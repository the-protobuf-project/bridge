# Usage

What the README leaves out: the parameters, registering the bridge, the
report, the Bazel rule, the checks and the release binaries.

## The parameters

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

An unknown parameter is an error. `bridge.yaml` is in [DESIGN.md](DESIGN.md).

## Register the bridge

Under protoc-gen-service, Go needs `service` and Rust needs `rust_service`.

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

## The report

`bridge.report.md` is written beside the generated code. It has a table for
each service (columns: method, call, reads only, generated, switched on) and
a line for each method that is not generated or does not carry a field over:

```text
| ModifyPetForm | updatePetWithForm: POST /pet/{pet_id} | no | yes | no |
| UploadFile | uploadFile: POST /pet/{pet_id}/uploadImage | no | no | no |
- UploadFile is not generated and returns UNIMPLEMENTED: its body is not JSON.
```

## Every service of a package at once

An API with a service for each resource has hundreds of services, so the
plugin writes one function for each proto package that registers them all:

```go
petpbbridge.Register(server, client) // any grpc.ServiceRegistrar
```

```rust
let mut routes = tonic::service::Routes::builder();
bridge::register_petstore_pet_v1(&mut routes, &client);
```

## The Rust hook into protoc-gen-service

With `rust_service=<module>` (the `rust_service_module` of
protoc-gen-service's output, such as `crate::service`), each Rust bridge has
`handlers()`. It returns protoc-gen-service's `<Service>Handlers`, filled
with the bridge's methods. `service` is for Go and `rust_service` is for Rust:
the plugin refuses the wrong one.

`examples/petstore/rust-service` runs the 30 Petstore cases through it
(`tests/service.rs`). It is a crate of its own because protoc-gen-service
needs runtime-rs, a private repository. `just check` runs it and CI leaves it
out. The design is in [DESIGN.md](DESIGN.md).

## Bazel: bridge_gen

The rule `bridge_gen` in `bazel/bridge.bzl` runs the plugin through kiln.
kiln is not in the Bazel Central Registry, so the caller passes it, such as a
pinned release binary.

```starlark
load("@tpp_bridge//bazel:bridge.bzl", "bridge_gen")

bridge_gen(
    name = "petstore_bridge",
    srcs = glob(["proto/**/*.proto"]),
    proto_root = "proto",
    config = "bridge.yaml",
    kiln = "@kiln//:kiln",
    lang = "rust",
    sdk = "petstore_sdk",
    spec = "openapi.json",
)
```

| Attribute | Meaning | Required |
| --- | --- | --- |
| `srcs` | The protos to generate for | yes |
| `lang`, `sdk`, `spec`, `kiln` | The parameters of the same names; the kiln binary to run | yes |
| `proto_root` | The directory the import paths of `srcs` start at | no |
| `imports`, `import_roots` | Protos that `srcs` import, and where they are found | no |
| `config`, `service`, `rust_proto`, `module`, `paths` | The parameters of the same names | no |
| `params` | Any other parameter, by name | no |
| `plugin` | The plugin; this module's, unless overridden | no |

The output is one directory named after the target, with the same files as
`kiln --emit=bridge=DIR`. Bazel cannot list their names, which come from the
protos, so take the directory whole (a copy, a filegroup, a genrule).
`e2e/` is a module that depends on `tpp_bridge` and runs the rule for Go and
for Rust.

## Checks

`just check` runs the plugin's format, clippy, unit and golden tests, Petstore
in Go and Rust (and `rust-service`), the line check and Bazel. CI leaves out
`rust-service`, which needs runtime-rs, a private repository. `just github`
runs the GitHub example.

## Release binaries

Each release is meant to carry the plugin for four machines, with a checksum
for each:

```text
protoc-gen-bridge-<version>-<os>-<arch>.tar.gz
protoc-gen-bridge-<version>-<os>-<arch>.tar.gz.sha256
```

The version has no leading `v`. Each file holds the plugin and the licence.
`os` is `linux` or `macos`, and `arch` is `x86_64` or `aarch64`. Each machine
builds with `cargo build --release --locked` from the tag, through
`scripts/package-binary.sh`, which you can run for your own machine:

```sh
scripts/package-binary.sh v0.2.0 dist
```

`.github/workflows/binaries.yaml` runs it on the four machines, checks the
checksums, and attaches the files to the release. Both release paths (the
Bazel one and the one for a private repository) make a draft; `finalize`
publishes it once the files are there.

It first ran for `v0.2.0`, which has all four. `v0.1.0` and `v0.1.1` have
no binaries.
