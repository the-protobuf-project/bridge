// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Rust names that other generators choose: prost and tonic for the protos,
//! progenitor for the SDK. A name here must be the one they write.

use crate::gotype::GoTypes;
use crate::model::Kind;
use kiln_abi::naming::{rust_ident, snake};

/// progenitor's name of a schema or an enum: capitals at each word.
pub fn sdk_type(s: &str) -> String {
    crate::gonames::sdk(s)
}

/// progenitor's name of a property, a parameter or an operation. A Rust
/// keyword gets an underscore after it.
pub fn sdk_field(s: &str) -> String {
    let name = snake(&crate::gonames::sdk(s));
    if rust_ident(&name) == name {
        name
    } else {
        format!("{name}_")
    }
}

/// The Rust type of a scalar of the source API, as progenitor writes it.
pub fn sdk_scalar(kind: &str, format: &str) -> &'static str {
    match (kind, format) {
        ("integer", "int32") => "i32",
        ("integer", _) => "i64",
        ("number", "float") => "f32",
        ("number", _) => "f64",
        ("boolean", _) => "bool",
        _ => "String",
    }
}

/// The Rust type of a proto scalar, as prost writes it.
pub fn pb_scalar(proto: &str) -> &'static str {
    match proto {
        "int32" | "sint32" => "i32",
        "int64" | "sint64" => "i64",
        "uint32" => "u32",
        "uint64" => "u64",
        "float" => "f32",
        "double" => "f64",
        "bool" => "bool",
        _ => "String",
    }
}

/// The module of a proto package, under proto, the module where the
/// packages are mounted: "proto::petstore::pet::v1".
pub fn module(package: &str) -> String {
    let parts = package.split('.').filter(|p| !p.is_empty()).map(rust_ident);
    std::iter::once("proto".to_owned())
        .chain(parts)
        .collect::<Vec<_>>()
        .join("::")
}

/// prost's path of a message or an enum: "proto::petstore::pet::v1::Pet".
/// A message inside another is in the outer one's module.
pub fn pb_path(types: &GoTypes, full: &str) -> Result<String, String> {
    let (file, ident) = types.ident(full)?;
    let mut names: Vec<&str> = ident.split('_').collect();
    let last = names.pop().unwrap_or_default();
    let inner: String = names.iter().map(|n| format!("{}::", snake(n))).collect();
    Ok(format!(
        "{}::{inner}{last}",
        module(types.proto_package(file))
    ))
}

/// The name that a message's or an enum's converters start with.
pub fn conv(types: &GoTypes, full: &str) -> Result<String, String> {
    Ok(snake(&types.ident(full)?.1.replace('_', "")))
}

/// The test that a proto value of this kind is set, for the reference x.
pub fn is_set(kind: &Kind) -> &'static str {
    match kind {
        Kind::Scalar { proto, .. } if proto == "bool" => "*x",
        Kind::Scalar { proto, .. } if proto == "float" || proto == "double" => "*x != 0.0",
        Kind::Scalar { proto, .. } if proto != "string" => "*x != 0",
        Kind::Enum { .. } => "*x != 0",
        _ => "!x.is_empty()",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(sdk_field("photoUrls"), "photo_urls");
        assert_eq!(sdk_field("getPetById"), "get_pet_by_id");
        assert_eq!(sdk_field("type"), "type_");
    }
}
