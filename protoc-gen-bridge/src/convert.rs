// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Builds each message's converter: its fields paired with its schema's properties.

use crate::config::Config;
use crate::model::{Converter, Home, Kind, Pair, Shape};
use crate::pair::{Pairer, prefix, short};
use kiln_abi::irv1;
use std::collections::{BTreeMap, BTreeSet};

/// Every message of the request, by full name, with its proto file.
pub type Messages<'a> = BTreeMap<String, (&'a str, &'a irv1::Message)>;

/// Adds the messages of a file, at any depth.
pub fn index<'a>(f: &'a irv1::File, file: &'a str, out: &mut Messages<'a>) {
    let mut stack: Vec<_> = f.messages.iter().collect();
    while let Some(m) = stack.pop() {
        out.insert(m.node.name.clone(), (file, m));
        stack.extend(m.messages.iter());
    }
}

/// The converters of the messages in roots and of every message they hold.
/// from and to say which roots a reply reads and which a request writes.
pub fn all(
    p: &mut Pairer,
    cfg: &Config,
    messages: &Messages,
    from: &BTreeSet<String>,
    to: &BTreeSet<String>,
) -> Vec<Converter> {
    let mut out: BTreeMap<String, Converter> = BTreeMap::new();
    let mut todo: Vec<(String, String, bool, bool)> = std::mem::take(&mut p.found)
        .into_iter()
        .map(|(m, s)| (m.clone(), s, from.contains(&m), to.contains(&m)))
        .collect();
    while let Some((message, schema, from, to)) = todo.pop() {
        let seen = out.get(&message).map(|c| (c.from, c.to));
        if seen.is_some_and(|(f, t)| (f || !from) && (t || !to)) {
            continue;
        }
        let Some((file, m)) = messages.get(&message) else {
            continue;
        };
        let mut c = one(p, cfg, file, m, &schema);
        c.from = from || seen.is_some_and(|s| s.0);
        c.to = to || seen.is_some_and(|s| s.1);
        todo.extend(
            std::mem::take(&mut p.found)
                .into_iter()
                .map(|(m, s)| (m, s, c.from, c.to)),
        );
        out.insert(message, c);
    }
    out.into_values().collect()
}

fn one(
    p: &mut Pairer,
    cfg: &Config,
    file: &str,
    m: &irv1::Message,
    schema_name: &str,
) -> Converter {
    let mut c = Converter {
        file: file.to_owned(),
        message: m.node.name.clone(),
        schema: schema_name.to_owned(),
        ..Converter::default()
    };
    let reference = crate::schema::Schema {
        reference: schema_name.to_owned(),
        ..Default::default()
    };
    let (_, schema) = p.spec.resolve(&reference);
    let schema = schema.clone();
    let mut left: BTreeSet<&str> = schema.properties.keys().map(String::as_str).collect();
    let own = |f: &irv1::Field| {
        m.resource.is_some() && short(&f.node.name) == "name" && f.type_ == "string"
    };
    for f in m.fields.iter().filter(|f| !own(f)) {
        let name = short(&f.node.name);
        let source = cfg
            .fields
            .get(&f.node.name)
            .unwrap_or(&f.json_name)
            .as_str();
        let Some(property) = schema.properties.get(source) else {
            c.skipped.push(format!(
                "field {name}: the schema {schema_name} has no property {source}"
            ));
            continue;
        };
        let home = Home::Property(schema_name.to_owned(), source.to_owned());
        let pair = p.pair(
            f,
            source,
            property,
            schema.required.iter().any(|r| r == source),
            home,
        );
        left.remove(source);
        if pair.kind == Kind::Unsupported {
            c.skipped.push(format!(
                "field {name}: its type and that of the property {source} do not pair"
            ));
        } else {
            c.fields.push(pair);
        }
    }
    if m.fields.iter().any(own) {
        match own_name(cfg, m, &schema, &left) {
            Ok(pair) => {
                left.remove(pair.source.as_str());
                c.fields.insert(0, pair);
            }
            Err(why) => c.skipped.push(format!("field name: {why}")),
        }
    }
    let paired: BTreeSet<&str> = c.fields.iter().map(|p| p.field.as_str()).collect();
    c.spare_fields = m
        .fields
        .iter()
        .map(|f| short(&f.node.name))
        .filter(|f| !paired.contains(f))
        .map(str::to_owned)
        .collect();
    let used: BTreeSet<&str> = c.fields.iter().map(|p| p.source.as_str()).collect();
    let always = |p: &str| schema.required.iter().any(|r| r == p);
    c.spare_properties = schema
        .properties
        .keys()
        .filter(|p| !used.contains(p.as_str()))
        .map(|p| (p.clone(), always(p)))
        .collect();
    c.skipped.extend(
        left.iter()
            .map(|property| format!("property {property}: the message has no field for it")),
    );
    c
}

/// The pair of a resource's name and the property with its id: the one
/// bridge.yaml names under ids, or else the one property that no other
/// field pairs with.
fn own_name(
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
    };
    let required = schema.required.iter().any(|r| r == source);
    Ok(Pair {
        field: "name".into(),
        source: source.to_owned(),
        required,
        shape: Shape::One,
        kind,
        ..Pair::default()
    })
}

fn display(m: &irv1::Message) -> bool {
    m.fields.iter().any(|f| f.json_name == "displayName")
}
