// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Go expressions for a string of the source API whose format has a type of
//! its own in oapi-codegen's SDK: a date, a UUID, an email address, bytes.

use crate::gonames::{pb_scalar, sdk_scalar};
use crate::goscope::Scope;
use crate::ints::checked;
use crate::model::Kind;

/// Whether reading one value of this kind from the SDK can fail: a number
/// the proto field cannot hold, an address the Rust bridge would refuse, or
/// a date with no year. The SDK has read bytes and a UUID already.
pub fn lossy(kind: &Kind) -> bool {
    match kind {
        Kind::Scalar {
            proto,
            source,
            format,
        } => checked(sdk_scalar(source, format), pb_scalar(proto)),
        Kind::Email | Kind::Date => true,
        _ => false,
    }
}

impl Scope<'_> {
    /// The SDK's Go type of one such value.
    pub fn format_type(&mut self, kind: &Kind) -> String {
        let name = match kind {
            Kind::Bytes => return "[]byte".into(),
            Kind::Date => "Date",
            Kind::Uuid => "UUID",
            _ => "Email",
        };
        self.import("github.com/oapi-codegen/runtime/types", "");
        format!("types.{name}")
    }

    /// The proto value of the SDK value x, or of what ptr points to.
    pub fn format_from(&mut self, kind: &Kind, x: &str, ptr: Option<&str>) -> String {
        match kind {
            Kind::Bytes => x.to_owned(),
            Kind::Uuid => format!("{}.String()", ptr.unwrap_or(x)),
            Kind::Date => format!("{}({x}, lost)", self.helper("Date")),
            _ => format!("{}({x}, lost)", self.helper("Mail")),
        }
    }

    /// The SDK value of the proto value x, and whether the expression also
    /// returns an error.
    pub fn format_to(&mut self, kind: &Kind, x: &str) -> (String, bool) {
        let ty = self.format_type(kind);
        match kind {
            Kind::Bytes => (x.to_owned(), false),
            Kind::Date => {
                let parts = format!("{x}.GetYear(), {x}.GetMonth(), {x}.GetDay()");
                (format!("{}[{ty}]({parts})", self.helper("Day")), true)
            }
            Kind::Uuid => (format!("{}[{ty}]({x})", self.helper("UUID")), true),
            _ => (format!("{}[{ty}]({x})", self.helper("Email")), true),
        }
    }
}
