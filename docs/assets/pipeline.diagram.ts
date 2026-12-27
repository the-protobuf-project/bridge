// How it works: one OpenAPI document gives protos (adopt), an SDK
// (oapi-codegen) and, from the protos, messages and a gRPC interface
// (protoc-gen-go). The plugin reads the protos and the document, and writes
// the converters and adapters between them. Three lanes, no arrow crosses.

import { box, boxWidth, INK, line, MESSAGING, SOURCE, svg } from "./kit/diagram.ts";

type Cell = [name: string, note: string];
const spec: Cell = ["OpenAPI document", "the one input"];
const adopt: Cell = ["adopt", "writes protos"];
const sdkgen: Cell = ["oapi-codegen", "writes the SDK"];
const protos: Cell = ["protos", "with source routes"];
const sdk: Cell = ["SDK", "typed client"];
const pbgen: Cell = ["protoc-gen-go, go-grpc", "messages, service"];
const plugin: Cell = ["protoc-gen-bridge", "reads protos and document"];
const iface: Cell = ["gRPC service interface", "and messages"];
const glue: Cell = ["converters, adapters", "between service and SDK"];

const gap = 44;
const cols = [[spec], [adopt, sdkgen], [protos, plugin, sdk], [pbgen], [iface, glue]];
const colW = cols.map((c) => Math.max(...c.map((cell) => boxWidth(...cell))));
const x: number[] = [];
colW.reduce((acc, w, i) => ((x[i] = acc), acc + w + gap), 20);
const rows = [48, 128, 208]; // centre lines: top, middle, bottom
const width = x[4] + colW[4] + 20;
const at = (c: number, r: number, cell: Cell, hue: typeof INK) => box(x[c], rows[r] - 28, colW[c], hue, ...cell);
const right = (c: number) => x[c] + colW[c];
const mid = (c: number) => x[c] + colW[c] / 2;

export default svg(
  width,
  256,
  "From one OpenAPI document, adopt writes protos and oapi-codegen writes an SDK; protoc-gen-go writes messages and the gRPC interface; protoc-gen-bridge reads the protos and the document and writes the converters and adapters between them.",
  at(0, 1, spec, SOURCE) +
    line(right(0), rows[1], x[1] - 2, rows[0]) +
    line(right(0), rows[1], x[1] - 2, rows[2]) +
    at(1, 0, adopt, INK) +
    at(1, 2, sdkgen, INK) +
    line(right(1), rows[0], x[2] - 2, rows[0]) +
    line(right(1), rows[2], x[2] - 2, rows[2]) +
    at(2, 0, protos, SOURCE) +
    at(2, 1, plugin, INK) +
    at(2, 2, sdk, INK) +
    line(mid(2), rows[0] + 28, mid(2), rows[1] - 30) +
    line(right(0), rows[1] - 6, x[2] - 2, rows[1] - 6, "reads") +
    line(right(2), rows[0], x[3] - 2, rows[0]) +
    at(3, 0, pbgen, INK) +
    line(right(3), rows[0], x[4] - 2, rows[0]) +
    at(4, 0, iface, MESSAGING) +
    at(4, 1, glue, INK) +
    line(right(2), rows[1], x[4] - 2, rows[1], "writes") +
    line(right(2), rows[2], x[4] - 2, rows[1] + 14) +
    line(mid(4), rows[1] - 28, mid(4), rows[0] + 30),
);
