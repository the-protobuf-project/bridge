// How it works: one OpenAPI document gives protos (onramp), an SDK
// (oapi-codegen) and messages and a gRPC interface (protoc-gen-go). The
// plugin reads the protos and the document, and writes the code between them.

import { box, boxWidth, INK, line, MESSAGING, SOURCE, svg } from "./kit/diagram.ts";

type Cell = [name: string, note: string];
const spec: Cell = ["OpenAPI document", "the one input"];
const onramp: Cell = ["onramp", "writes protos"];
const sdkgen: Cell = ["oapi-codegen", "writes the SDK"];
const protos: Cell = ["protos", "with source routes"];
const sdk: Cell = ["SDK", "typed client"];
const pbgen: Cell = ["protoc-gen-go, go-grpc", "messages, service"];
const plugin: Cell = ["protoc-gen-bridge", "reads protos and document"];
const iface: Cell = ["gRPC service interface", "and messages"];
const glue: Cell = ["converters, adapters", "between service and SDK"];

const gap = 36;
const colW = [[spec], [onramp, sdkgen], [protos, sdk], [pbgen, plugin], [iface, glue]].map((c) =>
  Math.max(...c.map((cell) => boxWidth(...cell))),
);
const x: number[] = [];
colW.reduce((acc, w, i) => ((x[i] = acc), acc + w + gap), 20);
const rows = [48, 128, 208]; // centre lines: top, middle, bottom
const width = x[4] + colW[4] + 20;
const at = (c: number, r: number, cell: Cell, hue: typeof INK) => box(x[c], rows[r] - 28, colW[c], hue, ...cell);
const right = (c: number) => x[c] + colW[c];

export default svg(
  width,
  256,
  "From one OpenAPI document, onramp writes protos and oapi-codegen writes an SDK; protoc-gen-go writes messages and the gRPC interface; protoc-gen-bridge reads the protos and the document and writes the converters and adapters between them.",
  at(0, 1, spec, SOURCE) +
    line(right(0), rows[1], x[1] - 2, rows[0]) +
    line(right(0), rows[1], x[1] - 2, rows[2]) +
    line(right(0), rows[1], x[3] - 2, rows[1]) +
    at(1, 0, onramp, INK) +
    at(1, 2, sdkgen, INK) +
    line(right(1), rows[0], x[2] - 2, rows[0]) +
    line(right(1), rows[2], x[2] - 2, rows[2]) +
    at(2, 0, protos, SOURCE) +
    at(2, 2, sdk, INK) +
    line(right(2), rows[0], x[3] - 2, rows[0]) +
    line(right(2), rows[0], x[3] - 2, rows[1]) +
    at(3, 0, pbgen, INK) +
    at(3, 1, plugin, INK) +
    line(right(3), rows[0], x[4] - 2, rows[0]) +
    line(right(3), rows[1], x[4] - 2, rows[2]) +
    line(right(2), rows[2], x[4] - 2, rows[2]) +
    at(4, 0, iface, MESSAGING) +
    at(4, 2, glue, INK) +
    line(x[4] + colW[4] / 2, rows[2] - 30, x[4] + colW[4] / 2, rows[0] + 30),
);
