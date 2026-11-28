import { describe, expect, it } from "vitest";
import type { AnchorRect } from "./battleAnchors";
import { resolveMoveAnchor } from "./MoveLayer";

describe("MoveLayer anchor resolution", () => {
  it("uses the registry's last rect after a gated cue outlives its step snapshot", () => {
    const last: AnchorRect = { x: 10, y: 20, w: 30, h: 40 };
    expect(resolveMoveAnchor(null, null, last)).toBe(last);
  });
});
