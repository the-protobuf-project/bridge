// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! A schema of the source API's document.

use std::collections::BTreeMap;

use serde::Deserialize;

/// A schema, or a reference to one.
#[derive(Debug, Default, Clone, Deserialize)]
pub struct Schema {
    #[serde(default, rename = "$ref")]
    pub reference: String,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub properties: BTreeMap<String, Schema>,
    #[serde(default)]
    pub required: Vec<String>,
    pub items: Option<Box<Schema>>,
    #[serde(default, rename = "enum")]
    pub values: Vec<serde_yaml_ng::Value>,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default, rename = "readOnly")]
    pub read_only: bool,
    #[serde(default, rename = "writeOnly")]
    pub write_only: bool,
    #[serde(default, rename = "additionalProperties")]
    pub additional: Option<Additional>,
    #[serde(default, rename = "oneOf")]
    pub one_of: Vec<Schema>,
}

/// additionalProperties: true, false or a schema.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Additional {
    #[allow(dead_code)]
    Any(bool),
    Of(Box<Schema>),
}
