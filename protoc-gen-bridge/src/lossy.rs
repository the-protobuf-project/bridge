// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Which values a reply may hold that their proto field cannot: a number too
//! large, or text that is not what its format says. Reading such a value
//! fails the method, so each renderer needs to know which converters can.

use crate::model::{Kind, Model, Op};
use std::collections::BTreeSet;

/// The messages whose converter from the SDK can fail, for one language.
#[derive(Debug)]
pub struct Lossy {
    messages: BTreeSet<String>,
    /// Whether reading one value of this kind can fail, messages aside.
    leaf: fn(&Kind) -> bool,
}

impl Lossy {
    /// Finds the messages: those with a field that can fail, and then those
    /// that hold one of them, until no more are found.
    pub fn new(m: &Model, leaf: fn(&Kind) -> bool) -> Self {
        let mut out = Lossy {
            messages: BTreeSet::new(),
            leaf,
        };
        loop {
            let found: Vec<&str> = m
                .converters
                .iter()
                .filter(|c| !out.messages.contains(&c.message))
                .filter(|c| c.fields.iter().any(|p| out.kind(&p.kind)))
                .map(|c| c.message.as_str())
                .collect();
            if found.is_empty() {
                return out;
            }
            out.messages.extend(found.into_iter().map(str::to_owned));
        }
    }

    /// Whether reading one value of this kind can fail.
    pub fn kind(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Message { name, .. } => self.messages.contains(name),
            _ => (self.leaf)(kind),
        }
    }

    /// Whether reading the reply of this method can fail.
    pub fn op(&self, op: &Op) -> bool {
        let reply = match &op.inline {
            Some(c) => c.fields.iter().any(|p| self.kind(&p.kind)),
            None => op.reply.iter().any(|p| self.kind(&p.kind)),
        };
        reply || op.whole.iter().any(|p| self.kind(&p.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Converter, Pair};

    fn converter(message: &str, kinds: Vec<Kind>) -> Converter {
        let pair = |kind| Pair {
            kind,
            ..Pair::default()
        };
        Converter {
            message: message.to_owned(),
            fields: kinds.into_iter().map(pair).collect(),
            ..Converter::default()
        }
    }

    fn holds(name: &str) -> Kind {
        Kind::Message {
            name: name.to_owned(),
            schema: String::new(),
        }
    }

    #[test]
    fn a_message_that_holds_a_lossy_one_is_lossy() {
        let model = Model {
            converters: vec![
                converter("a.Outer", vec![holds("a.Middle")]),
                converter("a.Middle", vec![holds("a.Inner"), holds("a.Outer")]),
                converter("a.Inner", vec![Kind::Bytes]),
                converter("a.Plain", vec![Kind::Timestamp, holds("a.Other")]),
            ],
            ..Model::default()
        };
        let lossy = Lossy::new(&model, |k| *k == Kind::Bytes);
        for name in ["a.Outer", "a.Middle", "a.Inner"] {
            assert!(lossy.kind(&holds(name)), "{name}");
        }
        assert!(!lossy.kind(&holds("a.Plain")));
    }
}
