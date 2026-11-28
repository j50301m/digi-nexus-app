import { describe, expect, it } from "vitest";
import { initialNumber, withSelectionOrder } from "./decisionNumbers";

const opt = (value: number, ordinal?: number) => ({ value, ordinal });

describe("withSelectionOrder", () => {
  it("numbers the selection in CLICK order, not in option order", () => {
    // The whole point: the engine peels in the order the answer lists, so the same two tiles in
    // the opposite click order must show the opposite numbers. A sort anywhere breaks this.
    const options = [opt(10), opt(20), opt(30)];
    const ordinalsOf = (sel: number[]) =>
      withSelectionOrder(options, sel).map((o) => o.selectionOrder);
    expect(ordinalsOf([10, 30])).toEqual([1, undefined, 2]);
    expect(ordinalsOf([30, 10])).toEqual([2, undefined, 1]);
  });

  it("renumbers from 1 after a deselect, and annotates nothing when nothing is chosen", () => {
    const options = [opt(10), opt(20)];
    expect(withSelectionOrder(options, []).map((o) => o.selectionOrder)).toEqual([undefined, undefined]);
    expect(withSelectionOrder(options, [20]).map((o) => o.selectionOrder)).toEqual([undefined, 1]);
  });

  it("preserves original card positions while independently numbering selections", () => {
    const options = [opt(0, 2), opt(1, 1)];
    const selected = withSelectionOrder(options, [1, 0]);
    expect(selected.map(o => o.ordinal)).toEqual([2, 1]);
    expect(selected.map(o => o.selectionOrder)).toEqual([2, 1]);
    expect(options).toEqual([opt(0, 2), opt(1, 1)]);
  });
});

describe("initialNumber", () => {
  it("opens at the top only when the number is spent on the opponent", () => {
    expect(initialNumber(1, 4, "AgainstOpponent")).toBe(4);
  });

  it("opens at the bottom for anything paid, traded, or positional", () => {
    // Opening at max here would pre-commit the player: milling their own deck, trashing their own
    // digivolution cards, or naming the bottom security card for no reason.
    expect(initialNumber(1, 4, "SelfCost")).toBe(1);
    expect(initialNumber(1, 4, "Tradeoff")).toBe(1);
    expect(initialNumber(1, 4, "Position")).toBe(1);
    expect(initialNumber(1, 4, undefined)).toBe(1);
  });
});
