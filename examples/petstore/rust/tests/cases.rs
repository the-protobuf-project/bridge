// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs ../cases through the bridge, which implements tonic's traits itself.

mod support;

use petstore::bridge::{PetServiceBridge, StoreServiceBridge, UserServiceBridge};
use petstore::petstore::pet::v1::pet_service_server::PetServiceServer;
use petstore::petstore::store::v1::store_service_server::StoreServiceServer;
use petstore::petstore::user::v1::user_service_server::UserServiceServer;
use prost_reflect::DescriptorPool;
use tonic::transport::server::Router;

fn serve(_pool: &DescriptorPool, client: petstore_sdk::Client) -> Router {
    tonic::transport::Server::builder()
        .add_service(PetServiceServer::new(PetServiceBridge::new(client.clone())))
        .add_service(StoreServiceServer::new(StoreServiceBridge::new(
            client.clone(),
        )))
        .add_service(UserServiceServer::new(UserServiceBridge::new(client)))
}

#[tokio::test]
async fn cases() {
    support::run::all(serve).await;
}
