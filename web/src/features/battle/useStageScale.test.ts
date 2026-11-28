import { describe, expect, it } from "vitest";
import { fitScale } from "./useStageScale";

describe("fitScale", () => {
  it("shrinks the stage to fit the available box", () => {
    // The measurement taken at 375px width, where the board had collapsed.
    expect(fitScale(687, 865)).toBeCloseTo(0.794, 3);
  });

  it("never enlarges past natural size", () => {
    expect(fitScale(900, 865)).toBe(1);
  });

  it("refuses to derive a scale from a box that has not been laid out", () => {
    // Both of these used to yield 0 — a stage scaled out of existence, with nothing to
    // re-derive it once the freeze swallowed the observer fire that would have.
    expect(fitScale(0, 865)).toBeNull();
    expect(fitScale(687, 0)).toBeNull();
  });
});
