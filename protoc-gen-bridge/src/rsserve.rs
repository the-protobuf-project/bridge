// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders a service as Rust: the type that answers it, and the methods of
//! tonic's trait. tonic wants the methods in one impl, and a large service
//! has more than fit one file, so they are written in parts: each part is a
//! macro that hands its methods on to the next, and the last writes the impl.

use crate::model::{Op, Service};
use crate::pair::short;
use crate::render::Piece;
use crate::rsnames::{module, pb_path};
use crate::rsrender::{Target, piece};
use askama::Template;
use kiln_abi::naming::snake;

type Res<T> = Result<T, String>;

/// How many methods go in one part.
const PART: usize = 24;

/// How many methods a service may have and need no parts: rustfmt, which
/// leaves a macro as written, may give a method of a plain impl many lines.
const PLAIN: usize = 10;

#[derive(Template)]
#[template(path = "rust/service.tpl", escape = "none")]
struct ServiceT<'a> {
    name: &'a str,
    sdk: &'a str,
    server: &'a str,
    /// No method of the service has a call that is switched on.
    idle: bool,
    /// The macro of the first part, or nothing when methods has them all.
    first: String,
    methods: &'a [Method],
    /// protoc-gen-service's handlers of the service, and the expression that
    /// fills them; both empty when the bridge does not fill them.
    handlers: String,
    fill: String,
}

#[derive(Template)]
#[template(path = "rust/part.tpl", escape = "none")]
struct PartT<'a> {
    name: &'a str,
    server: &'a str,
    this: String,
    /// The macro of the next part, or nothing in the last one.
    next: String,
    methods: &'a [Method],
}

struct Method {
    name: String,
    arg: &'static str,
    input: String,
    output: String,
    body: String,
}

impl Target<'_> {
    /// The type that answers a service, the parts of its methods, and the
    /// pieces that fill protoc-gen-service's handlers.
    pub fn service(&self, s: &Service) -> Res<(Piece, Vec<Piece>, Vec<Piece>)> {
        let name = short(&s.name);
        let module = module(self.proto, self.types.proto_package(&s.file));
        let server = format!("{module}::{}_server::{name}", snake(name));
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
        let chunks: Vec<&[Method]> = match methods.len() {
            n if n <= PLAIN => Vec::new(),
            _ => methods.chunks(PART).collect(),
        };
        let part = |i: usize| format!("{}_{}", snake(name), i + 1);
        let mut parts = Vec::new();
        for (i, chunk) in chunks.iter().enumerate() {
            parts.push(piece(PartT {
                name,
                server: &server,
                this: part(i),
                next: Some(i + 1)
                    .filter(|n| *n < chunks.len())
                    .map(part)
                    .unwrap_or_default(),
                methods: chunk,
            })?);
        }
        let (handlers, fill, fillers) = self.handlers(s)?;
        let head = piece(ServiceT {
            name,
            sdk: self.sdk,
            server: &server,
            idle: self.service.is_empty()
                && s.ops
                    .iter()
                    .all(|op| !op.unsupported.is_empty() || !op.enabled),
            first: if chunks.is_empty() {
                String::new()
            } else {
                part(0)
            },
            methods: &methods,
            handlers,
            fill,
        })?;
        Ok((head, parts, fillers))
    }
}

/// The name of the function that makes a method's call.
pub fn func(service: &str, op: &Op) -> String {
    format!("{}_{}", snake(service), snake(&op.name))
}

/// The error a method answers with when it makes no call: UNIMPLEMENTED when
/// the bridge has none, PERMISSION_DENIED when it changes data and is not
/// switched on.
pub fn refusal(op: &Op) -> Option<String> {
    if !op.unsupported.is_empty() {
        let why = format!(
            "{} has no call to the source API; see bridge.report.md",
            op.name
        );
        return Some(format!("Err(tonic::Status::unimplemented({why:?}))"));
    }
    if !op.enabled {
        let why = format!(
            "{} changes data and is not switched on: list it under writes in bridge.yaml",
            op.name
        );
        return Some(format!("Err(tonic::Status::permission_denied({why:?}))"));
    }
    None
}

fn method_body(service: &str, op: &Op) -> (&'static str, String) {
    if let Some(err) = refusal(op) {
        return ("_request", err);
    }
    (
        "request",
        format!(
            "{}(&self.client, request.into_inner()).await.map(tonic::Response::new)",
            func(service, op)
        ),
    )
}
