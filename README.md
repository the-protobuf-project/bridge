<p align="center">
  <img src="docs/assets/logo.svg" alt="bridge" width="140">
</p>

<h1 align="center">bridge</h1>

<p align="center">
  Offer a REST API as gRPC.<br>
  <code>protoc-gen-bridge</code> writes the converters and adapters between a gRPC service and the SDK of the API it answers from.
</p>

> **Status: v0.2.0 is the latest release.** Go and Rust output work and are tested on
> Petstore with the same cases. Each release carries the plugin for Linux and macOS.
> There are no packages and no Buf Schema Registry module yet. See [Status](#status).

bridge is part of [The Protobuf Project](https://github.com/the-protobuf-project).
It is a [kiln](https://github.com/the-protobuf-project/kiln) plugin, written
in Rust on `kiln-abi`. A gRPC service built from protos that keep the routes
of a REST API can answer by calling that API through its typed SDK: the plugin
writes a converter for each message and an adapter for each method, and
nothing else.

<p align="center">
  <img src="docs/assets/hero.svg" alt="A gRPC caller calls the generated bridge, which makes a typed SDK call to the source REST API and converts the answer back to messages." width="900">
</p>

## Contents

- [Why](#why)
- [Build and quick start](#build-and-quick-start)
- [How it works](#how-it-works)
- [What the generated code does](#what-the-generated-code-does)
- [Configuration](#configuration)
- [Repository layout](#repository-layout)
- [Status](#status)
- [License](#license)

## Why

| Today | With bridge |
| --- | --- |
| adopt writes protos, protoc-gen-go the messages and service, oapi-codegen an SDK. Nothing joins the two sides. | One plugin writes the join: a converter for each message and an adapter for each method. |
| A call that changes data goes out as soon as it is wired. | Reads are on by default. A method that changes data answers PERMISSION_DENIED until `bridge.yaml` lists it under `writes`. |
| What a converter skips is found in production. | A method the plugin cannot call answers UNIMPLEMENTED, and `bridge.report.md` lists it and every field not carried over. |

## Build and quick start

The plugin is built from a checkout. It needs Rust and
[kiln](https://github.com/the-protobuf-project/kiln) on `PATH` (CI tests with 0.3.0).
The releases are `v0.1.0` and `v0.1.1`; neither has a binary.

```sh
(cd protoc-gen-bridge && cargo build)   # or: bazel build //protoc-gen-bridge
```

Under Bazel the module is `tpp_bridge` and the plugin is
`@tpp_bridge//protoc-gen-bridge`. It is not on the Bazel Central Registry
yet. [docs/USAGE.md](docs/USAGE.md) has the rule
`bridge_gen` and the release binaries.

You bring three things, each made by an existing tool from one OpenAPI
document: protos that keep the source routes (adopt), the messages and gRPC
service (protoc-gen-go, protoc-gen-go-grpc), and an SDK of the source API
(oapi-codegen). Then run the plugin through kiln:

```sh
kiln proto \
  --emit=go=gen --emit=go-grpc=gen --emit=bridge=gen \
  -C bridge.lang=go \
  -C bridge.spec=openapi.json \
  -C bridge.sdk=example.com/petstore/sdk \
  -C bridge.config=bridge.yaml
```

For Rust the tools are protoc-gen-prost, protoc-gen-tonic and progenitor
(`bridge.lang=rust`, `bridge.sdk=petstore_sdk`); run rustfmt after.
`examples/petstore/generate.sh` runs the chain in both languages. Then
register the bridge as a gRPC server (under protoc-gen-service, Go needs
`service` and Rust needs `rust_service`):

```go
client, err := sdk.NewClientWithResponses(baseURL) // address, credentials, HTTP settings
bridge := petpbbridge.NewPetServiceBridge(client)

petpb.RegisterPetServiceServer(server, bridge) // as it is, or
svc, err := petpbsvc.NewPetServiceServer(bridge.Handlers(), petpbsvc.NopPetServiceHooks{}) // under protoc-gen-service
```

```rust
let client = petstore_sdk::Client::new(base_url); // or new_with_client, with your reqwest client
let service = PetServiceServer::new(PetServiceBridge::new(client.clone())); // as it is, or
let handlers = PetServiceBridge::new(client).handlers(); // under protoc-gen-service
```

The caller builds the SDK client, so no secret is in generated code or in `bridge.yaml`.

## How it works

<p align="center">
  <img src="docs/assets/pipeline.svg" alt="From one OpenAPI document, adopt writes protos and oapi-codegen writes an SDK; protoc-gen-go writes messages and the gRPC interface; protoc-gen-bridge reads the protos and the document and writes the converters and adapters between them." width="900">
</p>

Three tools write the two sides from the OpenAPI document. protoc-gen-bridge
reads the protos through kiln-abi and the document, and writes the code
between them. There is no bridge runtime: the generated code comes from
templates and depends only on the SDK, the protobuf library and gRPC. The
design, with what it takes from the protos and from `spec`, is in
[docs/DESIGN.md](docs/DESIGN.md).

## What the generated code does

<p align="center"><img src="docs/assets/adapter.svg" alt="One adapter converts the proto request to the SDK type, makes one SDK call and converts the reply to a proto reply; a method that is not generated answers UNIMPLEMENTED, a write not under writes answers PERMISSION_DENIED and a request that does not convert answers INVALID_ARGUMENT, all before any call." width="900"></p>

Reads are on, writes are off until you say so. In the Petstore example,
`bridge.yaml` switches on methods such as:

```yaml
writes:
  - petstore.pet.v1.PetService.AddPet
  - petstore.store.v1.StoreService.PlaceOrder
```

`bridge.report.md`, written beside the code, shows what was done with every
method and why one is not generated ([sample](docs/USAGE.md)). An HTTP status
from the source becomes a gRPC code by one table, such as 404 NOT_FOUND and
429 RESOURCE_EXHAUSTED ([docs/DESIGN.md](docs/DESIGN.md)). A 401 is INTERNAL,
because the bridge's own credential was refused, not the caller's. An error
never repeats the source's body.

The adapter makes one call and does not retry. An integer id is a name such
as `pets/10`; a name of the wrong form is INVALID_ARGUMENT before any call.
58 cases in `examples/petstore/cases` check the exact HTTP request and the
gRPC reply or code, against a local mock. Go and Rust run the same files and
send the same requests.

## Configuration

The plugin's parameters:

| Parameter | Meaning |
| --- | --- |
| `lang` | `go` or `rust`. Required. |
| `spec` | The OpenAPI document of the source API. Required. |
| `sdk` | Its SDK: the Go import path, or the Rust crate. Required. |
| `service` | Go: the module of protoc-gen-service's output; adds `Handlers()`. Optional. |
| `rust_service` | Rust: the module of protoc-gen-service's output; adds `handlers()`. Optional. |
| `config` | `bridge.yaml`; optional. |
| `rust_proto` | Rust: the module where prost's packages are mounted. Default `crate`. |
| `paths`, `module` | Go: as protoc-gen-go. |

An unknown parameter is an error, and so is a name in `bridge.yaml` that fits
nothing in the protos. The file holds what the protos cannot say:

| Key | Meaning |
| --- | --- |
| `writes` | The methods that may change data |
| `fields` | A field's source property, where it is not the field's JSON name |
| `ids` | The property with a resource's id, where more than one could be it |
| `query` | A request field's parameter, where it is not the field's JSON name |
| `paging` | The parameters for the page's size and number; the next page from the Link header |

## Repository layout

| Path | Its job |
| --- | --- |
| `protoc-gen-bridge/` | The plugin |
| `protoc-gen-bridge/templates/` | The layout of the generated files, one template per job |
| `protoc-gen-bridge/testdata/` | Five golden cases, two in Go and three in Rust (`kiln plugin test`) |
| `MODULE.bazel`, `bazel/`, `e2e/`, `.bcr/` | The Bazel module `tpp_bridge`, its rule `bridge_gen`, a module that uses both, and its registry entry |
| `examples/petstore/` | Petstore in Go and Rust, and `rust-service/` (Rust under protoc-gen-service), with the same cases against a local mock |
| `examples/github/` | The whole of GitHub's REST API, with tests against a local mock |
| `docs/` | The design, the usage and the progress |
| `scripts/package-binary.sh`, `.github/workflows/binaries.yaml` | Pack the plugin for one machine, and attach the packs to a release |
| `scripts/check-lines.sh` | Fails when a file passes 200 lines |

`just check` runs the plugin's format, clippy, unit and golden tests, Petstore
in Go and Rust (and `rust-service`), the line check and Bazel. CI leaves out
`rust-service`, which needs runtime-rs, a private repository. `just github`
runs the GitHub example.

## Status

| Area | State |
| --- | --- |
| Go output, and the hook into protoc-gen-service (`Handlers()`) | Works, tested |
| Rust output (progenitor SDK, prost and tonic types) | Works, tested |
| Rust hook into protoc-gen-service (`handlers()`) | Works, tested in `rust-service`, not in CI |
| Bodies that are not one JSON object; the binary format; uuid, email and byte as parameters | Reported, not converted |
| uuid, email, byte and date properties; a number that does not fit its field | Works, tested: converted both ways, or an error |
| GitHub's REST API, 1,307 methods ([examples/github](examples/github/README.md)) | Compiles in both; 1,148 (Go) and 1,128 (Rust) methods generated, the rest reported |
| oneOf, allOf, nested resource names, OpenAPI 3.1, paging by a cursor | Not supported or not tried |
| Bazel: the plugin, its tests and the rule `bridge_gen` | Works; ready for the BCR, not published |
| Release binaries (linux and macos, x86_64 and aarch64) | Works: attached to v0.2.0, each with a checksum |
| Cache, database, events, MCP and Code Mode | Later layers, through protoc-gen-service |

[docs/PROGRESS.md](docs/PROGRESS.md) has the open questions.

## License

Apache-2.0. See [LICENSE](LICENSE).
