#!/bin/sh
# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Fails when a file is longer than 200 lines: hand-written, a template, or
# written by protoc-gen-bridge. Not checked: lock files, licences, and what
# other tools write (onramp's protos, protoc-gen-go's and oapi-codegen's Go,
# and the OpenAPI documents of other projects).
set -eu
cd "$(dirname "$0")/.."
max=200
bad=0
for f in $(git ls-files --cached --others --exclude-standard); do
  [ -f "$f" ] || continue
  case "$f" in
    *.lock | *.sum | LICENSE | NOTICE) continue ;;
    *.pb.go | *.gen.go | *.proto | */openapi.json | */openapi.yaml) continue ;;
  esac
  n=$(wc -l < "$f")
  if [ "$n" -gt "$max" ]; then
    echo "$f: $n lines (limit $max)"
    bad=1
  fi
done
exit "$bad"
