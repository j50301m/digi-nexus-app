import { describe, expect, it } from "vitest";
import type { DecisionKind, RevealedView } from "../../types";
import { ordinalOfOption, revealedNotes, rowNeeded, unavailableReason, type Translate } from "./revealRow";

// The sentences don't matter here, only WHICH one gets built — assert on keys.
const t: Translate = (key) => key;
const alias = (n: string) => n;

const card = (card: string, r: Partial<RevealedView> = {}): RevealedView => ({ card, ...r });

// The real "no picker at all" kind is a bare string, not a tagged object — a hand-rolled
// `{ Confirm: … }` would reach the same answer down a different branch, i.e. be right by accident.
const yesNo: DecisionKind = "YesNo";
const chooseCards = (n: number): DecisionKind =>
  ({ ChooseCards: { options: Array.from({ length: n }, (_, i) => `C${i}`), min: 1, max: 1 } }) as DecisionKind;
const chooseGrouped = (n: number): DecisionKind =>
  ({
    ChooseGrouped: { options: Array.from({ length: n }, (_, i) => `C${i}`), groups: [] },
  }) as unknown as DecisionKind;
const chooseRoles = (n: number): DecisionKind =>
  ({
    ChooseRevealedRoles: { options: Array.from({ length: n }, (_, i) => `C${i}`), roles: [] },
  }) as unknown as DecisionKind;

describe("rowNeeded", () => {
  it("draws the row for a yes/no gate even when every card qualifies", () => {
    //  regression: the gate spends the effect, and asking it with nothing on screen is
    // a blind decision. A yes/no has no picker at all, so 'everything was offered' cannot make
    // the row redundant.
    const revealed = [card("BT1-001", { option_index: 0 }), card("BT1-002", { option_index: 1 })];
    expect(rowNeeded(revealed, yesNo)).toBe(true);
  });

  it("draws the row for a filtered gate, and keeps the rejected tiles labelled", () => {
    // BT14-064: it filters the reveal, THEN gates. Cards that failed the filter really did fail
    // one, so "doesn't qualify" is the truth here — the reverse direction of the bug.
    const revealed = [card("BT14-001", { option_index: 0 }), card("BT14-002", { unavailable: true })];
    expect(rowNeeded(revealed, yesNo)).toBe(true);
    expect(unavailableReason(revealed[1], t)).toBe("play.decision.notEligible");
    expect(unavailableReason(revealed[0], t)).toBe("");
  });

  it("drops the row when the card picker below is already drawing the whole reveal", () => {
    const revealed = [card("BT1-001", { option_index: 0 }), card("BT1-002", { option_index: 1 })];
    expect(rowNeeded(revealed, chooseCards(2))).toBe(false);
  });

  it("keeps the row when the picker offers only some of the revealed cards", () => {
    const revealed = [card("BT1-001", { option_index: 0 }), card("BT1-002", { unavailable: true })];
    expect(rowNeeded(revealed, chooseCards(1))).toBe(true);
  });

  it("drops the row for a grouped reveal — its options ARE the reveal", () => {
    const revealed = [card("BT1-001", { option_index: 0 }), card("BT1-002", { option_index: 1 })];
    expect(rowNeeded(revealed, chooseGrouped(2))).toBe(false);
    expect(revealedNotes(revealed, t, alias)).toEqual([]);
  });

  it("drops the row for a merged roles window — its options ARE the reveal too", () => {
    // The merged window draws every revealed card as a tile inside its role blocks; a row above
    // would draw the identical cards twice and read as a layout fault.
    const revealed = [
      card("BT10-019", { option_index: 0 }),
      card("BT10-088", { option_index: 1 }),
      card("ST1-03", { option_index: 2, unavailable: true }),
    ];
    expect(rowNeeded(revealed, chooseRoles(3))).toBe(false);
  });
});

describe("revealedNotes", () => {
  it("says 'already taken' on a grouped leftover the first question consumed", () => {
    // The whole point of engine half. Every grouped tile HAS an option_index, so the
    // old `option_index == null` gate could never fire here: 72 reveal functions asked a second
    // question about cards the first had removed, and said nothing about why they were greyed
    // out. Only `unavailable` distinguishes them.
    const revealed = [
      card("BT9-001", { option_index: 0 }),
      card("BT9-002", { option_index: 1, taken: true, unavailable: true }),
    ];
    expect(rowNeeded(revealed, chooseGrouped(2))).toBe(false); // row still absent...
    expect(revealedNotes(revealed, t, alias)).toEqual([
      { i: 1, card: "BT9-002", notes: ["play.decision.alreadyTaken"] }, // ...but the note is there
    ]);
  });

  it("keeps the reveal-scoped identity clauses working on a grouped reveal", () => {
    // BT17-068 is Lv.5 and also Lv.6 while revealed. This already worked; assert it still does.
    const revealed = [card("BT17-068", { option_index: 0, also_level: 6 })];
    expect(revealedNotes(revealed, t, alias)).toEqual([
      { i: 0, card: "BT17-068", notes: ["play.decision.alsoLevel"] },
    ]);
  });

  it("accumulates clauses rather than choosing between them", () => {
    const revealed = [
      card("BT15-060", { option_index: 0, also_level: 6, also_named: ["Omnimon"], taken: true, unavailable: true }),
    ];
    expect(revealedNotes(revealed, t, alias)[0].notes).toEqual([
      "play.decision.alsoLevel",
      "play.decision.alsoNamed",
      "play.decision.alreadyTaken",
    ]);
  });

  it("labels nothing on a context-only row, where no filter ever ran", () => {
    // BT16-060 reveals three cards to SET a number, then asks about the board. Deriving
    // "unavailable" from a missing option_index would stamp "doesn't qualify" across all 46 such
    // rows — stating a test that never happened.
    const revealed = [card("BT16-001"), card("BT16-002"), card("BT16-003")];
    expect(rowNeeded(revealed, yesNo)).toBe(true);
    expect(revealed.map((r) => unavailableReason(r, t))).toEqual(["", "", ""]);
    expect(revealedNotes(revealed, t, alias)).toEqual([]);
  });

  it("never says 'already taken' about a card the pick is still offering", () => {
    // BT11-056's sum-capped pick re-asks after an over-cap answer, leaving the discarded choice
    // recorded as taken while it is still selectable.
    const revealed = [card("BT11-001", { option_index: 0, taken: true })];
    expect(revealedNotes(revealed, t, alias)).toEqual([]);
    expect(unavailableReason(revealed[0], t)).toBe("");
  });
});

describe("ordinalOfOption", () => {
  it("maps each option slot to its 1-based reveal position, skipping unoffered cards", () => {
    const revealed = [card("A", { option_index: 1 }), card("B"), card("C", { option_index: 0 })];
    expect([...ordinalOfOption(revealed)]).toEqual([
      [1, 1],
      [0, 3],
    ]);
  });
});
