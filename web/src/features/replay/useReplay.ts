import { matchResult } from "../../lib/matchResult";
// Replay playback. A frozen replay is a list of full-information frames; this hook
// holds a cursor over them and synthesizes, for the current frame, the SAME `MatchState` +
// `MatchController` shape a live match produces — so `MatchView` renders a replay frame exactly
// like a live step (board + event animations + cut-ins + log), with zero board-renderer changes.
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { getReplay } from "../../api/replays";
import type { BoardDelta, LogEntry, GameResult, MatchState, PlayerView, ReplayFrame } from "../../types";
import { applyDelta, boardHash } from "../battle/boardDelta";
import { trace } from "../battle/presentationTrace";
import type { MatchController, PresentationGate } from "../battle/controller";

/** Reduced-motion pace (no cut-ins fire then; nothing to wait for) — a brisk fixed step. */
const REDUCED_FRAME_MS = 350;

const noop = () => {};

/** Where each frame's boards sit in one monotone numbering across the whole replay.
 *
 * A frozen frame carries no match-wide sequence — it does not need one, since nothing can go
 * missing between two frames of a file — so the viewer assigns it. Monotone across frames (rather
 * than restarting at each) so a board number the table has already shown never comes round again
 * while its queue is still draining. `starts[i]` is frame i's FIRST intermediate board; the frame's
 * own board is `starts[i] + boards.length`. Numbering begins at 1: `0` is the wire's "no stream". */
function boardSeqStarts(frames: readonly ReplayFrame[]): number[] {
  const starts: number[] = [];
  let next = 1;
  for (const f of frames) {
    starts.push(next);
    next += (f.boards?.length ?? 0) + 1;
  }
  return starts;
}

/** The frame's frozen intermediate boards in the shape a live push carries them.
 *
 * `base_seq` on every delta is the frame's own board (they are independent patches on it, exactly
 * as live), and the push claims `board_base_seq: 0` — "no predecessor" — because a seek may land
 * anywhere; that is the same re-base a live snapshot sends, so the reader accepts it instead of
 * reading a jump as a missed push.
 *
 * Display orientation is applied by the renderer; stored boards keep their hashes.
 *
 * The check runs on BOTH paths on purpose, even though the table would repeat it. The table's
 * answer to a board it cannot verify is the LIVE one: freeze presentation and ask the server for a
 * full snapshot. A replay has no server — its `refetch` is a no-op — so that path would leave the
 * viewer under a "re-syncing…" panel describing something that cannot happen here, until the hold
 * deadline expires. Catching it in the frame instead degrades the frame to a single board, which
 * is exactly what a replay did before it carried a stream. */
function frameDeltas(frame: ReplayFrame, start: number): BoardDelta[] {
  const stored = frame.boards ?? [];
  const finalSeq = start + stored.length;
  const out: BoardDelta[] = [];
  for (let i = 0; i < stored.length; i++) {
    const b = stored[i];
    if (!b) {
      trace("board", `frame ${frame.seq}: frozen board ${i} missing — playing the frame as one board`);
      return [];
    }
    const head = { seq: start + i, base_seq: finalSeq, events_len: b.events_len, kind: b.kind };
    const board = applyDelta(frame.board, b.patch) as PlayerView;
    if (boardHash(board) !== b.board_hash) {
      trace("board", `frame ${frame.seq}: frozen board ${i} failed its hash — playing the frame as one board`);
      return [];
    }
    out.push({ ...head, patch: b.patch, board_hash: b.board_hash });
  }
  return out;
}

export interface ReplayUi {
  isLoading: boolean;
  loadError: unknown;
  player0Name: string;
  player1Name: string;
  /** The recorded winner, available even when the replay carries no frames (a match
   * that ended before its opening committed) — so the viewer can state the outcome instead of
   * claiming the replay doesn't exist. */
  winner: number | null;
  result: GameResult | null;
  /** The current frame index, clamped to the valid range. */
  cursor: number;
  frameCount: number;
  playing: boolean;
  pauseAtStage: boolean;
  speed: number;
  flipped: boolean;
  /** Changes only on discontinuous seek/orientation resets, remounting presentation layers. */
  presentationEpoch: number;
  /** The synthesized state for the current frame (undefined while loading). */
  state: MatchState | undefined;
  /** The no-op controller (replay is non-interactive) MatchView consumes. */
  controller: MatchController;
  goTo: (i: number) => void;
  step: (delta: number) => void;
  togglePlay: () => void;
  setSpeed: (s: number) => void;
  toggleFlip: () => void;
}

export function useReplay(id: string | undefined): ReplayUi {
  const { t, i18n } = useTranslation();
  const lang = i18n.language;

  const {
    data: detail,
    isLoading,
    error,
  } = useQuery({
    queryKey: ["replay", id, lang],
    queryFn: () => getReplay(id as string, lang),
    enabled: !!id,
    refetchOnWindowFocus: false,
  });

  const frameCount = detail?.frames.length ?? 0;
  const lastIdx = Math.max(0, frameCount - 1);
  const playback = useRef({ id, version: 0 });
  if (playback.current.id !== id) playback.current = { id, version: playback.current.version + 1 };
  const [cursor, setCursor] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [pauseAtStage, setPauseAtStage] = useState(false);
  const [speed, setSpeed] = useState(1);
  const [flipped, setFlipped] = useState(false);
  const [presentationEpoch, setPresentationEpoch] = useState(0);
  // MatchView registers its presentation coordinator here, so autoplay advances a
  // frame only once that frame's animations (cut-ins/ghosts/spotlight/flash) have finished —
  // the same closed loop the live bot replay uses, instead of a blind fixed timer.
  const presentation = useRef<PresentationGate | null>(null);
  const attachPresentation = useCallback((gate: PresentationGate | null) => {
    presentation.current = gate;
  }, []);

  // A freshly-loaded replay starts at frame 0, paused.
  useEffect(() => {
    playback.current.version += 1;
    setCursor(0);
    setPlaying(false);
    setPauseAtStage(false);
    setPresentationEpoch((epoch) => epoch + 1);
  }, [detail?.id]);

  const goTo = (i: number) => {
    const next = Math.max(0, Math.min(i, lastIdx));
    if (next === cursor) return;
    playback.current.version += 1;
    setPauseAtStage(false);
    setPresentationEpoch((epoch) => epoch + 1);
    setCursor(next);
  };
  const step = (delta: number) => goTo(cursor + delta);
  const togglePlay = () => {
    playback.current.version += 1;
    setPauseAtStage(playing);
    // Pressing play at the end restarts from the beginning.
    if (!playing && cursor >= lastIdx) {
      setPresentationEpoch((epoch) => epoch + 1);
      setCursor(0);
    }
    setPlaying((p) => !p);
  };
  const toggleFlip = () => {
    setFlipped((f) => !f);
  };

  // Autoplay: advance to the next frame once THIS frame's presentation has finished playing,
  // not on a fixed timer — await the coordinator's `waitIdle` (all animation layers idle). So a
  // cut-in is never cut short by the next frame (the field complaint, worst in replay). Reduced
  // motion keeps a brisk fixed step (no cut-ins fire).
  useEffect(() => {
    if (!playing || frameCount === 0) return;
    if (cursor >= lastIdx) {
      setPlaying(false);
      return;
    }
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const identity = playback.current;
    const version = identity.version;
    let cancelled = false;
    const timers: number[] = [];
    const sleep = (ms: number) =>
      new Promise<void>((r) => timers.push(window.setTimeout(r, ms)));
    (async () => {
      {
        // `waitIdle` ALONE — deliberately not `waitPushPresented`. This driver owns the cursor,
        // so the frame it is waiting on was planned by MatchView's layout effect one step
        // earlier in this same commit; there is no push to acknowledge. Asking for the ack here
        // arms a waiter the nonce-keyed flush has already swept past, and the next flush needs a
        // nonce change — which needs the advance this wait is blocking. That cycle made every
        // frame cost the full cap below, whatever it had to show. See `PresentationGate`.
        //
        // And no watchdog: a stuck layer is caught by MatchView's board deadline, whose
        // `gate.cancel()` resolves this wait on the way out. Racing a timer here instead would
        // advance the cursor while the frame was still animating — the log and the counter ahead
        // of the board — which is the failure it was supposed to prevent.
        await presentation.current?.waitIdle();
      }
      if (reduced) await sleep(REDUCED_FRAME_MS);
      if (cancelled || playback.current !== identity || identity.version !== version) return;
      setCursor((c) => Math.min(c + 1, lastIdx));
    })();
    return () => {
      cancelled = true;
      timers.forEach((t) => window.clearTimeout(t));
    };
    // `speed` is intentionally NOT a dep: pacing follows the (speed-scaled) animation layers,
    // not this effect — a mid-frame speed change should not cancel/restart the current wait.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [playing, cursor, frameCount, lastIdx, presentationEpoch, detail?.id]);

  const clamped = Math.min(cursor, lastIdx);

  // One monotone board numbering for the whole replay, computed once per loaded replay.
  const starts = useMemo(() => boardSeqStarts(detail?.frames ?? []), [detail]);

  // The current frame as a live-shaped MatchState: full-info board, the frame's events to
  // animate the transition in, the frozen board stream (— so the table steps through the
  // turn the way it did live instead of jumping once per frame), and (only on the final frame) the
  // winner so the win banner / victory cut-in fire once, at the end.
  const state: MatchState | undefined = useMemo(() => {
    if (!detail || frameCount === 0) return undefined;
    const frame = detail.frames[clamped];
    const isLast = clamped === lastIdx;
    const view = frame.board;
    const start = starts[clamped] ?? 1;
    const deltas = frameDeltas(frame, start);
    return {
      match_id: detail.id,
      to_act: view.turn,
      view,
      board_seq: start + (frame.boards?.length ?? 0),
      // A seek lands anywhere, so a frame never claims to continue from the one before it.
      board_base_seq: 0,
      board_deltas: deltas,
      decision: null,
      pending_attack: false,
      legal_actions: [],
      pending_chooser: null,
      pending_intent: null,
      winner: isLast ? detail.winner : null,
      result: isLast ? matchResult(detail) : null,
      cards: detail.cards,
      events: frame.events,
    };
  }, [detail, clamped, lastIdx, frameCount, starts]);

  // The log grows to the cursor — every frame so far as a LogEntry. `nonce = cursor` makes
  // MatchView animate exactly once per frame (a live step bumps the nonce the same way).
  const controller: MatchController = useMemo(() => {
    const entries: LogEntry[] = (detail?.frames ?? []).slice(0, clamped + 1).map((f) => ({
      seq: f.seq,
      turn_count: f.turn_count,
      actor: f.actor,
      action: f.action ?? null,
      events: f.events,
    }));
    return {
      state,
      textReviewRequired: detail?.text_review_required,
      nonce: clamped,
      log: { entries, cards: detail?.cards ?? {} },
      // Not "pending": nothing is resolving. `pending` drives the "resolving…" spinner and the
      // board-input lock, and a replay is neither — it is finished, and non-interactive because
      // there is nobody to act, not because a request is in flight. Saying `true` here left the
      // spinner lit for the whole replay, which is exactly what "the viewer froze" looks like.
      pending: false,
      inputError: null,
      onAct: noop,
      onAnswer: noop,
      attachPresentation,
    };
  }, [detail, clamped, state, attachPresentation]);

  return {
    isLoading,
    loadError: error,
    player0Name: detail?.player0_deleted ? t("replay.deletedPlayer") : detail?.player0_name ?? "",
    player1Name: detail?.player1_deleted ? t("replay.deletedPlayer") : detail?.player1_name ?? "",
    winner: detail?.winner ?? null,
    result: detail ? matchResult(detail) : null,
    cursor: clamped,
    frameCount,
    playing,
    pauseAtStage,
    speed,
    flipped,
    presentationEpoch,
    state,
    controller,
    goTo,
    step,
    togglePlay,
    setSpeed,
    toggleFlip,
  };
}
