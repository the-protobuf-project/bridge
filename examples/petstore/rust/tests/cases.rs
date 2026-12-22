// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs ../cases: the same files the Go example runs. Each case is one gRPC
//! call, the HTTP request the bridge must make for it (none when http is
//! absent), what the mock answers, and the reply or the code the caller gets.

mod support;

use petstore::bridge::{PetServiceBridge, StoreServiceBridge, UserServiceBridge};
use petstore::petstore::pet::v1::pet_service_server::PetServiceServer;
use petstore::petstore::store::v1::store_service_server::StoreServiceServer;
use petstore::petstore::user::v1::user_service_server::UserServiceServer;
use prost_reflect::{DescriptorPool, DynamicMessage, MessageDescriptor};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::case::{Case, Respond};
use support::{Answer, Dynamic, Seen};

/// Where the Rust SDK is known not to send what the case records, as (case,
/// the query it sends). progenitor writes a space in a query as "+", through
/// reqwest; the Go SDK writes "%20". A server reads both as a space. The test
/// fails if this stops being what is sent.
const DIFFERENT: &[(&str, &str)] = &[("a list with a repeated parameter", "tags=a&tags=b+c")];

fn message(d: &MessageDescriptor, json: &Value) -> DynamicMessage {
    DynamicMessage::deserialize(d.clone(), json).expect("the case's JSON fits the message")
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

async fn run(pool: &DescriptorPool, c: &Case) -> Result<(), String> {
    let seen = Arc::new(Mutex::new(Vec::<Seen>::new()));
    let r = c.respond.as_ref();
    let body = match r {
        Some(r) if !r.raw.is_empty() => r.raw.clone(),
        Some(Respond { body: Some(b), .. }) => b.to_string(),
        _ => String::new(),
    };
    let status = r.map(|r| r.status).filter(|s| *s != 0).unwrap_or(200);
    let delay = Duration::from_millis(r.map(|r| r.delay_ms).unwrap_or(0));
    let source = support::mock(Answer {
        status,
        body,
        delay,
        seen: seen.clone(),
    })
    .await;
    // tonic answers a caller's deadline itself, with CANCELLED, so the case's
    // limit goes on the HTTP client: where a bridge learns the source is late.
    let mut http = reqwest::Client::builder();
    if c.timeout_ms > 0 {
        http = http.timeout(Duration::from_millis(c.timeout_ms));
    }
    let client = petstore_sdk::Client::new_with_client(&source, http.build().unwrap());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let server = tonic::transport::Server::builder()
        .add_service(PetServiceServer::new(PetServiceBridge::new(client.clone())))
        .add_service(StoreServiceServer::new(StoreServiceBridge::new(
            client.clone(),
        )))
        .add_service(UserServiceServer::new(UserServiceBridge::new(client)))
        .serve_with_incoming(tonic::transport::server::TcpIncoming::from(listener));
    let server = tokio::spawn(server);

    let (service, method) = c.method.trim_start_matches('/').split_once('/').unwrap();
    let m = pool
        .get_service_by_name(service)
        .and_then(|s| s.methods().find(|m| m.name() == method));
    let m = m.ok_or(format!("no method {}", c.method))?;
    let channel = tonic::transport::Endpoint::new(address)
        .unwrap()
        .connect()
        .await
        .unwrap();
    let mut grpc = tonic::client::Grpc::new(channel);
    grpc.ready().await.map_err(|e| e.to_string())?;
    let request = tonic::Request::new(message(&m.input(), &c.request));
    let path = c.method.parse().unwrap();
    let got = grpc.unary(request, path, Dynamic(m.output())).await;
    server.abort();

    let mut errors = Vec::new();
    match (&got, c.code.is_empty()) {
        (Err(s), false) => {
            if code_name(s.code()) != c.code {
                errors.push(format!(
                    "code {} ({s}), want {}",
                    code_name(s.code()),
                    c.code
                ));
            }
            if s.message().contains("do not repeat this") {
                errors.push(format!("the error repeats the source's body: {s}"));
            }
        }
        (Ok(_), false) => errors.push(format!("the call passed, want {}", c.code)),
        (Err(s), true) => return Err(format!("call: {s}")),
        (Ok(reply), true) => {
            let want = message(&m.output(), c.reply.as_ref().unwrap_or(&Value::Null));
            if reply.get_ref() != &want {
                let got = serde_json::to_string(reply.get_ref()).unwrap();
                errors.push(format!(
                    "reply\n got {got}\nwant {}",
                    serde_json::to_string(&want).unwrap()
                ));
            }
        }
    }
    let seen = seen.lock().unwrap().clone();
    match (&c.http, seen.as_slice()) {
        (None, []) => {}
        (None, more) => errors.push(format!("made {} HTTP requests, want none", more.len())),
        (Some(want), [g]) => {
            let query = DIFFERENT
                .iter()
                .find(|d| d.0 == c.name)
                .map_or(want.query.as_str(), |d| d.1);
            if (g.method.as_str(), g.path.as_str(), g.query.as_str())
                != (want.method.as_str(), want.path.as_str(), query)
            {
                errors.push(format!(
                    "request {} {} ?{}, want {} {} ?{}",
                    g.method, g.path, g.query, want.method, want.path, want.query
                ));
            }
            let sent: Option<Value> = if g.body.is_empty() {
                None
            } else {
                serde_json::from_slice(&g.body).ok()
            };
            if sent != want.body {
                errors.push(format!(
                    "body\n got {}\nwant {:?}",
                    String::from_utf8_lossy(&g.body),
                    want.body
                ));
            }
        }
        (Some(_), more) => {
            errors.push(format!("made {} HTTP requests, want exactly 1", more.len()))
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

#[tokio::test]
async fn cases() {
    let pool = DescriptorPool::decode(include_bytes!("../gen/petstore.binpb").as_ref()).unwrap();
    let mut files: Vec<_> = std::fs::read_dir("../cases")
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    let (mut ran, mut failed) = (0, Vec::new());
    for file in files {
        let cases: Vec<Case> = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for c in cases {
            ran += 1;
            if let Err(why) = run(&pool, &c).await {
                failed.push(format!("{}: {why}", c.name));
            }
        }
    }
    assert!(ran > 0, "no cases");
    assert!(
        failed.is_empty(),
        "{} of {ran} cases failed:\n{}",
        failed.len(),
        failed.join("\n\n")
    );
}
