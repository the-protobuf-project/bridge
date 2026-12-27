# The GitHub example

The whole of GitHub's REST API through the bridge, in Go and in Rust: 1,307
operations, 46 proto packages, 564 services (one for each resource). It is here to find what a large
document from someone else breaks, which Petstore cannot show.

Nothing here calls GitHub's API. `generate.sh` fetches the OpenAPI document
once, from `github/rest-api-description` at a fixed commit, and checks its
sha256. The tests run against a local mock.

<p align="center"><img src="../../docs/assets/github.svg" alt="One pinned OpenAPI document makes the protos with adopt and a Go and a Rust SDK; protoc-gen-bridge writes a bridge for each language; go test and cargo test run the same 53 cases through their bridge against a local mock, never GitHub's API." width="900"></p>

## Run it

```sh
just github
```

It needs `adopt` on `PATH`, beside what Petstore needs. It generates,
checks the format and the lints of each language, runs the cases, and fails
if a generated bridge file passes 200 lines. Last, `go/casegen` writes cases
for every read method both languages generate, Go runs them and records each
request and reply, and Rust must send and answer the same. It takes about five minutes;
most of that is compiling the Rust SDK.

What it writes is not kept in git: the document is 14 MB, the Go SDK 19 MB
and the Rust SDK 38 MB. For the same reason CI does not run it.

## What is kept

| Path | Its job |
| --- | --- |
| `generate.sh` | Every step, from the document to the code |
| `bridge.yaml` | The six writes that are switched on, two field names, five ids, and how the API pages |
| `skip-go.txt`, `skip-rs.txt` | The operations an SDK generator cannot read, and why |
| `cases/` | 53 cases: the exact HTTP request and the gRPC reply or code |
| `go/casegen/` | Writes the cases that compare Go with Rust, into `cases-all/` (not kept) |
| `differences.txt` | The known differences between Go and Rust: none now |
| `go/`, `rust/` | The module and the crate that hold the generated code, and each language's test |

## Numbers

| | Go | Rust |
| --- | --- | --- |
| Methods | 1,307 | 1,307 |
| Generated | 1,148 | 1,128 |
| Reported, answer UNIMPLEMENTED | 159 | 179 |
| Operations the SDK generator cannot read | 3 | 42 |
| Bridge files, none over 200 lines | 2,281 | 2,364 |
| Cases that pass | 53 of 53 | 53 of 53 |
| Generated cases, Go and Rust the same | 2,239 | 2,239 |
| Read methods those cover | 596 | 596 |

`bridge.report.md`, written beside the code, has the reason for every method
that is not generated. The main ones, counted in the Go report:

- 65: the reply sends a resource whole where the field holds its name, and
  the name has more than one variable (`a/{a}/b/{b}`) or no property can
  hold the id.
- 46: the reply and the field for it do not pair (a union, a map, a
  `google.protobuf.Value`).
- 38: a body, or a property the body always has, that no field fills.
- 29: a reply that is not a plain object.
- 15: no 2xx reply.
- 14: the reply is the whole message and no field pairs with it.
- 12: a parameter and its field do not pair.

The other 8 are two bodies that are not JSON, three operations the document
does not have, and three objects written in place that no field pairs with.

Three more shapes of reply are generated, each with a case in
`cases/replies.json`: one property of the reply named as its body (read as
the whole message), an object or a list of objects written in place (the
method reads its fields itself), and a resource sent whole where the field
holds its name (the name is made from its id, and the report says only the
id is read).

A body that the protos spread over the request's fields (the rule's body is
`*`) and a reply that is the whole reply message are generated: the cases
"create a comment" and "the root" show one of each. So is a page of a list
beside its count (`total_count` beside `runners`): the one list of the reply
message takes the one list of the schema, and the report names the count as
a property that is not read. The case "a page of a list" shows it.

Five more shapes are generated (`cases/replies.json`): a page that takes the
one list of the schema that pairs; names of resources sent whole inside a
whole reply, where a null in the list reads as an empty name; a body written
in place, filled from one field's message; a path value that is an integer or
a string, sent as the string; and a date parameter from `google.type.Date`,
where a date not in the calendar is INVALID_ARGUMENT before any call.

## Go against Rust, on every read method

`just github` ends with a differential test. `go/casegen` writes up to four cases for each of the 596 read methods both languages
generate (2,239 cases): every field and property set, only the required
ones, nulls wherever the schema allows, and an answer that is not JSON. Go
runs them and records the request and the reply; Rust must match. A
difference not listed in `differences.txt` fails the run.
It found three, all in Go, all fixed, and the list is empty:

- An answer that could not be read was UNAVAILABLE; it is INTERNAL, as in
  Rust. Petstore has a case for it, so CI checks it.
- A null answer where the schema allows one made an empty message; the
  field is left unset.
- A resource's id that is only read is a pointer in the Go SDK, and its
  address went into the name; the id does now.

Two read methods are left out: their answer is not JSON. A number too large
for an int32 field was cut by both; it is INTERNAL now, and three cases check
an email address, a date and such a number.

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

## Which kiln and adopt

The example runs on kiln 0.3.0. kiln 0.4 refuses a route at `/`, and GitHub
has one (`GET /`); see kiln issue 128. The plugin is the same either way.

The example needs adopt at b132913 or later: a service for each resource,
and no proto packages that import each other. Each bridge package has one
`Register` function (Rust: `register_<package>`), so the tests add all 564
services in 45 lines. A list of resources is now a list of messages; one
that may hold nulls reads a null as an empty message, and a case checks it.
