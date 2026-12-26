// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Lays out one pair as the Go statements that copy it, in each direction.
//! The templates print a Field; they decide nothing.

use crate::gonames::{is_set, pb};
use crate::goscope::Scope;
use crate::model::{Kind, Pair, Shape};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    One,
    Optional,
    List,
    Map,
}

/// One pair, ready to print.
pub struct Field {
    pub layout: Layout,
    /// What is assigned to, and what is read.
    pub dst: String,
    pub src: String,
    /// The converted value; in a list or a map, of the element v or x.
    pub expr: String,
    /// Reading from the SDK: the type of the proto map.
    pub make: String,
    /// Writing for the SDK: whether expr also returns an error, the test
    /// that the proto field is set, the element's type, how a list or map
    /// block opens, and "&" where the SDK wants a pointer.
    pub fallible: bool,
    pub cond: String,
    pub elem: String,
    pub open: String,
    pub amp: &'static str,
    /// The statement that gives up, such as "return nil, err".
    pub fail: &'static str,
    /// Reading from the SDK: the indent of each line past the first tab, and
    /// in a list whose values may be null, what a null reads as.
    pub pad: &'static str,
    pub null: String,
}

/// Reads the SDK expression src (a pointer unless the pair is required)
/// into the proto field of out.
pub fn from(scope: &mut Scope, p: &Pair, out: &str, src: &str) -> Result<Field, String> {
    let dst = format!("{out}.{}", pb(&p.field));
    let mut f = Field {
        layout: Layout::One,
        dst,
        src: src.to_owned(),
        expr: String::new(),
        make: String::new(),
        fallible: false,
        cond: String::new(),
        elem: String::new(),
        open: String::new(),
        amp: "",
        fail: "",
        pad: "",
        null: String::new(),
    };
    // A proto field that tells unset from zero is a pointer in Go, unless
    // it is a message or bytes, which are one already.
    let held = matches!(
        p.kind,
        Kind::Message { .. } | Kind::Timestamp | Kind::Date | Kind::Bytes
    );
    let pointer = p.presence && !held;
    match (p.shape, p.required && !p.guarded) {
        (Shape::One, true) => f.expr = scope.from(&p.kind, src, None)?,
        (Shape::One, false) => {
            f.layout = Layout::Optional;
            f.expr = scope.from(&p.kind, &format!("*{src}"), Some(src))?;
        }
        (shape, required) => {
            f.layout = if shape == Shape::List {
                Layout::List
            } else {
                Layout::Map
            };
            f.expr = scope.from(&p.kind, "v", None)?;
            match &p.kind {
                // The SDK holds each message that may be null by a pointer.
                Kind::Message { name, .. } if p.holes => {
                    f.expr = scope.from(&p.kind, "*v", Some("v"))?;
                    f.null = format!("&{}{{}}", scope.pb(name)?);
                }
                _ if p.holes => f.null = "\"\"".into(),
                _ => {}
            }
            if shape == Shape::Map {
                f.make = format!("map[string]{}", scope.pb_kind(&p.kind)?);
            }
            if !required {
                f.src = format!("{}({src})", scope.helper("Deref"));
            }
        }
    }
    if pointer && p.shape == Shape::One {
        f.expr = format!("{}({})", scope.helper("Ptr"), f.expr);
    }
    Ok(f)
}

/// Writes the proto field of recv to the SDK expression dst.
pub fn to(
    scope: &mut Scope,
    p: &Pair,
    recv: &str,
    dst: &str,
    fail: &'static str,
) -> Result<Field, String> {
    let getter = format!("{recv}.Get{}()", pb(&p.field));
    let mut f = Field {
        layout: Layout::One,
        dst: dst.to_owned(),
        src: getter.clone(),
        expr: String::new(),
        make: String::new(),
        fallible: false,
        cond: String::new(),
        elem: String::new(),
        open: "{".into(),
        amp: "",
        fail,
        pad: "",
        null: String::new(),
    };
    match (p.shape, p.required && !p.guarded) {
        (Shape::One, required) => {
            (f.expr, f.fallible) = scope.to(&p.kind, &getter)?;
            if !required {
                f.layout = Layout::Optional;
                f.cond = if p.presence {
                    format!("{recv}.{} != nil", pb(&p.field))
                } else {
                    is_set(&p.kind, &getter)
                };
            }
        }
        (shape, required) => {
            f.layout = if shape == Shape::List {
                Layout::List
            } else {
                Layout::Map
            };
            (f.expr, f.fallible) = scope.to(&p.kind, "x")?;
            f.elem = scope.sdk_kind(&p.kind);
            if !required {
                f.open = format!("if len({getter}) > 0 {{");
                f.amp = "&";
            }
        }
    }
    Ok(f)
}
