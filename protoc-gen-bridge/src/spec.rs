// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The OpenAPI document of the source API, as far as the bridge needs it:
//! operations by id, their parameters, bodies and replies, and the schemas.

use serde::Deserialize;
use std::collections::BTreeMap;

use crate::schema::Schema;

#[derive(Debug, Default, Deserialize)]
pub struct Spec {
    #[serde(default)]
    paths: BTreeMap<String, BTreeMap<String, serde_yaml_ng::Value>>,
    #[serde(default)]
    components: Components,
}

#[derive(Debug, Default, Deserialize)]
struct Components {
    #[serde(default)]
    schemas: BTreeMap<String, Schema>,
    #[serde(default, rename = "requestBodies")]
    bodies: BTreeMap<String, Content>,
    #[serde(default)]
    parameters: BTreeMap<String, Param>,
    #[serde(default)]
    responses: BTreeMap<String, Content>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct Param {
    #[serde(default, rename = "$ref")]
    reference: String,
    #[serde(default)]
    pub name: String,
    /// path, query, header or cookie.
    #[serde(default, rename = "in")]
    pub place: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub schema: Schema,
    /// Its name in components, or "" for one written in place.
    #[serde(skip)]
    pub component: String,
}

/// A request body or a reply: its schema for each media type.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct Content {
    #[serde(default, rename = "$ref")]
    reference: String,
    #[serde(default)]
    content: BTreeMap<String, Media>,
}

#[derive(Debug, Default, Clone, Deserialize)]
struct Media {
    #[serde(default)]
    schema: Schema,
}

#[derive(Debug, Default, Deserialize)]
struct RawOp {
    #[serde(default, rename = "operationId")]
    id: String,
    #[serde(default)]
    parameters: Vec<Param>,
    #[serde(rename = "requestBody")]
    body: Option<Content>,
    #[serde(default)]
    responses: BTreeMap<String, Content>,
}

/// One operation, with every reference to a parameter or a body followed.
#[derive(Debug, Default)]
pub struct Operation {
    pub params: Vec<Param>,
    /// True when the operation takes a body at all.
    pub has_body: bool,
    /// The schema of its JSON body, if it has one.
    pub body: Option<Schema>,
    /// The first 2xx status, and the schema of its JSON reply if it has one.
    pub reply: Option<(String, Option<Schema>)>,
}

const JSON: &str = "application/json";

/// Reads the document at path, JSON or YAML.
pub fn load(path: &str) -> Result<Spec, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("spec {path}: {e}"))?;
    serde_yaml_ng::from_str(&text).map_err(|e| format!("spec {path}: {e}"))
}

impl Spec {
    /// The operation with this operationId.
    pub fn operation(&self, id: &str) -> Option<Operation> {
        for item in self.paths.values() {
            let shared: Vec<Param> = item
                .get("parameters")
                .and_then(|v| serde_yaml_ng::from_value(v.clone()).ok())
                .unwrap_or_default();
            for (verb, raw) in item {
                if !matches!(verb.as_str(), "get" | "put" | "post" | "delete" | "patch") {
                    continue;
                }
                let Ok(op) = serde_yaml_ng::from_value::<RawOp>(raw.clone()) else {
                    continue;
                };
                if op.id == id {
                    return Some(self.finish(shared, op));
                }
            }
        }
        None
    }

    fn finish(&self, shared: Vec<Param>, op: RawOp) -> Operation {
        let mut params: Vec<Param> = Vec::new();
        for p in shared.into_iter().chain(op.parameters) {
            let p = match self.components.parameters.get(tail(&p.reference)) {
                Some(c) if !p.reference.is_empty() => Param {
                    component: tail(&p.reference).to_owned(),
                    ..c.clone()
                },
                _ => p,
            };
            params.retain(|q| {
                (q.name.as_str(), q.place.as_str()) != (p.name.as_str(), p.place.as_str())
            });
            params.push(p);
        }
        let body = op.body.map(|b| {
            self.components
                .bodies
                .get(tail(&b.reference))
                .cloned()
                .unwrap_or(b)
        });
        let reply = op
            .responses
            .iter()
            .find(|(code, _)| code.starts_with('2'))
            .map(|(code, r)| {
                let r = self
                    .components
                    .responses
                    .get(tail(&r.reference))
                    .unwrap_or(r);
                (code.clone(), r.content.get(JSON).map(|m| m.schema.clone()))
            });
        Operation {
            params,
            has_body: body.is_some(),
            body: body.and_then(|b| b.content.get(JSON).map(|m| m.schema.clone())),
            reply,
        }
    }

    /// The schema behind a reference, with its name in components; or the
    /// schema itself, with no name, when it is written in place.
    pub fn resolve<'a>(&'a self, s: &'a Schema) -> (&'a str, &'a Schema) {
        match self.components.schemas.get_key_value(tail(&s.reference)) {
            Some((name, target)) if !s.reference.is_empty() => (name.as_str(), target),
            _ => ("", s),
        }
    }
}

/// The last part of a reference: "Pet" of "#/components/schemas/Pet".
fn tail(reference: &str) -> &str {
    reference.rsplit('/').next().unwrap_or_default()
}
