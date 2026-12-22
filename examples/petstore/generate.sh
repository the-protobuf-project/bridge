#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Generates the Go code of the Petstore example, in three steps:
#   1. the SDK of the source API, from its OpenAPI document (oapi-codegen);
#   2. the messages and the gRPC service, from the protos that onramp wrote
#      with --http-routes source (protoc-gen-go, protoc-gen-go-grpc);
#   3. the service layer, with its checks and hooks (protoc-gen-service);
#   4. the bridge between the SDK and the rest (protoc-gen-bridge), which
#      also fills the service layer's handlers.
# Needs kiln, go, protoc-gen-go, protoc-gen-go-grpc and protoc-gen-service
# on PATH.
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
