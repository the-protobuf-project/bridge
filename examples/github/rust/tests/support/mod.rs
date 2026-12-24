// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! What the cases need: a mock of the source API and a gRPC codec for
//! messages known only by their descriptors.

pub mod case;
pub mod harness;
pub mod run;
pub mod serve;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use prost::Message;
use prost_reflect::{DynamicMessage, MessageDescriptor};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tonic::Status;
use tonic::codec::{Codec, DecodeBuf, Decoder, EncodeBuf, Encoder};

/// One request that reached the mock.
#[derive(Clone, Debug)]
pub struct Seen {
    pub method: String,
    pub path: String,
    pub query: String,
    pub body: Vec<u8>,
}

/// What the mock answers every request with, until a case sets another.
#[derive(Clone)]
pub struct Answer {
    pub status: u16,
    pub body: String,
    pub link: String,
    pub delay: Duration,
    pub seen: Arc<Mutex<Vec<Seen>>>,
}

async fn answer(
    State(a): State<Arc<Mutex<Answer>>>,
    method: Method,
    uri: Uri,
    body: Bytes,
) -> (StatusCode, HeaderMap, String) {
    let a = a.lock().unwrap().clone();
    a.seen.lock().unwrap().push(Seen {
        method: method.to_string(),
        path: uri.path().to_owned(),
        query: uri.query().unwrap_or_default().to_owned(),
        body: body.to_vec(),
    });
    tokio::time::sleep(a.delay).await;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
    if !a.link.is_empty() {
        headers.insert(header::LINK, a.link.parse().unwrap());
    }
    (StatusCode::from_u16(a.status).unwrap(), headers, a.body)
}

/// Starts the mock on a free local port and returns its address.
pub async fn mock(a: Arc<Mutex<Answer>>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let app = axum::Router::new().fallback(answer).with_state(a);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    address
}

/// Sends and reads messages of one method by their descriptors.
#[derive(Clone)]
pub struct Dynamic(pub MessageDescriptor);

impl Codec for Dynamic {
    type Encode = DynamicMessage;
    type Decode = DynamicMessage;
    type Encoder = Dynamic;
    type Decoder = Dynamic;

    fn encoder(&mut self) -> Dynamic {
        self.clone()
    }

    fn decoder(&mut self) -> Dynamic {
        self.clone()
    }
}

impl Encoder for Dynamic {
    type Item = DynamicMessage;
    type Error = Status;

    fn encode(&mut self, item: DynamicMessage, dst: &mut EncodeBuf<'_>) -> Result<(), Status> {
        item.encode(dst)
            .map_err(|e| Status::internal(e.to_string()))
    }
}

impl Decoder for Dynamic {
    type Item = DynamicMessage;
    type Error = Status;

    fn decode(&mut self, src: &mut DecodeBuf<'_>) -> Result<Option<DynamicMessage>, Status> {
        let mut m = DynamicMessage::new(self.0.clone());
        m.merge(src).map_err(|e| Status::internal(e.to_string()))?;
        Ok(Some(m))
    }
}
