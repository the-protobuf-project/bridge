// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Reads, in Rust, a reply field whose message pairs with an object written
//! in place. The method builds the message itself, so the bridge needs no
//! name for the SDK's type of the object.

use crate::model::{Converter, Kind, Op, Pair, Shape};
use crate::rsfield::read;
use crate::rsnames::{pb_path, sdk_field};
use crate::rsrender::Target;
use kiln_abi::naming::rust_ident;

type Res<T> = Result<T, String>;

/// The value of the reply field of r, read from the SDK's reply v by the
/// pairs of c. Where a value of the object may not fit its field, each
/// object is read as a Result.
pub fn inline(t: &Target, op: &Op, r: &Pair, c: &Converter) -> Res<String> {
    let Kind::Message { name, .. } = &r.kind else {
        return Err(format!("the reply field {} is not a message", r.field));
    };
    // The object is v itself, or x in a closure over the list or the Option.
    let x = if r.shape == Shape::One && !r.nullable {
        "v"
    } else {
        "x"
    };
    let mut fields = Vec::new();
    for (i, p) in c.fields.iter().enumerate() {
        let always = p.required || p.shape != Shape::One;
        // A property that a later field reads as well is copied.
        let again = c.fields[i + 1..].iter().any(|q| q.source == p.source);
        let copy = if again { ".clone()" } else { "" };
        let src = format!("{x}.{}{copy}", sdk_field(&p.source));
        fields.push(format!(
            "{}: {}",
            rust_ident(&p.field),
            read(t, p, &src, always)?
        ));
    }
    for f in &c.spare_fields {
        fields.push(format!("{}: Default::default()", rust_ident(f)));
    }
    let body = format!(
        "{} {{ {} }}",
        pb_path(t.types, t.proto, name)?,
        fields.join(", ")
    );
    // The list is the reply, or one property of it.
    let v = match r.source.as_str() {
        "" => "v".to_owned(),
        p => format!("v.{}", sdk_field(p)),
    };
    // A list with a name in components is a type of its own in progenitor,
    // which holds the Vec.
    let list = if op.list.is_empty() { v } else { v + ".0" };
    let unfit = "bridgex::Unfit";
    let lossy = c.fields.iter().any(|p| t.lossy.kind(&p.kind));
    Ok(match (r.shape, r.nullable, lossy) {
        (Shape::List, _, true) => {
            format!("{list}.into_iter().map(|x| Ok({body})).collect::<Result<_, {unfit}>>()?")
        }
        (Shape::List, _, false) => format!("{list}.into_iter().map(|x| {body}).collect()"),
        (_, true, true) => format!("v.map(|x| Ok::<_, {unfit}>({body})).transpose()?"),
        (_, true, false) => format!("v.map(|x| {body})"),
        (_, false, _) => format!("Some({body})"),
    })
}
