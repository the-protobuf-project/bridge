// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! What the source API sends for each enum value. onramp writes it in the
//! value's comment, as: Wire value "available".

use crate::model::{Enum, Rename};
use kiln_abi::irv1;

const MARK: &str = "Wire value \"";

/// The wire value in a comment, if it names one.
fn wire(comment: &str) -> Option<String> {
    let rest = &comment[comment.find(MARK)? + MARK.len()..];
    Some(rest[..rest.find('"')?].to_owned())
}

/// Adds the enums of a file, and of its messages at any depth, that have a
/// wire value.
pub fn collect(file: &irv1::File, out: &mut Vec<Enum>) {
    let from = out.len();
    for e in &file.enums {
        add(e, out);
    }
    for m in &file.messages {
        nested(m, out);
    }
    for e in &mut out[from..] {
        e.file = file.node.name.clone();
    }
}

fn nested(m: &irv1::Message, out: &mut Vec<Enum>) {
    for e in &m.enums {
        add(e, out);
    }
    for inner in &m.messages {
        nested(inner, out);
    }
}

fn add(e: &irv1::Enum, out: &mut Vec<Enum>) {
    let values: Vec<Rename> = e
        .values
        .iter()
        .filter_map(|v| {
            let name = v
                .node
                .name
                .rsplit('.')
                .next()
                .unwrap_or_default()
                .to_owned();
            wire(&v.node.comment).map(|source| Rename {
                name,
                source,
                number: v.number,
            })
        })
        .collect();
    if !values.is_empty() {
        out.push(Enum {
            file: String::new(),
            name: e.node.name.clone(),
            values,
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn wire_value() {
        assert_eq!(super::wire("Wire value \"sold\"."), Some("sold".into()));
        assert_eq!(
            super::wire("pet status\n\nWire value \"a b\"."),
            Some("a b".into())
        );
        assert_eq!(super::wire("The value is unknown."), None);
    }
}
