// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders one method of a bridge as Go.

use crate::goexpr::Scope;
use crate::gofield::{self, Field, Layout};
use crate::gonames::{pb, sdk};
use crate::gotype::GoTypes;
use crate::model::{Op, Service};
use crate::pair::short;
use crate::render::{Piece, done};
use askama::Template;

type Res<T> = Result<T, String>;

#[derive(Template)]
#[template(path = "go/method.go.txt", escape = "none")]
struct MethodT<'a> {
    op: &'a Op,
    service: &'a str,
    input: String,
    output: String,
    body: Option<Field>,
    params: Option<String>,
    param_fields: Vec<Field>,
    call: String,
    post: bool,
    reply: Option<Field>,
}

/// One method. None for a method with no call, which the embedded
/// Unimplemented server answers.
pub fn method(s: &Service, op: &Op, types: &GoTypes, sdk_path: &str) -> Res<Option<Piece>> {
    if !op.unsupported.is_empty() {
        return Ok(None);
    }
    let mut scope = Scope::new(types, &s.file, sdk_path);
    scope.import("context", "");
    let (input, output) = (scope.pb(&op.input)?, scope.pb(&op.output)?);
    let mut t = MethodT {
        op,
        service: short(&s.name),
        input,
        output,
        body: None,
        params: None,
        param_fields: Vec::new(),
        call: String::new(),
        post: op.verb == "POST",
        reply: None,
    };
    if !op.enabled {
        scope.import("google.golang.org/grpc/codes", "");
        scope.import("google.golang.org/grpc/status", "");
        return done(t, scope).map(Some);
    }
    let mut args = vec!["ctx".to_owned()];
    for a in &op.args {
        args.push(scope.to(&a.kind, &format!("req.Get{}()", pb(&a.field)))?.0);
    }
    if op.has_params {
        t.params = Some(scope.sdk_type(&format!("{}Params", sdk(&op.id))));
        args.push("params".into());
        for p in &op.params {
            t.param_fields.push(gofield::to(
                &mut scope,
                p,
                "req",
                &format!("params.{}", sdk(&p.source)),
                "return nil, err",
            )?);
        }
    }
    if let Some(b) = &op.body {
        t.body = Some(gofield::to(
            &mut scope,
            b,
            "req",
            "body",
            "return nil, err",
        )?);
        args.push("body".into());
    }
    t.call = format!("{}WithResponse({})", sdk(&op.id), args.join(", "));
    if let Some(r) = &op.reply {
        t.reply = Some(gofield::from(
            &mut scope,
            r,
            "out",
            &format!("r.JSON{}", op.status),
        )?);
    }
    done(t, scope).map(Some)
}
