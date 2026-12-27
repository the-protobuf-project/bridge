// One generated adapter, for one call: the request is converted, the SDK is
// called once, the reply is converted. A method that is not generated answers
// UNIMPLEMENTED, and a write not under writes answers PERMISSION_DENIED; a
// request that cannot be converted is INVALID_ARGUMENT. None of the three calls.

import { box, boxWidth, INK, line, MESSAGING, svg } from "./kit/diagram.ts";

type Cell = [name: string, note: string];
const request: Cell = ["proto request", "gRPC message"];
const toSdk: Cell = ["PetToSDK", "request to SDK type"];
const call: Cell = ["SDK call", "one call, no retry"];
const fromSdk: Cell = ["PetFromSDK", "SDK reply to message"];
const reply: Cell = ["proto reply", "gRPC message"];
const stops: Cell[] = [
  ["UNIMPLEMENTED", "method not generated"],
  ["PERMISSION_DENIED", "write, not under writes"],
  ["INVALID_ARGUMENT", "bad name or number"],
];

const gap = 44;
const cells = [request, toSdk, call, fromSdk, reply];
const w = cells.map((c) => boxWidth(...c));
const x: number[] = [];
w.reduce((acc, v, i) => ((x[i] = acc), acc + v + gap), 20);
const top = 40;
const low = 170;
const sw = Math.max(...stops.map((c) => boxWidth(...c)));
const sx = [x[0], x[1] + 20, x[2] + 40];
const hues = [MESSAGING, INK, INK, INK, MESSAGING];

export default svg(
  x[4] + w[4] + 20,
  250,
  "One adapter converts the request, calls the SDK once and converts the reply; a method not generated, a write not switched on and a request that does not convert answer with a code before any call.",
  cells.map((c, i) => box(x[i], top, w[i], hues[i], ...c)).join("") +
    [0, 1, 2, 3].map((i) => line(x[i] + w[i], top + 28, x[i + 1] - 2, top + 28)).join("") +
    stops.map((c, i) => box(sx[i], low, sw, INK, ...c)).join("") +
    line(x[0] + 40, top + 56, sx[0] + 40, low - 2, "", { dash: true }) +
    line(x[0] + w[0] - 40, top + 56, sx[1] + 40, low - 2, "", { dash: true }) +
    line(x[1] + w[1] - 40, top + 56, sx[2] + 40, low - 2, "", { dash: true }),
);
