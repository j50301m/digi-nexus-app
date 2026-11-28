import { describe, expect, it } from "vitest";
import type { AnchorRect } from "./battleAnchors";
import { planGhosts, type Ghost } from "./ghostPlan";
import { nextHidden, NO_HIDDEN } from "./hiddenInstances";
import { cueBoards, eventBoards, type BoardStep } from "./boardStream";
import { readyBoard, unlockedBoard } from "./presentedView";

const ghost = (over: Partial<Ghost> & Pick<Ghost, "kind">): Ghost => ({
  id: 1,
  number: null,
  sx: 0,
  sy: 0,
  dx: 0,
  dy: 0,
  w: 80,
  h: 112,
  delay: 0,
  dur: 440,
  ...over,
});

describe("hidden instances", () => {
  it("hides the tile a ghost is speaking for while it flies", () => {
    const state = nextHidden(NO_HIDDEN, [ghost({ kind: "leave", sourceIid: 7 })]);
    expect(state.has(7)).toBe(true);
  });

  it("reveals it again the moment the ghost lands — both directions", () => {
    // A `land`/`lunge` source is a DESTINATION being masked until arrival; a `leave` source is a
    // card on its way out. Both stop being hidden when the ghost is gone, because the board that
    // follows the ghost is the one the ghost was explaining: it no longer holds a departed card,
    // and it does hold an arrived one. (the board lagged the whole push, so a
    // departure had to be remembered — see the board-stream test below for where that invariant
    // now lives.)
    for (const kind of ["leave", "land", "lunge"] as const) {
      let state = nextHidden(NO_HIDDEN, [ghost({ kind, sourceIid: 9 })]);
      expect(state.has(9)).toBe(true);
      state = nextHidden(state, []);
      expect(state.has(9)).toBe(false);
    }
  });

  it("hides several tiles at once", () => {
    const state = nextHidden(NO_HIDDEN, [
      ghost({ kind: "leave", sourceIid: 7 }),
      ghost({ kind: "leave", id: 2, sourceIid: 8 }),
    ]);
    expect([...state].sort()).toEqual([7, 8]);
  });

  it("returns the same object when nothing changed (no needless re-render)", () => {
    const state = nextHidden(NO_HIDDEN, []);
    expect(nextHidden(state, [])).toBe(state);
  });
});

describe("hidden instances, from real planner output", () => {
  const ANCHORS: Record<string, AnchorRect> = {
    "hand:you": { x: 600, y: 900, w: 80, h: 112 },
    "hand:opp": { x: 600, y: 100, w: 80, h: 112 },
    "deck:you": { x: 1000, y: 800, w: 80, h: 112 },
    "trash:you": { x: 100, y: 800, w: 80, h: 112 },
    "trash:opp": { x: 100, y: 200, w: 80, h: 112 },
    "inst:7": { x: 500, y: 700, w: 80, h: 112 },
  };
  const ctx = {
    rect: (key: string | null) => (key == null ? null : (ANCHORS[key] ?? null)),
    viewer: 0,
    ownerOf: (iid: number) => iid === 7 ? 0 : undefined,
    cards: {} as never,
    handSlot: () => null,
    takePlayOrigin: () => null,
    nextId: (() => {
      let n = 1;
      return () => n++;
    })(),
  };

  it.each([
    ["returned to the deck", { LeftField: { card: { iid: 7, card: "ST1-02" }, to: "DeckBottom" } }],
    ["deleted", { Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Battle" } }],
  ])("a Digimon %s is hidden while its own ghost carries it away", (_name, event) => {
    const { ghosts } = planGhosts([event as never], ctx);
    // A deletion also plans a decorative burst; what matters is that the card itself is carried
    // away by a `leave` ghost naming the tile it left.
    expect(ghosts.map((g) => g.kind)).toContain("leave");
    expect(nextHidden(NO_HIDDEN, ghosts).has(7)).toBe(true);
  });
});

//  invariant — "a card that has left never stands back up" — restated where it now
// lives. It used to be a renderer's memory of departed cards, held because the board only moved
// once the WHOLE push had been told. With the board stream the guarantee is arithmetic: the cue
// that tells a departure holds the board on which the card is GONE, so the two boards the player
// sees are (card present) → (card gone), in that order, with nothing in between and no way back.
describe("a departure's board is held until its own cue has told it", () => {
  // A push of three events; the card leaves on event 1. The engine settled twice: board 10 has
  // the first event landed (the card is still there), board 11 is the push's own board (gone).
  const boards: BoardStep[] = [
    { seq: 10, eventsLen: 1, kind: "Settled", view: { cardPresent: true } as never },
  ];
  const FINAL = 11;

  it("stamps the departure's cue with the board that no longer has the card", () => {
    const stamps = eventBoards(3, boards, FINAL);
    expect(stamps).toEqual([10, FINAL, FINAL]);
    // The cue telling event 1 (the departure) therefore holds board 11 — the one where the card
    // is gone — and NOT board 10, which is the board the ghost flies over.
    const cues = [{ id: 1, stamp: stamps[0] }, { id: 2, stamp: stamps[1] }];
    expect(cueBoards(cues, 9).get(2)).toBe(FINAL);
  });

  it("releases the board with the card gone only once that cue is done", () => {
    const stamps = eventBoards(3, boards, FINAL);
    const queue = [{ seq: 10 }, { seq: FINAL }];
    // While the departure cue is outstanding, the newest board a player may see is the one that
    // still shows the card: the ghost is mid-flight, and the card is under it.
    const held = unlockedBoard([stamps[1] as number]);
    expect(readyBoard(queue, held)).toBe(0);
    // Its cue completes (the ghost has landed) — now the board without the card is released, and
    // it is the NEWEST one: the queue never goes back to a board that still has it.
    expect(readyBoard(queue, unlockedBoard([]))).toBe(1);
  });

  it("never releases the departure's board while an EARLIER cue is still playing", () => {
    // Ordering teeth: a cue for event 0 holds board 10, so board 11 (card gone) cannot slip out
    // first just because the departure's own cue happened to finish early.
    const stamps = eventBoards(3, boards, FINAL);
    expect(readyBoard([{ seq: 10 }, { seq: FINAL }], unlockedBoard([stamps[0] as number]))).toBe(-1);
  });
});
