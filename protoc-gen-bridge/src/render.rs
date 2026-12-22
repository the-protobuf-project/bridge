// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders the model as Go: one template for each job, and files packed so
//! that none passes the line limit.

use crate::goexpr::Scope;
use crate::gofield::{self, Field, Layout};
use crate::gonames::sdk;
use crate::gotype::GoTypes;
use crate::model::{Converter, Enum, Model, Rename, Service};
use crate::pair::short;
use askama::Template;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;
type Imports = BTreeSet<(String, String)>;
/// A piece of a file and what it imports.
pub type Piece = (String, Imports);

#[derive(Template)]
#[template(path = "go/convert.go.txt", escape = "none")]
struct ConvertT<'a> {
    name: &'a str,
    schema: &'a str,
    sdk: String,
    from: Option<Vec<Field>>,
    to: Option<Vec<Field>>,
}

#[derive(Template)]
#[template(path = "go/enum.go.txt", escape = "none")]
struct EnumT<'a> {
    name: &'a str,
    prefix: &'a str,
    values: &'a [Rename],
}

#[derive(Template)]
#[template(path = "go/service.go.txt", escape = "none")]
struct ServiceT<'a> {
    name: &'a str,
}

#[derive(Template)]
#[template(path = "go/helpers.go.txt", escape = "none")]
struct HelpersT {}

#[derive(Template)]
#[template(path = "go/file.go.txt", escape = "none")]
pub struct FileT<'a> {
    pub header: &'a str,
    pub package: &'a str,
    pub imports: Vec<String>,
    pub bodies: Vec<String>,
}

pub fn done<T: Template>(t: T, scope: Scope) -> Res<Piece> {
    Ok((t.render().map_err(|e| e.to_string())?, scope.imports))
}

pub fn converter(c: &Converter, types: &GoTypes, sdk_path: &str) -> Res<Piece> {
    let mut scope = Scope::new(types, &c.file, sdk_path);
    let name = types.ident(&c.message)?.1;
    let mut t = ConvertT {
        name,
        schema: &c.schema,
        sdk: scope.sdk_type(&sdk(&c.schema)),
        from: None,
        to: None,
    };
    if c.from {
        let fields = c
            .fields
            .iter()
            .map(|p| gofield::from(&mut scope, p, "out", &format!("in.{}", sdk(&p.source))));
        t.from = Some(fields.collect::<Res<_>>()?);
    }
    if c.to {
        let fields = c.fields.iter().map(|p| {
            gofield::to(
                &mut scope,
                p,
                "in",
                &format!("out.{}", sdk(&p.source)),
                "return out, err",
            )
        });
        t.to = Some(fields.collect::<Res<_>>()?);
    }
    done(t, scope)
}

pub fn enumeration(e: &Enum, types: &GoTypes) -> Res<Piece> {
    let t = EnumT {
        name: types.ident(&e.name)?.1,
        prefix: types.prefix(&e.name)?,
        values: &e.values,
    };
    Ok((t.render().map_err(|e| e.to_string())?, Imports::new()))
}

pub fn service(s: &Service, types: &GoTypes, sdk_path: &str) -> Res<Piece> {
    let mut scope = Scope::new(types, &s.file, sdk_path);
    scope.sdk_type("");
    done(
        ServiceT {
            name: short(&s.name),
        },
        scope,
    )
}

pub fn helpers() -> Res<Piece> {
    let paths = [
        "context",
        "errors",
        "net/http",
        "strconv",
        "strings",
        "google.golang.org/grpc/codes",
        "google.golang.org/grpc/status",
    ];
    let imports = paths
        .iter()
        .map(|p| ((*p).to_owned(), String::new()))
        .collect();
    Ok((HelpersT {}.render().map_err(|e| e.to_string())?, imports))
}

/// Everything the model asks for, as (proto file, job, piece), in a fixed
/// order. The job names the file a piece goes to.
pub fn pieces(
    m: &Model,
    types: &GoTypes,
    sdk_path: &str,
) -> Res<Vec<(String, &'static str, Piece)>> {
    let mut out = Vec::new();
    for s in &m.services {
        out.push((s.file.clone(), "service", service(s, types, sdk_path)?));
        for op in &s.ops {
            if let Some(piece) = crate::gomethod::method(s, op, types, sdk_path)? {
                out.push((s.file.clone(), "methods", piece));
            }
        }
    }
    for c in &m.converters {
        out.push((c.file.clone(), "convert", converter(c, types, sdk_path)?));
    }
    for e in &m.enums {
        out.push((e.file.clone(), "enums", enumeration(e, types)?));
    }
    Ok(out)
}
