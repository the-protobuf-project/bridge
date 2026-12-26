// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Rust names that other generators choose: prost and tonic for the protos,
//! progenitor for the SDK. A name here must be the one they write.

use crate::gotype::GoTypes;
use crate::model::Kind;
use kiln_abi::naming::{rust_ident, snake};

/// The words of a name as progenitor (typify, heck) splits it: at every
/// character that is not a letter or a digit, where a small letter meets a
/// capital, and before the last capital of a run that a small letter follows.
fn words(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in s.split(|c: char| !c.is_ascii_alphanumeric()) {
        let c: Vec<char> = part.chars().collect();
        let mut word = String::new();
        for i in 0..c.len() {
            let lower_upper = i > 0 && c[i - 1].is_ascii_lowercase() && c[i].is_ascii_uppercase();
            let run_end = i > 0
                && c[i - 1].is_ascii_uppercase()
                && c[i].is_ascii_uppercase()
                && c.get(i + 1).is_some_and(char::is_ascii_lowercase);
            if (lower_upper || run_end) && !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            word.push(c[i].to_ascii_lowercase());
        }
        if !word.is_empty() {
            out.push(word);
        }
    }
    out
}

/// progenitor's name of a schema or an enum: each word with a capital.
pub fn sdk_type(s: &str) -> String {
    let cap = |w: &String| w[..1].to_ascii_uppercase() + &w[1..];
    words(s).iter().map(cap).collect()
}

/// progenitor's name of a property, a parameter or an operation. A Rust
/// keyword gets an underscore after it, and a sign at the start is spelled
/// out: "+1" is "plus1".
pub fn sdk_field(s: &str) -> String {
    let sign = match s.chars().next() {
        Some('+') => "plus",
        Some('-') => "minus",
        _ => "",
    };
    let name = sign.to_owned() + &words(s).join("_");
    if rust_ident(&name) == name {
        name
    } else {
        format!("{name}_")
    }
}

/// The Rust type of a scalar of the source API, as progenitor writes it.
pub fn sdk_scalar(kind: &str, format: &str) -> &'static str {
    match (kind, format) {
        ("integer", "int8") => "i8",
        ("integer", "int16") => "i16",
        ("integer", "int32" | "int") => "i32",
        ("integer", "uint8") => "u8",
        ("integer", "uint16") => "u16",
        ("integer", "uint32" | "uint") => "u32",
        ("integer", "uint64") => "u64",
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

/// The module of a proto package, under root, the module where the
/// packages are mounted: "crate::petstore::pet::v1".
pub fn module(root: &str, package: &str) -> String {
    let parts = package.split('.').filter(|p| !p.is_empty()).map(rust_ident);
    std::iter::once(root.to_owned())
        .chain(parts)
        .collect::<Vec<_>>()
        .join("::")
}

/// prost's path of a message or an enum: "crate::petstore::pet::v1::Pet".
/// A message inside another is in the outer one's module.
pub fn pb_path(types: &GoTypes, root: &str, full: &str) -> Result<String, String> {
    let (file, ident) = types.ident(full)?;
    let mut names: Vec<&str> = ident.split('_').collect();
    let last = names.pop().unwrap_or_default();
    let inner: String = names.iter().map(|n| format!("{}::", snake(n))).collect();
    Ok(format!(
        "{}::{inner}{last}",
        module(root, types.proto_package(file))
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
        assert_eq!(sdk_field("gists/list-comments"), "gists_list_comments");
        assert_eq!(sdk_type("code-of-conduct"), "CodeOfConduct");
        assert_eq!(sdk_type("HTMLUrl"), "HtmlUrl");
    }
}
