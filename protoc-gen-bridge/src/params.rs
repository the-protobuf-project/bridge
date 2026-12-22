// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The plugin's parameters.

use std::collections::BTreeMap;

/// What the parameter string asks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Params {
    /// The output language. Only "go" is written so far.
    pub lang: String,
    /// The path of bridge.yaml, or "" for none.
    pub config: String,
    /// The path of the source API's OpenAPI document.
    pub spec: String,
    /// The Go import path of the SDK that oapi-codegen made from spec.
    pub sdk: String,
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
            "module" => p.module = value.clone(),
            "paths" => match value.as_str() {
                "source_relative" => p.source_relative = true,
                "import" => p.source_relative = false,
                other => return Err(format!("paths={other}: want import or source_relative")),
            },
            other => {
                return Err(format!(
                    "unknown parameter {other}: want lang, spec, sdk, service, config, paths or module"
                ));
            }
        }
    }
    if p.spec.is_empty() || p.sdk.is_empty() {
        return Err("the parameters spec (the OpenAPI document) and sdk (the import path of its Go client) are both needed".into());
    }
    match p.lang.as_str() {
        "go" => Ok(p),
        "" => Err("the parameter lang is missing: add lang=go".into()),
        "rust" => Err("lang=rust is not written yet; see docs/COVERAGE.md".into()),
        other => Err(format!("lang={other}: want go")),
    }
}
