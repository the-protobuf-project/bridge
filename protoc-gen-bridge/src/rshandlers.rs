// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders what fills protoc-gen-service's handlers of a service in Rust:
//! one closure for each method, which calls the same function as the impl of
//! tonic's trait. A large service has more than fit one function, so they are
//! written in parts: each fills its methods and hands the rest to the next.

use crate::model::Service;
use crate::pair::short;
use crate::render::Piece;
use crate::rsnames::module;
use crate::rsrender::{Target, piece};
use crate::rsserve::{func, refusal};
use askama::Template;
use kiln_abi::naming::snake;

type Res<T> = Result<T, String>;

/// How many methods one part fills.
const PART: usize = 10;

#[derive(Template)]
#[template(path = "rust/handlers.tpl", escape = "none")]
struct HandlersT<'a> {
    name: &'a str,
    sdk: &'a str,
    handlers: &'a str,
    this: String,
    /// The part after this one, or nothing in the last.
    next: String,
    /// "client", or "_client" when this part and the rest do not call.
    client: &'static str,
    methods: Vec<Handler>,
}

struct Handler {
    name: String,
    /// The function that makes the call, when the method makes one.
    func: String,
    /// The error it answers with, when it makes no call.
    refusal: Option<String>,
}

impl Target<'_> {
    /// protoc-gen-service's handlers of a service, the expression that fills
    /// them, and the parts that do it. All are empty when the bridge does not
    /// fill them.
    pub fn handlers(&self, s: &Service) -> Res<(String, String, Vec<Piece>)> {
        if self.service.is_empty() {
            return Ok(Default::default());
        }
        let name = short(&s.name);
        let package = module(self.service, self.types.proto_package(&s.file));
        let handlers = format!("{package}::{name}Handlers");
        let part = |i: usize| format!("{}_handlers{}", snake(name), i + 1);
        let chunks: Vec<_> = s.ops.chunks(PART).collect();
        for i in 0..chunks.len() {
            if let Some(op) = s.ops.iter().find(|op| func(name, op) == part(i)) {
                return Err(format!(
                    "{}: the method {} has the name of a part of its handlers",
                    s.name, op.name
                ));
            }
        }
        let mut pieces = Vec::new();
        for (i, chunk) in chunks.iter().enumerate() {
            let calls = chunks[i..]
                .iter()
                .flat_map(|c| c.iter())
                .any(|op| refusal(op).is_none());
            pieces.push(piece(HandlersT {
                name,
                sdk: self.sdk,
                handlers: &handlers,
                this: part(i),
                next: Some(i + 1)
                    .filter(|n| *n < chunks.len())
                    .map(part)
                    .unwrap_or_default(),
                client: if calls { "client" } else { "_client" },
                methods: chunk
                    .iter()
                    .map(|op| Handler {
                        name: snake(&op.name),
                        func: func(name, op),
                        refusal: refusal(op),
                    })
                    .collect(),
            })?);
        }
        let fill = match pieces.is_empty() {
            true => "Default::default()".to_owned(),
            false => format!("{}(&self.client, Default::default())", part(0)),
        };
        Ok((handlers, fill, pieces))
    }
}
