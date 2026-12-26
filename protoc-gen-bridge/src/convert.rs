// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Builds the converter of each message that an operation's body or reply
//! reaches, by pairing its fields with the properties of its schema.

use crate::config::Config;
use crate::model::{Converter, Home, Kind};
use crate::ownname::own_name;
use crate::pair::{Pairer, short};
use crate::schema::Schema;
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
    let reference = Schema {
        reference: schema_name.to_owned(),
        ..Default::default()
    };
    let (_, schema) = p.spec.resolve(&reference);
    let schema = schema.clone();
    fill(p, cfg, file, m, schema_name, &schema)
}

/// The oneof a field is in, or "". The oneof that proto3 writes for an
/// optional field, named for the field after "_", is none.
fn oneof(f: &irv1::Field) -> &str {
    let name = short(&f.oneof);
    match name.strip_prefix('_') {
        Some(field) if field == short(&f.node.name) => "",
        _ => name,
    }
}

/// The converter of the message m and the object schema, which key names:
/// its name in components, or where it is written in place.
pub fn fill(
    p: &mut Pairer,
    cfg: &Config,
    file: &str,
    m: &irv1::Message,
    schema_name: &str,
    schema: &Schema,
) -> Converter {
    let mut c = Converter {
        file: file.to_owned(),
        message: m.node.name.clone(),
        schema: schema_name.to_owned(),
        ..Converter::default()
    };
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
        // The bridge fills no oneof: a member of one is reported, not paired.
        if !oneof(f).is_empty() {
            left.remove(source);
            c.skipped.push(format!(
                "field {name}: it is in a oneof, which the bridge does not fill"
            ));
            continue;
        }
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
        match own_name(cfg, m, schema, &left) {
            Ok(pair) => {
                left.remove(pair.source.as_str());
                c.fields.insert(0, pair);
            }
            Err(why) => c.skipped.push(format!("field name: {why}")),
        }
    }
    let paired: BTreeSet<&str> = c.fields.iter().map(|p| p.field.as_str()).collect();
    // What prost names in the struct: a field, or the oneof it is in.
    let mut seen = BTreeSet::new();
    c.spare_fields = m
        .fields
        .iter()
        .map(|f| match oneof(f) {
            "" => short(&f.node.name),
            name => name,
        })
        .filter(|f| !paired.contains(f) && seen.insert(*f))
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
