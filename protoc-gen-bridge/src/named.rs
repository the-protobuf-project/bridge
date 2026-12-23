// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! A reply field that holds a resource by its name, where the source sends
//! the whole resource: the name is made from the resource's id.

use crate::build::Builder;
use crate::model::{Kind, Op, Pair, Shape};
use crate::ownname::own_name;
use crate::pair::{SPECIAL, prefix, short};
use crate::schema::Schema;
use kiln_abi::irv1;
use std::collections::BTreeSet;

impl Builder<'_, '_> {
    /// The pair of a reply field that refers to a resource, as a name or a
    /// list of names, with a reply that is the resource or a list of them.
    /// None when the field and the reply are not of that shape.
    pub fn named(
        &self,
        field: &irv1::Field,
        schema: &Schema,
        op: &mut Op,
    ) -> Option<Result<Pair, String>> {
        let reference = field
            .reference
            .as_ref()
            .filter(|_| field.type_ == "string")?;
        let spec = self.pairer.spec;
        let (_, s) = spec.resolve(schema);
        let (shape, item) = match (field.cardinality.as_str(), s.kind.as_str(), &s.items) {
            ("repeated", "array", Some(items)) => (Shape::List, items.as_ref()),
            ("repeated", ..) => return None,
            _ => (Shape::One, schema),
        };
        let (name, object) = spec.resolve(item);
        if object.properties.is_empty() {
            return None;
        }
        let what = if name.is_empty() { "object" } else { name };
        let id = self.id(&reference.type_, shape, object).map_err(|why| {
            format!(
                "its reply sends each {what} whole, and the field {} holds its name: {why}",
                short(&field.node.name)
            )
        });
        let id = match id {
            Ok(id) => id,
            Err(e) => return Some(Err(e)),
        };
        let Kind::Id {
            prefix,
            source,
            format,
            ..
        } = id.kind
        else {
            return None;
        };
        op.named = Some((id.source.clone(), what.to_owned()));
        Some(Ok(Pair {
            field: short(&field.node.name).to_owned(),
            shape,
            kind: Kind::Id {
                prefix,
                source,
                format,
                property: id.source,
            },
            presence: field.cardinality == "optional",
            nullable: s.nullable,
            ..Pair::default()
        }))
    }

    /// The property of object that holds the id of the resource of type
    /// kind, by the rules of a resource's own name.
    fn id(&self, kind: &str, shape: Shape, object: &Schema) -> Result<Pair, String> {
        if shape == Shape::List && object.nullable {
            return Err("each may be null".into());
        }
        let (message, pattern) = self
            .pairer
            .resources
            .get(kind)
            .ok_or(format!("no message is the resource {kind}"))?;
        if prefix(pattern).is_none() {
            return Err(
                "its pattern has more than one variable, so the id alone does not make the name"
                    .into(),
            );
        }
        let (_, m) = self
            .messages
            .get(message)
            .ok_or(format!("the message {message} is not in the request"))?;
        let own = |f: &&irv1::Field| short(&f.node.name) == "name" && f.type_ == "string";
        let taken: Vec<&String> = m
            .fields
            .iter()
            .filter(|f| !own(f))
            .map(|f| self.cfg.fields.get(&f.node.name).unwrap_or(&f.json_name))
            .collect();
        let left: BTreeSet<&str> = object
            .properties
            .keys()
            .filter(|p| !taken.contains(p))
            .map(String::as_str)
            .collect();
        let id = own_name(self.cfg, m, object, &left)?;
        let (_, p) = self.pairer.spec.resolve(&object.properties[&id.source]);
        let Kind::Id { format, .. } = &id.kind else {
            return Err("its id is not a number or a string".into());
        };
        if !id.required || p.nullable || p.read_only || p.write_only {
            return Err(format!("the property {} is not always there", id.source));
        }
        if SPECIAL.contains(&format.as_str()) {
            return Err(format!(
                "the property {} has the format {format}",
                id.source
            ));
        }
        Ok(id)
    }
}
