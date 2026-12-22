# bridge

`protoc-gen-bridge` generates the code that lets a gRPC service answer by
calling another REST API through its SDK: a converter for each message and an
adapter for each method. It is a kiln plugin, written in Rust on `kiln-abi`.

```mermaid
flowchart LR
    caller["gRPC caller"] --> server["generated bridge"]
    server -->|"typed SDK call"| api["the source REST API"]
```

You bring three things, each made by an existing tool from one OpenAPI
document: protos that keep the source routes (onramp), the messages and gRPC
service (protoc-gen-go, protoc-gen-go-grpc), and an SDK of the source API
(oapi-codegen). The plugin writes the code between them. See
[docs/DESIGN.md](docs/DESIGN.md).

## Use

```sh
kiln proto \
  --emit=go=gen --emit=go-grpc=gen --emit=bridge=gen \
  -C bridge.lang=go \
  -C bridge.spec=openapi.json \
  -C bridge.sdk=example.com/petstore/sdk \
  -C bridge.config=bridge.yaml
```

```go
client, err := sdk.NewClientWithResponses(baseURL) // address, credentials, HTTP settings
bridge := petpbbridge.NewPetServiceBridge(client)

petpb.RegisterPetServiceServer(server, bridge) // as it is, or
svc, err := petpbsvc.NewPetServiceServer(bridge.Handlers(), hooks) // under protoc-gen-service
```

| Parameter | Meaning |
| --- | --- |
| `lang` | `go`. Rust is not written yet. |
| `spec` | The OpenAPI document of the source API. |
| `sdk` | The Go import path of its SDK. |
| `service` | The Go module of protoc-gen-service's output; adds `Handlers()`. Optional. |
| `config` | `bridge.yaml`; optional. |
| `paths`, `module` | As protoc-gen-go. |

Reads are on by default. A method that changes data answers
PERMISSION_DENIED until `bridge.yaml` lists it under `writes`. A method the
plugin cannot call answers UNIMPLEMENTED. `bridge.report.md`, written beside
the code, lists both and every field that is not carried over.

## Repository layout

| Path | Its job |
| --- | --- |
| `protoc-gen-bridge/` | The plugin |
| `protoc-gen-bridge/templates/` | The layout of the generated files, one template per job |
| `protoc-gen-bridge/testdata/` | Test cases and their golden output (`kiln plugin test`) |
| `examples/petstore/` | Petstore end to end, with a test against a local mock |
| `docs/` | The design and the progress |
| `scripts/check-lines.sh` | Fails when a file passes 200 lines |

## Development

```sh
just check   # everything below
(cd protoc-gen-bridge && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && kiln plugin test)
(cd examples/petstore && ./generate.sh && cd go && go vet ./... && go test ./...)
./scripts/check-lines.sh
```

## License

Apache-2.0.
