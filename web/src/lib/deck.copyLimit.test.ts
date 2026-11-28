import { describe, expect, it } from "vitest";
import {
  addCard,
  changeCountById,
  copyCapHit,
  copyLimit,
  DEFAULT_COPY_LIMIT,
  emptyDeck,
  fromCodec,
  printsOwnCopyLimit,
  validate,
  type CardMeta,
  type DeckData,
} from "./deck";

const meta = (number: string, cardType: string, deckCopyLimit?: number | null): CardMeta => ({
  number,
  cardType,
  colors: [],
  langs: {},
  ...(deckCopyLimit === undefined ? {} : { deckCopyLimit }),
});

const EOSMON = { "BT6-085": meta("BT6-085", "digimon", 50) };
const PLAIN = { "ST1-02": meta("ST1-02", "digimon", null) };

const addTimes = (d: DeckData, number: string, cardType: string, metas: Record<string, CardMeta>, n: number) => {
  for (let i = 0; i < n; i++) d = addCard(d, number, cardType, metas);
  return d;
};
const mainCount = (d: DeckData, number: string) =>
  d.main.filter((c) => c.number === number).reduce((s, c) => s + c.count, 0);

describe("copyLimit", () => {
  // §1-4-1-2: the default, and fail-closed for a card whose meta has not loaded or resolved to
  // no printed cap.
  it("is the default for an unknown card and for a card printing no cap", () => {
    expect(copyLimit("ST1-02", {})).toBe(DEFAULT_COPY_LIMIT);
    expect(copyLimit("ST1-02", PLAIN)).toBe(DEFAULT_COPY_LIMIT);
    expect(copyLimit("BT6-085", { "BT6-085": meta("BT6-085", "digimon") })).toBe(DEFAULT_COPY_LIMIT);
  });
  // §2-3-4-6: the card's own cap wins.
  it("is the printed cap when the card prints one", () => {
    expect(copyLimit("BT6-085", EOSMON)).toBe(50);
    expect(printsOwnCopyLimit("BT6-085", EOSMON)).toBe(true);
    expect(printsOwnCopyLimit("ST1-02", PLAIN)).toBe(false);
  });
});

describe("addCard", () => {
  // The player-visible defect: the 5th Eosmon used to be swallowed. Revert `addCard` to a
  // constant cap of 4 and this fails.
  it("adds a 5th copy of a card that prints a 50-copy cap", () => {
    const d = addTimes(emptyDeck(), "BT6-085", "digimon", EOSMON, 5);
    expect(mainCount(d, "BT6-085")).toBe(5);
  });
  it("adds up to the printed cap and no further", () => {
    const d = addTimes(emptyDeck(), "BT6-085", "digimon", EOSMON, 51);
    expect(mainCount(d, "BT6-085")).toBe(50);
  });
  // A card printing no cap keeps the default — the exemption is never widened.
  it("still refuses a 5th copy of an ordinary card", () => {
    const d = addTimes(emptyDeck(), "ST1-02", "digimon", PLAIN, 5);
    expect(mainCount(d, "ST1-02")).toBe(4);
  });
  // Fail-closed: no meta loaded yet ⇒ the default applies even to Eosmon.
  it("refuses a 5th copy while the card's meta is unknown", () => {
    const d = addTimes(emptyDeck(), "BT6-085", "digimon", {}, 5);
    expect(mainCount(d, "BT6-085")).toBe(4);
  });
});

describe("copyCapHit", () => {
  // The refusal is reported, not swallowed: which card, which cap, and whether that cap is the
  // card's own rule — what the builder shows the player.
  it("names the default cap for an ordinary card at 4", () => {
    const d = addTimes(emptyDeck(), "ST1-02", "digimon", PLAIN, 4);
    expect(copyCapHit(d, "main", "ST1-02", PLAIN)).toEqual({
      number: "ST1-02",
      pile: "main",
      limit: DEFAULT_COPY_LIMIT,
      printed: false,
      resolved: true,
    });
  });
  // With no meta the default cap still applies, but the hit says it applied for want of a
  // fact — the builder must not then state the 4-copy rule about a card it knows nothing of.
  it("marks the hit unresolved while the card's meta is unknown", () => {
    const d = addTimes(emptyDeck(), "ST1-02", "digimon", {}, 4);
    expect(copyCapHit(d, "main", "ST1-02", {})).toMatchObject({ limit: DEFAULT_COPY_LIMIT, resolved: false });
  });
  it("names the printed cap for Eosmon at 50, and nothing below it", () => {
    const at4 = addTimes(emptyDeck(), "BT6-085", "digimon", EOSMON, 4);
    expect(copyCapHit(at4, "main", "BT6-085", EOSMON)).toBeNull();
    const at50 = addTimes(emptyDeck(), "BT6-085", "digimon", EOSMON, 50);
    expect(copyCapHit(at50, "main", "BT6-085", EOSMON)).toEqual({
      number: "BT6-085",
      pile: "main",
      limit: 50,
      printed: true,
      resolved: true,
    });
  });
});

describe("per-pile counting", () => {
  // §1-4-1-2 / §1-4-1-3: each pile has its own cap. A number already at 4 in the Digi-Egg deck
  // (an imported, misplaced deck) does not consume the main deck's 4. Revert the counting to
  // `[...eggs, ...main]` and these fail.
  const misplacedEggs = fromCodec({ name: "T", "digi-eggs": [{ number: "X-1", count: 4 }] });

  it("addCard counts only the target pile", () => {
    const d = addCard(misplacedEggs, "X-1", "digimon", {});
    expect(mainCount(d, "X-1")).toBe(1);
  });
  it("changeCountById counts only its own pile", () => {
    const start: DeckData = { ...misplacedEggs, main: [{ number: "X-1", count: 1, parallelId: 0 }] };
    const d = changeCountById(start, "main", "X-1", 0, +1, {});
    expect(mainCount(d, "X-1")).toBe(2);
  });
  it("changeCountById still stops at the pile's own cap", () => {
    const start: DeckData = { ...emptyDeck(), main: [{ number: "ST1-02", count: 4, parallelId: 0 }] };
    expect(changeCountById(start, "main", "ST1-02", 0, +1, PLAIN)).toBe(start);
    const eos: DeckData = { ...emptyDeck(), main: [{ number: "BT6-085", count: 4, parallelId: 0 }] };
    expect(mainCount(changeCountById(eos, "main", "BT6-085", 0, +1, EOSMON), "BT6-085")).toBe(5);
  });
  it("validate reports over-copies per pile with the cap that applied", () => {
    const d: DeckData = { ...misplacedEggs, main: [{ number: "X-1", count: 4, parallelId: 0 }] };
    expect(validate(d, {}).overCopies).toEqual([]);
    const over: DeckData = {
      ...emptyDeck(),
      main: [
        { number: "ST1-02", count: 5, parallelId: 0 },
        { number: "BT6-085", count: 5, parallelId: 0 },
      ],
    };
    expect(validate(over, { ...PLAIN, ...EOSMON }).overCopies).toEqual([
      { number: "ST1-02", pile: "main", count: 5, limit: DEFAULT_COPY_LIMIT },
    ]);
  });
});
