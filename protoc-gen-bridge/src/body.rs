// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a method's body and reply with those of its operation.

use crate::build::Builder;
use crate::model::{Home, Kind, Op, Pair, Shape};
use crate::pair::short;
use crate::schema::Schema;
use crate::spec::Operation;
use kiln_abi::irv1;

impl Builder<'_, '_> {
    pub fn body(
        &mut self,
        rule: &irv1::HttpRule,
        input: &irv1::Message,
        source: &Operation,
        id: &str,
    ) -> Result<Option<Pair>, String> {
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
        match (&pair.kind, pair.shape) {
            (Kind::Message { .. }, Shape::One) => Ok(Some(pair)),
            _ => Err(format!(
                "its body and the field {} do not pair as one message",
                rule.body
            )),
        }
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
            "" => {
                self.whole(output, schema, op)?;
                return Ok((status.clone(), None));
            }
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
                if self.whole(output, schema, op).is_ok() {
                    return Ok((status.clone(), None));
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
