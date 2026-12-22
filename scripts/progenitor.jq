# Copyright 2026 The Protobuf Project authors.
# SPDX-License-Identifier: Apache-2.0
#
# Prepares an OpenAPI document for progenitor 0.14, which reads less than
# the documents say. The requests the SDK sends stay the same. It:
#   - keeps the JSON media type where a body or a reply has several;
#   - drops the "default" and the 304 replies, so that there is one kind of
#     success (a client that sends no conditions gets no 304);
#   - empties the error replies, which progenitor wants to be of one type;
#     the bridge reads their status and never their body;
#   - opens the enums of properties: progenitor's enums are closed, so one
#     word the document does not list would fail a whole reply;
#   - moves "nullable" from a named object, union or enum schema to each
#     reference,
#     so that the type is a plain one held in an Option, and drops the
#     titles, which progenitor names inner types by and which repeat;
#   - drops the limits of strings, numbers and lists (length, pattern,
#     minimum, unique items),
#     which would make each a type of its own that checks them; the source
#     API checks them;
#   - writes a named schema that is one plain value (a string, a number or
#     a boolean with no list of words) in place where it is used, so that
#     it is that value and not a type that wraps it;
#   - drops the default of a value, which would make a property that may be
#     absent one that the SDK always sends.
def wrapped: .nullable == true and (.type == "object" or has("anyOf") or has("oneOf") or has("enum"));
(.components.schemas | to_entries | map(select(.value | wrapped) | "#/components/schemas/" + .key)) as $nullable
| (.components.schemas |= map_values(if wrapped then del(.nullable) | if has("enum") then .enum -= [null] else . end else . end))
| walk(if type == "object" and (keys == ["$ref"]) and (.["$ref"] as $r | $nullable | index($r))
       then {nullable: true, allOf: [.]} else . end)
| walk(if type == "object" and (.type | type) == "string" and (.type | IN("string", "integer", "number", "boolean"))
       then del(.maxLength, .minLength, .pattern, .minimum, .maximum, .exclusiveMinimum, .exclusiveMaximum, .multipleOf, .default)
       else . end)
| walk(if type == "object" and .type == "array" then del(.maxItems, .minItems, .uniqueItems) else . end)
| (.components.schemas | with_entries(select(.value | (.type | type) == "string" and (.type | IN("string", "integer", "number", "boolean")) and (has("enum") | not)))) as $plain
| walk(if type == "object" and (keys == ["$ref"]) and (.["$ref"] | startswith("#/components/schemas/"))
          and $plain[.["$ref"] | ltrimstr("#/components/schemas/")] != null
       then $plain[.["$ref"] | ltrimstr("#/components/schemas/")] else . end)
| walk(if type == "object" and (.title | type) == "string" and (has("type") or has("properties") or has("allOf") or has("oneOf") or has("anyOf")) then del(.title) else . end)
| (.components.schemas |= map_values(
  if has("properties") then .properties |= map_values(del(.enum)) else . end))
| walk(
  if type == "object" and has("content") and (.content | type == "object") and (.content | has("application/json"))
  then .content |= {"application/json": .["application/json"]}
  elif type == "object" and has("responses") and (.responses | type == "object") and (.responses | keys | any(test("^[0-9]")))
  then .responses |= (del(.default, .["304"]) | with_entries(
    if (.key | test("^[45]")) then .value = {description: "An error."} else . end))
  else . end)
