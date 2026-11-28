import { describe, expect, it } from "vitest";
import { addCard, changeCountById, constructionViolation, copyCapHit, emptyDeck, validate, type CardMeta } from "./deck";
import { cardNumbers, countCopies } from "./cardNumbers";
import { checkRestrictions, restrictionStatus } from "./restriction";
import type { RestrictionList } from "../types";

const pairs = [["RB1-004", "P-009"], ["RB1-006", "P-058"], ["RB1-007", "P-010"]];
const meta = (number: string, alsoCardNumbers: string[] = []): CardMeta => ({ number, cardType: "digimon", colors: [], langs: {}, deckCopyLimit: null, alsoCardNumbers });

describe("rule card numbers", () => {
  it("uses a known violated cap before a cap whose data was never loaded", () => {
    const deck = { ...emptyDeck(), main: [{ number: "RB1-004", count: 4 }] };
    const hit = copyCapHit(deck, "main", "RB1-004", { "RB1-004": meta("RB1-004", ["P-009"]) });
    expect(hit).toMatchObject({ number: "RB1-004", limit: 4, resolved: true });
  });
  it("gates the shared fifth copy on add, increase and import while preserving each physical print", () => {
    for (const [rb, p] of pairs) {
      const metas = { [rb]: meta(rb, [p]), [p]: meta(p), "BT6-085": { ...meta("BT6-085"), deckCopyLimit: 50 } };
      let deck = emptyDeck();
      deck.main = [{ number: rb, count: 2, parallelId: 1 }, { number: p, count: 2 }];
      for (const number of [rb, p]) {
        expect(addCard(deck, number, "digimon", metas, 2)).toBe(deck);
        expect(copyCapHit(deck, "main", number, metas)?.numbers).toEqual([p, rb]);
      }
      expect(changeCountById(deck, "main", rb, 1, 1, metas)).toBe(deck);
      const below = changeCountById(deck, "main", p, 0, -1, metas);
      expect(addCard(below, rb, "digimon", metas, 2).main).toContainEqual({ number: rb, count: 1, parallelId: 2 });
      deck = { ...deck, main: [{ number: rb, count: 2 }, { number: p, count: 3 }, { number: "BT6-085", count: 45 }] };
      expect(constructionViolation({ name: "Mixed", deck: deck.main }, metas)).toMatchObject({ kind: "overCopies", numbers: [p, rb], count: 5, limit: 4 });
      expect(validate(deck, metas).overCopies).toHaveLength(1);
      expect(constructionViolation({ name: "Mixed", deck: [{ number: rb, count: 2 }, { number: p, count: 2 }, { number: "BT6-085", count: 46 }] }, metas)).toBeNull();
      expect(validate({ ...deck, main: [{ number: rb, count: 5 }] }, metas).overCopies).toHaveLength(1);
    }
  });

  it("counts aliases once and applies ban, limit and pair policies to all numbers", () => {
    const aliases = { "RB1-004": ["P-009", "P-009", "RB1-004"] };
    const counts = countCopies([{ number: "RB1-004", count: 2 }, { number: "P-009", count: 1 }, { number: "ST1-03", count: 1 }], aliases);
    expect(cardNumbers("RB1-004", aliases)).toEqual(["RB1-004", "P-009"]);
    expect(counts.get("RB1-004")).toBe(2);
    expect(counts.get("P-009")).toBe(3);
    const list: RestrictionList = { source: "fixture", region: "fixture", effective: "fixture", fetched: "fixture", banned: ["P-009"], limited: { "P-009": 1 }, banned_pairs: [{ a: ["P-009"], b: ["ST1-03"] }] };
    expect(checkRestrictions(counts, list).map((v) => v.kind)).toEqual(["banned", "over_limit", "banned_pair"]);
    expect(restrictionStatus("RB1-004", list, aliases)).toBe("banned");
    expect(restrictionStatus("RB1-004", { ...list, banned: [] }, aliases)).toBe(1);
  });
});
