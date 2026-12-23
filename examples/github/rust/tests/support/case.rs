// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! A case of ../cases, as the files write it.

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Case {
    pub name: String,
    pub method: String,
    pub request: Value,
    #[serde(default)]
    pub timeout_ms: u64,
    pub http: Option<Http>,
    pub respond: Option<Respond>,
    pub reply: Option<Value>,
    #[serde(default)]
    pub code: String,
}

#[derive(Deserialize)]
pub struct Http {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub query: String,
    pub body: Option<Value>,
}

#[derive(Deserialize, Default)]
pub struct Respond {
    #[serde(default)]
    pub status: u16,
    pub body: Option<Value>,
    #[serde(default)]
    pub raw: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub delay_ms: u64,
}
