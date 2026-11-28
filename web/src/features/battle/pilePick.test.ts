import { describe, expect, it } from "vitest";
import { pileSlots } from "./pilePick";
import type { CardMap } from "./format";

// A Digimon top, so the host's under-cards read as digivolution cards (§4-3-2). Only
// `card_type` is read here, so the rest of the display record stays out of the way.
const cards = {
  "BT13-075": { number: "BT13-075", card_type: "Digimon" },
} as unknown as CardMap;
const iidTop = new Map<number, string>([[1, "BT13-075"]]);

describe("pileSlots", () => {
  it("uses the real slot the engine sent, not the option count", () => {
    // BT13-075's prevent-cost pick: the pile is [filler, T-RKT, T-XAU, top], and only the two
    // qualifying cards are offered. Counting them would label T-RKT 進化元1, while the pile —
    // and the inspector — call it 進化元2.
    const slots = pileSlots([1, 1], 2, cards, iidTop, [1, 2]);
    expect(slots?.map((s) => s.position)).toEqual([2, 3]);
  });

  it("falls back to counting when the engine sent no positions", () => {
    // The whole-pile senders (and any older record) leave `positions` out; there the running
    // count IS the slot.
    expect(pileSlots([1, 1], 2, cards, iidTop)?.map((s) => s.position)).toEqual([1, 2]);
    expect(pileSlots([1, 1], 2, cards, iidTop, [])?.map((s) => s.position)).toEqual([1, 2]);
  });

  it("ignores a positions list that is not parallel to the options", () => {
    expect(pileSlots([1, 1], 2, cards, iidTop, [5])?.map((s) => s.position)).toEqual([1, 2]);
  });

  it("counts per host, so two piles each start at their own bottom", () => {
    const tops = new Map<number, string>([
      [1, "BT13-075"],
      [2, "BT13-075"],
    ]);
    const slots = pileSlots([1, 1, 2], 3, cards, tops, [0, 2, 3]);
    expect(slots?.map((s) => [s.host, s.position])).toEqual([
      [1, 1],
      [1, 3],
      [2, 4],
    ]);
  });
});
