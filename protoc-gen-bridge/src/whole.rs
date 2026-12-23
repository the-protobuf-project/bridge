// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a message's own fields with the properties of a body or a reply:
//! a reply that is the whole reply message, and a body that the request's
//! fields spread over (the rule's body is "*").

use crate::build::Builder;
use crate::model::{Home, Kind, Op, Pair, Shape, Spread};
use crate::pair::short;
use crate::schema::Schema;
use kiln_abi::irv1;
use std::collections::BTreeSet;

impl Builder<'_, '_> {
    /// The fields of m that pair with a property of the object schema, by
    /// JSON name, and the fields whose property is of a type that does not
    /// pair. skip names the fields that go elsewhere.
    fn fields(
        &mut self,
        m: &irv1::Message,
        s: &Schema,
        key: &str,
        skip: &BTreeSet<&str>,
    ) -> (Vec<Pair>, Vec<String>) {
        let (mut pairs, mut not) = (Vec::new(), Vec::new());
        for f in &m.fields {
            let name = short(&f.node.name);
            let source = self.cfg.fields.get(&f.node.name).unwrap_or(&f.json_name);
            let Some(property) = s.properties.get(source).filter(|_| !skip.contains(name)) else {
                continue;
            };
            let home = Home::Property(key.to_owned(), source.clone());
            let required = s.required.iter().any(|r| r == source);
            let pair = self.pairer.pair(f, source, property, required, home);
            if pair.kind == Kind::Unsupported {
                not.push(name.to_owned());
            } else {
                pairs.push(pair);
            }
        }
        (pairs, not)
    }

    /// A reply that is the whole reply message: writes to op its properties
    /// by field, the fields not filled, and the properties not read.
    pub fn whole(
        &mut self,
        output: &irv1::Message,
        schema: &Schema,
        op: &mut Op,
    ) -> Result<(), String> {
        let (name, s) = self.pairer.spec.resolve(schema);
        let (key, s) = (anchor(name, &op.id, "reply"), s.clone());
        if s.properties.is_empty() || s.nullable {
            return Err("its reply is the whole message, and is not a plain object".into());
        }
        let (mut pairs, not) = self.fields(output, &s, &key, &BTreeSet::new());
        if pairs.is_empty() {
            pairs.extend(self.page(output, &s, &key));
        }
        if pairs.is_empty() {
            return Err("its reply is the whole message, and no field pairs with it".into());
        }
        let read = |p: &str| pairs.iter().any(|f| f.source == p);
        op.dropped = s.properties.keys().filter(|p| !read(p)).cloned().collect();
        (op.whole, op.unread) = (pairs, not);
        Ok(())
    }

    /// A page of a list: the one list of the reply message with the one list
    /// of the schema, whatever each is called ("runners" beside a count).
    fn page(&mut self, output: &irv1::Message, s: &Schema, key: &str) -> Option<Pair> {
        let mut fields = output.fields.iter();
        let field = fields.find(|f| short(&f.node.name) != "next_page_token")?;
        let mut lists = s.properties.iter().filter(|(_, p)| p.kind == "array");
        let (source, property) = lists.next()?;
        if fields.any(|f| short(&f.node.name) != "next_page_token") || lists.next().is_some() {
            return None;
        }
        let home = Home::Property(key.to_owned(), source.clone());
        let required = s.required.iter().any(|r| r == source);
        let pair = self.pairer.pair(field, source, property, required, home);
        (pair.shape == Shape::List && pair.kind != Kind::Unsupported).then_some(pair)
    }

    /// A body that the request's fields spread over. used names the fields
    /// that are parameters.
    pub fn spread(
        &mut self,
        input: &irv1::Message,
        schema: &Schema,
        id: &str,
        used: &BTreeSet<&str>,
    ) -> Result<Spread, String> {
        let (name, s) = self.pairer.spec.resolve(schema);
        let (schema, key, s) = (name.to_owned(), anchor(name, id, "body"), s.clone());
        if s.properties.is_empty() {
            return Err("its body is spread over the request, and is not a plain object".into());
        }
        let (fields, _) = self.fields(input, &s, &key, used);
        let filled = |p: &str| fields.iter().any(|f| f.source == p);
        if let Some(p) = s.required.iter().find(|p| !filled(p)) {
            return Err(format!(
                "its body always has the property {p}, and no request field fills it"
            ));
        }
        let spare = s.properties.keys().filter(|p| !filled(p)).cloned();
        Ok(Spread {
            schema,
            nullable: s.nullable,
            spare: spare.collect(),
            fields,
        })
    }

    /// Marks the messages that an enabled method's body and reply reach.
    pub fn roots(&mut self, op: &Op) {
        let spread = op.spread.iter().flat_map(|s| s.fields.iter());
        for p in op.body.iter().chain(spread) {
            if let Kind::Message { name, .. } = &p.kind {
                self.to.insert(name.clone());
            }
        }
        let inline = op.inline.iter().flat_map(|c| c.fields.iter());
        for p in op.reply.iter().chain(op.whole.iter()).chain(inline) {
            if let Kind::Message { name, schema } = &p.kind
                && !schema.is_empty()
            {
                self.from.insert(name.clone());
            }
        }
    }
}

/// What a schema's enums are named by: its name in components, or for one
/// written in place the operation and where it is, as "gists/create#body".
fn anchor(name: &str, id: &str, place: &str) -> String {
    if name.is_empty() {
        format!("{id}#{place}")
    } else {
        name.to_owned()
    }
}
