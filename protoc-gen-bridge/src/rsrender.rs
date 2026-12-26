// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders the model as Rust: one template for each job.

use crate::gotype::GoTypes;
use crate::lossy::Lossy;
use crate::model::{Converter, Enum, Kind, Rename};
use crate::pair::short;
use crate::render::Piece;
use crate::rsfield::{read, write};
use crate::rsnames::{conv, pb_path, sdk_field, sdk_type};
use askama::Template;
use kiln_abi::naming::rust_ident;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;
type Fields = Vec<(String, String)>;

/// What a Rust run generates against.
pub struct Target<'a> {
    pub types: &'a GoTypes,
    /// The SDK's crate, and the module where prost's packages are mounted.
    pub sdk: &'a str,
    pub proto: &'a str,
    /// The module of protoc-gen-service's output, when the bridge fills its
    /// handlers; "" for none.
    pub service: &'a str,
    /// The messages whose converter from the SDK can fail.
    pub lossy: &'a Lossy,
}

#[derive(Template)]
#[template(path = "rust/convert.tpl", escape = "none")]
struct ConvertT<'a> {
    name: &'a str,
    schema: &'a str,
    func: String,
    /// The value to convert: "_v" when no field of it pairs.
    arg: &'static str,
    sdk: String,
    pb: String,
    /// What the converter from the SDK returns, and what goes around the
    /// message it builds: nothing, or what makes it a Result.
    ret: String,
    wrap: (&'static str, &'static str),
    from: Option<Fields>,
    to: Option<Fields>,
}

#[derive(Template)]
#[template(path = "rust/enum.tpl", escape = "none")]
struct EnumT<'a> {
    name: &'a str,
    func: String,
    values: &'a [Rename],
}

pub fn piece<T: Template>(t: T) -> Res<Piece> {
    Ok((t.render().map_err(|e| e.to_string())?, BTreeSet::new()))
}

impl Target<'_> {
    pub fn converter(&self, c: &Converter) -> Res<Piece> {
        let name = short(&c.message);
        let pb = pb_path(self.types, self.proto, &c.message)?;
        let lossy = self.lossy.kind(&Kind::Message {
            name: c.message.clone(),
            schema: String::new(),
        });
        let (ret, wrap) = match lossy {
            true => (format!("Result<{pb}, bridgex::Unfit>"), ("Ok(", ")")),
            false => (pb.clone(), ("", "")),
        };
        let mut t = ConvertT {
            name,
            schema: &c.schema,
            func: conv(self.types, &c.message)?,
            arg: if c.fields.is_empty() { "_v" } else { "v" },
            sdk: format!("{}::types::{}", self.sdk, sdk_type(&c.schema)),
            pb,
            ret,
            wrap,
            from: None,
            to: None,
        };
        if c.from {
            let mut fields = Fields::new();
            for (i, p) in c.fields.iter().enumerate() {
                let always = p.required || p.shape != crate::model::Shape::One;
                // A property that a later field reads as well is copied.
                let again = c.fields[i + 1..].iter().any(|q| q.source == p.source);
                let copy = if again { ".clone()" } else { "" };
                fields.push((
                    rust_ident(&p.field),
                    read(
                        self,
                        p,
                        &format!("v.{}{copy}", sdk_field(&p.source)),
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
            for (i, p) in c.fields.iter().enumerate() {
                // A property that two fields hold is written from the last.
                if c.fields[i + 1..].iter().any(|q| q.source == p.source) {
                    continue;
                }
                fields.push((
                    sdk_field(&p.source),
                    write(self, p, &format!("v.{}", rust_ident(&p.field)), p.required)?,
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
}
