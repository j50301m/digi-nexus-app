// The transport contract the battle table consumes. Both transports — local hotseat
// (TanStack Query over HTTP) and online (WebSocket push) — produce this same shape, so
// MatchView/BattleTable/MoveLayer/CutInLayer/DecisionModal never know which one is live.
import type { Action, Answer, CardDisplay, ClientEvent, LogEntry, MatchState } from "../../types";

/** The presentation layer's completion feedback, as two separate waits — because the two
 * drivers need different ones and fusing them deadlocked the replay for a year.
 *
 * `waitPlanned` is the view's ack that it has turned the caller's latest PUSH into cues. Only a
 * driver that pushed state needs it, and only if it arms the waiter BEFORE the push re-renders:
 * the view drains these waiters from a layout effect keyed on `nonce`, and every layout effect
 * of a commit runs before any passive effect of it. A driver that arms one afterwards — the
 * replay's autoplay, keyed on its own cursor — waits for a drain that needs a nonce change,
 * which needs the advance this very wait is blocking. Its only exit was the 11s idle cap, on
 * every single frame.
 *
 * `waitIdle` is the runner alone: every queued cut-in, board move, attack line and spotlight
 * has completed. A driver that OWNS the frame it is showing wants this one by itself — its
 * frame was planned in the same commit, one layout effect before it ran.
 *
 * Compose them (`waitPushPresented`) when you pushed; take `waitIdle` alone when you didn't.
 *
 * Neither wait carries a watchdog. Every renderer already fuses itself with a timer rather than
 * relying on `animationend`, and above them `MatchView`'s `HOLD_DEADLINE_MS` re-arms on each cue
 * transition — so a genuinely stuck layer is caught there, and its `gate.cancel()` drains these
 * waiters on the way out. A second watchdog down here bought nothing and could only ever fire
 * on a healthy sequence, letting the cursor run ahead of the animation still playing. */
export interface PresentationGate {
  waitPlanned: () => Promise<void>;
  waitIdle: () => Promise<void>;
}

/** Wait out the presentation for a push you JUST made, arming the ack synchronously — before
 * the push re-renders. The runner's queue is meaningless until the view has planned that push:
 * sampling it first reads "nothing pending" and skips the animation entirely. */
export const waitPushPresented = (gate: PresentationGate): Promise<void> =>
  gate.waitPlanned().then(() => gate.waitIdle());

export interface MatchController {
  /** The authoritative state for the seat this client watches (undefined while loading). */
  state: MatchState | undefined;
  /** Monotonic, advances once per committed step — keys animations (MoveLayer/CutIn). */
  nonce: number;
  /** Online presentation may catch up to newer verified game state. */
  allowAnimationCatchUp?: boolean;
  /** Display data is invalidated independently of the committed board and animation cursor. */
  textReviewRequired?: boolean;
  /** The accumulated game log (append-only, seq-filtered). */
  log: { entries: LogEntry[]; cards: Record<string, CardDisplay>; text_review_required?: boolean };
  /** True while an action/answer is in flight (UI disables inputs). */
  pending: boolean;
  /** Transport synchronization blocks input without claiming an action is resolving. */
  inputBlocked?: boolean;
  /** The opponent (bot replay in progress, or the PvP opponent's turn/choice) is acting —
   * the waiting UI reads "waiting for opponent"; own-submit resolution stays "resolving". */
  waitingOpponent?: boolean;
  /** Events already delivered by the CURRENT uncommitted action (paused mid-resolution).
   * Feeds the log's "in progress" section — the server log records committed actions only,
   * so without this an opponent action pausing on OUR decision is invisible in the log. */
  inFlight?: ClientEvent[];
  /** Re-pull the authoritative state (pokes the server's stranded-bot heal). */
  refetch?: () => void;
  /** MatchView registers the mounted presentation layer here (null on unmount) — explicit
   * threading, no module-level singleton. Transports without step pacing may omit it. */
  attachPresentation?: (gate: PresentationGate | null) => void;
  /** A submit error to surface inline (already human-readable / localized). */
  inputError: string | null;
  onAct: (a: Action) => void;
  onAnswer: (a: Answer) => void;
}
