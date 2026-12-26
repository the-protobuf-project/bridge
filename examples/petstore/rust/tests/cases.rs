// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs ../cases through the bridge, which implements tonic's traits itself.

mod support;

use petstore::bridge;
use prost_reflect::DescriptorPool;
use tonic::transport::server::Router;

fn serve(_pool: &DescriptorPool, client: petstore_sdk::Client) -> Router {
    let mut routes = tonic::service::Routes::builder();
    bridge::register_petstore_pet_v1(&mut routes, &client);
    bridge::register_petstore_store_v1(&mut routes, &client);
    bridge::register_petstore_user_v1(&mut routes, &client);
    tonic::transport::Server::builder().add_routes(routes.routes())
}

#[tokio::test]
async fn cases() {
    support::run::all(serve).await;
}
