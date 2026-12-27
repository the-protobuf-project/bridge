// Who writes which generated files (Go, petstore): protoc-gen-go and
// protoc-gen-go-grpc write the .pb.go files, oapi-codegen writes the SDK, and
// protoc-gen-bridge writes the bridge package, bridgex and the report.

import { box, boxWidth, INK, line, MESSAGING, svg, type Hue } from "./kit/diagram.ts";

type Out = [name: string, note: string, hue: Hue, y: number];
const writers: Array<[name: string, note: string, y: number]> = [
  ["protoc-gen-go, go-grpc", "from the protos", 20],
  ["oapi-codegen", "from the OpenAPI document", 92],
  ["protoc-gen-bridge", "from the protos and the document", 220],
];
const outs: Out[] = [
  ["pet/v1/*.pb.go", "messages and the gRPC service", MESSAGING, 20],
  ["sdk/", "typed client, beside gen/", INK, 92],
  ["pet/v1/petpbbridge/", "bridge, adapters, converters, enums", MESSAGING, 164],
  ["bridgex/", "calls and values shared by the run", INK, 236],
  ["bridge.report.md", "what was generated, what was not", INK, 308],
];
const ww = Math.max(...writers.map(([n, t]) => boxWidth(n, t)));
const ow = Math.max(...outs.map(([n, t]) => boxWidth(n, t)));
const ox = 20 + ww + 200;
const wy = (y: number) => y + 28;

export default svg(
  ox + ow + 20,
  384,
  "protoc-gen-go and go-grpc write the .pb.go files, oapi-codegen writes the SDK, and protoc-gen-bridge writes the bridge package, bridgex and the report.",
  writers.map(([n, t, y]) => box(20, y, ww, INK, n, t)).join("") +
    outs.map(([n, t, h, y]) => box(ox, y, ow, h, n, t)).join("") +
    line(20 + ww, wy(20), ox - 2, wy(20)) +
    line(20 + ww, wy(92), ox - 2, wy(92)) +
    [164, 236, 308].map((y) => line(20 + ww, wy(220), ox - 2, wy(y))).join(""),
);
