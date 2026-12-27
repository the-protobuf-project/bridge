# protoc-gen-bridge: design

## What it is

An API we do not own speaks REST. We want to offer it as gRPC, shaped the
way the AIPs ask. Three generators already do most of that work:

| Step | Tool | Reads | Writes |
| --- | --- | --- | --- |
| 1 | adopt (`--http-routes source`) | the OpenAPI document | protos that keep each source route |
| 2 | an SDK generator (oapi-codegen for Go) | the OpenAPI document | a typed client of the source API |
| 3 | protoc-gen-go, protoc-gen-go-grpc | the protos | messages and the gRPC service |

Nothing joins the two sides. protoc-gen-bridge is that join and nothing
more: for each message a converter to and from the SDK's type, and for each
method an adapter that calls the SDK and converts.

<p align="center"><img src="assets/pipeline.svg" alt="The OpenAPI document goes to adopt for the protos and to an SDK generator for the client; protoc-gen-bridge reads both and writes the converters and adapters between them." width="900"></p>

There is no bridge runtime. All generated code comes from templates and
depends only on the SDK, the protobuf library and gRPC.

## Inputs

- The protos, through kiln-abi: the graph (`g.ir_file`) and the facts
  (`g.facts_file`). From them: each method's HTTP rule, the operationId in
  its `Source:` comment, each field's JSON name (the source property),
  resource patterns, and `aip.read_only`.
- `spec=`: the OpenAPI document. The plugin needs it to name the SDK's
  types exactly: which schema a message pairs with, which properties are
  required (a value in the SDK) or optional (a pointer), and each
  parameter's place.
- `sdk=`: the SDK: the Go import path, or the Rust crate.
- `service=`: the Go module of protoc-gen-service's output; optional.
- `rust_service=`: for Rust, the module where protoc-gen-service's output
  is mounted (its `rust_service_module`, such as `crate::service`);
  optional.
- `config=`: `bridge.yaml`, for what neither input says. It never holds a
  secret.

The plugin runs no other program.

## bridge.yaml

| Key | Meaning |
| --- | --- |
| `writes` | The methods that may change data. Every other method that is not read-only answers PERMISSION_DENIED. |
| `fields` | A field's source property, where it is not the field's JSON name. |
| `ids` | The property with a resource's id, where more than one could be it. |
| `query` | A request field's parameter, where it is not the field's JSON name. |
| `paging` | The parameters for the page's size and number; the next page comes from the Link header. |

A name in the file that matches nothing in the protos is an error.

## Inside the plugin

One neutral model, then one renderer per language. The model
(`src/model.rs`) names nothing of Go or of oapi-codegen:

- `Op`: a method, its operation, and how its path arguments, parameters,
  body and reply pair with request and reply fields.
- `Converter`: a message, the schema it pairs with, and each field paired
  with a property.
- `Pair`: a shape (one, list, map), whether the source always has it, and
  a kind (scalar, enum, message, timestamp, id).

The Go renderer adds names (`src/gonames.rs`: protoc-gen-go's and
oapi-codegen's rules) and expressions (`src/goexpr.rs`). Templates under
`templates/go` lay the code out, one file per job, and decide nothing.

## Generated files

<p align="center"><img src="assets/files.svg" alt="protoc-gen-go and protoc-gen-go-grpc write the .pb.go files, oapi-codegen writes the SDK beside gen, and protoc-gen-bridge writes the bridge package, bridgex and bridge.report.md." width="900"></p>

The layout follows protoc-gen-service, which puts its code in a package
beside the protos' own (`petpbsvc`). The bridge's is `petpbbridge`:

```text
gen/
  bridgex/bridge.helpers.go          shared by every bridge of the run: calls
  bridgex/bridge.values.go           and values; bridge.dates.go with a date
  bridge.report.md                   what was generated, what was not, why
  pet/v1/
    pet.pb.go ...                    protoc-gen-go, protoc-gen-go-grpc
    petpbbridge/
      pet_service.bridge.go          PetServiceBridge, its constructor, Handlers
      pet_service.bridge.methods.go  one adapter for each method
      pet.bridge.convert.go          PetFromSDK and PetToSDK
      enums.bridge.enums.go          PetStateFromSDK and PetStateToSDK
```

protoc-gen-service names its directory after the proto package, so its
`petpbsvc` is at `gen/petstore/pet/v1/petpbsvc`.

`bridgex` holds the status mapping and the value checks, once, under what
the Go packages of the run have in common. It is generated, not a runtime to
depend on; when runtime-go gains the same package, the plugin can import
that instead.

No file passes 200 lines. A job that would is split into numbered files
(`pet_service.bridge.methods1.go`), and the plugin fails if one piece alone
is too long. `scripts/check-lines.sh` checks the repository the same way.

## The hook into protoc-gen-service

`XxxBridge` implements the gRPC server interface, so it can be registered
as it is. With `service=<go module of protoc-gen-service's output>` it also
gets `Handlers()`, which returns protoc-gen-service's `XxxHandlers` filled
with the bridge's methods:

```go
bridge := petpbbridge.NewPetServiceBridge(client)
server, err := petpbsvc.NewPetServiceServer(bridge.Handlers(), petpbsvc.NopPetServiceHooks{})
```

In Rust, with `rust_service=<module of protoc-gen-service's output>`, each
bridge gets `handlers()`, which returns its `XxxHandlers` with one closure
for each method. Each closure calls the same function as tonic's trait, so a
method that is not generated or not switched on answers as it does there:

```rust
let handlers = PetServiceBridge::new(client).handlers();
let server = service::petstore::pet::v1::PetServiceServer::new(options, handlers)?;
```

The closures are written in `pet_service.bridge.handlers.rs`, in parts of
ten methods for a large service; each part hands the handlers to the next.
`examples/petstore/rust-service` runs the shared cases through
protoc-gen-service's servers this way. It is a crate of its own, beside
`examples/petstore/rust`, because the service layer needs runtime-rs, a
private repository: `just check` runs it, and CI leaves it out.

The service layer then runs its checks, hooks, error translation and
registration (gRPC, REST, MCP) around each call to the source API, and its
cache and application shell apply unchanged. The bridge stays the innermost
step and knows nothing of them.

## Rules the generated code keeps

- Read-only by default. A method that changes data and is not under
  `writes` makes no call and answers PERMISSION_DENIED.
- Nothing is dropped silently. A method the bridge cannot call is not
  generated, answers UNIMPLEMENTED, and is in the report with the reason. So
  is every field, property or parameter that is not carried over.
- No secret in generated code or in `bridge.yaml`. The caller builds the
  SDK client, with its address, credentials and HTTP settings, and passes it
  in. That is outbound auth. Inbound auth is the server's and is not here.
- An error never repeats the source's body.
- No retries. The adapter makes one call. Retrying belongs to a layer that
  knows which calls are idempotent.

## HTTP status to gRPC code

| Source answers | Caller gets |
| --- | --- |
| 400, 422 | INVALID_ARGUMENT |
| 401 | INTERNAL (the bridge's credential was refused, not the caller's) |
| 403 | PERMISSION_DENIED |
| 404 | NOT_FOUND |
| 409 | ALREADY_EXISTS for POST, else ABORTED |
| 429 | RESOURCE_EXHAUSTED |
| 501 | UNIMPLEMENTED |
| 502, 503 | UNAVAILABLE |
| 504, or no answer in time | DEADLINE_EXCEEDED |
| other 5xx | INTERNAL |
| no connection | UNAVAILABLE |

## Values

| Source | Proto | Note (for a format: the type in the Go SDK, in the Rust SDK) |
| --- | --- | --- |
| absent or null | unset | both read as unset |
| string enum | enum | an unknown value reads as UNSPECIFIED |
| integer id | `name` such as `pets/10` | a name of the wrong form is INVALID_ARGUMENT, before any call |
| date-time | Timestamp | |
| int64 | int64 | every digit kept |
| integer wider than the field | int32, int64 | one that does not fit is INTERNAL, not cut |
| integer narrower than the field | int64 | a request's number that does not fit is INVALID_ARGUMENT, before any call |
| string, format uuid | string | `openapi_types.UUID`, `uuid::Uuid`; written in the form of 36 characters, the only one taken from a request |
| string, format email | string | `openapi_types.Email`, `String`; the plain form, name@host, both ways; letters need not be ASCII |
| string, format byte | bytes | `[]byte`, `String`; base64 with padding |
| string, format date | `google.type.Date` | `openapi_types.Date`, `chrono::NaiveDate`; the years 1 to 9999 |
| optional scalar | scalar without presence | a zero value is not sent |

A value of the source's answer that its field cannot hold, or that is not
what its format says, answers INTERNAL with the message of an answer that
could not be read: it names the operation and not the value. The same value
in a request answers INVALID_ARGUMENT before any call.

## Later layers

Cache, database, events, MCP and Code Mode wrap the server through
protoc-gen-service. They are the existing plugins' work and add nothing to
the core here.

## Open questions

See `PROGRESS.md`.
