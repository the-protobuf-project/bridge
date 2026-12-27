// The hero: a gRPC caller calls the generated bridge, which makes a typed SDK
// call to the source REST API and converts the answer back to messages.

import { box, boxWidth, INK, line, MESSAGING, svg } from "./kit/diagram.ts";

const caller: [string, string] = ["gRPC caller", "any gRPC client"];
const bridge: [string, string] = ["generated bridge", "converters and adapters"];
const api: [string, string] = ["source REST API", "the API you offer as gRPC"];

const gap = 220;
const w1 = boxWidth(...caller);
const w2 = boxWidth(...bridge);
const w3 = boxWidth(...api);
const x1 = 20;
const x2 = x1 + w1 + gap;
const x3 = x2 + w2 + gap;
const mid = 60;

export default svg(
  x3 + w3 + 20,
  120,
  "A gRPC caller calls the generated bridge, which makes a typed SDK call to the source REST API and converts the answer back to messages.",
  box(x1, mid - 28, w1, INK, ...caller) +
    line(x1 + w1, mid - 12, x2 - 2, mid - 12, "gRPC call") +
    box(x2, mid - 28, w2, MESSAGING, ...bridge) +
    line(x2 + w2, mid - 12, x3 - 2, mid - 12, "typed SDK call") +
    box(x3, mid - 28, w3, INK, ...api) +
    line(x3 - 2, mid + 14, x2 + w2, mid + 14, "SDK reply", { dash: true }) +
    line(x2 - 2, mid + 14, x1 + w1, mid + 14, "reply message", { dash: true }),
);
