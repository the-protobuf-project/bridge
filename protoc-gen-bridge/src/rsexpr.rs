// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Rust expressions that convert one value between prost's types and the
//! SDK's. Values are owned: each expression takes its input by value.

use crate::gotype::GoTypes;
use crate::model::{Kind, Pair, Shape};
use crate::rsnames::{conv, is_set, pb_scalar, sdk_field, sdk_scalar};

type Res<T> = Result<T, String>;

/// How one value converts: not at all, by a function, or by an expression
/// of x.
pub enum Conv {
    Same,
    Call(String),
    Body(String),
}

impl Conv {
    /// The converted value of the expression x.
    pub fn of(&self, x: &str) -> String {
        match self {
            Conv::Same => x.to_owned(),
            Conv::Call(f) => format!("{f}({x})"),
            Conv::Body(body) if x == "x" => body.clone(),
            Conv::Body(body) => format!("{{ let x = {x}; {body} }}"),
        }
    }

    /// ".map(...)" over an iterator or an Option, or nothing.
    fn map(&self) -> String {
        match self {
            Conv::Same => String::new(),
            Conv::Call(f) => format!(".map({f})"),
            Conv::Body(body) => format!(".map(|x| {body})"),
        }
    }
}

/// Whether prost holds the field of this pair in an Option.
fn optional(p: &Pair) -> bool {
    p.shape == Shape::One
        && (p.presence || matches!(p.kind, Kind::Message { .. } | Kind::Timestamp | Kind::Date))
}

/// The proto value of one SDK value.
pub fn from(types: &GoTypes, kind: &Kind) -> Res<Conv> {
    Ok(match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } if pb_scalar(proto) == sdk_scalar(source, format) => Conv::Same,
        Kind::Scalar { proto, .. } => Conv::Body(format!("x as {}", pb_scalar(proto))),
        Kind::Enum { name, .. } => {
            Conv::Body(format!("{}_from_sdk(&x.to_string())", conv(types, name)?))
        }
        Kind::Message { name, .. } => Conv::Call(format!("{}_from_sdk", conv(types, name)?)),
        Kind::Timestamp => Conv::Call("bridgex::timestamp".into()),
        Kind::Id {
            prefix, property, ..
        } if !property.is_empty() => Conv::Body(format!(
            "bridgex::name({prefix:?}, x.{})",
            sdk_field(property)
        )),
        Kind::Id { prefix, .. } => Conv::Body(format!("bridgex::name({prefix:?}, x)")),
        Kind::Either { .. } | Kind::Date => {
            return Err("a union or a date is never read".into());
        }
        Kind::Unsupported => return Err("a value that does not pair reached the renderer".into()),
    })
}

/// The SDK value of one proto value, and whether it is a Result.
pub fn to(types: &GoTypes, kind: &Kind) -> Res<(Conv, bool)> {
    Ok(match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } if pb_scalar(proto) == sdk_scalar(source, format) => (Conv::Same, false),
        Kind::Scalar { source, format, .. } => (
            Conv::Body(format!("x as {}", sdk_scalar(source, format))),
            false,
        ),
        Kind::Enum { name, .. } => (
            Conv::Body(format!("bridgex::parse({}_to_sdk(x))", conv(types, name)?)),
            true,
        ),
        Kind::Message { name, .. } => (Conv::Call(format!("{}_to_sdk", conv(types, name)?)), true),
        Kind::Timestamp => (Conv::Call("bridgex::datetime".into()), true),
        Kind::Date => (
            Conv::Body("bridgex::day(x.year, x.month, x.day)".into()),
            true,
        ),
        Kind::Id { property, .. } if !property.is_empty() => {
            return Err("a name made from a whole resource is never written".into());
        }
        Kind::Id { prefix, source, .. } if source == "integer" && prefix.is_empty() => {
            (Conv::Body("bridgex::page(&x)".into()), true)
        }
        Kind::Id { prefix, source, .. } if source == "integer" => {
            (Conv::Body(format!("bridgex::id({prefix:?}, &x)")), true)
        }
        Kind::Id { prefix, .. } => (
            Conv::Body(format!("bridgex::id_text({prefix:?}, &x)")),
            false,
        ),
        Kind::Either { .. } => return Err("the method writes a union itself".into()),
        Kind::Unsupported => return Err("a value that does not pair reached the renderer".into()),
    })
}

/// The proto field's value, read from the SDK expression src. always says
/// the SDK holds the value itself and not an Option of it.
pub fn read(types: &GoTypes, p: &Pair, src: &str, always: bool) -> Res<String> {
    let c = from(types, &p.kind)?;
    // progenitor holds a list or a map that may be null in an Option.
    let src = &if p.shape != Shape::One && p.nullable {
        format!("{src}.unwrap_or_default()")
    } else {
        src.to_owned()
    };
    Ok(match (p.shape, always, optional(p)) {
        (Shape::One, true, true) => format!("Some({})", c.of(src)),
        (Shape::One, true, false) => c.of(src),
        (Shape::One, false, true) => format!("{src}{}", c.map()),
        // One short line, where a map over the Option would be four in a
        // message that has many enums.
        (Shape::One, false, false) if matches!(p.kind, Kind::Enum { .. }) => {
            let Kind::Enum { name, .. } = &p.kind else {
                unreachable!()
            };
            format!("bridgex::word({src}, {}_from_sdk)", conv(types, name)?)
        }
        (Shape::One, false, false) => format!("{src}{}.unwrap_or_default()", c.map()),
        // A null in the list reads as the value's default.
        (Shape::List, ..) if p.holes => format!(
            "{src}.into_iter().map(|x| x{}.unwrap_or_default()).collect()",
            c.map()
        ),
        (Shape::List, ..) if matches!(c, Conv::Same) => src.to_owned(),
        (Shape::List, ..) => format!("{src}.into_iter(){}.collect()", c.map()),
        (Shape::Map, ..) if matches!(c, Conv::Same) => src.to_owned(),
        (Shape::Map, ..) => format!(
            "{src}.into_iter().map(|(k, x)| (k, {})).collect()",
            c.of("x")
        ),
    })
}

/// The SDK field's value, written from the proto expression src. always
/// says the SDK wants the value itself and not an Option of it.
pub fn write(types: &GoTypes, p: &Pair, src: &str, always: bool) -> Res<String> {
    let (c, fallible) = to(types, &p.kind)?;
    let (q, collect) = if fallible {
        ("?", ".collect::<Result<_, tonic::Status>>()?")
    } else {
        ("", ".collect()")
    };
    let many = match p.shape {
        Shape::One => String::new(),
        _ if matches!(c, Conv::Same) => src.to_owned(),
        Shape::List => format!("{src}.into_iter(){}{collect}", c.map()),
        Shape::Map if fallible => format!(
            "{src}.into_iter().map(|(k, x)| {}.map(|y| (k, y))){collect}",
            c.of("x")
        ),
        Shape::Map => format!(
            "{src}.into_iter().map(|(k, x)| (k, {})){collect}",
            c.of("x")
        ),
    };
    Ok(match (p.shape, always, optional(p)) {
        (Shape::List | Shape::Map, ..) if p.nullable => {
            format!("Some({many}).filter(|x| !x.is_empty())")
        }
        (Shape::List | Shape::Map, ..) => many,
        (Shape::One, true, true) => format!("{}{q}", c.of(&format!("{src}.unwrap_or_default()"))),
        (Shape::One, true, false) => format!("{}{q}", c.of(src)),
        (Shape::One, false, opt) => {
            let some = if opt {
                src.to_owned()
            } else {
                format!("Some({src}).filter(|x| {})", is_set(&p.kind))
            };
            format!(
                "{some}{}{}",
                c.map(),
                if fallible { ".transpose()?" } else { "" }
            )
        }
    })
}
