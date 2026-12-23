// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The plugin's parameters.

use std::collections::BTreeMap;

/// What the parameter string asks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Params {
    /// The output language: "go" or "rust".
    pub lang: String,
    /// The path of bridge.yaml, or "" for none.
    pub config: String,
    /// The path of the source API's OpenAPI document.
    pub spec: String,
    /// The SDK made from spec: for Go the import path of oapi-codegen's
    /// package, for Rust the path of progenitor's crate.
    pub sdk: String,
    /// Rust: the module where prost's packages are mounted; "crate" if unset.
    pub rust_proto: String,
    /// The Go module of protoc-gen-service's output, when the bridge is to
    /// fill its handlers; "" for none.
    pub service: String,
    /// Rust: the module of protoc-gen-service's root mod.rs (its
    /// rust_service_module), when the bridge is to fill its handlers; "" for
    /// none.
    pub rust_service: String,
    /// As protoc-gen-go: put each file beside its proto.
    pub source_relative: bool,
    /// As protoc-gen-go: the prefix to take off each Go import path.
    pub module: String,
}

/// Reads the parameters. An unknown key is an error, so a typing mistake
/// is not taken for a default.
pub fn parse(raw: &BTreeMap<String, String>) -> Result<Params, String> {
    let mut p = Params::default();
    for (key, value) in raw {
        match key.as_str() {
            "lang" => p.lang = value.clone(),
            "config" => p.config = value.clone(),
            "spec" => p.spec = value.clone(),
            "sdk" => p.sdk = value.clone(),
            "service" => p.service = value.clone(),
            "rust_proto" => p.rust_proto = value.clone(),
            "rust_service" => p.rust_service = value.clone(),
            "module" => p.module = value.clone(),
            "paths" => match value.as_str() {
                "source_relative" => p.source_relative = true,
                "import" => p.source_relative = false,
                other => return Err(format!("paths={other}: want import or source_relative")),
            },
            other => {
                return Err(format!(
                    "unknown parameter {other}: want lang, spec, sdk, service, rust_proto, rust_service, config, paths or module"
                ));
            }
        }
    }
    if p.spec.is_empty() || p.sdk.is_empty() {
        return Err("the parameters spec (the OpenAPI document) and sdk (its generated client) are both needed".into());
    }
    if p.rust_proto.is_empty() {
        p.rust_proto = "crate".into();
    }
    match p.lang.as_str() {
        "go" if !p.rust_service.is_empty() => {
            Err("rust_service is for lang=rust; Go takes service".into())
        }
        "rust" if !p.service.is_empty() => {
            Err("service is for lang=go; Rust takes rust_service".into())
        }
        "go" | "rust" => Ok(p),
        "" => Err("the parameter lang is missing: add lang=go or lang=rust".into()),
        other => Err(format!("lang={other}: want go or rust")),
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use std::collections::BTreeMap;

    fn raw(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        let base = [("spec", "a.json"), ("sdk", "sdk")];
        base.iter()
            .chain(pairs)
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn service_per_language() {
        let p = parse(&raw(&[
            ("lang", "rust"),
            ("rust_service", "crate::service"),
        ]));
        assert_eq!(p.map(|p| p.rust_service), Ok("crate::service".to_owned()));
        assert!(parse(&raw(&[("lang", "go"), ("rust_service", "crate::service")])).is_err());
        assert!(parse(&raw(&[("lang", "rust"), ("service", "example.com/gen")])).is_err());
    }
}
