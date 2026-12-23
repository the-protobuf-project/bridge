// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a method's body and reply with those of its operation.

use crate::build::Builder;
use crate::model::{Home, Kind, Op, Pair, Shape};
use crate::pair::short;
use crate::schema::Schema;
use crate::spec::Operation;
use kiln_abi::irv1;
use std::collections::BTreeSet;

impl Builder<'_, '_> {
    /// The pair of the body with the field the rule names. A body written in
    /// place, which the SDK names after the operation, is instead spread over
    /// that field's message, in op.
    pub fn body(
        &mut self,
        rule: &irv1::HttpRule,
        input: &irv1::Message,
        source: &Operation,
        op: &mut Op,
    ) -> Result<Option<Pair>, String> {
        let id = &op.id.clone();
        let Some(schema) = &source.body else {
            return if source.has_body {
                Err("its body is not JSON".into())
            } else {
                Ok(None)
            };
        };
        let field = input
            .fields
            .iter()
            .find(|f| short(&f.node.name) == rule.body);
        let field = field.ok_or(format!(
            "the operation has a body, and the rule's body is \"{}\"",
            rule.body
        ))?;
        let pair = self.pairer.pair(
            field,
            "",
            schema,
            true,
            Home::Param(id.to_owned(), "body".into()),
        );
        if let (Kind::Message { .. }, Shape::One) = (&pair.kind, pair.shape) {
            return Ok(Some(pair));
        }
        let (name, s) = self.pairer.spec.resolve(schema);
        let plain = name.is_empty() && !s.properties.is_empty() && s.kind != "array";
        let message = self.messages.get(&field.type_name).map(|(_, m)| *m);
        let Some(m) = message.filter(|_| plain && field.cardinality != "repeated") else {
            return Err(format!(
                "its body and the field {} do not pair as one message",
                rule.body
            ));
        };
        let holder = format!("field of {}", rule.body);
        let mut spread = self.spread(m, schema, id, &BTreeSet::new(), &holder)?;
        (spread.field, spread.message) = (rule.body.clone(), field.type_name.clone());
        let sent: BTreeSet<&str> = spread.fields.iter().map(|p| p.field.as_str()).collect();
        for f in m.fields.iter().map(|f| short(&f.node.name)) {
            if !sent.contains(f) {
                op.unsent.push(format!("field {}.{f}", rule.body));
            }
        }
        op.spread = Some(spread);
        Ok(None)
    }

    pub fn reply(
        &mut self,
        rule: &irv1::HttpRule,
        output: &irv1::Message,
        source: &Operation,
        op: &mut Op,
    ) -> Result<(String, Option<Pair>), String> {
        let id = &op.id.clone();
        let (status, schema) = source
            .reply
            .as_ref()
            .ok_or("the operation has no 2xx reply")?;
        let Some(schema) = schema else {
            return Ok((status.clone(), None));
        };
        let list = self.pairer.spec.resolve(schema).1.kind == "array";
        let field = match rule.response_body.as_str() {
            "" if list => output.fields.iter().find(|f| f.cardinality == "repeated"),
            "" => return Ok((status.clone(), self.whole(output, schema, op)?)),
            name => output.fields.iter().find(|f| short(&f.node.name) == name),
        };
        let field = field.ok_or("its reply message has no field for the body")?;
        let pair = self.pairer.pair(
            field,
            "",
            schema,
            false,
            Home::Param(id.to_owned(), "reply".into()),
        );
        if pair.kind == Kind::Unsupported {
            if let Some(named) = self.named(field, schema, op) {
                return Ok((status.clone(), Some(named?)));
            }
            if let Some(inline) = self.inline(field, schema, op) {
                return Ok((status.clone(), Some(inline?)));
            }
            // onramp names one property of the reply as the body; the reply
            // is then the whole message, and the field one of its parts.
            if !list && self.holds(field, schema) {
                if let Ok(reply) = self.whole(output, schema, op) {
                    return Ok((status.clone(), reply));
                }
                if let Some(Ok(inline)) = self.within(field, schema, op) {
                    return Ok((status.clone(), Some(inline)));
                }
            }
            return Err(format!(
                "its reply and the field {} do not pair",
                pair.field
            ));
        }
        Ok((status.clone(), Some(pair)))
    }

    /// Whether the field is one property of the object schema.
    fn holds(&self, field: &irv1::Field, schema: &Schema) -> bool {
        let source = self.cfg.fields.get(&field.node.name);
        let source = source.unwrap_or(&field.json_name);
        let (_, s) = self.pairer.spec.resolve(schema);
        s.properties.contains_key(source)
    }
}
