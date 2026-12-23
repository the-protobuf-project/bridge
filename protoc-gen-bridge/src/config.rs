// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! bridge.yaml: what the protos cannot say about the source API.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// The configuration of a bridge. Every key is optional, and an unknown key
/// is an error. It never holds a secret.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The methods that may change data, by full name. Every other method
    /// that is not read-only answers PERMISSION_DENIED.
    #[serde(default)]
    pub writes: BTreeSet<String>,
    /// The source property of a field, by the field's full name, where it
    /// is not the field's JSON name.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// The parameter of a request field, by method and field, where it is
    /// not the field's JSON name.
    #[serde(default)]
    pub query: BTreeMap<String, BTreeMap<String, String>>,
    /// The source property that identifies a resource, by the resource
    /// message's full name, where it is not "id". Its value becomes the last
    /// part of the resource's name.
    #[serde(default)]
    pub ids: BTreeMap<String, String>,
    /// How the source API pages a list, where it does.
    #[serde(default)]
    pub paging: Paging,
}

/// The source API's paging by page number. A method uses it when its
/// operation has these parameters; a page token is the page's number.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paging {
    /// The parameter that page_size is sent as, such as "per_page".
    #[serde(default)]
    pub size: String,
    /// The parameter with the page's number, such as "page".
    #[serde(default)]
    pub page: String,
    /// Where the next page's number is: "link", the Link header, or "".
    #[serde(default)]
    pub next: String,
}

/// Reads the file at path, or gives the defaults when path is empty.
pub fn load(path: &str) -> Result<Config, String> {
    if path.is_empty() {
        return Ok(Config::default());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("config {path}: {e}"))?;
    let cfg: Config = serde_yaml_ng::from_str(&text).map_err(|e| format!("config {path}: {e}"))?;
    match cfg.paging.next.as_str() {
        "" | "link" => Ok(cfg),
        other => Err(format!("config {path}: paging.next is {other}: want link")),
    }
}

impl Config {
    /// The names in the configuration that fit nothing in the protos, so a
    /// misspelt method or field is an error and not a silent no-op.
    pub fn unused(
        &self,
        methods: &BTreeSet<String>,
        fields: &BTreeSet<String>,
        messages: &BTreeSet<String>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        for m in self.writes.iter().chain(self.query.keys()) {
            if !methods.contains(m) {
                out.push(format!("no method {m}"));
            }
        }
        for m in self.ids.keys() {
            if !messages.contains(m) {
                out.push(format!("no message {m}"));
            }
        }
        for f in self.fields.keys() {
            if !fields.contains(f) {
                out.push(format!("no field {f}"));
            }
        }
        out
    }
}
