// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a message's own fields with the properties of a body or a reply:
//! a reply that is the whole reply message, and a body that the request's
//! fields spread over (the rule's body is "*").

use crate::build::Builder;
use crate::model::{Home, Kind, Op, Pair, Spread};
use crate::pair::short;
use crate::schema::Schema;
use kiln_abi::irv1;
use std::collections::BTreeSet;

impl Builder<'_, '_> {
    /// The fields of m that pair with a property of the object schema, by
    /// JSON name, and the fields whose property is of a type that does not
    /// pair. skip names the fields that go elsewhere. For a reply, op is the
    /// method, and a field may name a resource that the source sends whole;
    /// the last string is why the first such field does not.
    fn fields(
        &mut self,
        m: &irv1::Message,
        s: &Schema,
        key: &str,
        skip: &BTreeSet<&str>,
        mut op: Option<&mut Op>,
    ) -> (Vec<Pair>, Vec<String>, Option<String>) {
        let (mut pairs, mut not, mut why) = (Vec::new(), Vec::new(), None);
        for f in &m.fields {
            let name = short(&f.node.name);
            let source = self.cfg.fields.get(&f.node.name).unwrap_or(&f.json_name);
            let Some(property) = s.properties.get(source).filter(|_| !skip.contains(name)) else {
                continue;
            };
            let home = Home::Property(key.to_owned(), source.clone());
            let required = s.required.iter().any(|r| r == source);
            let pair = self.pairer.pair(f, source, property, required, home);
            if pair.kind != Kind::Unsupported {
                pairs.push(pair);
                continue;
            }
            let named = op.as_deref_mut().and_then(|op| self.named(f, property, op));
            match named {
                Some(Ok(p)) => pairs.push(within(p, source, required)),
                Some(Err(e)) => {
                    why.get_or_insert(e);
                    not.push(name.to_owned());
                }
                None => not.push(name.to_owned()),
            }
        }
        (pairs, not, why)
    }

    /// A reply that is the whole reply message: writes to op its properties
    /// by field, the fields not filled, and the properties not read. A page
    /// whose list holds objects written in place is read as the reply field,
    /// which this returns.
    pub fn whole(
        &mut self,
        output: &irv1::Message,
        schema: &Schema,
        op: &mut Op,
    ) -> Result<Option<Pair>, String> {
        let (name, s) = self.pairer.spec.resolve(schema);
        let (key, s) = (anchor(name, &op.id, "reply"), s.clone());
        if s.properties.is_empty() || s.nullable {
            return Err("its reply is the whole message, and is not a plain object".into());
        }
        let (mut pairs, mut not, why) =
            self.fields(output, &s, &key, &BTreeSet::new(), Some(&mut *op));
        let mut reply = None;
        let paired: BTreeSet<String> = pairs.iter().map(|p| p.field.clone()).collect();
        match self.page(output, &s, &key, op, &paired) {
            Some(Ok(p)) if op.inline.is_some() => reply = Some(p),
            Some(Ok(p)) => pairs.push(p),
            Some(Err(e)) if pairs.is_empty() => return Err(e),
            _ => {}
        }
        if pairs.is_empty() && reply.is_none() {
            return Err(why.unwrap_or_else(|| {
                "its reply is the whole message, and no field pairs with it".into()
            }));
        }
        let read = |p: &str| pairs.iter().chain(reply.iter()).any(|f| f.source == p);
        op.dropped = s.properties.keys().filter(|p| !read(p)).cloned().collect();
        not.retain(|f| !pairs.iter().chain(reply.iter()).any(|p| &p.field == f));
        (op.whole, op.unread) = (pairs, not);
        Ok(reply)
    }

    /// A body that the fields of input spread over. used names the fields
    /// that are parameters, and holder says what input is: "request field",
    /// or "field of tag" for a field's message.
    pub fn spread(
        &mut self,
        input: &irv1::Message,
        schema: &Schema,
        id: &str,
        used: &BTreeSet<&str>,
        holder: &str,
    ) -> Result<Spread, String> {
        let (name, s) = self.pairer.spec.resolve(schema);
        let (schema, key, s) = (name.to_owned(), anchor(name, id, "body"), s.clone());
        if s.properties.is_empty() {
            return Err("its body is spread over the request, and is not a plain object".into());
        }
        let (fields, ..) = self.fields(input, &s, &key, used, None);
        let filled = |p: &str| fields.iter().any(|f| f.source == p);
        if let Some(p) = s.required.iter().find(|p| !filled(p)) {
            return Err(format!(
                "its body always has the property {p}, and no {holder} fills it"
            ));
        }
        let spare = s.properties.keys().filter(|p| !filled(p)).cloned();
        Ok(Spread {
            schema,
            field: String::new(),
            message: String::new(),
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

/// A pair made for a whole value, as one property of an object instead.
pub fn within(mut p: Pair, source: &str, required: bool) -> Pair {
    p.source = source.to_owned();
    p.required = required && !p.nullable;
    p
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
