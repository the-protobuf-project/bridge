// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! A reply field whose message pairs with an object written in place, which
//! has no name in components and so no converter of its own: the method
//! reads its fields itself.

use crate::build::Builder;
use crate::convert::fill;
use crate::model::{Kind, Op, Pair, Shape};
use crate::pair::short;
use crate::schema::Schema;
use kiln_abi::irv1;

impl Builder<'_, '_> {
    /// The pair of a reply field that is a message, or a list of them, with
    /// a reply that is an object written in place, or a list of them. None
    /// when the field and the reply are not of that shape.
    pub fn inline(
        &mut self,
        field: &irv1::Field,
        schema: &Schema,
        op: &mut Op,
    ) -> Option<Result<Pair, String>> {
        self.place(field, schema, "", false, op)
    }

    /// The same for one property of a reply that is an object, which the
    /// field is named for. The other properties are not read.
    pub fn within(
        &mut self,
        field: &irv1::Field,
        schema: &Schema,
        op: &mut Op,
    ) -> Option<Result<Pair, String>> {
        let (_, s) = self.pairer.spec.resolve(schema);
        let source = self.cfg.fields.get(&field.node.name);
        let source = source.unwrap_or(&field.json_name);
        let property = s.properties.get(source).filter(|_| !s.nullable)?;
        if self.pairer.spec.resolve(property).1.kind != "array" {
            return None;
        }
        let required = s.required.contains(source);
        let pair = self.place(field, property, source, required, op);
        if matches!(pair, Some(Ok(_))) {
            op.dropped = s
                .properties
                .keys()
                .filter(|p| *p != source)
                .cloned()
                .collect();
        }
        pair
    }

    /// The pair of field and the schema of the reply, or of its property
    /// source when that is not "".
    pub fn place(
        &mut self,
        field: &irv1::Field,
        schema: &Schema,
        source: &str,
        required: bool,
        op: &mut Op,
    ) -> Option<Result<Pair, String>> {
        if field.type_ != "message" {
            return None;
        }
        let spec = self.pairer.spec;
        let (list, s) = spec.resolve(schema);
        let (shape, item) = match (field.cardinality.as_str(), s.kind.as_str(), &s.items) {
            ("repeated", "array", Some(items)) => (Shape::List, items.as_ref()),
            ("repeated" | "map", ..) => return None,
            _ => (Shape::One, schema),
        };
        let (name, object) = spec.resolve(item);
        let plain = matches!(object.kind.as_str(), "object" | "");
        if !name.is_empty() || object.properties.is_empty() || !plain {
            return None;
        }
        let (file, m) = self.messages.get(&field.type_name)?;
        let short = short(&field.node.name).to_owned();
        if shape == Shape::List && (s.nullable || object.nullable) {
            return Some(Err(format!(
                "its reply holds a list of objects written in place, and it or each of them may be null; the field {short} cannot hold that"
            )));
        }
        let key = format!("{}#reply", op.id);
        let c = fill(self.pairer, self.cfg, file, m, &key, object);
        if c.fields.is_empty() {
            return Some(Err(format!(
                "its reply holds an object written in place, and no field of {short} pairs with it"
            )));
        }
        op.inline = Some(c);
        if shape == Shape::List {
            op.list = list.to_owned();
        }
        Some(Ok(Pair {
            field: short,
            source: source.to_owned(),
            required,
            shape,
            kind: Kind::Message {
                name: field.type_name.clone(),
                schema: String::new(),
            },
            nullable: s.nullable,
            ..Pair::default()
        }))
    }
}
