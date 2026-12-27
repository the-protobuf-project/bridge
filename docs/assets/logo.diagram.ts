// The mark: a yellow pill (the schema) on the left, an arch of ink pills
// rising over to a blue pill (gRPC, the messaging pillar) on the right.
// The colour pills are kiln's 70 long and sit where kiln's horizontal pills
// sit (x 17 and 169); the ink pills are kiln's 56. Pills are 30 thick, 13
// apart, at 0, -45 and 45 degrees, and centred on the canvas by eye.

import { bar, INK, logo, MESSAGING, SOURCE } from "./kit/diagram.ts";

export default logo(
  "bridge",
  bar(17, 155, 70, 30, SOURCE) +
    bar(53, 103, 56, 30, INK, -45, 81, 118) +
    bar(100, 59, 56, 30, INK) +
    bar(147, 103, 56, 30, INK, 45, 175, 118) +
    bar(169, 155, 70, 30, MESSAGING),
);
