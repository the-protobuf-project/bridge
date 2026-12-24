// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a resource's name with the property that holds its id.

use crate::config::Config;
use crate::model::{Kind, Pair, Shape};
use crate::pair::prefix;
use kiln_abi::irv1;
use std::collections::BTreeSet;

/// The pair of a resource's name and the property with its id: the one
/// bridge.yaml names under ids, or else the one property that no other
/// field pairs with.
pub fn own_name(
    cfg: &Config,
    m: &irv1::Message,
    schema: &crate::schema::Schema,
    left: &BTreeSet<&str>,
) -> Result<Pair, String> {
    let source = match (cfg.ids.get(&m.node.name), left.len()) {
        (Some(named), _) => named.as_str(),
        // The protos call a property "name" display_name: it is no id.
        (None, 1) if left.contains("name") && display(m) => {
            return Err("the property name is its display name, not an id".into());
        }
        (None, 1) => left.first().copied().unwrap_or_default(),
        (None, n) => {
            return Err(format!(
                "{n} properties could hold the id; name one under ids in bridge.yaml"
            ));
        }
    };
    let property = schema
        .properties
        .get(source)
        .ok_or(format!("the schema has no property {source}"))?;
    let pattern = m
        .resource
        .as_ref()
        .and_then(|r| r.patterns.first())
        .and_then(|p| prefix(p));
    let prefix = pattern
        .ok_or("its pattern has more than one variable, so the id alone does not make the name")?;
    if !matches!(property.kind.as_str(), "integer" | "string") {
        return Err(format!(
            "the property {source} is neither a number nor a string"
        ));
    }
    let kind = Kind::Id {
        prefix,
        source: property.kind.clone(),
        format: property.format.clone(),
        property: String::new(),
    };
    let required = schema.required.iter().any(|r| r == source);
    Ok(Pair {
        field: "name".into(),
        source: source.to_owned(),
        required,
        shape: Shape::One,
        kind,
        // oapi-codegen holds a property that is only read as a pointer.
        guarded: property.read_only || property.write_only,
        ..Pair::default()
    })
}

fn display(m: &irv1::Message) -> bool {
    m.fields.iter().any(|f| f.json_name == "displayName")
}
