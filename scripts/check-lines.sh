#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Fails when a file is longer than 200 lines: hand-written, a template, or
# written by protoc-gen-bridge. Not checked: lock files, licences, and what
# other tools write (onramp's protos; the Go of protoc-gen-go, oapi-codegen
# and protoc-gen-service; the Rust of progenitor, protoc-gen-prost and
# protoc-gen-tonic and protoc-gen-service; kiln's descriptor sets; the project's diagram kit in
# docs/assets/kit; and the OpenAPI documents of other projects).
set -eu
cd "$(dirname "$0")/.."
max=200
bad=0
for f in $(git ls-files --cached --others --exclude-standard); do
  [ -f "$f" ] || continue
  case "$f" in
    *.lock | *.sum | LICENSE | NOTICE | *.svg) continue ;;
    docs/assets/kit/*) continue ;;
    *.pb.go | *.gen.go | *.svc.go | *.proto | */openapi.json | */openapi.yaml) continue ;;
    examples/*/rust/sdk/* | *.binpb) continue ;;
    examples/*/rust/gen/*bridge* | examples/*/rust-service/gen/*bridge*) ;;
    examples/*/rust/gen/* | examples/*/rust-service/gen/*) continue ;;
  esac
  n=$(wc -l < "$f")
  if [ "$n" -gt "$max" ]; then
    echo "$f: $n lines (limit $max)"
    bad=1
  fi
done
exit "$bad"
