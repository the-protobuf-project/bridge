#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Generates the Go and the Rust code of the GitHub example: the whole of
# GitHub's REST API (1,307 operations), as a larger and less tidy document
# than Petstore. The document is fetched once, at a fixed commit, and
# checked; nothing here calls GitHub's API. What this writes (openapi.json,
# proto/, go/gen, go/sdk, rust/gen, rust/sdk) is large and is not kept in
# the repository.
# Needs on PATH: adopt, kiln, go, protoc-gen-go, protoc-gen-go-grpc; curl,
# jq, shasum, cargo-progenitor 0.14.0, protoc-gen-prost 0.5.0,
# protoc-gen-tonic 0.5.0 and rustfmt.
set -eu
cd "$(dirname "$0")"
commit=
sum=58602456601bcbc91719ab9538d251c5cd249acd4eff84d7140e3f3ca64a8979
if [ ! -f openapi.json ]; then
  curl -fsSL -o openapi.json \
    "https://raw.githubusercontent.com/github/rest-api-description/$commit/descriptions/api.github.com/api.github.com.json"
fi
echo "$sum  openapi.json" | shasum -a 256 -c - > /dev/null

(cd ../../protoc-gen-bridge && cargo build --quiet)
PATH="$PWD/../../protoc-gen-bridge/target/debug:$PATH"
module=example.com/github/gen
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# kiln warns some thousand times about the protos; only its errors are shown.
said() {
  grep -A3 '^error' "$tmp/kiln.log" >&2
  exit 1
}

# The protos, with the source's routes kept.
adopt build --in openapi.json --kind openapi --prefix github \
  --http-routes source --go-module "$module" --no-lint --out "$tmp/adopt" > /dev/null
rm -rf proto
cp -R "$tmp/adopt/protobuf" proto

# Go. skip-go.txt names what oapi-codegen cannot read; the bridge is given
# the same document, so it reports those as having no call.
jq --rawfile skip skip-go.txt -f ../../scripts/drop-ops.jq openapi.json \
  | jq -f ../../scripts/oapi-codegen.jq > "$tmp/go.json"
mkdir -p go/sdk
(cd go && go tool oapi-codegen -generate types,client -package sdk -o sdk/github.gen.go "$tmp/go.json")
rm -rf go/gen
mkdir -p go/gen
kiln proto \
  --emit=go=go/gen --emit=go-grpc=go/gen --emit=bridge=go/gen \
  -C go.module="$module" -C go-grpc.module="$module" \
  -C bridge.module="$module" -C bridge.lang=go \
  -C bridge.spec="$tmp/go.json" -C bridge.sdk=example.com/github/sdk \
  -C bridge.config=bridge.yaml > "$tmp/kiln.log" 2>&1 || said

# Rust. The SDK is made from a prepared document; the bridge reads the
# document as it is, less the operations of skip-rs.txt.
jq --rawfile skip skip-rs.txt -f ../../scripts/drop-ops.jq openapi.json > "$tmp/rust.json"
jq -f ../../scripts/progenitor.jq "$tmp/rust.json" > "$tmp/sdk.json"
cargo progenitor -i "$tmp/sdk.json" -o "$tmp/sdk" -n github-sdk -v 0.1.0 \
  --license-name Apache-2.0 > /dev/null
rm -rf rust/sdk rust/gen
mkdir -p rust/sdk/src rust/gen
cp "$tmp/sdk/Cargo.toml" rust/sdk/Cargo.toml
cp "$tmp/sdk/src/lib.rs" rust/sdk/src/lib.rs
kiln proto \
  --emit=prost=rust/gen --emit=tonic=rust/gen --emit=bridge=rust/gen \
  --emit=descriptors=rust/gen/github.binpb \
  -C tonic.no_include=true \
  -C bridge.lang=rust -C bridge.spec="$tmp/rust.json" -C bridge.sdk=github_sdk \
  -C bridge.config=bridge.yaml > "$tmp/kiln.log" 2>&1 || said
find rust/gen -name 'bridge*.rs' -o -name '*.bridge.*.rs' | sort | xargs rustfmt --edition 2024
