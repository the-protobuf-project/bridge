# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Drops the operations named in $skip (text: one operationId a line, "#"
# starts a comment) from an OpenAPI document, for an SDK generator that
# cannot read them. The bridge reads the same document, so it reports each
# as having no call and answers UNIMPLEMENTED.
#   jq --rawfile skip skip.txt -f drop-ops.jq openapi.json
($skip | split("\n") | map(sub("#.*"; "") | gsub("\\s"; "")) | map(select(. != ""))) as $ids
| .paths |= with_entries(.value |= with_entries(
    select((.value | type) != "object" or ((.value.operationId // "") as $id | $ids | index($id) | not))))
