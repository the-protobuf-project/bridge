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
            "module" => p.module = value.clone(),
            "paths" => match value.as_str() {
                "source_relative" => p.source_relative = true,
                "import" => p.source_relative = false,
                other => return Err(format!("paths={other}: want import or source_relative")),
            },
            other => {
                return Err(format!(
                    "unknown parameter {other}: want lang, spec, sdk, service, rust_proto, config, paths or module"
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
        "go" | "rust" => Ok(p),
        "" => Err("the parameter lang is missing: add lang=go or lang=rust".into()),
        other => Err(format!("lang={other}: want go or rust")),
    }
}
