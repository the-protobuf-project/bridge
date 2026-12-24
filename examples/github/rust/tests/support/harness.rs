// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The bridge of every service in front of a mock of the source API, as
//! one gRPC server that many cases can share: each case sets the mock's
//! answer before its call. Sharing it keeps a run of many cases from using
//! up the local ports.

use super::{Answer, Dynamic};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::JoinHandle;
use tonic::client::Grpc;
use tonic::transport::Channel;

pub struct Harness {
    pub answer: Arc<Mutex<Answer>>,
    grpc: Grpc<Channel>,
    server: JoinHandle<Result<(), tonic::transport::Error>>,
}

impl Harness {
    /// Starts the mock and the bridge. A timeout over 0 goes on the HTTP
    /// client: tonic answers a caller's deadline itself, with CANCELLED, so
    /// the limit is where a bridge learns the source is late.
    pub async fn start(timeout_ms: u64) -> Harness {
        let answer = Arc::new(Mutex::new(Answer {
            status: 200,
            body: String::new(),
            link: String::new(),
            delay: Duration::ZERO,
            seen: Default::default(),
        }));
        let source = super::mock(answer.clone()).await;
        let mut http = reqwest::Client::builder();
        if timeout_ms > 0 {
            http = http.timeout(Duration::from_millis(timeout_ms));
        }
        let client = github_sdk::Client::new_with_client(&source, http.build().unwrap());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let server = tonic::transport::Server::builder()
            .add_routes(super::serve::routes(&client))
            .serve_with_incoming(tonic::transport::server::TcpIncoming::from(listener));
        let server = tokio::spawn(server);
        let channel = tonic::transport::Endpoint::new(address)
            .unwrap()
            .connect()
            .await
            .unwrap();
        Harness {
            answer,
            grpc: Grpc::new(channel),
            server,
        }
    }

    /// Makes one unary call of a method known by its descriptors.
    pub async fn call(
        &self,
        method: &prost_reflect::MethodDescriptor,
        path: &str,
        request: prost_reflect::DynamicMessage,
    ) -> Result<tonic::Response<prost_reflect::DynamicMessage>, tonic::Status> {
        let mut grpc = self.grpc.clone();
        grpc.ready()
            .await
            .map_err(|e| tonic::Status::unavailable(e.to_string()))?;
        let path = path.parse().unwrap();
        let request = tonic::Request::new(request);
        grpc.unary(request, path, Dynamic(method.output())).await
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.server.abort();
    }
}
