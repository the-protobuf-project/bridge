// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Renders, in Rust, the reply message of one method from what the SDK
//! answered.

use crate::model::{Op, Shape};
use crate::rsfield::read;
use crate::rsinline::inline;
use crate::rsnames::sdk_field;
use crate::rsrender::Target;
use kiln_abi::naming::rust_ident;

type Res<T> = Result<T, String>;

/// The reply message of a method, ready to print.
pub struct Reply {
    /// Each field with its value, read from the SDK's reply v.
    pub fields: Vec<(String, String)>,
    /// What goes around the message to make it the method's Result.
    pub wrap: (String, String),
}

/// The reply message of op. Where a value may not fit its field, the message
/// is built in a closure, and a value that does not fit is answered as an
/// answer that could not be read.
pub fn reply(target: &Target, op: &Op) -> Res<Reply> {
    let mut out = Vec::new();
    for f in &op.out_fields {
        if f == "next_page_token" && op.next.is_some() {
            out.push((rust_ident(f), "next".to_owned()));
            continue;
        }
        if let Some(p) = op.whole.iter().find(|p| &p.field == f) {
            let always = p.required || p.shape != Shape::One;
            let src = format!("v.{}", sdk_field(&p.source));
            out.push((rust_ident(f), read(target, p, &src, always)?));
            continue;
        }
        let expr = match op.reply.as_ref().filter(|r| &r.field == f) {
            Some(r) if op.inline.is_some() => {
                let c = op.inline.as_ref().ok_or("no inline reply")?;
                inline(target, op, r, c)?
            }
            // A reply that may be null is an Option in the SDK.
            Some(r) => read(target, r, "v", r.shape != Shape::One || !r.nullable)?,
            None => "Default::default()".to_owned(),
        };
        out.push((rust_ident(f), expr));
    }
    let wrap = match target.lossy.op(op) {
        true => (
            "let read = || Ok::<_, bridgex::Unfit>(".to_owned(),
            format!(");\n    read().map_err(|_| bridgex::unread({:?}))", op.id),
        ),
        false => ("Ok(".to_owned(), ")".to_owned()),
    };
    Ok(Reply { fields: out, wrap })
}
