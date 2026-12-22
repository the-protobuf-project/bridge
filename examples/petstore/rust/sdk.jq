# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Prepares an OpenAPI document for progenitor, which wants one media type
# for each body and reply and one kind of success. Keeps the JSON media
# type, and drops the "default" reply, which the Petstore document uses for
# "unexpected error" with no schema. It also opens the enums of properties:
# progenitor's enums are closed, so one word the document does not list
# would fail a whole reply. The requests the SDK sends stay the same.
(.components.schemas |= map_values(
  if has("properties") then .properties |= map_values(del(.enum)) else . end))
| walk(
  if type == "object" and has("content") and (.content | type == "object") and (.content | has("application/json"))
  then .content |= {"application/json": .["application/json"]}
  elif type == "object" and has("responses") and (.responses | type == "object")
  then .responses |= del(.default)
  else . end)
