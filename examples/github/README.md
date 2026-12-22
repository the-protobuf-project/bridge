# The GitHub example

The whole of GitHub's REST API through the bridge, in Go and in Rust: 1,307
operations, 46 proto packages, 45 services. It is here to find what a large
document from someone else breaks, which Petstore cannot show.

Nothing here calls GitHub's API. `generate.sh` fetches the OpenAPI document
once, from `github/rest-api-description` at a fixed commit, and checks its
sha256. The tests run against a local mock.

## Run it

```sh
just github
```

It needs `onramp` on `PATH`, beside what Petstore needs. It generates,
checks the format and the lints of each language, runs the cases, and fails
if a generated bridge file passes 200 lines. It takes about five minutes;
most of that is compiling the Rust SDK.

What it writes is not kept in git: the document is 14 MB, the Go SDK 19 MB
and the Rust SDK 38 MB. For the same reason CI does not run it.

## What is kept

| Path | Its job |
| --- | --- |
| `generate.sh` | Every step, from the document to the code |
| `bridge.yaml` | The three writes that are switched on |
| `skip-go.txt`, `skip-rs.txt` | The operations an SDK generator cannot read, and why |
| `cases/` | 19 cases: the exact HTTP request and the gRPC reply or code |
| `go/`, `rust/` | The module and the crate that hold the generated code, and each language's test |

## Numbers

| | Go | Rust |
| --- | --- | --- |
| Methods | 1,307 | 1,307 |
| Generated | 522 | 518 |
| Reported, answer UNIMPLEMENTED | 785 | 789 |
| Operations the SDK generator cannot read | 3 | 42 |
| Bridge files, none over 200 lines | 538 | 1,019 |
| Cases that pass | 19 of 19 | 19 of 19 |

`bridge.report.md`, written beside the code, has the reason for every method
that is not generated. The main ones:

- 327: the operation has a body that the protos spread over the request's
  fields (the rule's body is `*`), not one message.
- 220: the reply is the whole output message, with no field named for it.
- About 100: the reply and the field for it do not pair (a union, a list of
  values that may be null, an object written in place).
- About 20: a date-time query parameter.
- 15: no 2xx reply.

## What the SDK generators need

oapi-codegen stops when a schema and a parameter share a name, so
`scripts/oapi-codegen.jq` renames the parameters, replies and headers of the
components. progenitor reads less: `scripts/progenitor.jq` lists what it
changes. Neither changes a request the SDK sends. `scripts/drop-ops.jq`
takes out the operations of the skip files; the bridge reads the same
document, so it reports each as having no call.

## Known wrong

A schema with a property `name` that is not an id (a license's "MIT
License") becomes the resource name in onramp's protos, so the bridge writes
`licenses/MIT License`. The case "a license" records this as it is today.
