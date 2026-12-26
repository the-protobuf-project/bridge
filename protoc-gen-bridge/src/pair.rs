// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Pairs a proto field with a schema of the source API: what shape the value
//! has and what kind it is on both sides. A pair the bridge cannot convert
//! is Kind::Unsupported, and the caller reports it.

use crate::model::{Home, Kind, Pair, Shape};
use crate::names::Resources;
use crate::schema::{Additional, Schema};
use crate::spec::Spec;
use kiln_abi::irv1;

/// String formats that an SDK gives a type of its own. A plain string field
/// does not pair with one; format has the pairs that the bridge converts.
pub const SPECIAL: &[&str] = &["date", "date-time", "uuid", "email", "byte", "binary"];

pub struct Pairer<'a> {
    pub spec: &'a Spec,
    pub resources: &'a Resources,
    /// Messages paired with a schema on the way, to convert in turn.
    pub found: Vec<(String, String)>,
}

impl Pairer<'_> {
    /// The pair of a field and the schema of its property or parameter.
    pub fn pair(
        &mut self,
        field: &irv1::Field,
        source: &str,
        schema: &Schema,
        required: bool,
        home: Home,
    ) -> Pair {
        let (name, s) = self.spec.resolve(schema);
        let guarded = matches!(home, Home::Property(..)) && (s.read_only || s.write_only);
        let (shape, mut kind) = match (
            field.cardinality.as_str(),
            s.kind.as_str(),
            &s.items,
            &s.additional,
        ) {
            ("repeated", "array", Some(items), _) => (Shape::List, self.kind(field, items, home)),
            ("map", _, _, Some(Additional::Of(value))) if field.map_key == "string" => {
                (Shape::Map, self.kind(field, value, home))
            }
            ("repeated" | "map", ..) => (Shape::One, Kind::Unsupported),
            _ if name.is_empty() => (Shape::One, self.kind(field, schema, home)),
            _ => (
                Shape::One,
                self.kind(field, schema, Home::Schema(name.to_owned())),
            ),
        };
        // Neither SDK holds a list of values that may each be null as a plain
        // list. Of messages it is read with an empty message for a null; of
        // anything else the bridge has no reading yet.
        let each = s.items.as_deref().or(match &s.additional {
            Some(Additional::Of(value)) => Some(value),
            _ => None,
        });
        let null = each.is_some_and(|e| self.spec.resolve(e).1.nullable);
        let holes = null && shape == Shape::List && matches!(kind, Kind::Message { .. });
        if shape != Shape::One && null && !holes {
            kind = Kind::Unsupported;
        }
        Pair {
            field: short(&field.node.name).to_owned(),
            source: source.to_owned(),
            required: required && !s.nullable,
            shape,
            kind,
            presence: field.cardinality == "optional",
            nullable: s.nullable,
            guarded,
            holes,
        }
    }

    /// The kind of one value: the field's type against the schema.
    fn kind(&mut self, field: &irv1::Field, schema: &Schema, home: Home) -> Kind {
        let (name, s) = self.spec.resolve(schema);
        let home = if name.is_empty() {
            home
        } else {
            Home::Schema(name.to_owned())
        };
        let plain = s.values.is_empty();
        match (field.type_.as_str(), s.kind.as_str()) {
            ("message", "string")
                if field.type_name == "google.protobuf.Timestamp" && s.format == "date-time" =>
            {
                Kind::Timestamp
            }
            ("message", "object" | "") if !name.is_empty() && !s.properties.is_empty() => {
                self.found.push((field.type_name.clone(), name.to_owned()));
                Kind::Message {
                    name: field.type_name.clone(),
                    schema: name.to_owned(),
                }
            }
            ("enum", "string") if !plain => Kind::Enum {
                name: field.type_name.clone(),
                home,
            },
            ("string", "integer" | "string") if plain && field.reference.is_some() => {
                self.id(field, s)
            }
            (_, "string") if plain && format(field, s).is_some() => {
                format(field, s).unwrap_or_default()
            }
            ("string", "string") if plain && !SPECIAL.contains(&s.format.as_str()) => {
                scalar(field, s)
            }
            ("int32" | "int64" | "uint32" | "uint64" | "sint32" | "sint64", "integer") if plain => {
                scalar(field, s)
            }
            ("float" | "double", "number") if plain => scalar(field, s),
            ("bool", "boolean") => scalar(field, s),
            _ => Kind::Unsupported,
        }
    }

    /// A field that refers to a resource, whose source is the id alone.
    fn id(&self, field: &irv1::Field, s: &Schema) -> Kind {
        let pattern = field
            .reference
            .as_ref()
            .and_then(|r| self.resources.get(&r.type_))
            .map(|(_, p)| p.as_str());
        match pattern.and_then(prefix) {
            Some(prefix) if !SPECIAL.contains(&s.format.as_str()) => Kind::Id {
                prefix,
                source: s.kind.clone(),
                format: s.format.clone(),
                property: String::new(),
            },
            _ => Kind::Unsupported,
        }
    }
}

/// The kind of a field and a string whose format has a type of its own in
/// the SDK, or None when the two do not pair.
fn format(field: &irv1::Field, s: &Schema) -> Option<Kind> {
    let date = field.type_name == "google.type.Date";
    match (field.type_.as_str(), s.format.as_str()) {
        ("string", "uuid") => Some(Kind::Uuid),
        ("string", "email") => Some(Kind::Email),
        ("bytes", "byte") => Some(Kind::Bytes),
        ("message", "date") if date => Some(Kind::Date),
        _ => None,
    }
}

fn scalar(field: &irv1::Field, s: &Schema) -> Kind {
    Kind::Scalar {
        proto: field.type_.clone(),
        source: s.kind.clone(),
        format: s.format.clone(),
    }
}

/// The part of a pattern before its one variable: "pets/" of "pets/{pet}".
/// A pattern with more variables has no single id, and gives None.
pub fn prefix(pattern: &str) -> Option<String> {
    let (head, var) = pattern.split_once('{')?;
    (var.ends_with('}') && !var.contains('{') && !var.contains('/')).then(|| head.to_owned())
}

/// The last part of a full name.
pub fn short(full: &str) -> &str {
    full.rsplit('.').next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_prefix() {
        assert_eq!(prefix("pets/{pet}"), Some("pets/".into()));
        assert_eq!(prefix("shelves/{shelf}/books/{book}"), None);
        assert_eq!(prefix("pets"), None);
    }
}
