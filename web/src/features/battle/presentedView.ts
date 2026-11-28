// The board the player looks at trails the engine's authoritative board: it only moves once
// every cue planned for the push it is showing has finished. See ADR-0001 in docs/architecture.md.
//
// Framework-free on purpose. The bug this exists to stop (an outcome rendering before the
// animation that explains it) has been reintroduced by three separate rewrites of the
// presentation layer, each of which passed its tests — because the board was never part of
// what those tests modelled. These functions ARE the invariant, and they are testable
// without mounting anything.
import { PRESENTATION_IDLE_CAP_MS } from "./CutInLayer";
import type { MatchState } from "../../types";

/** The newest board that no outstanding cue still has to explain.
 *
 * Keeps ADR-0001's guarantee at a finer grain: instead of "no board until the whole
 * push is told", it is "no board until the cue that explains it is done". A cue stamped with
 * board S is showing the story of S, so S itself must wait — hence `- 1`. With nothing
 * outstanding every board is released — which is how a push carrying no intermediate boards at
 * all still obeys the whole-push rule, through this same arithmetic rather than a second path
 * beside it (deleted that path).
 *
 * Takes the stamps rather than the cues so the rule is one line of arithmetic with no way to
 * reach into the runner and no way to be accidentally right. */
export function unlockedBoard(stamps: readonly number[]): number {
  if (stamps.length === 0) return Number.POSITIVE_INFINITY;
  return Math.min(...stamps) - 1;
}

/** The index of the newest queued board that may be shown now, or `-1` for none.
 *
 * Boards before it are skipped, not replayed: several cues can finish between two renders, and
 * the player has already been told the story for every board they released. The queue is
 * ascending, so the scan stops at the first board still held. */
export function readyBoard(queue: readonly { seq: number }[], unlocked: number): number {
  let ready = -1;
  for (let i = 0; i < queue.length; i++) {
    const board = queue[i];
    if (board == null || board.seq > unlocked) break;
    ready = i;
  }
  return ready;
}

/** Which view the HAND row may be read from.
 *
 * The hand is deliberately not held with the board: a drawn card really is in it the moment the
 * push lands, and the draw ghost needs that to fly toward. That trade only works while both ends
 * describe the same player — and hotseat serves whichever seat is to act, so the push that ends a
 * turn also swaps the viewer. The authoritative hand then belongs to the person the held board is
 * still calling the opponent: the row under the old board fills with the new player's cards, the
 * turn draw is classified as the opponent's and flies to the far row, and the mask hides a card
 * in a hand it was never counting. There is no transition to animate between two different
 * people, so when the seats disagree the hand is held with everything else. */
export function handView<V extends { viewer: number }>(authoritative: V, presented: V): V {
  return authoritative.viewer === presented.viewer ? authoritative : presented;
}

/** How long a finished presentation rests before the hotseat board turns over to the other seat.
 *
 * Advancing the instant the queue empties is technically "after the animation", but there is no
 * beat in it: the last ghost of a turn-ending push lands and the entire board mirrors itself
 * ~20ms later (a draw ghost runs 420ms, the leave ghost beside it 440ms), so the card never
 * visibly arrives anywhere — it reads as the swap cutting the flight short. A seat swap is the
 * one board change that relocates everything at once, so it is the one that needs the card to be
 * seen at rest first. Only the swap waits; every other advance is immediate as before. */
export const SEAT_SWAP_SETTLE_MS = 420;

/** How far presentation has to give way when it falls behind. Order matters: everything
 * above `truncate` keeps the events in order and keeps their causality intact. */
export type Degradation =
  | { kind: "normal" }
  | { kind: "faster"; speed: number }
  | { kind: "dropDecorative" }
  | { kind: "truncate" };

// Backlog depth is counted in un-presented pushes, not cues: one opponent action is one
// push, and a turn-based game drains the queue on its own every time a turn ends.
const FASTER_AT = 2;
const DROP_DECORATIVE_AT = 5;
const TRUNCATE_AT = 12;

/** `backlog` counts pushes that landed while the board was still behind.
 *
 * A reconnect snapshot needs no special case: it is just another push, and when the queue
 * drains the board jumps to it — the only cost is a second of animation for a board state
 * that has since moved on. */
export function degradation({ backlog }: { backlog: number }): Degradation {
  if (backlog >= TRUNCATE_AT) return { kind: "truncate" };
  if (backlog >= DROP_DECORATIVE_AT) return { kind: "dropDecorative" };
  if (backlog >= FASTER_AT) return { kind: "faster", speed: 2 };
  return { kind: "normal" };
}

/** How long the board may stay behind before it stops waiting and jumps to the truth.
 *
 * The board never used to be able to hang: it rendered whatever arrived, and a renderer that
 * forgot to report only cost an animation. Holding it makes that same bug freeze the game, so
 * the hold gets a deadline.
 *
 * It MUST outlast every renderer's own fallback. The cut-in layer completes on `animationend`
 * and keeps a 9s watchdog for when that never arrives (a backgrounded tab, a lost event); a
 * shorter deadline here does not rescue anything — it pre-empts that watchdog and cancels the
 * whole queue first, so the cut-in, the lunge, the attack line and the deletion ghosts are all
 * discarded and the card simply blinks out. Shipping it at 8s did exactly that on every single
 * attack. Anything added here that waits on its own timer has to be counted in this number. */
export const HOLD_DEADLINE_MS = PRESENTATION_IDLE_CAP_MS + 3000;

/** The state as the table may act on it: `legal_actions` describes the seat that is to act and
 * nobody else, so when that seat is not the one this client plays (a bot table whose drive
 * dead-ended with the bot still to act) the list is the BOT's — offering it would submit the
 * bot's move as the player's. Returns the same object when the acting seat is the viewer. */
export function actionsForViewer(state: MatchState): MatchState {
  if (state.to_act === state.view.viewer) return state;
  return { ...state, legal_actions: [], action_costs: [] };
}
