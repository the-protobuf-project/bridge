// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Go names that other generators choose: protoc-gen-go for the protos and
//! oapi-codegen for the SDK. A name here must be the one they write.

use crate::model::{Home, Kind};

/// protoc-gen-go's name of a field: "pet_id" is "PetId", and a name that a
/// method of every message has gets "_" after it: "reset" is "Reset_".
pub fn pb(s: &str) -> String {
    const METHODS: [&str; 8] = [
        "Reset",
        "String",
        "ProtoMessage",
        "Marshal",
        "Unmarshal",
        "ExtensionRangeArray",
        "ExtensionMap",
        "Descriptor",
    ];
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let lower_next = b.get(i + 1).is_some_and(u8::is_ascii_lowercase);
        match c {
            b'.' if lower_next => {}
            b'.' => out.push('_'),
            b'_' if i == 0 || b[i - 1] == b'.' => out.push('X'),
            b'_' if lower_next => {}
            _ if c.is_ascii_digit() => out.push(c as char),
            _ => {
                out.push(c.to_ascii_uppercase() as char);
                while b.get(i + 1).is_some_and(u8::is_ascii_lowercase) {
                    i += 1;
                    out.push(b[i] as char);
                }
            }
        }
        i += 1;
    }
    if METHODS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

/// oapi-codegen's name of a schema, a property or an operation, by its
/// ToCamelCase: capitals and digits stay, a small letter is a capital at the
/// start and after one of the separators, and every other character goes.
/// "/" is not a separator: "gists/list-comments" is "GistslistComments".
pub fn sdk(s: &str) -> String {
    const SEPARATORS: &str = "-#@!$&=.+:;_~ (){}[]";
    let mut out = prefix(s);
    let mut up = true;
    for c in s.trim_matches(' ').chars() {
        if c.is_ascii_uppercase() || c.is_ascii_digit() {
            out.push(c);
        } else if c.is_ascii_lowercase() {
            out.push(if up { c.to_ascii_uppercase() } else { c });
        }
        up = SEPARATORS.contains(c);
    }
    out
}

/// What typeNamePrefix puts before a name that starts with signs or a digit:
/// "+1" is "Plus1", "-1" is "Minus1" and "2fa" is "N2fa".
fn prefix(s: &str) -> String {
    const SIGNS: [(char, &str); 13] = [
        ('-', "Minus"),
        ('+', "Plus"),
        ('&', "And"),
        ('|', "Or"),
        ('~', "Tilde"),
        ('=', "Equal"),
        ('>', "GreaterThan"),
        ('<', "LessThan"),
        ('#', "Hash"),
        ('.', "Dot"),
        ('*', "Asterisk"),
        ('^', "Caret"),
        ('%', "Percent"),
    ];
    let mut out = String::new();
    for c in s.chars() {
        match SIGNS.iter().find(|(sign, _)| *sign == c) {
            Some((_, word)) => out += word,
            None if c == '_' => out += "Underscore",
            None if out.is_empty() && c.is_ascii_digit() => return "N".into(),
            None => break,
        }
    }
    out
}

/// The SDK's type of an enum, by where the source document declares it.
pub fn sdk_enum(home: &Home) -> String {
    match home {
        Home::Schema(name) => sdk(name),
        // A body written in place is the operation's JSONBody type.
        Home::Property(schema, property) => match schema.strip_suffix("#body") {
            Some(op) => format!("{}JSONBody{}", sdk(op), sdk(property)),
            None => sdk(schema) + &sdk(property),
        },
        Home::Param(op, param) => format!("{}Params{}", sdk(op), sdk(param)),
        Home::Strings => "string".into(),
    }
}

/// The SDK's type of a parameter: the type of its name in components, or
/// else the operation's type for it.
pub fn sdk_param(op: &str, param: &str, component: &str) -> String {
    match component {
        "" => format!("{}Params{}", sdk(op), sdk(param)),
        name => sdk(name),
    }
}

/// The Go type of a scalar of the source API, as oapi-codegen writes it.
pub fn sdk_scalar(kind: &str, format: &str) -> &'static str {
    match (kind, format) {
        ("integer", "int8") => "int8",
        ("integer", "int16") => "int16",
        ("integer", "int32") => "int32",
        ("integer", "int64") => "int64",
        ("integer", "uint8") => "uint8",
        ("integer", "uint16") => "uint16",
        ("integer", "uint32") => "uint32",
        ("integer", "uint64") => "uint64",
        ("integer", "uint") => "uint",
        ("integer", _) => "int",
        ("number", "double") => "float64",
        ("number", _) => "float32",
        ("boolean", _) => "bool",
        _ => "string",
    }
}

/// The Go type of a proto scalar.
pub fn pb_scalar(proto: &str) -> &'static str {
    match proto {
        "int32" | "sint32" => "int32",
        "int64" | "sint64" => "int64",
        "uint32" => "uint32",
        "uint64" => "uint64",
        "float" => "float32",
        "double" => "float64",
        "bool" => "bool",
        _ => "string",
    }
}

/// The test that a proto value of this kind is set, for the Go expression x.
pub fn is_set(kind: &Kind, x: &str) -> String {
    match kind {
        Kind::Scalar { proto, .. } if proto == "bool" => x.to_owned(),
        Kind::Scalar { proto, .. } if proto != "string" => format!("{x} != 0"),
        Kind::Enum { .. } => format!("{x} != 0"),
        Kind::Message { .. } | Kind::Timestamp | Kind::Date => format!("{x} != nil"),
        Kind::Bytes => format!("len({x}) > 0"),
        _ => format!("{x} != \"\""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(pb("pet_id"), "PetId");
        assert_eq!(pb("photo_uris"), "PhotoUris");
        assert_eq!(pb("field_1"), "Field_1");
        assert_eq!(pb("reset"), "Reset_");
        assert_eq!(sdk("getPetById"), "GetPetById");
        assert_eq!(sdk("api_key"), "ApiKey");
        assert_eq!(sdk("gists/list-comments"), "GistslistComments");
        assert_eq!(sdk("code-of-conduct"), "CodeOfConduct");
        assert_eq!(sdk("+1"), "Plus1");
        assert_eq!(sdk("-1"), "Minus1");
        assert_eq!(
            sdk_enum(&Home::Param("findPetsByStatus".into(), "status".into())),
            "FindPetsByStatusParamsStatus"
        );
    }
}
