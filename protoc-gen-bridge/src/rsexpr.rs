// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Rust expressions that convert one value between prost's types and the
//! SDK's. Values are owned: each expression takes its input by value.

use crate::ints::checked;
use crate::model::Kind;
use crate::rsnames::{conv, pb_scalar, sdk_field, sdk_scalar};
use crate::rsrender::Target;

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
    pub fn map(&self) -> String {
        match self {
            Conv::Same => String::new(),
            Conv::Call(f) => format!(".map({f})"),
            Conv::Body(body) => format!(".map(|x| {body})"),
        }
    }
}

/// The proto value of one SDK value, and whether it is a Result, which fails
/// with bridgex::Unfit for a value that the proto field cannot hold.
pub fn from(t: &Target, kind: &Kind) -> Res<(Conv, bool)> {
    let conv = |name: &str| conv(t.types, name);
    Ok(match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } => match (sdk_scalar(source, format), pb_scalar(proto)) {
            (sdk, pb) if sdk == pb => (Conv::Same, false),
            (sdk, pb) if checked(sdk, pb) => (Conv::Call("bridgex::fit".into()), true),
            (_, pb) => (Conv::Body(format!("x as {pb}")), false),
        },
        Kind::Enum { name, .. } => (
            Conv::Body(format!("{}_from_sdk(&x.to_string())", conv(name)?)),
            false,
        ),
        Kind::Message { name, .. } => (
            Conv::Call(format!("{}_from_sdk", conv(name)?)),
            t.lossy.kind(kind),
        ),
        Kind::Timestamp => (Conv::Call("bridgex::timestamp".into()), false),
        Kind::Date => (Conv::Call("bridgex::date".into()), true),
        Kind::Uuid => (Conv::Body("x.to_string()".into()), false),
        Kind::Email => (Conv::Call("bridgex::mail".into()), true),
        Kind::Bytes => (Conv::Call("bridgex::bytes".into()), true),
        Kind::Id {
            prefix, property, ..
        } if !property.is_empty() => {
            let id = format!("bridgex::name({prefix:?}, x.{})", sdk_field(property));
            (Conv::Body(id), false)
        }
        Kind::Id { prefix, .. } => (Conv::Body(format!("bridgex::name({prefix:?}, x)")), false),
        Kind::Either { .. } => return Err("a union is never read".into()),
        Kind::Unsupported => return Err("a value that does not pair reached the renderer".into()),
    })
}

/// The SDK value of one proto value, and whether it is a Result, which fails
/// with a status for a value that the SDK does not take.
pub fn to(t: &Target, kind: &Kind) -> Res<(Conv, bool)> {
    let conv = |name: &str| conv(t.types, name);
    Ok(match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } => match (pb_scalar(proto), sdk_scalar(source, format)) {
            (pb, sdk) if pb == sdk => (Conv::Same, false),
            (pb, sdk) if checked(pb, sdk) => (Conv::Call("bridgex::narrow".into()), true),
            (_, sdk) => (Conv::Body(format!("x as {sdk}")), false),
        },
        Kind::Enum { name, .. } => (
            Conv::Body(format!("bridgex::parse({}_to_sdk(x))", conv(name)?)),
            true,
        ),
        Kind::Message { name, .. } => (Conv::Call(format!("{}_to_sdk", conv(name)?)), true),
        Kind::Timestamp => (Conv::Call("bridgex::datetime".into()), true),
        Kind::Date => (
            Conv::Body("bridgex::day(x.year, x.month, x.day)".into()),
            true,
        ),
        Kind::Uuid => (Conv::Body("bridgex::uuid(&x)".into()), true),
        Kind::Email => (Conv::Call("bridgex::email".into()), true),
        Kind::Bytes => (Conv::Body("bridgex::base64(&x)".into()), false),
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
