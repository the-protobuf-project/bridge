// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Parameters whose value has a type of its own in the SDK. A path
//! parameter that is a union of an integer and a string, filled by a string
//! field: the string branch holds any text the field has, and in a path both
//! branches are written the same, so the field takes that branch. And a date,
//! filled by a google.type.Date.

use crate::build::Builder;
use crate::model::{Home, Kind, Pair, Shape};
use crate::pair::short;
use crate::spec::{Param, Spec};
use kiln_abi::irv1;

impl Builder<'_, '_> {
    /// The pair of a request field and the parameter p of the operation op,
    /// and whether the field is a page token.
    pub fn param(&mut self, field: &irv1::Field, p: &Param, op: &str) -> (Pair, bool) {
        if let Some(token) = self.token(field, p) {
            return (token, true);
        }
        let list = self.pairer.spec.resolve(&p.schema).1.kind == "array";
        let home = match p.component.as_str() {
            "" => Home::Param(op.to_owned(), p.name.clone()),
            _ if !list => Home::Param(op.to_owned(), p.name.clone()),
            _ => Home::Strings,
        };
        let pair = self
            .pairer
            .pair(field, &p.name, &p.schema, p.required, home);
        let spec = self.pairer.spec;
        let special = either(spec, field, p, op).or_else(|| date(spec, field, p));
        // A UUID, an email address, bytes or a list of dates is converted
        // in a property only: as a parameter it does not pair.
        let property_only = match pair.kind {
            Kind::Uuid | Kind::Email | Kind::Bytes => true,
            Kind::Date => pair.shape != Shape::One,
            _ => false,
        };
        match special {
            Some(s) if matches!(pair.kind, Kind::Unsupported | Kind::Date) => (s, false),
            _ if property_only => (unpaired(pair), false),
            _ => (pair, false),
        }
    }
}

/// The same pair, as one the bridge does not convert.
fn unpaired(pair: Pair) -> Pair {
    Pair {
        kind: Kind::Unsupported,
        ..pair
    }
}

/// The pair of a string field and such a parameter, or None.
pub fn either(spec: &Spec, field: &irv1::Field, p: &Param, op: &str) -> Option<Pair> {
    if p.place != "path" || field.type_ != "string" || field.cardinality == "repeated" {
        return None;
    }
    let (_, s) = spec.resolve(&p.schema);
    let kinds: Vec<&str> = s
        .one_of
        .iter()
        .map(|b| spec.resolve(b).1)
        .filter(|b| b.format.is_empty() && b.values.is_empty())
        .map(|b| b.kind.as_str())
        .collect();
    let branch = kinds.iter().position(|k| *k == "string")?;
    if s.one_of.len() != 2 || kinds.len() != 2 || !kinds.contains(&"integer") {
        return None;
    }
    Some(Pair {
        field: short(&field.node.name).to_owned(),
        source: p.name.clone(),
        required: p.required,
        kind: Kind::Either {
            op: op.to_owned(),
            param: p.name.clone(),
            component: p.component.clone(),
            branch,
        },
        ..Pair::default()
    })
}

/// The pair of a google.type.Date field and a parameter that is a date, or
/// None.
pub fn date(spec: &Spec, field: &irv1::Field, p: &Param) -> Option<Pair> {
    let (_, s) = spec.resolve(&p.schema);
    let one = field.cardinality != "repeated";
    let date = s.kind == "string" && s.format == "date" && s.values.is_empty();
    (field.type_name == "google.type.Date" && one && date).then(|| Pair {
        field: short(&field.node.name).to_owned(),
        source: p.name.clone(),
        required: p.required,
        kind: Kind::Date,
        presence: field.cardinality == "optional",
        ..Pair::default()
    })
}
