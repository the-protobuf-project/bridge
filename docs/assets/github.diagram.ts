// The GitHub example: one pinned OpenAPI document makes the protos and two
// SDKs; the bridge is generated in Go and in Rust; both languages run the
// same 53 cases against a local mock, never GitHub's API.

import { box, boxWidth, INK, line, MESSAGING, SOURCE, svg } from "./kit/diagram.ts";

type Cell = [name: string, note: string];
const spec: Cell = ["openapi.json", "pinned by sha256"];
const adopt: Cell = ["adopt", "protos"];
const oapi: Cell = ["oapi-codegen", "Go SDK"];
const prog: Cell = ["progenitor", "Rust SDK"];
const goGen: Cell = ["go/gen", "generated bridge"];
const rsGen: Cell = ["rust/gen", "generated bridge"];
const goTest: Cell = ["go test", "runs the cases"];
const rsTest: Cell = ["cargo test", "runs the cases"];
const cases: Cell = ["cases/", "53 cases, shared"];
const mock: Cell = ["local mock", "stands in for GitHub"];

const gap = 48;
const cols = [[spec], [adopt, oapi, prog], [goGen, rsGen], [mock], [goTest, rsTest, cases]];
const colW = cols.map((c) => Math.max(...c.map((cell) => boxWidth(...cell))));
const x: number[] = [];
colW.reduce((acc, w, i) => ((x[i] = acc), acc + w + gap), 20);
const rows = [48, 128, 208];
const right = (c: number) => x[c] + colW[c];
const at = (c: number, r: number, cell: Cell, hue: typeof INK) => box(x[c], rows[r] - 28, colW[c], hue, ...cell);

export default svg(
  right(4) + 20,
  256,
  "One pinned OpenAPI document makes the protos and two SDKs; the bridge is generated in Go and in Rust; both languages run the same cases against a local mock server.",
  at(0, 1, spec, SOURCE) +
    [0, 1, 2].map((r) => line(right(0), rows[1], x[1] - 2, rows[r])).join("") +
    at(1, 0, oapi, INK) +
    at(1, 1, adopt, INK) +
    at(1, 2, prog, INK) +
    line(right(1), rows[0], x[2] - 2, rows[0] - 10) +
    line(right(1), rows[1], x[2] - 2, rows[0] + 10) +
    line(right(1), rows[1], x[2] - 2, rows[2] - 10) +
    line(right(1), rows[2], x[2] - 2, rows[2] + 10) +
    at(2, 0, goGen, MESSAGING) +
    at(2, 2, rsGen, MESSAGING) +
    at(3, 1, mock, INK) +
    line(right(2), rows[0] + 10, x[3] - 2, rows[1] - 10, "HTTP") +
    line(right(2), rows[2] - 10, x[3] - 2, rows[1] + 10, "HTTP") +
    at(4, 0, goTest, INK) +
    at(4, 1, cases, INK) +
    at(4, 2, rsTest, INK) +
    line(x[4] - 2, rows[0] - 10, right(2), rows[0] - 10, "gRPC") +
    line(x[4] - 2, rows[2] + 10, right(2), rows[2] + 10, "gRPC") +
    line(mid(4), rows[1] - 28, mid(4), rows[0] + 30) +
    line(mid(4), rows[1] + 28, mid(4), rows[2] - 30),
);
function mid(c: number) {
  return x[c] + colW[c] / 2;
}
