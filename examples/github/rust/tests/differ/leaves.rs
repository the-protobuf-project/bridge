// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Where two replies differ: each value that is not the same in both, by
//! its place in the reply.

use serde_json::Value;

/// One value that differs: where, and what Go and Rust gave.
pub struct Leaf {
    pub at: String,
    pub go: String,
    pub rust: String,
}

/// The values that differ between Go's reply and Rust's.
pub fn leaves(go: &Value, rust: &Value) -> Vec<Leaf> {
    let mut out = Vec::new();
    walk("", Some(go), Some(rust), &mut out);
    out
}

fn show(v: Option<&Value>) -> String {
    v.map_or("absent".into(), |v| v.to_string())
}

fn walk(at: &str, go: Option<&Value>, rust: Option<&Value>, out: &mut Vec<Leaf>) {
    match (go, rust) {
        (Some(Value::Object(g)), Some(Value::Object(r))) => {
            let mut keys: Vec<&String> = g.keys().chain(r.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                walk(&format!("{at}.{k}"), g.get(k), r.get(k), out);
            }
        }
        (Some(Value::Array(g)), Some(Value::Array(r))) => {
            for i in 0..g.len().max(r.len()) {
                walk(&format!("{at}[{i}]"), g.get(i), r.get(i), out);
            }
        }
        (g, r) if g != r => out.push(Leaf {
            at: if at.is_empty() { ".".into() } else { at.into() },
            go: show(g),
            rust: show(r),
        }),
        _ => {}
    }
}
