# Progress

`main` is the default branch and the ground truth, in a public repository.
The releases are `v0.1.0`, `v0.1.1`, `v0.2.0` and `v0.3.0`, the latest, built
on kiln-abi 0.4.5. The module is not on the Bazel Central Registry.

## Done

- The plugin, in `protoc-gen-bridge/`: Rust on kiln-abi, askama templates.
- Go output: converters, adapters, enum tables, the report, in a package of
  its own beside the protos' (`petpbbridge`), with one shared `bridgex`.
- The hook into protoc-gen-service: `Handlers()` fills its handlers, tested
  in `examples/petstore/go/service_test.go`.
- The hook into protoc-gen-service for Rust: with `rust_service=<module>`, each
  bridge has `handlers()`. It is tested in `examples/petstore/rust-service`
  (`tests/service.rs`) with the same 58 cases. CI leaves that crate out, since
  it needs runtime-rs, a private repository; `just check` runs it.
- Rust output (`lang=rust`): the same converters, adapters and enum tables
  over progenitor's SDK and prost's and tonic's types; one module,
  `bridge.rs`, that mounts the rest; one shared `bridgex.rs`.
- Petstore in Rust (`examples/petstore/rust`): the SDK from cargo-progenitor
  0.14.0, protoc-gen-prost and protoc-gen-tonic 0.5.0 through kiln, and a
  test that runs the same 58 cases through tonic against a local mock.
- Bazel: the module `tpp_bridge`. `//protoc-gen-bridge` is the plugin, built
  from the crates of Cargo.lock; its test runs the unit tests and the golden
  cases with the kiln 0.4.5 release binary, pinned by sha256. `e2e/` is a
  module that depends on it. Bazel's and Cargo's binaries write the same.
  The rule `bridge_gen` (`bazel/bridge.bzl`) runs the plugin through kiln,
  which the caller passes; `e2e/` uses it for Go and Rust.
- Petstore example (`examples/petstore`): the SDK from oapi-codegen v2.9.0,
  the protos from adopt, the bridge, and a test that runs the generated
  server against a local mock of the source API.
- 58 shared cases (`examples/petstore/cases`): the exact HTTP request and
  the gRPC reply or code. They cover 400, 401, 403, 404, 409, 422, 429, 500,
  503, 504, a timeout, an empty page, null against missing, an unknown enum
  value, large integers, a date-time, writes on and off, and the next item.
- A number that does not fit its field is an error and is not cut; a uuid,
  an email address, base64 bytes and a date convert both ways in a property.
  A bad value is INTERNAL from the source's answer and INVALID_ARGUMENT from
  a request, before any call (`numbers.json`, `formats.json`; DESIGN.md, Values).
- Checks that pass: `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test`, `kiln plugin test` (five golden cases: petstore, petstore-rust,
  petstore-rust-service, replies, replies-rust), `gofmt -l`,
  `go vet`, `go test`; on the generated Rust `cargo fmt --check`,
  `cargo clippy -D warnings`, `cargo test`; a second run that is
  byte-identical; `scripts/check-lines.sh`.

## GitHub's REST API (`examples/github`, `just github`)

- The whole document, 1,307 operations: adopt writes 46 packages, 564 services and
  3,402 proto files; both SDKs, the protos' code and the bridge compile; `go vet`,
  `gofmt`, `cargo fmt --check` and `cargo clippy -D warnings` pass; a second
  run is byte-identical. Generated: 1,148 methods in Go, 1,128 in Rust. The other
  159 and 179 are in the report and answer UNIMPLEMENTED. Bridge files: 2,281 in
  Go, 2,364 in Rust, none over 200 lines.
- 53 shared cases pass in both languages, against a local mock: 18 reads, 13
  errors, 8 writes and 14 replies (`examples/github/cases`).
- `bridge.yaml` switches on six writes, names the id or the field of a few
  messages, and sets paging.
- A body that the request's own fields spread over (the rule's body is
  `*`) and a reply that is the whole reply message are generated, from the
  method itself and with no converter. They took 522 methods to 900 in Go.
- Paging by page number, set once under `paging` in bridge.yaml: page_size
  goes out as `per_page`, a page token is the page's number, next_page_token
  comes from the Link header. 159 of GitHub's list methods page this way. A
  method that cannot fill next_page_token says so in the report.
- Go writes the query's parameters in the order progenitor does (by its own
  name for each), so the two languages send the same request.
- A date-time as a parameter (20 more methods).
- A page of a list beside its count: the one list of the reply message
  takes the one list of the schema (36 more methods). A property of a whole
  reply that no field holds is named in the report.
- What it changed in the plugin: SDK names follow oapi-codegen's and
  progenitor's rules exactly ("/" in an operationId, "+1"); a proto field
  with presence; a property the source marks read-only (a pointer in Go);
  a value that may be null; a Rust service with many methods, written as
  parts (one macro a file, the last writes tonic's impl); a long list of
  Rust files, split over index files.
- Three more shapes of reply: one property of the reply named as its body;
  an object or a list of objects written in place, which the method reads
  field by field; a resource sent whole where the field holds its name,
  made from its id. 69 more methods in Go, 68 in Rust.
- New shapes (commit 46d7312, 55 more methods in Go and 47 in Rust): a page
  takes the one list of the schema that pairs with its field; a whole reply
  holds the names of resources sent whole, and a null in such a list reads as
  an empty name; a body written in place is filled from one field's message;
  a path value that is an integer or a string is sent as the string; a date
  parameter is filled from `google.type.Date`, and a date not in the calendar
  is INVALID_ARGUMENT before any call.
- Not generated yet, by count of the Go report: 65 resources sent whole whose
  name has more than one variable (`a/{a}/b/{b}`) or has no property for the
  id; 46 replies that are a union, a map or a `google.protobuf.Value`; 38
  bodies; 29 replies that are not a plain object; 15 with no 2xx reply; 14
  whole replies where no field pairs; 12 parameters.
- A Rust message with very many long fields can still pass 200 lines after
  rustfmt; `just github` fails if one does. None does today.
- A property `name` that is not an id is `display_name` in the protos, with
  no record of its source. The bridge no longer takes it for the id; it
  leaves both fields empty unless bridge.yaml names them. Reported: adopt issue 14.

### Go against Rust, on every read method

`just github` ends by running 2,239 generated cases over 596 read methods
in Go and requiring the same request and reply from Rust. It found three
differences, all in Go and all fixed; `examples/github/README.md` has them.

## Where Rust differs from Go

- The query is the same in both, written as a form does: `+` for a space,
  `*` as it is, `%7E` for `~`. That is what progenitor sends, through
  reqwest, and cargo-progenitor has no hook to change it; the Go SDK would
  send `%20`, `%2A` and `~`, so each Go method that has a query passes
  `bridgex.Query` to the call. A case in each example checks the exact query
  in both languages, with no exception in either test.
- The timeout case. tonic answers a caller's deadline itself, with CANCELLED,
  before the bridge can. The Rust test puts the case's limit on the HTTP
  client instead, and the bridge answers DEADLINE_EXCEEDED.
- progenitor cannot read the Petstore document as it is: it wants one media
  type for each body and one kind of success, and its enums are closed, so a
  new word fails a whole reply. `scripts/progenitor.jq` prepares the
  document for it and lists each change.
- A number with no format is 64 bits in both: the document is prepared so
  that oapi-codegen does not use float32, and a case checks 0.008.
- Open: a date-time in a JSON body. For a part of a second, Rust (chrono)
  writes 3, 6 or 9 digits (`.250Z`) and Go drops trailing zeros (`.25Z`).
  Both are RFC 3339 for the same instant, and neither SDK lets the bridge
  choose. No case covers it: one could not pass in both. In the query the
  two are the same, because Go rewrites the date-times it knows
  (`bridgex.Times`), and a case checks it.
- An enum value with no word in the source API answers INVALID_ARGUMENT in
  both, before any call. A case in each example checks it.
- Open, in a reply only: an email address not in the plain form, such as
  `Ann <ann@example.com>` (the Go SDK keeps the address alone, Rust answers
  INTERNAL), and a date not written with two digits, `2021-3-4` (chrono
  reads it, Go answers INTERNAL). The SDKs hide the text; no case has them.
- The plugin does not run rustfmt, so the build does, over the bridge's
  files. The golden files are as the plugin wrote them.
- The hook into protoc-gen-service is `handlers()` in Rust and `Handlers()`
  in Go. Both call the same functions as the server interface.
- Not checked against progenitor, since Petstore has none: date-time
  parameters, optional enum and list parameters, maps of messages.

## Not done

- Bodies that are not one JSON object: a list, a form, raw bytes. Such a
  method is reported and answers UNIMPLEMENTED (Petstore: UploadFile,
  AddUsersListInput: adopt wrote `repeated string` for a list of objects).
- The binary format; a uuid, an email address, bytes or a list of dates as a
  parameter; an id that is a uuid. Each is reported and not converted. A
  double sent to a float32 of the SDK is cut, not checked.
- oneOf, allOf, and oneOf query parameters.
- Nested resource names (`a/{a}/b/{b}`): adopt does not record where a
  parent comes from.
- Objects written in place as properties of a whole reply or of a body.
- OpenAPI 3.1 documents (`type` as a list).
- Bazel: a rule that runs the plugin on a proto_library (`bridge_gen` takes
  .proto files and a kiln).
- Publishing to the Bazel Central Registry. What is ready: `.bcr/`,
  `scripts/set-version.sh`, `release_prep.sh` and `release.yaml`, as mcp
  has them; the archive that release_prep.sh writes builds on its own. What
  it waits for: the BCR_PUBLISH_TOKEN secret and the WALLE_BOT variables on
  the repository, which is public now. The public path of the release workflow has
  not run. The registry's presubmit lists Bazel 9 only; 8 is not tried.
- `v0.1.0` was released by hand: bazel-contrib's workflow cannot read a
  private repository. `release.yaml` now has a job for one (the same tests
  and archive, no provenance, no BCR), and it made `v0.1.1`.
- The GitHub example in git and in CI: it needs adopt, a private repository,
  and is over a million lines. It runs on kiln 0.3.0 only (kiln issue 128).
- Release binaries ran first for `v0.2.0`. `.github/workflows/binaries.yaml` and
  `scripts/package-binary.sh` attach `protoc-gen-bridge-<version>-<os>-<arch>.tar.gz`
  and its `.sha256` (linux and macos, x86_64 and aarch64) to each release.
  Both release paths make a draft and `finalize` publishes it. `v0.1.0` and
  `v0.1.1` have no binaries. `v0.2.0` took the private path: no provenance.
- Paging other than by page number (a cursor, an offset): page_size and
  page_token are not sent, and the report says so for each method.
- protoc-gen-service's application shell (Go needs `store=true` today), the
  cache, database, events, MCP and Code Mode layers over it; GraphQL sources.
- A oneof is reported and left empty; converting one is not done.
- A list of messages that may each be null reads a null as an empty
  message. Only the GitHub example checks it, which CI does not run.
- adopt's AIP routes (the default) can still give proto packages that
  import each other; `--http-routes source`, which the bridge needs, cannot.

## To decide

1. `src/gonames.rs` has protoc-gen-go's field naming rule (`pet_id` is
   `PetId`). kiln-abi's `naming::go_name` gives `PetID`. Reported: kiln
   issue 75.
2. adopt: a schema with both `name` and `displayName` gives two fields
   with one JSON name, which kiln rejects. Reported: adopt issue 15.
3. Other generators' files pass 200 lines (protoc-gen-go, oapi-codegen,
   protoc-gen-service, progenitor, protoc-gen-prost, protoc-gen-tonic).
   They are exempt from the check by file name.
4. The local adopt branch `feat/bridge-map` is not used here. It holds
   two commits that are not on adopt's main, one of them a fix for item 2;
   its owner decides whether it goes.
5. kiln cannot run protoc-gen-tonic as it is: "protoc-gen-tonic inserts into
   petstore/pet/v1/petstore.pet.v1.rs, which kiln does not support". The
   examples pass `tonic.no_include=true`. Reported: kiln issue 74. A proto
   directory that is a symbolic link is kiln issue 76.
