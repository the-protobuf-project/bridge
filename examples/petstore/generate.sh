#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Generates the Go and the Rust code of the Petstore example. For Go:
#   1. the SDK of the source API, from its OpenAPI document (oapi-codegen);
#   2. the messages and the gRPC service, from the protos that onramp wrote
#      with --http-routes source (protoc-gen-go, protoc-gen-go-grpc);
#   3. the service layer, with its checks and hooks (protoc-gen-service);
#   4. the bridge between the SDK and the rest (protoc-gen-bridge), which
#      also fills the service layer's handlers.
# For Rust: the SDK (progenitor, from the document as ../../scripts/progenitor.jq prepares
# it), the messages and the services (protoc-gen-prost, protoc-gen-tonic),
# the bridge, and rustfmt over the bridge's files. rust-service has the same
# again with the service layer (protoc-gen-service), whose handlers its
# bridge fills; it shares the SDK of rust.
# Needs on PATH: kiln, go, protoc-gen-go, protoc-gen-go-grpc,
# protoc-gen-service; jq, cargo-progenitor 0.14.0, protoc-gen-prost 0.5.0,
# protoc-gen-tonic 0.5.0 and rustfmt.
set -eu
cd "$(dirname "$0")"
(cd ../../protoc-gen-bridge && cargo build --quiet)
PATH="$PWD/../../protoc-gen-bridge/target/debug:$PATH"
module=example.com/petstore/gen

mkdir -p go/sdk
(cd go && go tool oapi-codegen -generate types,client -package sdk -o sdk/petstore.gen.go ../openapi.json)

rm -rf go/gen
mkdir -p go/gen
kiln proto \
  --emit=go=go/gen --emit=go-grpc=go/gen --emit=service=go/gen --emit=bridge=go/gen \
  -C go.module="$module" -C go-grpc.module="$module" \
  -C service.lang=go -C service.go_module="$module" \
  -C service.gateway=false -C service.mcp=false \
  -C bridge.module="$module" -C bridge.lang=go -C bridge.service="$module" \
  -C bridge.spec=openapi.json -C bridge.sdk=example.com/petstore/sdk \
  -C bridge.config=bridge.yaml

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
jq -f ../../scripts/progenitor.jq openapi.json > "$tmp/openapi.json"
cargo progenitor -i "$tmp/openapi.json" -o "$tmp/sdk" -n petstore-sdk -v 0.1.0 \
  --license-name Apache-2.0 > /dev/null
rm -rf rust/sdk rust/gen rust-service/gen
mkdir -p rust/sdk/src rust/gen rust-service/gen
cp "$tmp/sdk/Cargo.toml" rust/sdk/Cargo.toml
cp "$tmp/sdk/src/lib.rs" rust/sdk/src/lib.rs
kiln proto \
  --emit=prost=rust/gen --emit=tonic=rust/gen --emit=bridge=rust/gen \
  --emit=descriptors=rust/gen/petstore.binpb \
  -C tonic.no_include=true \
  -C bridge.lang=rust -C bridge.spec=openapi.json -C bridge.sdk=petstore_sdk \
  -C bridge.config=bridge.yaml
kiln proto \
  --emit=prost=rust-service/gen --emit=tonic=rust-service/gen \
  --emit=bridge=rust-service/gen --emit=service=rust-service/gen/service \
  -C tonic.no_include=true \
  -C service.lang=rust -C service.rust_proto_module=crate \
  -C service.rust_service_module=crate::service \
  -C bridge.lang=rust -C bridge.rust_service=crate::service \
  -C bridge.spec=openapi.json -C bridge.sdk=petstore_sdk \
  -C bridge.config=bridge.yaml
find rust/gen rust-service/gen -name 'bridge*.rs' -o -name '*.bridge.*.rs' | sort | xargs rustfmt --edition 2024
