// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! Runs ../cases through protoc-gen-service's servers, whose handlers the
//! bridge fills, so the service layer runs around each call to the source
//! API. The replies and the HTTP requests are those of the bridge alone.

mod support;

use petstore::bridge::{PetServiceBridge, StoreServiceBridge, UserServiceBridge};
use petstore::service::petstore::pet::v1::PetServiceServer;
use petstore::service::petstore::store::v1::StoreServiceServer;
use petstore::service::petstore::user::v1::UserServiceServer;
use petstore::service::servicex::Options;
use prost_reflect::DescriptorPool;
use tonic::transport::server::Router;

fn serve(pool: &DescriptorPool, client: petstore_sdk::Client) -> Router {
    let options = || Options::new(pool.clone());
    let pet = PetServiceBridge::new(client.clone()).handlers();
    let store = StoreServiceBridge::new(client.clone()).handlers();
    let user = UserServiceBridge::new(client).handlers();
    let pet = PetServiceServer::new(options(), pet).expect("a handler for each method");
    let store = StoreServiceServer::new(options(), store).expect("a handler for each method");
    let user = UserServiceServer::new(options(), user).expect("a handler for each method");
    tonic::transport::Server::builder()
        .add_service(pet.into_service())
        .add_service(store.into_service())
        .add_service(user.into_service())
}

#[tokio::test]
async fn service_cases() {
    support::run::all(serve).await;
}

#[test]
fn every_method_has_a_handler() {
    let client = petstore_sdk::Client::new("http://127.0.0.1:9");
    let pet = PetServiceBridge::new(client.clone()).handlers().missing();
    let store = StoreServiceBridge::new(client.clone()).handlers().missing();
    let user = UserServiceBridge::new(client).handlers().missing();
    assert!(pet.is_empty(), "PetService: no handler for {pet:?}");
    assert!(store.is_empty(), "StoreService: no handler for {store:?}");
    assert!(user.is_empty(), "UserService: no handler for {user:?}");
}
