# Progress

Branch `feat/bridge`, pushed to the private repository. No `main`, no tags.

## Done

- The plugin, in `protoc-gen-bridge/`: Rust on kiln-abi, askama templates.
- Go output: converters, adapters, enum tables, the report, in a package of
  its own beside the protos' (`petpbbridge`), with one shared `bridgex`.
- The hook into protoc-gen-service: `Handlers()` fills its handlers, tested
  in `examples/petstore/go/service_test.go`.
- Petstore example (`examples/petstore`): the SDK from oapi-codegen v2.9.0,
  the protos from onramp, the bridge, and a test that runs the generated
  server against a local mock of the source API.
- 29 shared cases (`examples/petstore/cases`): the exact HTTP request and
  the gRPC reply or code. They cover 400, 401, 403, 404, 409, 422, 429, 500,
  503, 504, a timeout, an empty page, null against missing, an unknown enum
  value, large integers, a date-time, and writes on and off.
- Checks that pass: `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test`, `kiln plugin test`, `gofmt -l`, `go vet`, `go test`, a
  second run that is byte-identical, `scripts/check-lines.sh`.

## Not done

- Rust output (progenitor SDK, prost types).
- Bodies that are not one JSON object: a list, a form, raw bytes. Such a
  method is reported and answers UNIMPLEMENTED (Petstore: UploadFile,
  AddUsersListInput).
- String formats with a type of their own in the SDK: date, uuid, email,
  byte. Such a field is reported and not converted.
- oneOf, allOf, nested resource patterns (`a/{a}/b/{b}`).
- OpenAPI 3.1 documents (`type` as a list).
- A larger spec than Petstore.
- Paging: page_size and page_token are not sent, and say so in the report.
- protoc-gen-service's application shell (Go needs `store=true` today),
  and the cache, database, events, MCP and Code Mode layers over it.
  GraphQL sources.

## To decide

1. `src/gonames.rs` has protoc-gen-go's field naming rule (`pet_id` is
   `PetId`). kiln-abi's `naming::go_name` gives `PetID`, which is not what
   protoc-gen-go writes. Proposal: add the rule to kiln-abi and delete it
   here.
2. onramp: a schema with both `name` and `displayName` gives two fields
   with one JSON name, which kiln rejects. To report with a small example.
3. Other generators' files pass 200 lines (protoc-gen-go, oapi-codegen,
   protoc-gen-service).
   They are exempt from the check by file name.
4. The local onramp branch `feat/bridge-map` is not used and can go.
