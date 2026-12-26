// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders the model as Go: one template for each job, and files packed so
//! that none passes the line limit.

use crate::gofield::{self, Field, Layout};
use crate::gonames::sdk;
use crate::goscope::{Scope, Target};
use crate::model::{Converter, Enum, Model, Rename, Service};
use crate::pair::short;
use askama::Template;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;
type Imports = BTreeSet<(String, String)>;
/// A piece of a file and what it imports.
pub type Piece = (String, Imports);

#[derive(Template)]
#[template(path = "go/convert.tpl", escape = "none")]
struct ConvertT<'a> {
    name: &'a str,
    ty: String,
    schema: &'a str,
    sdk: String,
    from: Option<Vec<Field>>,
    to: Option<Vec<Field>>,
}

#[derive(Template)]
#[template(path = "go/enum.tpl", escape = "none")]
struct EnumT<'a> {
    name: &'a str,
    ty: String,
    prefix: String,
    values: &'a [Rename],
}

#[derive(Template)]
#[template(path = "go/service.tpl", escape = "none")]
struct ServiceT<'a> {
    name: &'a str,
    pb: &'a str,
    /// protoc-gen-service's package, when the bridge fills its handlers.
    svc: Option<String>,
    methods: Vec<&'a str>,
}

#[derive(Template)]
#[template(path = "go/helpers.tpl", escape = "none")]
struct HelpersT {}

#[derive(Template)]
#[template(path = "go/file.tpl", escape = "none")]
pub struct FileT<'a> {
    pub header: &'a str,
    pub package: &'a str,
    pub imports: Vec<String>,
    pub bodies: Vec<String>,
}

pub fn done<T: Template>(t: T, scope: Scope) -> Res<Piece> {
    Ok((t.render().map_err(|e| e.to_string())?, scope.imports))
}

pub fn converter(c: &Converter, target: &Target) -> Res<Piece> {
    let mut scope = Scope::new(target, &c.file);
    let name = target.types.ident(&c.message)?.1;
    let mut t = ConvertT {
        name,
        ty: scope.pb(&c.message)?,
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

pub fn enumeration(e: &Enum, target: &Target) -> Res<Piece> {
    let mut scope = Scope::new(target, &e.file);
    let pb = target.types.package(&e.file)?.name.clone();
    let t = EnumT {
        name: target.types.ident(&e.name)?.1,
        ty: scope.pb(&e.name)?,
        prefix: format!("{pb}.{}", target.types.prefix(&e.name)?),
        values: &e.values,
    };
    done(t, scope)
}

pub fn service(s: &Service, target: &Target) -> Res<Piece> {
    let mut scope = Scope::new(target, &s.file);
    scope.sdk_type("");
    let pb = target.types.package(&s.file)?;
    scope.import(&pb.path, "");
    let svc = match target.service {
        "" => None,
        module => {
            let p = target.types.service(&s.file, module)?;
            scope.import(&p.path, "");
            Some(p.name)
        }
    };
    let methods = s.ops.iter().map(|op| op.name.as_str()).collect();
    done(
        ServiceT {
            name: short(&s.name),
            pb: &pb.name,
            svc,
            methods,
        },
        scope,
    )
}

pub fn helpers() -> Res<Piece> {
    let paths = [
        "context",
        "errors",
        "net/http",
        "net/url",
        "slices",
        "sort",
        "strconv",
        "strings",
        "time",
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
pub fn pieces(m: &Model, target: &Target) -> Res<Vec<(String, &'static str, Piece)>> {
    let mut out = Vec::new();
    for s in &m.services {
        out.push((s.file.clone(), "service", service(s, target)?));
        for op in &s.ops {
            if let Some(piece) = crate::gomethod::method(s, op, target)? {
                out.push((s.file.clone(), "methods", piece));
            }
        }
    }
    out.extend(crate::register::go(m, target)?);
    for c in m.converters.iter().filter(|c| c.from || c.to) {
        out.push((c.file.clone(), "convert", converter(c, target)?));
    }
    for e in &m.enums {
        out.push((e.file.clone(), "enums", enumeration(e, target)?));
    }
    Ok(out)
}
