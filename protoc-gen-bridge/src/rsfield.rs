// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Rust expressions that copy one pair between prost's types and the SDK's,
//! in each direction: one value, an Option of it, a list or a map.

use crate::ints::checked;
use crate::model::{Kind, Pair, Shape};
use crate::rsexpr::{Conv, from, to};
use crate::rsnames::{conv, is_set, pb_scalar, sdk_scalar};
use crate::rsrender::Target;

type Res<T> = Result<T, String>;

/// Whether reading one value of this kind from the SDK can fail: a number
/// the proto field cannot hold, bytes that are not base64, an address that
/// is not in its plain form, or a year the protos do not hold.
pub fn lossy(kind: &Kind) -> bool {
    match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } => checked(sdk_scalar(source, format), pb_scalar(proto)),
        Kind::Email | Kind::Date | Kind::Bytes => true,
        _ => false,
    }
}

/// Whether prost holds the field of this pair in an Option.
fn optional(p: &Pair) -> bool {
    p.shape == Shape::One
        && (p.presence || matches!(p.kind, Kind::Message { .. } | Kind::Timestamp | Kind::Date))
}

/// The proto field's value, read from the SDK expression src. always says
/// the SDK holds the value itself and not an Option of it.
pub fn read(t: &Target, p: &Pair, src: &str, always: bool) -> Res<String> {
    let (c, fallible) = from(t, &p.kind)?;
    let (q, each, collect) = if fallible {
        (
            "?",
            ".transpose()?",
            ".collect::<Result<_, bridgex::Unfit>>()?",
        )
    } else {
        ("", "", ".collect()")
    };
    // progenitor holds a list or a map that may be null in an Option.
    let src = &if p.shape != Shape::One && p.nullable {
        format!("{src}.unwrap_or_default()")
    } else {
        src.to_owned()
    };
    Ok(match (p.shape, always, optional(p)) {
        (Shape::One, true, true) => format!("Some({}{q})", c.of(src)),
        (Shape::One, true, false) => format!("{}{q}", c.of(src)),
        (Shape::One, false, true) => format!("{src}{}{each}", c.map()),
        // One short line, where a map over the Option would be four in a
        // message that has many enums.
        (Shape::One, false, false) if matches!(p.kind, Kind::Enum { .. }) => {
            let Kind::Enum { name, .. } = &p.kind else {
                unreachable!()
            };
            format!("bridgex::word({src}, {}_from_sdk)", conv(t.types, name)?)
        }
        (Shape::One, false, false) => format!("{src}{}{each}.unwrap_or_default()", c.map()),
        // A null in the list reads as the value's default.
        (Shape::List, ..) if p.holes && fallible => format!(
            "{src}.into_iter().map(|x| Ok(x{}{each}.unwrap_or_default())){collect}",
            c.map()
        ),
        (Shape::List, ..) if p.holes => format!(
            "{src}.into_iter().map(|x| x{}.unwrap_or_default()).collect()",
            c.map()
        ),
        (Shape::List | Shape::Map, ..) if matches!(c, Conv::Same) => src.to_owned(),
        (Shape::List, ..) => format!("{src}.into_iter(){}{collect}", c.map()),
        (Shape::Map, ..) if fallible => format!(
            "{src}.into_iter().map(|(k, x)| Ok((k, {}?))){collect}",
            c.of("x")
        ),
        (Shape::Map, ..) => format!(
            "{src}.into_iter().map(|(k, x)| (k, {})).collect()",
            c.of("x")
        ),
    })
}

/// The SDK field's value, written from the proto expression src. always
/// says the SDK wants the value itself and not an Option of it.
pub fn write(t: &Target, p: &Pair, src: &str, always: bool) -> Res<String> {
    let (c, fallible) = to(t, &p.kind)?;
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
