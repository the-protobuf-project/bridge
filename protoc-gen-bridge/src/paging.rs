// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Paging by page number: page_size and page_token as the parameters that
//! bridge.yaml names, and next_page_token from the Link header.

use crate::build::Builder;
use crate::model::{Kind, Op, Pair, Shape};
use crate::pair::short;
use crate::spec::Param;
use kiln_abi::irv1;

impl Builder<'_, '_> {
    /// The paging field of the request that the parameter carries, if any.
    pub fn page_field<'m>(&self, input: &'m irv1::Message, param: &str) -> Option<&'m irv1::Field> {
        let paging = &self.cfg.paging;
        let name = match param {
            "" => return None,
            p if p == paging.size => "page_size",
            p if p == paging.page => "page_token",
            _ => return None,
        };
        input.fields.iter().find(|f| short(&f.node.name) == name)
    }

    /// The pair of page_token and the parameter with the page's number: the
    /// token is the number, written as text.
    pub fn token(&self, field: &irv1::Field, p: &Param) -> Option<Pair> {
        let token = short(&field.node.name) == "page_token" && p.name == self.cfg.paging.page;
        (token && p.schema.kind == "integer" && p.place == "query").then(|| Pair {
            field: "page_token".into(),
            source: p.name.clone(),
            shape: Shape::One,
            kind: Kind::Id {
                prefix: String::new(),
                source: p.schema.kind.clone(),
                format: p.schema.format.clone(),
                property: String::new(),
            },
            ..Pair::default()
        })
    }

    /// Says where next_page_token comes from, or that nothing fills it.
    pub fn next(&self, output: &irv1::Message, op: &mut Op) {
        if !output
            .fields
            .iter()
            .any(|f| short(&f.node.name) == "next_page_token")
        {
            return;
        }
        let sent = op.params.iter().find(|p| p.field == "page_token");
        match sent.filter(|_| self.cfg.paging.next == "link") {
            Some(p) => op.next = Some(p.source.clone()),
            None => op.unread.push("next_page_token".into()),
        }
    }
}
