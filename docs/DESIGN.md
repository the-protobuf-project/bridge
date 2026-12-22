# protoc-gen-bridge: design

Status: draft for review, 2026-12-22. No code is written yet.

bridge is a kiln plugin, written in Rust on the crate kiln-abi. From AIP protos
that onramp made out of an OpenAPI or GraphQL spec, and one map file, it
generates a gRPC proxy in Go or in Rust that calls the original system.

```mermaid
flowchart LR
  S["spec"] --> O["onramp"]
  O --> P["AIP protos"]
  O --> M["bridge.map.yaml"]
  O --> N["normalised spec, OpenAPI 3.0.3"]
  P --> K["kiln"]
  K --> SV["service, http, mcp, codemode"]
  K --> B["bridge"]
  M --> B
  N --> C["oapi-codegen or progenitor"]
  B --> X["proxy: service ! rest"]
  C --> X
  SV --> X
  X --> U["the real server"]
```

## 1. Findings

### Where the repos are

| Name in the brief | Checkout | Note |
| --- | --- | --- |
| kiln | kiln | Working tree is behind origin/main by 8 commits (pre 0.2). Installed kiln and crates.io kiln-abi are 0.3.0. I read docs from origin/main |
| onramp | onramp | main, clean |
| service | service | main, clean |
| http | http | main, has uncommitted deletions under plugin/target that are not mine |
| mcp | grpc-mcp-gateway | main. On kiln's Go ABI v0.2.0 |
| codemode | .worktrees/codemode-bazel | main is still on protokit. The kiln version is on branch stack/on-kiln/11-bazel, not merged |
| store | store-rust | branch feat/repox, remote oh-tarnished/protorm |
| runtime-go, runtime-rs | runtime/runtime-go, runtime/runtime-rs | main, clean |

No repo has a CLAUDE.md. Conventions come from the READMEs and from mcp and
codemode: Apache-2.0, the two-line header (Copyright 2026 The Protobuf Project
authors, SPDX), cases in testdata/NAME/{proto,params,golden}, a Justfile,
Bazel with .bcr, goreleaser to the Homebrew tap on a v* tag, and in codemode
scripts/check-lines.sh, which fails a hand-written file over 200 lines.

### kiln and kiln-abi

- kiln-abi 0.3.0 has what the plugin needs: Gen::ir_file, Gen::facts_file,
  params, write, and the naming, header, plugintest and golden modules. I found
  nothing missing so far.
- The facts work on onramp's protos as they are. On the Petstore example every
  method is class custom, and aip.read_only and aip.idempotent are still right
  (FindPetId: true, true; AddPet: false, false). bridge takes "read-only by
  default" and "may retry" from these two facts and from nothing else.
- kiln 0.3.0 also reads the source spec itself (Swagger 2.0, OpenAPI 3.0 to
  3.2, GraphQL) and its ir-json keeps source_name, source_path, the location of
  each parameter, servers, security schemes and the security of each method.
  But a plugin cannot run on a document, only on protos, so bridge still needs
  the map to get from a proto method to its source.
- askama 0.16.1 is MIT OR Apache-2.0 and needs Rust 1.88. Suitable.

### onramp

- It is built on protokit, not on kiln. protokit's apispec model holds all
  that the map needs: operation id, verb, path, parameter location, style and
  explode, body content types, responses, security, servers, and the detected
  paging (style, size and token parameters, items and next fields).
- Almost none of that reaches the output. Verb, path and operation id are only
  in a comment ("Source: GET /pet/{petId} (getPetById)."). Wire names of enum
  values are only in a comment. Security schemes, paging parameter names,
  status codes and content types are discarded.
- json_name is not a safe link to the source. The source property "name"
  becomes display_name and is sent as "displayName". So the map names the
  source property of every field outright.
- Header and cookie parameters are dropped from request messages.
- The default surface, endpoints, makes every RPC a custom method with a
  wrapped response. --surface resources makes real Get, List, Create, Update
  and Delete with name and parent.
- onramp.plan.yaml already works as "onramp proposes, a person edits, onramp
  reads it back". It joins resources to operation ids, not fields.
- It has no golden tests, no release workflow, and the year in the licence
  header comes from the clock, so output changes on 1 January.

### service

- Without store, the seam is one struct of functions per service, over whole
  proto requests and replies. bridge can fill it with no store and no database
  code in the build.

```go
type OrganizationsHandlers struct {
    GetOrganization func(ctx context.Context, req *directoryv1.GetOrganizationRequest) (*directoryv1.Organization, error)
    // one field for each RPC, custom methods too
}
func NewOrganizationsServer(handlers OrganizationsHandlers, hooks OrganizationsHooks, opts ...servicex.Option) (*OrganizationsServer, error)
```

```rust
pub struct OrganizationsHandlers { pub get_organization: Option<servicex::Handler<pb::GetOrganizationRequest, pb::Organization>>, /* ... */ }
pub type HandlerFn<Req, Resp> = dyn Fn(Context, Req) -> BoxFuture<Result<Resp, Status>> + Send + Sync;
```

- A handler that is not set fails the constructor (MissingHandlers). So bridge
  sets every one, and an unsupported method gets a handler that returns
  UNIMPLEMENTED.
- With store=true the Go interface is generated by store and imports gorm.
  bridge does not use that mode.
- The Go app shell (app=) is refused without store=true, so bridge generates
  the Go main. The Rust app shell works without store.
- service has no inbound authentication of its own, only interceptor hooks in
  the runtimes. The brief says inbound auth lives in service and is never
  optional. See open question 5.

### mcp and codemode

- mcp Go takes any pb server in process (RegisterXxxMCPHandler) or a dialled
  client (ForwardToXxxMCPClient). mcp Rust has a JSON trait and no forwarder.
- mcp chooses tools with tools=all or tools=annotated. It cannot expose only
  read-only methods from config. See open question 4.
- codemode output is TypeScript only and calls over HTTP transcoding or
  Connect. Read-only by config works, by listing each method in codemode.yaml.

### runtimes

- network (Go) and tpp-network (Rust) have an HTTP client, but it retries
  every error on every verb with a fixed delay, Go loses the status code in a
  string, and there is no mapping from HTTP status to gRPC code, no auth
  injection, no secret loading and no helper for upstream page tokens. All of
  that is new runtime work for bridge.
- cache has Aside (GetOrLoad, Refresh, Invalidate) in both. Nothing keys on
  who is calling; tenant scope is worked out by the cache plugin from proto
  fields. The caller part of the key is new.
- The Go GraphQL client that store uses is runtime-go/network. Rust has a
  hand-written one in tpp-network over reqwest.

### Client generators

| Generator | Reads | Decision |
| --- | --- | --- |
| oapi-codegen (Go) | OpenAPI 3.0; 3.1 only in part since v2.8.0 | Feed it 3.0.3 |
| progenitor (Rust) | OpenAPI 3.0.x only; 3.1 is an error | Feed it 3.0.3 |

onramp writes the normalised spec from its own model, always as OpenAPI 3.0.3,
whatever the input version. Nothing converts a document after the fact.

## 2. The map

One file, bridge.map.yaml, beside the protos. onramp writes it; bridge reads
it through the parameter map=PATH. Unknown keys are errors.

```yaml
version: bridge.map.v1
source: {kind: openapi, spec: bridge.openapi.yaml}
servers: [{url: /api/v3}]
auth:
  api_key: {type: apiKey, in: header, name: api_key}
methods:
  petstore.pet.v1.PetService.GetPet:
    operation: getPetById          # operationId in the normalised spec
    verb: GET
    path: /pet/{petId}
    auth: [[api_key]]              # alternatives, as OpenAPI writes them
    params:
      name: {in: path, source: petId, pattern: "pets/{pet}", segment: pet, type: int64}
    response: {field: "", status: [200]}   # "" means the reply is the body
  petstore.pet.v1.PetService.ListPets:
    operation: findPetsByStatus
    verb: GET
    path: /pet/findByStatus
    params:
      status: {in: query, source: status, style: form, explode: true}
    paging: {style: none}          # or cursor, offset, page, link
    response: {field: pets, items: ""}
messages:
  petstore.pet.v1.Pet:
    fields:
      display_name: {source: name}
      photo_urls: {source: photoUrls}
      status: {source: status, enum: {PET_STATUS_AVAILABLE: available}}
unsupported:
  - {method: petstore.pet.v1.PetService.UploadFile, reason: "body is application/octet-stream"}
```

- It holds names and shapes only. It never holds a secret, a host of a real
  deployment or a credential.
- unsupported is how nothing is dropped in silence: bridge copies it into
  bridge.report.md and gives each such method an UNIMPLEMENTED handler.
- For GraphQL a method has document (the query text with its selection set)
  in place of verb and path. onramp proposes a selection of every scalar field
  to depth 2; a person edits it.

### Keeping a person's edits

onramp also writes .onramp/bridge.map.base.yaml, the map exactly as it last
proposed it, and this file is committed. On the next run, for each entry
(a method, or a field of a message):

| The entry in bridge.map.yaml | onramp does |
| --- | --- |
| equals the base | writes its new proposal |
| differs from the base (a person edited it) | keeps it; when its own proposal also changed, says so and changes nothing |
| is gone from the source | moves it under removed, with the edit kept |

## 3. The normalised spec

onramp writes bridge.openapi.yaml: only the operations the map uses, each
with the operationId the map names, schemas named as onramp's messages, all
$ref local, one JSON media type for each body. Property names are the wire
names and never change, since they are what the real server reads.

Client field names are then a function of the generator, not of onramp. For
Go, each property gets x-go-name with the proto field's Go name, which
oapi-codegen follows. progenitor has no such key that I know of. See open
question 2.

## 4. The element interface

service's seam is typed per service, and an element such as cache must be
written once for every resource. So the chain runs on one generic interface
in the runtimes, and generated code adapts the typed handlers to it.

```go
// runtime-go/bridge
type Op struct {            // one static table entry for each RPC, generated
    Method, Resource, Class string // full name, resource type, "get" ... "custom"
    ReadOnly, Idempotent    bool
    NameOf                  func(req proto.Message) string // resource name, or ""
}
type Element interface {
    Call(ctx context.Context, op *Op, req proto.Message) (proto.Message, error)
}
type Factory func(next Element) (Element, error)
```

```rust
// runtime-rs: crate tpp-bridge
#[async_trait]
pub trait Element: Send + Sync {
    async fn call(&self, cx: &Context, op: &'static Op, req: Payload) -> Result<Payload, Status>;
}
// Payload: a boxed prost message that can be downcast, encoded and decoded.
```

- The generated code for a service is a table of Ops and a function that fills
  XxxHandlers with closures of one line: chain.Call(ctx, &opGetPet, req).
- rest and graphql are the last element. Their generated part is the typed
  conversion for each resource: proto request to client call, client reply to
  proto. Auth, retries, timeouts, paging and error mapping are in the runtime.
- Each element has a manifest, element.yaml, with what it needs and provides:

```yaml
name: cache
go: github.com/the-protobuf-project/runtime-go/bridge/cache
rust: {crate: tpp-bridge, feature: cache}
needs: [source, caller-identity]     # something after it answers reads; who calls is known
provides: []
position: before-source
```

  bridge reads the manifests of the elements in the pipeline and checks them
  at generation: exactly one source and it is last, every need is provided by
  an element after it or by service, events after a database needs outbox.
  An error names the element and says what to move or add. The built-in
  manifests ship with the runtimes; another element names its own in config,
  so adding one changes neither service, bridge nor the other elements.
- An element that is not in the pipeline is not imported in Go and its
  feature is not on in the generated Cargo.toml.

## 5. Config

bridge.yaml, through the parameter config=PATH. Strict decoding.

```yaml
pipeline:
  - rest: {timeout: 10s, retries: 2}
writes: []                      # full method names; empty means read only
auth:
  outbound:
    api_key: {env: PETSTORE_API_KEY}        # or file: /run/secrets/petstore
server: {url_env: PETSTORE_URL}
```

A write method that is not in writes returns PERMISSION_DENIED with a reason
that names the key to set, and is listed in the report. Secrets are named by
environment variable or file, read at start, and held in a type that prints
as "[redacted]".

## 6. Behaviour that both runtimes share

| HTTP | gRPC | Retried |
| --- | --- | --- |
| 400, 422 | INVALID_ARGUMENT | no |
| 401 | UNAUTHENTICATED; I propose INTERNAL instead, see question 6 | no |
| 403 | PERMISSION_DENIED | no |
| 404 | NOT_FOUND | no |
| 409 | ABORTED; ALREADY_EXISTS on a create | no |
| 429 | RESOURCE_EXHAUSTED | yes, honouring Retry-After, when the Op is idempotent |
| 500, 502, 503, 504 | INTERNAL, UNAVAILABLE, UNAVAILABLE, DEADLINE_EXCEEDED | 502, 503, 504 when idempotent |
| timeout | DEADLINE_EXCEEDED | when idempotent |

A page token is the upstream cursor, or offset, wrapped with a hash of the
request's filter fields, base64url. A token used with another filter is
INVALID_ARGUMENT. Both languages build the same bytes.

Conversion rules, the same in both: a null and a missing key both leave an
optional field unset, and an explicit null is sent only for a field named in
an update mask; an unknown enum string becomes the UNSPECIFIED value and is
counted in a metric; int64 is read from a JSON number or a string with no
loss; date-time is Timestamp, date is google.type.Date.

## 7. The plugin and what it writes

```text
src/main.rs            entry, header set-up
src/params.rs          lang, map, config, go_module, ...
src/mapfile/           the map: types, load, check
src/config/            bridge.yaml: types, load
src/caps.rs            the pipeline check
src/model/             the neutral model: service, op, convert, report
src/render/{go,rust}.rs  model to askama structs, no decisions
templates/go/*.go.txt  templates/rust/*.rs.txt   one file for each job
testdata/              petstore, a larger spec, _errors/
scripts/check-lines.sh
```

| Job | Go (lang=go) | Rust (lang=rust) |
| --- | --- | --- |
| Op table for a service | pet_service.ops.bridge.go | pet_service_ops.rs |
| Handlers wiring for a service | pet_service.wire.bridge.go | pet_service_wire.rs |
| Conversion for a resource | pet.convert.bridge.go | pet_convert.rs |
| Source calls for a resource | pet.rest.bridge.go | pet_rest.rs |
| Pipeline assembly | pipeline.bridge.go | pipeline.rs |
| Program | cmd/bridge/main.go | main.rs, Cargo.toml features |
| Report | bridge.report.md | bridge.report.md |

A file that would pass 200 lines is split by method group, and the plugin
fails when one template instance still does.

## 8. The 200-line rule, and who already breaks it

The check covers hand-written files, templates and bridge's own output. These
existing generators write longer files, which I report as asked:

- service: 700 to 1,000 lines for each resource in Go (the project's own
  review says so).
- mcp: one file for each service, several hundred lines.
- oapi-codegen and progenitor: one file for the whole client.
- protoc-gen-go and prost output.

I propose that the check exempts the output of other generators, by
directory, and lists each exemption with its reason.

## 9. Tests

- Plugin: kiln plugin test and cargo test, a case for each language and spec.
- Conformance: cases/NAME.yaml, each with the gRPC request, the exact HTTP
  request expected (verb, path, query, headers, body) with the canned reply,
  and the gRPC reply. One mock server, in Go, serves the canned replies and
  records requests. A Go runner and a Rust runner both run every case.
- The second spec: I propose GitHub's REST description cut to about 40
  operations (cursor and link paging, nullable fields, large ids, oneOf).

## 10. Open questions

1. Petstore has no list of pets. "List and get pets" needs ListPets to map to
   findPetsByStatus, as in the example above, with status as a filter. Is that
   the demo you want? And should bridge ask onramp for --surface resources,
   so Get and List are real standard methods, with the rest left custom?
2. Rust client field names. Either bridge repeats typify's naming rule, or
   the Rust conversion goes between prost and progenitor types by serde_json
   values with the map's names. I would prototype both in phase 1 and take the
   typed one only when a test can pin the rule. Which do you prefer?
3. Header and cookie parameters. onramp drops them. Adding them as request
   fields changes onramp's protos for everyone, a breaking change. I propose
   leaving the protos alone: the map lists them, config can give a constant,
   and an operation that requires one with no constant is unsupported.
4. mcp cannot hide write tools from config. Options: (a) onramp's existing
   overlay puts (mcp.v1.tool) on the read-only methods and mcp runs with
   tools=annotated, which uses an annotation that exists; (b) ask mcp for a
   read_only parameter that reads aip.read_only, and wait for it. I recommend
   (b) as the report to mcp and (a) for January. Agreed?
5. Inbound auth. service has none built in. Should bridge require an
   authenticator in config (static bearer or JWT, as an interceptor in the
   runtimes) and refuse to start without one, or is this work for service?
6. A 401 from the real server means our credential is bad, not the caller's.
   I propose INTERNAL to the caller with reason UPSTREAM_AUTH, not
   UNAUTHENTICATED. The table above would change. Agreed?
7. codemode on kiln is an unmerged branch. For the January demo I would build
   it from that worktree. Or should phase 3 wait for its release?
8. New code in existing repos, each on a new branch: onramp (map, base file,
   normalised spec, golden tests), runtime-go (module bridge), runtime-rs
   (crate tpp-bridge). All additions. This directory is not a git repository
   yet; I would run git init here on approval.
9. The Rust Payload: a boxed dynamic message, as above, or encoded bytes with
   the Op carrying decoders. Boxed is faster and what I propose.
