import { describe, expect, it } from "vitest";
import { matchResult } from "./matchResult";

describe("match result compatibility", () => {
  it("treats the explicit result as authoritative, including ongoing and draw", () => {
    expect(matchResult({ result: null, winner: 0 })).toBeNull();
    expect(matchResult({ result: { kind: "draw" }, winner: 1 })).toEqual({ kind: "draw" });
    expect(matchResult({ result: { kind: "win", player: 1 }, winner: 0 })).toEqual({ kind: "win", player: 1 });
  });

  it("reads only valid legacy winning seats and keeps unknown results distinct from draws", () => {
    for (const player of [0, 1]) {
      expect(matchResult({ winner: player })).toEqual({ kind: "win", player });
    }
    for (const winner of [null, -1, 2]) expect(matchResult({ winner })).toBeNull();
  });
});
