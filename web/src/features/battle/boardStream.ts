// Reading the board stream a push carries — and refusing to guess when it does not add up.
//
// The stream is an optimisation on top of an authority that never moves: the server's per-seat
// masked view. So this file's job is not "apply patches", it is "decide whether we are still in
// step with the server". Three ways we can be out:
//
//   - the push claims a base board we are not holding  → we missed a push entirely;
//   - the deltas do not cover base+1 … seq-1 in order  → one went missing or was reordered;
//   - a rebuilt board does not match the server's hash → we applied one wrong.
//
// All three mean the same thing: the board on screen, the log beside it and the animation queue
// driving both are describing a game state the server never produced. The answer is always to
// re-fetch a full snapshot, never to squint at it and carry on — a board that is only probably
// right is the bug class exists to remove, not a smaller version of it.
import type { BoardDelta, MatchState, PlayerView } from "../../types";
import { boardHash, rebuildBoard } from "./boardDelta";
import { readyBoard } from "./presentedView";

export type DesyncReason = "missed-push" | "broken-chain" | "bad-board";

/** One board the push passed through, ready to present. */
export interface BoardStep {
  seq: number;
  /** How many of the push's delivered events had landed on this board. */
  eventsLen: number;
  kind: BoardDelta["kind"];
  view: PlayerView;
}

export type StreamOutcome =
  | { kind: "boards"; boards: BoardStep[]; seq: number }
  | { kind: "desync"; reason: DesyncReason };

type StreamPush = Pick<MatchState, "view" | "board_seq" | "board_base_seq" | "board_deltas">;

/** The intermediate boards this push carries, or the reason we cannot trust it.
 *
 * `held` is the board seq this client is currently standing on (`null` before the first push).
 * The returned `seq` is what it becomes. */
export function readBoardStream(held: number | null, push: StreamPush): StreamOutcome {
  const seq = push.board_seq ?? 0;
  // A server that sends no stream at all (or a payload from before this existed): the push's
  // `view` is still the whole truth, there is simply nothing to step through.
  if (seq === 0) return { kind: "boards", boards: [], seq: held ?? 0 };

  const base = push.board_base_seq ?? 0;
  const deltas = push.board_deltas ?? [];
  // Base 0 = "I claim no predecessor": a snapshot. It RE-BASES the client — whatever it held is
  // replaced, which is exactly what makes re-fetching a working recovery.
  if (base !== 0 && held != null && base !== held) return { kind: "desync", reason: "missed-push" };

  const expected = base === 0 ? deltas.length : Math.max(0, seq - base - 1);
  if (deltas.length !== expected) return { kind: "desync", reason: "broken-chain" };

  const boards: BoardStep[] = [];
  for (let i = 0; i < deltas.length; i++) {
    const delta = deltas[i];
    if (!delta) return { kind: "desync", reason: "broken-chain" };
    // Every delta patches the push's own `view`; they are independent, so a gap in the seqs is
    // the only way a missing one can show, and it always does.
    if (delta.base_seq !== seq) return { kind: "desync", reason: "broken-chain" };
    if (base !== 0 && delta.seq !== base + 1 + i) return { kind: "desync", reason: "broken-chain" };
    const { board, verified } = rebuildBoard(push.view, delta);
    if (!verified) return { kind: "desync", reason: "bad-board" };
    boards.push({ seq: delta.seq, eventsLen: delta.events_len, kind: delta.kind, view: board });
  }
  return { kind: "boards", boards, seq };
}

export function isPresentationSnapshot(state: MatchState): boolean {
  return state.board_base_seq === 0 && !state.board_deltas?.length && !state.events?.length &&
    !state.steps_committed && !state.bot_steps?.length && !state.handover;
}

/** Only presentation metadata may change without a new delivery identity. */
export function samePresentation(previous: MatchState, next: MatchState): boolean {
  const facts = (state: MatchState) => [state.match_id, state.board_seq, state.board_base_seq,
    state.board_deltas, state.events, state.pending_attack, state.handover, state.decision,
    state.to_act, state.pending_chooser, state.pending_intent, state.legal_actions, state.action_costs];
  return boardHash(previous.view) === boardHash(next.view) && JSON.stringify(facts(previous)) === JSON.stringify(facts(next));
}

/** Which board each of a push's delivered events landed on, by event index.
 *
 * The first board that has the event fully landed on it; past the last such board, the push's own
 * final board (a paused run settles no further). This is the join between a story and a board: the
 * cue telling event i holds board `eventBoards[i]` back until it finishes, so the board on which a
 * departing card is GONE cannot be on screen until the ghost carrying it away has flown. That is
 * the invariant ("a card that has left never stands back up") stated where it belongs —
 * in the board stream, rather than in a set of cards the renderer remembers to keep hiding. */
export function eventBoards(
  eventCount: number,
  boards: readonly BoardStep[],
  finalSeq: number,
): number[] {
  const out: number[] = [];
  for (let i = 0; i < eventCount; i++) {
    out.push(boards.find((b) => b.eventsLen > i)?.seq ?? finalSeq);
  }
  return out;
}

/** Which board each cue of a planned batch holds, by cue id.
 *
 * A cue that carries an event of its own arrives already stamped with that event's board. One that
 * does not — a cut-in, a turn announcement — takes the board of the cue before it: an announcement
 * holds the board where it already is, and never releases the board its own successor is about to
 * explain. `heldBefore` is the board on screen when the batch was planned. */
export function cueBoards(
  batch: readonly { id: number; stamp?: number }[],
  heldBefore: number,
): Map<number, number> {
  const out = new Map<number, number>();
  let carried = heldBefore;
  for (const cue of batch) {
    const stamp = cue.stamp ?? carried;
    out.set(cue.id, stamp);
    carried = stamp;
  }
  return out;
}

/** The boards waiting to be shown, plus the freeze that stops them.
 *
 * One object, held in a ref, because the two halves of a React commit must agree. The desync is
 * noticed in one LAYOUT effect and the board advances in another LAYOUT effect of the same commit
 * — they are ordered only by declaration order, with no render in between — so a `useState` freeze
 * flag is still `false` when the advance runs, and the board jumps to the very push whose stream
 * was just refused, underneath a panel that says the table is paused. That was shipped once;
 * making the queue and the freeze the same synchronous object is what stops it coming back, since
 * there is no second flag to reach for.
 *
 * The React state beside this exists only to RENDER the placeholder. Nothing decides anything
 * from it.
 */
export function createBoardTrack<S>() {
  let queue: { seq: number; state: S }[] = [];
  let held: number | null = null;
  let frozen = false;
  return {
    /** The board-stream position this client stands on (`null` before the first push). */
    get heldSeq(): number | null {
      return held;
    },
    /** Whether presentation is frozen waiting for a full snapshot. */
    get resyncing(): boolean {
      return frozen;
    },
    get depth(): number {
      return queue.length;
    },
    /** The stream did not add up: drop everything queued and stop advancing until a snapshot
     *  re-bases us. `held` is cleared so the snapshot is accepted whatever it claims. */
    desync(): void {
      queue = [];
      held = null;
      frozen = true;
    },
    /** A push (or snapshot) verified: adopt its position and lift any freeze. */
    accept(seq: number): void {
      held = seq;
      frozen = false;
    },
    push(board: { seq: number; state: S }): void {
      queue.push(board);
    },
    /** Refresh metadata identity without replaying an unchanged verified board. */
    replaceState(previous: S, next: S): void {
      queue = queue.map(entry => entry.state === previous ? { ...entry, state: next } : entry);
    },
    /** Drop the queue without lifting the freeze (truncation / the hold deadline). */
    clear(): void {
      queue = [];
    },
    /** Index of the newest queued board that may be shown now, or `-1`. */
    ready(unlocked: number): number {
      return readyBoard(queue, unlocked);
    },
    at(index: number): { seq: number; state: S } | undefined {
      return queue[index];
    },
    /** Consume everything up to and including `index`. */
    take(index: number): void {
      queue = queue.slice(index + 1);
    },
    /** The seat of the newest queued board, or `fallback` when nothing is queued. */
    tailViewer(fallback: number, viewerOf: (state: S) => number): number {
      const tail = queue[queue.length - 1];
      return tail ? viewerOf(tail.state) : fallback;
    },
  };
}
