// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs one case: the gRPC call through the bridge, against a mock that
//! answers as the case says, and how what the bridge did differs from what
//! the case wants.

use super::case::{Case, Respond};
use super::harness::Harness;
use super::{Answer, Seen};
use prost_reflect::{DescriptorPool, DynamicMessage, MessageDescriptor, SerializeOptions};
use serde_json::Value;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One way the bridge did not do what a case wants: what it is about
/// (path, query, body, requests, code or reply), what the bridge did and
/// what the case wants. A reply is written as JSON, with proto names.
pub struct Miss {
    pub what: &'static str,
    pub got: String,
    pub want: String,
}

impl fmt::Display for Miss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n got {}\nwant {}", self.what, self.got, self.want)
    }
}

fn miss(what: &'static str, got: String, want: String) -> Miss {
    Miss { what, got, want }
}

fn message(d: &MessageDescriptor, json: &Value) -> Result<DynamicMessage, String> {
    DynamicMessage::deserialize(d.clone(), json)
        .map_err(|e| format!("the case's JSON does not fit: {e}"))
}

/// A message as JSON, with the fields' proto names.
pub fn json(m: &DynamicMessage) -> Value {
    let options = SerializeOptions::new().use_proto_field_name(true);
    m.serialize_with_options(serde_json::value::Serializer, &options)
        .unwrap_or(Value::Null)
}

/// The code as the status names write it: DEADLINE_EXCEEDED.
fn code_name(c: tonic::Code) -> String {
    let mut out = String::new();
    for (i, ch) in format!("{c:?}").chars().enumerate() {
        if i > 0 && ch.is_ascii_uppercase() {
            out.push('_');
        }
        out.push(ch.to_ascii_uppercase());
    }
    out
}

/// Runs a case on a harness and returns each way the bridge did not do
/// what it wants; an error when the case cannot be run.
pub async fn run(h: &Harness, pool: &DescriptorPool, c: &Case) -> Result<Vec<Miss>, String> {
    let seen = Arc::new(Mutex::new(Vec::<Seen>::new()));
    let r = c.respond.as_ref();
    let body = match r {
        Some(r) if !r.raw.is_empty() => r.raw.clone(),
        Some(Respond { body: Some(b), .. }) => b.to_string(),
        _ => String::new(),
    };
    *h.answer.lock().unwrap() = Answer {
        status: r.map(|r| r.status).filter(|s| *s != 0).unwrap_or(200),
        body,
        link: r.map(|r| r.link.clone()).unwrap_or_default(),
        delay: Duration::from_millis(r.map(|r| r.delay_ms).unwrap_or(0)),
        seen: seen.clone(),
    };
    let (service, method) = c.method.trim_start_matches('/').split_once('/').unwrap();
    let m = pool
        .get_service_by_name(service)
        .and_then(|s| s.methods().find(|m| m.name() == method));
    let m = m.ok_or(format!("no method {}", c.method))?;
    let got = h
        .call(&m, &c.method, message(&m.input(), &c.request)?)
        .await;

    let mut misses = Vec::new();
    match (&got, c.code.is_empty()) {
        (Err(s), false) => {
            if code_name(s.code()) != c.code {
                let got = format!("{} ({})", code_name(s.code()), s.message());
                misses.push(miss("code", got, c.code.clone()));
            }
            if s.message().contains("do not repeat this") {
                let got = format!("the error repeats the source's body: {s}");
                misses.push(miss("code", got, "an error without it".into()));
            }
        }
        (Ok(reply), false) => {
            let got = format!("a reply {}", json(reply.get_ref()));
            misses.push(miss("code", got, c.code.clone()));
        }
        (Err(s), true) => {
            let got = format!("{} ({})", code_name(s.code()), s.message());
            misses.push(miss("code", got, "a reply".into()));
        }
        (Ok(reply), true) => {
            let want = message(&m.output(), c.reply.as_ref().unwrap_or(&Value::Null))?;
            if reply.get_ref() != &want {
                let got = json(reply.get_ref()).to_string();
                misses.push(miss("reply", got, json(&want).to_string()));
            }
        }
    }
    let seen = seen.lock().unwrap().clone();
    match (&c.http, seen.as_slice()) {
        (None, []) => {}
        (None, more) => misses.push(miss("requests", more.len().to_string(), "none".into())),
        (Some(want), [g]) => {
            if (g.method.as_str(), g.path.as_str()) != (want.method.as_str(), want.path.as_str()) {
                let got = format!("{} {}", g.method, g.path);
                misses.push(miss("path", got, format!("{} {}", want.method, want.path)));
            }
            if g.query != want.query {
                misses.push(miss("query", g.query.clone(), want.query.clone()));
            }
            let sent: Option<Value> = if g.body.is_empty() {
                None
            } else {
                serde_json::from_slice(&g.body).ok()
            };
            if sent != want.body {
                let got = String::from_utf8_lossy(&g.body).into_owned();
                misses.push(miss("body", got, format!("{:?}", want.body)));
            }
        }
        (Some(_), more) => {
            misses.push(miss("requests", more.len().to_string(), "exactly 1".into()))
        }
    }
    Ok(misses)
}
