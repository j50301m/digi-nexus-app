import { describe, expect, it } from "vitest";
import { reconcileHandOrder, type HandEntry } from "./handOrder";

describe("reconcileHandOrder", () => {
  it("preserves local order, appends draws, and remaps duplicate source indices", () => {
    const entries: HandEntry[] = [
      { key: "b", number: "B", sourceIndex: 1 },
      { key: "a1", number: "A", sourceIndex: 0 },
      { key: "a2", number: "A", sourceIndex: 2 },
    ];
    let next = 0;

    expect(reconcileHandOrder(entries, ["A", "A", "B", "C"], () => `new-${next++}`)).toEqual([
      { key: "b", number: "B", sourceIndex: 2 },
      { key: "a1", number: "A", sourceIndex: 0 },
      { key: "a2", number: "A", sourceIndex: 1 },
      { key: "new-0", number: "C", sourceIndex: 3 },
    ]);
  });
});
