// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! A page of a list: the reply message holds one list beside its page
//! token and the fields that pair by name (a count), and the schema one
//! list that pairs with it, whatever each is called.

use crate::build::Builder;
use crate::model::{Home, Kind, Op, Pair, Shape};
use crate::pair::short;
use crate::schema::Schema;
use crate::whole::within;
use kiln_abi::irv1;
use std::collections::BTreeSet;

impl Builder<'_, '_> {
    /// The pair of the one field of the reply message that is not paired
    /// with the one list of the schema s that pairs with it. None when there is no such pair; the
    /// reason when s has only one list and it gives one.
    pub fn page(
        &mut self,
        output: &irv1::Message,
        s: &Schema,
        key: &str,
        op: &mut Op,
        paired: &BTreeSet<String>,
    ) -> Option<Result<Pair, String>> {
        let rest = |f: &&irv1::Field| {
            let name = short(&f.node.name);
            name != "next_page_token" && !paired.contains(name)
        };
        let mut fields = output.fields.iter().filter(rest);
        let field = fields.next()?;
        if fields.next().is_some() {
            return None;
        }
        let spec = self.pairer.spec;
        let lists: Vec<(&String, &Schema)> = s
            .properties
            .iter()
            .filter(|(_, p)| spec.resolve(p).1.kind == "array")
            .collect();
        let (mut fit, mut why) = (Vec::new(), None);
        for (source, property) in &lists {
            // Each is a trial: what it records is undone.
            let (found, named) = (self.pairer.found.len(), op.named.len());
            let required = s.required.contains(source);
            match self.list(field, source, property, required, key, op) {
                Some(Ok(_)) => fit.push((*source, *property, required)),
                Some(Err(e)) => why = Some(e),
                None => {}
            }
            self.pairer.found.truncate(found);
            op.named.truncate(named);
            (op.inline, op.list) = (None, String::new());
        }
        match fit[..] {
            [(source, property, required)] => self.list(field, source, property, required, key, op),
            [] if lists.len() == 1 => why.map(Err),
            _ => None,
        }
    }

    /// The pair of the list field with the list property source: values
    /// that pair, names of resources sent whole, or objects written in place.
    fn list(
        &mut self,
        field: &irv1::Field,
        source: &str,
        property: &Schema,
        required: bool,
        key: &str,
        op: &mut Op,
    ) -> Option<Result<Pair, String>> {
        let home = Home::Property(key.to_owned(), source.to_owned());
        let pair = self.pairer.pair(field, source, property, required, home);
        if pair.kind != Kind::Unsupported {
            return (pair.shape == Shape::List).then_some(Ok(pair));
        }
        if let Some(named) = self.named(field, property, op) {
            return Some(named.map(|p| within(p, source, required)));
        }
        self.place(field, property, source, required, op)
    }
}
