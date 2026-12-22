// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders the model as Rust: one template for each job.

use crate::gotype::GoTypes;
use crate::model::{Converter, Enum, Op, Rename, Service};
use crate::pair::short;
use crate::render::Piece;
use crate::rsexpr::{read, write};
use crate::rsnames::{conv, module, pb_path, sdk_field, sdk_type};
use askama::Template;
use kiln_abi::naming::{rust_ident, snake};
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;
type Fields = Vec<(String, String)>;

/// What a Rust run generates against.
pub struct Target<'a> {
    pub types: &'a GoTypes,
    /// The SDK's crate, and the module where prost's packages are mounted.
    pub sdk: &'a str,
    pub proto: &'a str,
}

#[derive(Template)]
#[template(path = "rust/convert.rs.txt", escape = "none")]
struct ConvertT<'a> {
    name: &'a str,
    schema: &'a str,
    func: String,
    sdk: String,
    pb: String,
    from: Option<Fields>,
    to: Option<Fields>,
}

#[derive(Template)]
#[template(path = "rust/enum.rs.txt", escape = "none")]
struct EnumT<'a> {
    name: &'a str,
    func: String,
    values: &'a [Rename],
}

#[derive(Template)]
#[template(path = "rust/service.rs.txt", escape = "none")]
struct ServiceT<'a> {
    name: &'a str,
    sdk: &'a str,
    server: String,
    /// No method of the service has a call that is switched on.
    idle: bool,
    methods: Vec<Method>,
}

struct Method {
    name: String,
    arg: &'static str,
    input: String,
    output: String,
    body: String,
}

fn piece<T: Template>(t: T) -> Res<Piece> {
    Ok((t.render().map_err(|e| e.to_string())?, BTreeSet::new()))
}

impl Target<'_> {
    pub fn converter(&self, c: &Converter) -> Res<Piece> {
        let name = short(&c.message);
        let mut t = ConvertT {
            name,
            schema: &c.schema,
            func: conv(self.types, &c.message)?,
            sdk: format!("{}::types::{}", self.sdk, sdk_type(&c.schema)),
            pb: pb_path(self.types, self.proto, &c.message)?,
            from: None,
            to: None,
        };
        if c.from {
            let mut fields = Fields::new();
            for p in &c.fields {
                let always = p.required || p.shape != crate::model::Shape::One;
                fields.push((
                    rust_ident(&p.field),
                    read(
                        self.types,
                        p,
                        &format!("v.{}", sdk_field(&p.source)),
                        always,
                    )?,
                ));
            }
            fields.extend(
                c.spare_fields
                    .iter()
                    .map(|f| (rust_ident(f), "Default::default()".to_owned())),
            );
            t.from = Some(fields);
        }
        if c.to {
            let mut fields = Fields::new();
            for p in &c.fields {
                fields.push((
                    sdk_field(&p.source),
                    write(
                        self.types,
                        p,
                        &format!("v.{}", rust_ident(&p.field)),
                        p.required,
                    )?,
                ));
            }
            for (property, required) in &c.spare_properties {
                if *required {
                    return Err(format!(
                        "{}: the source always wants the property {property}, and no field fills it",
                        c.message
                    ));
                }
                fields.push((sdk_field(property), "Default::default()".to_owned()));
            }
            t.to = Some(fields);
        }
        piece(t)
    }

    pub fn enumeration(&self, e: &Enum) -> Res<Piece> {
        piece(EnumT {
            name: short(&e.name),
            func: conv(self.types, &e.name)?,
            values: &e.values,
        })
    }

    pub fn service(&self, s: &Service) -> Res<Piece> {
        let name = short(&s.name);
        let module = module(self.proto, self.types.proto_package(&s.file));
        let mut methods = Vec::new();
        for op in &s.ops {
            let (arg, body) = method_body(name, op);
            methods.push(Method {
                name: snake(&op.name),
                arg,
                input: pb_path(self.types, self.proto, &op.input)?,
                output: pb_path(self.types, self.proto, &op.output)?,
                body,
            });
        }
        piece(ServiceT {
            name,
            sdk: self.sdk,
            idle: s
                .ops
                .iter()
                .all(|op| !op.unsupported.is_empty() || !op.enabled),
            server: format!("{module}::{}_server::{name}", snake(name)),
            methods,
        })
    }
}

/// The name of the function that makes a method's call.
pub fn func(service: &str, op: &Op) -> String {
    format!("{}_{}", snake(service), snake(&op.name))
}

fn method_body(service: &str, op: &Op) -> (&'static str, String) {
    if !op.unsupported.is_empty() {
        let why = format!(
            "{} has no call to the source API; see bridge.report.md",
            op.name
        );
        return (
            "_request",
            format!("Err(tonic::Status::unimplemented({why:?}))"),
        );
    }
    if !op.enabled {
        let why = format!(
            "{} changes data and is not switched on: list it under writes in bridge.yaml",
            op.name
        );
        return (
            "_request",
            format!("Err(tonic::Status::permission_denied({why:?}))"),
        );
    }
    (
        "request",
        format!(
            "{}(&self.client, request.into_inner()).await.map(tonic::Response::new)",
            func(service, op)
        ),
    )
}
