import { describe, expect, it } from "vitest";
import { constructionIllegal, constructionViolation, type CardMeta, type CodecDeck } from "./deck";

// Client mirror of the server's construction rule (50 main / 0-5 eggs / per-pile copy cap /
// each pile holding only the category that builds it).
const deck = (main: number, eggs: number): CodecDeck => ({
  name: "T",
  deck: Array.from({ length: main }, (_, i) => ({ number: `X-${i}`, count: 1 })),
  "digi-eggs": Array.from({ length: eggs }, (_, i) => ({ number: `E-${i}`, count: 1 })),
});

const meta = (number: string, cardType: string, deckCopyLimit: number | null = null): CardMeta => ({
  number,
  cardType,
  colors: [],
  langs: {},
  deckCopyLimit,
});

describe("constructionIllegal", () => {
  it("rejects wrong sizes", () => {
    expect(constructionIllegal(deck(0, 0), {})).toBe(true);
    expect(constructionIllegal(deck(49, 4), {})).toBe(true);
    expect(constructionIllegal(deck(51, 4), {})).toBe(true);
    expect(constructionIllegal(deck(50, 6), {})).toBe(true);
  });
  it("accepts legal decks", () => {
    expect(constructionIllegal(deck(50, 5), {})).toBe(false);
    expect(constructionIllegal(deck(50, 0), {})).toBe(false);
  });
  it("rejects >4 copies of one number", () => {
    const d = deck(45, 0);
    d.deck?.push({ number: "X-0", count: 5 } as never);
    // 45 unique + 5 more copies of X-0 = 50 cards, 6 copies of X-0 total.
    expect(constructionIllegal(d, {})).toBe(true);
  });

  // §2-3-4-6: a card printing its own cap is judged by that cap — the deck the server accepts
  // must not be refused at pick time. Revert `copyLimit` to a constant 4 and this fails.
  it("accepts 5+ copies of a card that prints a 50-copy cap", () => {
    const d = deck(45, 0);
    d.deck?.push({ number: "BT6-085", count: 5 });
    expect(constructionIllegal(d, { "BT6-085": meta("BT6-085", "digimon", 50) })).toBe(false);
  });

  // Fail-closed: with no meta loaded the same deck is still refused — an unknown cap is
  // never read as a higher one.
  it("falls back to the default cap while the card's meta is unknown", () => {
    const d = deck(45, 0);
    d.deck?.push({ number: "BT6-085", count: 5 });
    expect(constructionViolation(d, {})).toEqual({
      kind: "overCopies",
      pile: "main",
      number: "BT6-085",
      count: 5,
      limit: 4,
    });
  });

  // A caller that could not read some cards' data names them, and their cap is not judged at
  // all — a count against the stand-in default is no finding — while every other rule still is.
  it("judges every other rule when the named cards' caps are left out", () => {
    const d = deck(40, 0);
    d.deck = [{ number: "BT6-085", count: 6 }, ...(d.deck ?? []), { number: "X-0", count: 4 }];
    expect(constructionViolation(d, {})).toMatchObject({ kind: "overCopies", number: "BT6-085" });
    expect(constructionViolation(d, {}, new Set(["BT6-085"]))).toEqual({
      kind: "overCopies",
      pile: "main",
      number: "X-0",
      count: 5,
      limit: 4,
    });
    expect(constructionViolation(d, {}, new Set(["BT6-085", "X-0"]))).toBeNull();
  });

  // §1-4-1-2 / §1-4-1-3 count per pile: 4 in the main deck and 4 in the Digi-Egg deck is not
  // 8 of one number. (What that deck breaks is placement — checked below — never the cap.)
  it("counts copies per pile, not across both", () => {
    const d = deck(46, 0);
    d.deck?.push({ number: "E-0", count: 4 });
    d["digi-eggs"]?.push({ number: "E-0", count: 4 });
    expect(constructionViolation(d, {})).toBeNull();
  });

  // §2-2-3…2-2-6 placement, judged only for cards whose category is known.
  it("refuses a non-Digi-Egg card in the Digi-Egg deck once its category is known", () => {
    const d = deck(50, 1);
    expect(constructionViolation(d, {})).toBeNull();
    expect(constructionViolation(d, { "E-0": meta("E-0", "digimon") })).toEqual({
      kind: "misplaced",
      pile: "eggs",
      number: "E-0",
    });
  });
  it("refuses a Digi-Egg card in the main deck once its category is known", () => {
    const d = deck(50, 0);
    expect(constructionViolation(d, { "X-3": meta("X-3", "digi-egg") })).toEqual({
      kind: "misplaced",
      pile: "main",
      number: "X-3",
    });
  });
  it("accepts a Digi-Egg card in the Digi-Egg deck", () => {
    const d = deck(50, 1);
    expect(constructionViolation(d, { "E-0": meta("E-0", "digi-egg") })).toBeNull();
  });

  // Two rules broken by one pile: placement is the finding. A Digi-Egg card in the main deck is
  // out of place before it is over any cap, in the order the server reports them.
  it("reports a misplaced card before its over-copies count in the same pile", () => {
    const d = deck(45, 0);
    d.deck?.push({ number: "E-9", count: 5 });
    expect(constructionViolation(d, { "E-9": meta("E-9", "digi-egg") })).toEqual({
      kind: "misplaced",
      pile: "main",
      number: "E-9",
    });
  });
  // Both sizes wrong: the main deck's count is the finding, in the order the server reports them.
  it("reports the main-deck size before the Digi-Egg deck's", () => {
    expect(constructionViolation(deck(49, 6), {})).toEqual({ kind: "mainSize", count: 49 });
  });
});
