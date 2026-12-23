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
| `bridge.yaml` | The five writes that are switched on, two names, and how the API pages |
| `skip-go.txt`, `skip-rs.txt` | The operations an SDK generator cannot read, and why |
| `cases/` | 28 cases: the exact HTTP request and the gRPC reply or code |
| `go/`, `rust/` | The module and the crate that hold the generated code, and each language's test |

## Numbers

| | Go | Rust |
| --- | --- | --- |
| Methods | 1,307 | 1,307 |
| Generated | 936 | 925 |
| Reported, answer UNIMPLEMENTED | 371 | 382 |
| Operations the SDK generator cannot read | 3 | 42 |
| Bridge files, none over 200 lines | 597 | 1,088 |
| Cases that pass | 28 of 28 | 28 of 28 |

`bridge.report.md`, written beside the code, has the reason for every method
that is not generated. The main ones:

- 165: the reply and the field for it do not pair (a union, a list of
  values that may be null, a list of objects written in place).
- 57: the reply is the whole message and no field pairs with it, mostly a
  list beside a count whose items do not pair.
- 51: a parameter and its field do not pair (mostly a date-time).
- 49: a body, or a property the body always has, that no field fills.
- 29: a reply that is a union or may be null as a whole.
- 15: no 2xx reply.

A body that the protos spread over the request's fields (the rule's body is
`*`) and a reply that is the whole reply message are generated: the cases
"create a comment" and "the root" show one of each. So is a page of a list
beside its count (`total_count` beside `runners`): the one list of the reply
message takes the one list of the schema, and the report names the count as
a property that is not read. The case "a page of a list" shows it.

## What the SDK generators need

oapi-codegen stops when a schema and a parameter share a name, so
`scripts/oapi-codegen.jq` renames the parameters, replies and headers of the
components. progenitor reads less: `scripts/progenitor.jq` lists what it
changes. Neither changes a request the SDK sends. `scripts/drop-ops.jq`
takes out the operations of the skip files; the bridge reads the same
document, so it reports each as having no call.

## Names

A property `name` that is not an id (a license's "MIT License") is
`display_name` in the protos, and nothing there says where it came from or
which property is the id. The bridge does not guess: `bridge.yaml` says so
for the license, and the case "a license" checks `licenses/mit`. Every other
such message leaves both fields empty, and the report lists it.
