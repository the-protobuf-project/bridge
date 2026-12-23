# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Prepares an OpenAPI document for oapi-codegen, which gives one Go type to
# each schema, parameter, reply and header of the components, by name, and
# stops when two share a name ("actor" the schema and "actor" the
# parameter). Renames every parameter, reply and header of the components
# with its kind at the end. The schemas keep their names, and the requests
# the SDK sends stay the same.
#
# It also gives a number with no format the format double. oapi-codegen
# would use float32, which cannot hold what the source sends (0.008 becomes
# 0.00800000037997961); the Rust SDK and the protos use 64 bits.
def rename($section; $suffix):
  (if .components[$section] then .components[$section] |= with_entries(.key += $suffix) else . end)
  | walk(if type == "object" and (.["$ref"] | type) == "string"
            and (.["$ref"] | startswith("#/components/" + $section + "/"))
         then .["$ref"] += $suffix else . end);
rename("parameters"; "-param") | rename("responses"; "-response") | rename("headers"; "-header")
| walk(if type == "object" and .type == "number" and (has("format") | not)
       then .format = "double" else . end)
