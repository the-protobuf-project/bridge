// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders one method's call to the SDK as Rust.

use crate::model::{Kind, Op, Pair, Shape};
use crate::render::Piece;
use crate::rsexpr::{read, write};
use crate::rsinline::inline;
use crate::rsnames::{pb_path, sdk_field, sdk_scalar, sdk_type};
use crate::rsrender::Target;
use askama::Template;
use kiln_abi::naming::rust_ident;
use std::collections::BTreeSet;

type Res<T> = Result<T, String>;

#[derive(Template)]
#[template(path = "rust/method.tpl", escape = "none")]
struct MethodT<'a> {
    op: &'a Op,
    sdk: &'a str,
    func: String,
    req: &'static str,
    input: String,
    output: String,
    lets: Vec<(String, String)>,
    call: String,
    args: String,
    post: bool,
    reply: bool,
    out: Vec<(String, String)>,
}

/// Whether progenitor takes a value of this pair by reference.
fn by_ref(p: &Pair) -> bool {
    p.shape != Shape::One
        || match &p.kind {
            Kind::Scalar { source, format, .. } => sdk_scalar(source, format) == "String",
            Kind::Id { source, .. } => source != "integer",
            Kind::Enum { .. } => false,
            _ => true,
        }
}

/// A local name for the value of a parameter.
fn local(source: &str) -> String {
    let name = sdk_field(source);
    match name.as_str() {
        "client" | "req" | "r" | "v" | "body" => format!("{name}_"),
        _ => name,
    }
}

/// The function that makes the call of one method. None for a method with
/// no call or one not switched on, which the service answers itself.
pub fn method(target: &Target, func: String, op: &Op) -> Res<Option<Piece>> {
    let types = target.types;
    if !op.unsupported.is_empty() || !op.enabled {
        return Ok(None);
    }
    let (mut lets, mut args) = (Vec::new(), Vec::new());
    for a in &op.args {
        let name = local(&a.source);
        lets.push((
            name.clone(),
            write(types, a, &format!("req.{}", rust_ident(&a.field)), true)?,
        ));
        args.push(if by_ref(a) { format!("&{name}") } else { name });
    }
    // progenitor puts the other parameters after the path's, by name.
    let mut rest: Vec<(String, Option<&Pair>)> = Vec::new();
    for name in &op.all_params {
        rest.push((
            sdk_field(name),
            op.params.iter().find(|p| &p.source == name),
        ));
    }
    rest.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, pair) in rest {
        let Some(p) = pair else {
            args.push("None".to_owned());
            continue;
        };
        let name = local(&p.source);
        lets.push((
            name.clone(),
            write(
                types,
                p,
                &format!("req.{}", rust_ident(&p.field)),
                p.required,
            )?,
        ));
        args.push(match (p.required, by_ref(p), p.shape) {
            (true, true, _) => format!("&{name}"),
            (false, true, Shape::One) if p.kind == Kind::Timestamp => format!("{name}.as_ref()"),
            (false, true, Shape::One) => format!("{name}.as_deref()"),
            (false, true, _) => format!("Some(&{name}).filter(|x| !x.is_empty())"),
            (_, false, _) => name,
        });
    }
    if let Some(b) = &op.body {
        lets.push((
            "body".to_owned(),
            write(types, b, &format!("req.{}", rust_ident(&b.field)), true)?,
        ));
        args.push(body_arg(b.nullable));
    }
    if let Some(s) = &op.spread {
        let name = match s.schema.as_str() {
            "" => format!("{}Body", sdk_type(&op.id)),
            schema => sdk_type(schema),
        };
        let mut body = format!("{}::types::{name} {{\n", target.sdk);
        for p in &s.fields {
            let value = write(
                types,
                p,
                &format!("req.{}", rust_ident(&p.field)),
                p.required,
            )?;
            body += &format!("{}: {value},\n", sdk_field(&p.source));
        }
        for p in &s.spare {
            body += &format!("{}: Default::default(),\n", sdk_field(p));
        }
        lets.push(("body".to_owned(), body + "}"));
        args.push(body_arg(s.nullable));
    }
    let mut out = Vec::new();
    for f in &op.out_fields {
        if f == "next_page_token" && op.next.is_some() {
            out.push((rust_ident(f), "next".to_owned()));
            continue;
        }
        if let Some(p) = op.whole.iter().find(|p| &p.field == f) {
            let always = p.required || p.shape != Shape::One;
            let src = format!("v.{}", sdk_field(&p.source));
            out.push((rust_ident(f), read(types, p, &src, always)?));
            continue;
        }
        let expr = match op.reply.as_ref().filter(|r| &r.field == f) {
            Some(r) if op.inline.is_some() => {
                let c = op.inline.as_ref().ok_or("no inline reply")?;
                inline(types, target.proto, op, r, c)?
            }
            // A reply that may be null is an Option in the SDK.
            Some(r) => read(types, r, "v", r.shape != Shape::One || !r.nullable)?,
            None => "Default::default()".to_owned(),
        };
        out.push((rust_ident(f), expr));
    }
    let t = MethodT {
        op,
        func,
        req: if lets.is_empty() { "_req" } else { "req" },
        sdk: target.sdk,
        input: pb_path(types, target.proto, &op.input)?,
        output: pb_path(types, target.proto, &op.output)?,
        lets,
        call: sdk_field(&op.id),
        args: args.join(", "),
        post: op.verb == "POST",
        reply: op.reply.is_some() || !op.whole.is_empty(),
        out,
    };
    Ok(Some((
        t.render().map_err(|e| e.to_string())?,
        BTreeSet::new(),
    )))
}

/// The body as the SDK takes it: an Option when the source lets it be null.
fn body_arg(nullable: bool) -> String {
    if nullable { "Some(&body)" } else { "&body" }.to_owned()
}
