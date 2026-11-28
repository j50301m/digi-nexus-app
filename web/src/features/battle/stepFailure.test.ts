// One server marker, three situations, three sentences. Before the split every one of them said
// "that action couldn't be resolved — check the board and try again", which is advice on a board
// the player never acted on (the creation) and advice they cannot follow (a board with no move).
import { describe, expect, it } from "vitest";
import { isStuckOnOpponent, stepFailureKey } from "./stepFailure";
import { ENGINE_OPENING_FAILED, ENGINE_STEP_FAILED } from "../../lib/serverError";
import type { MatchState } from "../../types";

const board = (over: Partial<MatchState>): MatchState =>
  ({
    match_id: "m",
    to_act: 0,
    view: { viewer: 0 },
    decision: null,
    legal_actions: [],
    winner: null,
    ...over,
  }) as unknown as MatchState;

/** The player's own table: the seat to act is the one this client plays. */
const mine = board({ to_act: 0 });
/** A bot table the engine gave up in the middle of: the bot is to act with nothing pending. */
const stuck = board({ to_act: 1 });
/** The healable cousin: the bot's own decision is open, so a re-fetch drives it on. */
const stranded = board({ to_act: 1, decision: { chooser: 1 } as never });

describe("a board this client cannot move on", () => {
  it("is the bot's to act with nothing pending", () => {
    expect(isStuckOnOpponent(stuck)).toBe(true);
  });
  it("is not one where the player is the seat to act", () => {
    expect(isStuckOnOpponent(mine)).toBe(false);
  });
  it("is not one waiting on the bot's own decision — that heals itself", () => {
    expect(isStuckOnOpponent(stranded)).toBe(false);
    expect(isStuckOnOpponent(board({ to_act: 1, pending_chooser: 1 }))).toBe(false);
  });
  it("is not a finished game", () => {
    expect(isStuckOnOpponent(board({ to_act: 1, winner: 1 }))).toBe(false);
  });
  it("does not offer bot recovery after a draw", () => {
    expect(isStuckOnOpponent(board({ to_act: 1, winner: null, result: { kind: "draw" } }))).toBe(false);
  });
  it("is nothing at all before a board has loaded", () => {
    expect(isStuckOnOpponent(undefined)).toBe(false);
  });
});

/** A hot-seat or bot table with its exit control up and nothing in flight — the only place a
 * board can be dead. */
const alone = { standalone: true, exitControlShown: true, resolving: false };

describe("the sentence an abandoned step gets", () => {
  it("tells the player to retry when the step was theirs", () => {
    expect(stepFailureKey(ENGINE_STEP_FAILED, mine, alone)).toBe("play.engineStepFailed");
  });

  it("says the match was created when the bot's opening was the step", () => {
    expect(stepFailureKey(ENGINE_OPENING_FAILED, mine, alone)).toBe("play.engineOpeningFailed");
  });

  it("says there is no move left when the board came back dead", () => {
    expect(stepFailureKey(ENGINE_STEP_FAILED, stuck, alone)).toBe("play.engineStepStuck");
  });

  it("leaves a server sentence alone", () => {
    expect(stepFailureKey("match not found", mine, alone)).toBeNull();
  });
});

// The marker reports ONE read: the heal that gave up. The record it healed is already stored, so
// the next read does not heal and sends no marker — while the board it left behind is the same
// unplayable board, on every reload. The sentence therefore has to come off the board.
// REVERT-PROOF: drop the `isStuckOnOpponent` branch from `stepFailureKey` and the first case here
// (and the view's "with no marker at all" case) fails.
describe("a dead board with no marker at all", () => {
  it("still says there is no move left", () => {
    expect(stepFailureKey(null, stuck, alone)).toBe("play.engineStepStuck");
  });

  it("says nothing on a board the player can still move on", () => {
    expect(stepFailureKey(null, mine, alone)).toBeNull();
  });

  it("says nothing while a step is still playing out", () => {
    // A bot drive's mid-turn pushes blank the decision on purpose: that board is an animation
    // frame, not the server's last word.
    expect(stepFailureKey(null, stuck, { ...alone, resolving: true })).toBeNull();
  });

  it("says nothing on a table someone else still has to move", () => {
    // Online and replay reach `isStuckOnOpponent` on every opponent turn: there the board is
    // someone else's to move, whatever controls are on screen.
    expect(stepFailureKey(null, stuck, { ...alone, standalone: false })).toBeNull();
  });

  it("says nothing without the exit control it would name", () => {
    expect(stepFailureKey(null, stuck, { ...alone, exitControlShown: false })).toBeNull();
  });
});
