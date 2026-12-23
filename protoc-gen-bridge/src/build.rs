// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Builds the services of the neutral model: for each method, the
//! operation of the source API that answers it and how the two pair.

use crate::config::Config;
use crate::convert::Messages;
use crate::model::{Kind, Op, Service, Shape};
use crate::pair::{Pairer, short};
use kiln_abi::factsv1::{Name, Node};
use kiln_abi::irv1;
use std::collections::{BTreeSet, HashMap};

pub struct Builder<'a, 'b> {
    pub cfg: &'a Config,
    pub messages: &'a Messages<'a>,
    pub pairer: &'b mut Pairer<'a>,
    /// Messages a reply reads, and messages a request writes.
    pub from: BTreeSet<String>,
    pub to: BTreeSet<String>,
}

impl Builder<'_, '_> {
    pub fn service(
        &mut self,
        f: &irv1::File,
        s: &irv1::Service,
        facts: &HashMap<Name, &Node>,
    ) -> Service {
        let mut out = Service {
            file: f.node.name.clone(),
            name: s.node.name.clone(),
            ops: Vec::new(),
        };
        for m in &s.methods {
            let fact = |key: &str| -> bool {
                let node = facts.get(&Name::new(
                    "method",
                    m.node.name.as_str(),
                    f.node.name.as_str(),
                ));
                node.and_then(|n| n.facts.get(key))
                    .and_then(|v| v.decode().ok())
                    .unwrap_or(false)
            };
            let rule = m.http.first();
            let mut op = Op {
                name: short(&m.node.name).to_owned(),
                input: m.input.clone(),
                output: m.output.clone(),
                verb: rule.map(|r| r.verb.clone()).unwrap_or_default(),
                path: rule.map(|r| r.path.clone()).unwrap_or_default(),
                id: source_id(&m.node.comment).unwrap_or_default(),
                read_only: fact("aip.read_only"),
                ..Op::default()
            };
            op.enabled = op.read_only || self.cfg.writes.contains(&m.node.name);
            let found = self.pairer.found.len();
            if let Err(reason) = self.call(m, &mut op) {
                op.unsupported = reason;
                self.pairer.found.truncate(found);
            } else if op.enabled {
                self.roots(&op);
            } else {
                self.pairer.found.truncate(found);
            }
            out.ops.push(op);
        }
        out
    }

    /// Pairs the method with its operation, or says why it cannot be called.
    fn call(&mut self, m: &irv1::Method, op: &mut Op) -> Result<(), String> {
        if m.client_streaming || m.server_streaming {
            return Err("it streams".into());
        }
        let rule = m.http.first().ok_or("it has no google.api.http rule")?;
        if op.id.is_empty() {
            return Err("its comment has no Source line with an operationId".into());
        }
        let source = self
            .pairer
            .spec
            .operation(&op.id)
            .ok_or(format!("the source document has no operation {}", op.id))?;
        let (_, input) = self
            .messages
            .get(&m.input)
            .ok_or("its request message is not in the request")?;
        let (_, output) = self
            .messages
            .get(&m.output)
            .ok_or("its reply message is not in the request")?;
        op.out_fields = output
            .fields
            .iter()
            .map(|f| short(&f.node.name).to_owned())
            .collect();
        let renames = self.cfg.query.get(&m.node.name);
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for p in &source.params {
            let field = input.fields.iter().find(|f| {
                match renames.and_then(|r| r.get(short(&f.node.name))) {
                    Some(param) => *param == p.name,
                    None => f.json_name == p.name,
                }
            });
            let field = field.or_else(|| self.page_field(input, &p.name));
            op.has_params |= p.place != "path";
            if p.place != "path" {
                op.all_params.push(p.name.clone());
            }
            let Some(field) = field else {
                if p.required {
                    return Err(format!(
                        "no request field fills the required parameter {}",
                        p.name
                    ));
                }
                op.unsent.push(format!("parameter {}", p.name));
                continue;
            };
            let (pair, paged) = self.param(field, p, &op.id);
            let plain = matches!(
                pair.kind,
                Kind::Scalar { .. }
                    | Kind::Enum { .. }
                    | Kind::Timestamp
                    | Kind::Either { .. }
                    | Kind::Date
            );
            let simple = (paged || plain) && pair.shape != Shape::Map;
            if !simple || (p.place == "path" && pair.shape != Shape::One) {
                return Err(format!(
                    "the parameter {} and the field {} do not pair",
                    p.name, pair.field
                ));
            }
            used.insert(short(&field.node.name));
            match p.place.as_str() {
                "path" => op.args.push(pair),
                "query" | "header" => op.params.push(pair),
                other => return Err(format!("the parameter {} is in {other}", p.name)),
            }
        }
        op.args
            .sort_by_key(|a| rule.path.find(&format!("{{{}}}", a.field)));
        (op.status, op.reply) = self.reply(rule, output, &source, op)?;
        self.next(output, op);
        match (&source.body, rule.body.as_str()) {
            (Some(schema), "*") => {
                op.spread = Some(self.spread(input, schema, &op.id, &used, "request field")?)
            }
            _ => op.body = self.body(rule, input, &source, op)?,
        }
        used.extend(op.body.iter().map(|b| b.field.as_str()));
        match &op.spread {
            Some(s) if !s.field.is_empty() => {
                used.insert(s.field.as_str());
            }
            Some(s) => used.extend(s.fields.iter().map(|p| p.field.as_str())),
            None => {}
        }
        op.unsent.extend(
            input
                .fields
                .iter()
                .map(|f| short(&f.node.name))
                .filter(|f| !used.contains(f))
                .map(|f| format!("field {f}")),
        );
        Ok(())
    }
}

/// The operationId in a comment that ends "Source: GET /pets (listPets).".
fn source_id(comment: &str) -> Option<String> {
    let line = comment
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with("Source: "))?;
    let (rest, _) = line.rsplit_once(')')?;
    Some(rest.rsplit_once('(')?.1.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn source_line() {
        assert_eq!(
            super::source_id("Add a pet.\n\nSource: POST /pet (addPet)."),
            Some("addPet".into())
        );
        assert_eq!(super::source_id("Add a pet."), None);
    }
}
