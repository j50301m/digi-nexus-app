import { describe, expect, it } from "vitest";
import type { RestrictionList } from "../types";
import { checkRestrictions, countCopies, restrictionStatus, violationNumbers } from "./restriction";

// The frontend mirror of `restriction::check_counts` — these cases are ported 1:1 from the
// backend crate's unit tests so the two implementations can't silently diverge (the list
// itself always comes from the server; only the CHECK logic is mirrored).
const LIST: RestrictionList = {
  source: "test",
  region: "jp",
  effective: "2026-04-04",
  fetched: "2026-07-28",
  banned: ["BT5-109"],
  limited: { "ST2-13": 1 },
  banned_pairs: [
    { a: ["EX2-007"], b: ["EX7-064"] },
    { a: ["BT20-037"], b: ["BT17-035", "EX8-037"] },
  ],
};

const counts = (...entries: [string, number][]) =>
  countCopies(entries.map(([number, count]) => ({ number, count })));

describe("checkRestrictions (backend mirror)", () => {
  it("clean deck passes", () => {
    expect(checkRestrictions(counts(["ST1-01", 2], ["ST1-02", 1]), LIST)).toEqual([]);
  });

  it("banned card flagged", () => {
    expect(checkRestrictions(counts(["BT5-109", 1]), LIST)).toEqual([
      { kind: "banned", number: "BT5-109", count: 1 },
    ]);
  });

  it("limited card: at limit legal, over limit flagged", () => {
    expect(checkRestrictions(counts(["ST2-13", 1]), LIST)).toEqual([]);
    expect(checkRestrictions(counts(["ST2-13", 2]), LIST)).toEqual([
      { kind: "over_limit", number: "ST2-13", limit: 1, count: 2 },
    ]);
  });

  it("banned pair needs both sides; reports only present members", () => {
    expect(checkRestrictions(counts(["EX2-007", 1]), LIST)).toEqual([]);
    expect(checkRestrictions(counts(["EX7-064", 1]), LIST)).toEqual([]);
    expect(checkRestrictions(counts(["EX2-007", 1], ["EX7-064", 1]), LIST)).toEqual([
      { kind: "banned_pair", a: ["EX2-007"], b: ["EX7-064"] },
    ]);
    expect(checkRestrictions(counts(["BT20-037", 1], ["EX8-037", 1]), LIST)).toEqual([
      { kind: "banned_pair", a: ["BT20-037"], b: ["EX8-037"] },
    ]);
  });

  it("countCopies merges parallel prints of the same number", () => {
    // Parallel arts arrive as separate {number, count} entries sharing one card number.
    expect(checkRestrictions(counts(["ST2-13", 1], ["ST2-13", 1]), LIST)).toEqual([
      { kind: "over_limit", number: "ST2-13", limit: 1, count: 2 },
    ]);
  });

  it("restrictionStatus classifies badges", () => {
    expect(restrictionStatus("BT5-109", LIST)).toBe("banned");
    expect(restrictionStatus("ST2-13", LIST)).toBe(1);
    expect(restrictionStatus("ST1-01", LIST)).toBeNull();
  });

  it("violationNumbers dedupes across kinds", () => {
    const v = checkRestrictions(counts(["BT5-109", 2], ["EX2-007", 1], ["EX7-064", 1]), LIST);
    expect(violationNumbers(v).sort()).toEqual(["BT5-109", "EX2-007", "EX7-064"]);
  });
});
