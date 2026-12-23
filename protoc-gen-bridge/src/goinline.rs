// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Reads, in Go, a reply field whose message pairs with an object written
//! in place. The method builds the message itself, so the bridge needs no
//! name for the SDK's type of the object.

use crate::gofield::{self, Field};
use crate::gonames::{pb, sdk};
use crate::goscope::Scope;
use crate::model::{Converter, Kind, Pair, Shape};

type Res<T> = Result<T, String>;

/// A reply field whose message pairs with an object written in place: the
/// block that reads the object, the message's type, its fields, and the
/// statement that stores it.
pub struct Inline {
    pub head: String,
    pub ty: String,
    pub fields: Vec<Field>,
    pub set: String,
}

/// Reads the object or the list of objects at src into the reply field of r,
/// by the pairs of c.
pub fn inline(scope: &mut Scope, r: &Pair, c: &Converter, src: &str) -> Res<Inline> {
    let Kind::Message { name, .. } = &r.kind else {
        return Err(format!("the reply field {} is not a message", r.field));
    };
    let dst = format!("out.{}", pb(&r.field));
    let deref = scope.helper("Deref");
    // The list is the reply, or one property of it that may be absent.
    let list = match r.source.as_str() {
        "" => format!("{deref}({src})"),
        p if r.required => format!("{deref}({src}).{}", sdk(p)),
        p => format!("{deref}({deref}({src}).{})", sdk(p)),
    };
    let (head, set) = match r.shape {
        Shape::List => (
            format!("for _, in := range {list} {{"),
            format!("{dst} = append({dst}, o)"),
        ),
        _ => (
            format!("if in := {src}; in != nil {{"),
            format!("{dst} = o"),
        ),
    };
    let mut fields = Vec::new();
    for p in &c.fields {
        let mut f = gofield::from(scope, p, "o", &format!("in.{}", sdk(&p.source)))?;
        f.pad = "\t";
        fields.push(f);
    }
    Ok(Inline {
        head,
        ty: scope.pb(name)?,
        fields,
        set,
    })
}
