// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders one method of a bridge as Go.

use crate::gofield::{self, Field, Layout};
use crate::goinline::{Inline, inline};
use crate::gonames::{pb, sdk};
use crate::goscope::{Scope, Target};
use crate::model::{Kind, Op, Service, Shape};
use crate::pair::short;
use crate::render::{Piece, done};
use crate::rsnames::sdk_field;
use askama::Template;

type Res<T> = Result<T, String>;

#[derive(Template)]
#[template(path = "go/method.tpl", escape = "none")]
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
    /// A reply that is the whole message, by field.
    whole: Vec<Field>,
    /// A body spread over the request: its type, and each property.
    spread: Option<(String, Vec<Field>)>,
    /// A body spread over one field's message instead: how to get it, and
    /// its type for when it is unset.
    message: Option<(String, String)>,
    /// Whether err is needed before the call declares it.
    declare: bool,
    /// Path values whose conversion can fail: the name, and the expression.
    checked: Vec<(String, String)>,
    /// A reply field whose message the method reads itself.
    inline: Option<Inline>,
    /// Whether the reply may hold a value that its field cannot.
    lossy: bool,
}

/// One method. None for a method with no call, which the embedded
/// Unimplemented server answers.
pub fn method(s: &Service, op: &Op, target: &Target) -> Res<Option<Piece>> {
    if !op.unsupported.is_empty() {
        return Ok(None);
    }
    let mut scope = Scope::new(target, &s.file);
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
        whole: Vec::new(),
        spread: None,
        message: None,
        declare: false,
        checked: Vec::new(),
        inline: None,
        lossy: target.lossy.op(op),
    };
    if !op.enabled {
        scope.import("google.golang.org/grpc/codes", "");
        scope.import("google.golang.org/grpc/status", "");
        return done(t, scope).map(Some);
    }
    scope.helper("");
    let mut args = vec!["ctx".to_owned()];
    for (i, a) in op.args.iter().enumerate() {
        let (expr, fallible) = scope.to(&a.kind, &format!("req.Get{}()", pb(&a.field)))?;
        if fallible {
            t.checked.push((format!("arg{i}"), expr));
            args.push(format!("arg{i}"));
        } else {
            args.push(expr);
        }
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
    if let Some(s) = &op.spread {
        let ty = scope.sdk_type(&format!("{}JSONRequestBody", sdk(&op.id)));
        let recv = match s.field.as_str() {
            "" => "req",
            field => {
                t.message = Some((format!("req.Get{}()", pb(field)), scope.pb(&s.message)?));
                "msg"
            }
        };
        let fields = s.fields.iter().map(|p| {
            let dst = format!("body.{}", sdk(&p.source));
            gofield::to(&mut scope, p, recv, &dst, "return nil, err")
        });
        t.spread = Some((ty, fields.collect::<Res<_>>()?));
        args.push("body".into());
    }
    for p in &op.whole {
        let src = format!("in.{}", sdk(&p.source));
        t.whole.push(gofield::from(&mut scope, p, "out", &src)?);
    }
    let times = op.params.iter().filter(|p| p.kind == Kind::Timestamp);
    let times: Vec<String> = times.map(|p| format!("{:?}", p.source)).collect();
    if !times.is_empty() {
        args.push(format!("{}({})", scope.helper("Times"), times.join(", ")));
    }
    if op.has_params {
        // progenitor sends the parameters by its own names for them, sorted.
        let mut keys: Vec<&String> = op.all_params.iter().collect();
        keys.sort_by_key(|k| sdk_field(k));
        let keys: Vec<String> = keys.iter().map(|k| format!("{k:?}")).collect();
        args.push(format!("{}({})", scope.helper("Query"), keys.join(", ")));
    }
    t.declare =
        t.body.is_none() && (t.spread.is_some() || t.param_fields.iter().any(|f| f.fallible));
    t.call = format!("{}WithResponse({})", sdk(&op.id), args.join(", "));
    if let Some(r) = &op.reply {
        let src = format!("r.JSON{}", op.status);
        match &op.inline {
            Some(c) => t.inline = Some(inline(&mut scope, r, c, &src)?),
            // The SDK reads null as an empty value: the body tells them apart.
            None if r.nullable && r.shape == Shape::One => {
                let read = format!("!{}(r.Body) && {src}", scope.helper("Null"));
                let mut f = gofield::from(&mut scope, r, "out", &src)?;
                f.src = read;
                t.reply = Some(f);
            }
            None => t.reply = Some(gofield::from(&mut scope, r, "out", &src)?),
        }
    }
    done(t, scope).map(Some)
}
