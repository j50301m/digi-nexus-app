// @vitest-environment node
import { describe, expect, it } from "vitest";
import { degradation, handView, readyBoard, unlockedBoard, actionsForViewer } from "./presentedView";
import type { MatchState } from "../../types";

// The whole-push rule — "the board does not move until the push has been told" — used to be its
// own predicate beside the board stream (`canAdvance`). It is now the same arithmetic every other
// board goes through: a push with no intermediate boards queues exactly one board, and the cues
// telling that push hold it. deleted the second path; this pins that the first one still
// covers what it did.
describe("a push with no intermediate boards", () => {
  it("holds its only board while any cue still has to tell it", () => {
    expect(readyBoard([{ seq: 7 }], unlockedBoard([7]))).toBe(-1);
  });

  it("releases it once the cues have drained", () => {
    expect(readyBoard([{ seq: 7 }], unlockedBoard([]))).toBe(0);
  });

  it("releases it immediately when the push planned no cues at all (a bare refetch)", () => {
    expect(unlockedBoard([])).toBe(Number.POSITIVE_INFINITY);
    expect(readyBoard([{ seq: 7 }], unlockedBoard([]))).toBe(0);
  });
});

describe("degradation", () => {
  it("plays everything at full length when the board is keeping up", () => {
    expect(degradation({ backlog: 0 })).toEqual({ kind: "normal" });
    expect(degradation({ backlog: 1 })).toEqual({ kind: "normal" });
  });

  it("speeds up before it starts dropping anything", () => {
    expect(degradation({ backlog: 2 })).toEqual({ kind: "faster", speed: 2 });
  });

  it("drops decoration before it drops narration", () => {
    expect(degradation({ backlog: 5 })).toEqual({ kind: "dropDecorative" });
  });

  it("truncates only at the hard ceiling", () => {
    expect(degradation({ backlog: 12 })).toEqual({ kind: "truncate" });
  });
});

describe("handView", () => {
  const seat = (viewer: number, tag: string) => ({ viewer, tag });

  it("reads the authoritative hand while the board is held for the SAME player", () => {
    const authoritative = seat(0, "fresh");
    expect(handView(authoritative, seat(0, "held"))).toBe(authoritative);
  });

  // The turn-ending push swaps the hotseat viewer. Reading the authoritative hand then puts the
  // NEW player's cards in the row under the OLD player's board, sends their turn draw to the far
  // row as if it were the opponent's, and masks a slot in a hand nobody is counting.
  it("holds the hand too once the seats disagree", () => {
    const held = seat(1, "held");
    expect(handView(seat(0, "fresh"), held)).toBe(held);
  });
});

describe("unlockedBoard / readyBoard", () => {
  const queue = [{ seq: 5 }, { seq: 6 }, { seq: 7 }];

  it("releases every board once nothing is outstanding", () => {
    expect(unlockedBoard([])).toBe(Number.POSITIVE_INFINITY);
    expect(readyBoard(queue, unlockedBoard([]))).toBe(2);
  });

  // The ADR-0001 invariant at board granularity: the cue explaining board 6 is still playing,
  // so 6 must not be on screen — but 5, whose story has been told, may be.
  it("never releases the board a pending cue is still explaining", () => {
    const unlocked = unlockedBoard([6, 7]);
    expect(unlocked).toBe(5);
    expect(readyBoard(queue, unlocked)).toBe(0);
  });

  it("is governed by the OLDEST outstanding cue, not the newest", () => {
    // A held attack from an earlier push still owes the player its animation; a later cue
    // finishing first must not let the board run past it.
    expect(unlockedBoard([7, 5, 6])).toBe(4);
    expect(readyBoard(queue, unlockedBoard([7, 5, 6]))).toBe(-1);
  });

  it("skips boards whose stories have all been told rather than replaying them", () => {
    expect(readyBoard(queue, 6)).toBe(1);
  });

  it("stops at the first held board even if a later one would qualify", () => {
    // Out-of-order seqs cannot happen (the queue is appended in stream order), but the scan
    // must not silently reorder if they ever did.
    expect(readyBoard([{ seq: 5 }, { seq: 9 }, { seq: 6 }], 6)).toBe(0);
  });

  it("holds everything when a cue carries no stamp we can read", () => {
    // An unstamped cue is treated as explaining a board beyond every queued one, so it blocks
    // nothing — the whole-push rule below it is what then decides.
    expect(unlockedBoard([Number.POSITIVE_INFINITY])).toBe(Number.POSITIVE_INFINITY);
  });
});

describe("actionsForViewer", () => {
  const board = (toAct: number, viewer: number): MatchState =>
    ({
      to_act: toAct,
      view: { viewer },
      legal_actions: ["AdvancePhase"],
      action_costs: [null],
    }) as unknown as MatchState;

  // REVERT-PROOF: return `state` unconditionally and the bot's AdvancePhase reaches the table.
  it("hands the table nothing when the acting seat is not the viewer", () => {
    // A bot table whose drive dead-ended: `legal_actions` is the bot's, and a phase button built
    // from it submits the bot's move as the player's (a 500, on a board that is already dead).
    const shown = actionsForViewer(board(1, 0));
    expect(shown.legal_actions).toEqual([]);
    expect(shown.action_costs).toEqual([]);
  });

  it("returns the same object when the acting seat is the viewer", () => {
    const own = board(0, 0);
    expect(actionsForViewer(own)).toBe(own);
  });
});
