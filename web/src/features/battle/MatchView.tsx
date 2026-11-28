import { arrivalLayout } from "../../lib/arrivalLayout";
import { matchResult } from "../../lib/matchResult";
import { CARD_TEXT_REVIEW_REQUIRED, retryErrorKey } from "../../lib/serverError";
// The battle screen, transport-agnostic: renders whatever MatchController state it is given.
// Both /play/:matchId (local HTTP) and /online/:matchId (WebSocket) mount this; loading /
// connection error states stay in the pages (they differ per transport).
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import type { ClientEvent, MatchState, PlayerView } from "../../types";
import BattleTable, { handCountOf } from "./BattleTable";
import ConcedeButton from "./ConcedeButton";
import EndBattleButton from "./EndBattleButton";
import SettingsActions from "../../components/SettingsActions";
import DecisionModal from "./DecisionModal";
import CardOrderDecision from "./CardOrderDecision";
import { causeOf } from "./cause";
import { BattleHoverProvider } from "./HoverDetail";
import EventSpotlight from "./EventSpotlight";
import GameLog from "./GameLog";
import { isBreedingMove, isGated } from "./cutins";
import { breedingChoiceLabels, buildIidTop, handNumbers } from "./format";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";
import { usePresentation } from "./presentation";
import { createPresentationPlanner, insertBarrier, isTurnDrawCue } from "./presentationPlan";
import type { PresentationCue } from "./presentationPlan";
import {
  degradation,
  handView,
  HOLD_DEADLINE_MS,
  SEAT_SWAP_SETTLE_MS,
  unlockedBoard,
  actionsForViewer,
} from "./presentedView";
import { createBoardTrack, cueBoards, eventBoards, readBoardStream, samePresentation, isPresentationSnapshot } from "./boardStream";
import { trace } from "./presentationTrace";
import { resolveMotion, projectPeeling } from "./motionState";
import { stepFailureKey, type TableFacts } from "./stepFailure";
import type { MatchController } from "./controller";

/** What the board looked like before and after an advance — the counts a player watches (deck,
 * trash, security, hand) plus which seat is at the bottom, so a "the trash never went up" report
 * can be read straight off the trace instead of re-derived. */
function traceAdvance(from: MatchState, to: MatchState, why: string): void {
  const counts = (s: MatchState) =>
    s.view.players
      .map((p, i) => `p${i}{deck:${p.deck_count ?? "?"} trash:${p.trash?.length ?? "?"} sec:${p.security_count ?? "?"}}`)
      .join(" ");
  trace("board", `advance (${why}) seat ${from.view.viewer}->${to.view.viewer}  ${counts(from)}  =>  ${counts(to)}`);
}

function inputErrorText(
  message: string | null,
  state: MatchState,
  table: TableFacts,
  t: (k: string, o?: Record<string, string>) => string,
): string | null {
  if (message === CARD_TEXT_REVIEW_REQUIRED) return t("play.cardTextReviewRequired");
  const retry = retryErrorKey(message);
  if (retry) return t(retry);
  const key = stepFailureKey(message, state, table);
  // A dead board's sentence points at the exit control beside it, so it has to name that control
  // by the label the button is actually wearing.
  return key ? t(key, { endBattle: t("play.endBattle") }) : message;
}

/** Both seats named — the "A vs B" label renders only as a complete pair. */
function bothNamed(names: Record<number, string> | undefined, viewer: number): boolean {
  return names?.[viewer] != null && names?.[1 - viewer] != null;
}

/** Engine phase → cut-in key. Only Breeding and Main announce: Unsuspend / Draw are
 * housekeeping the player can't act on, and they also surfaced as spurious cut-ins on the
 * §5-2 mulligan frames (phase stays Unsuspend while the deciding `turn` flips). */
const PHASE_CUTIN: Record<string, string> = {
  Breeding: "breeding",
  Main: "main",
};

function MatchPresentation({
  controller,
  state,
  statusHint,
  inputNotice,
  exitAction,
  names,
  spectator,
  standalone,
  onConcede,
  onEndBattle,
  cutInSpeed,
  pauseAtStage = false,
  flipped = false,
}: {
  controller: MatchController;
  /** The non-null state (pages render their own loading/error before mounting this). */
  state: MatchState;
  /** Transport-specific turn-state note (⏳ opponent deciding / ✓ mulligan locked),
   * shown in the centre HUD bar in place of the default "waiting for opponent" text. */
  statusHint?: React.ReactNode;
  inputNotice?: React.ReactNode;
  /** Overrides the result overlay's exit control (online: leave to the lobby with
   * its state-clearing side effect). Unset = the default Link to /play. */
  exitAction?: { label: string; onClick: () => void };
  /** Seat-indexed member display names (online,; replay,). */
  names?: Record<number, string>;
  /** Replay: there is no "you" — show the winner by name, not "You win/lose". */
  spectator?: boolean;
  /** Nobody else will move this table: hot-seat, bot, playground. Online (an opponent still to
   * act) and replay (more tape) pass `false`. Required, and not derived from `onEndBattle`:
   * which control is on screen is a different question from whether the board can still move. */
  standalone: boolean;
  /** Surrender the given seat (hotseat: whoever is acting; online passes its own fixed seat
   * regardless of the argument). Unset for replay (no button). */
  onConcede?: (seat: number) => void;
  /** #22 hotseat/bot only: abandon the match without recording it. Unset for online/replay. */
  onEndBattle?: () => void;
  /** Replay playback factor — cut-ins drain their queue this much faster so 2× playback
   * doesn't leave them lagging ever further behind the board. */
  cutInSpeed?: number;
  pauseAtStage?: boolean;
  flipped?: boolean;
}) {
  const { t } = useTranslation();
  const { nonce, log, pending, inputError, onAct, onAnswer } = controller;

  // One event planner owns attack gating/transactions and one runner owns every
  // cross-renderer dependency. Layers receive only runner-released cues.
  // The presentation queue does NOT lock input: it orders what the player SEES (modal holds,
  // verdict overlay), while a decision the engine is paused on can be answered — and a next
  // action submitted — the moment the player wants to. Freezing every control (including the
  // decision dialog's options) for the whole cue drain read as the game hanging.
  const [displayFlipped, setDisplayFlipped] = useState(flipped);
  const orientationPending = flipped !== displayFlipped;
  const gate = usePresentation(pauseAtStage || orientationPending);
  const presentationStage = gate.stageId;
  const stagePaused = (pauseAtStage || orientationPending) && gate.active.length === 0 && gate.pending.length > 0;
  useLayoutEffect(() => {
    if (orientationPending && gate.active.length === 0) setDisplayFlipped(flipped);
  }, [orientationPending, flipped, gate.active.length]);
  const planner = useRef(createPresentationPlanner()).current;
  const attach = controller.attachPresentation;
  // A driver that PUSHED state must not sample the runner before this view has planned that
  // push — TanStack Query notifies subscribers on a setTimeout(0) macrotask, and nothing
  // guarantees that beats the driver's next animation frame. Explicit handshake: waiters armed
  // synchronously after the push resolve only once the orchestration pass below has run (the
  // flush effect fires AFTER it, same deps, later declaration order).
  //
  // The ack is handed over as its OWN method rather than folded into `waitIdle`, because a
  // waiter armed after that flush is never drained: the next flush needs a nonce change, which
  // needs the advance the waiter is blocking. The replay PAGE's autoplay is exactly that shape
  // and paid the full idle cap on every frame until it stopped asking for the ack. (The two
  // are easy to confuse — the hotseat's bot "replay" is a push driver and does need it.)
  const planWaiters = useRef<(() => void)[]>([]);
  const waitPlanned = useCallback(
    () => new Promise<void>((resolve) => planWaiters.current.push(resolve)),
    [],
  );
  useEffect(() => {
    attach?.({ waitPlanned, waitIdle: gate.waitIdle });
    return () => {
      attach?.(null);
      const waiters = planWaiters.current;
      planWaiters.current = [];
      waiters.forEach((resolve) => resolve());
    };
  }, [attach, gate.waitIdle, waitPlanned]);
  const prevView = useRef<{ phase: string; turn: number; winner: number | null; finished: boolean } | null>(null);
  const [cutBusy, setCutBusy] = useState(false);
  const [resultHidden, setResultHidden] = useState(false);
  const reduced = usePrefersReducedMotion();
  useLayoutEffect(() => {
    if (reduced) setCutBusy(false);
  }, [reduced]);
  // The dialog waits for the board to catch up (`caughtUp` below) — one rule where four
  // hand-written holds used to sit (a cut-in busy flag, a queued-cut-in flag, an
  // opponent-spotlight flag and a keyword-spotlight flag). The player sees WHAT fired, and the
  // board it happened on, before being asked what to do about it.
  //
  const causeCard = causeOf(state);
  const verdictPending = gate.pending.some(
    (cue) =>
      cue.kind === "cutin" &&
      (cue.fire.key === "victory" || cue.fire.key === "defeat"),
  );
  const lastOrchNonce = useRef<number | null>(null);
  const wireSequence = useRef<number | null>(null);
  const lastOrchState = useRef<MatchState | null>(null);
  const snapshot = isPresentationSnapshot(state);
  useLayoutEffect(() => {
    if (lastOrchState.current === state && lastOrchNonce.current === nonce) return;
    const sameNonce = lastOrchNonce.current === nonce;
    const previousDelivery = lastOrchState.current;
    lastOrchNonce.current = nonce;
    lastOrchState.current = state;
    if (snapshot) {
      gate.cancel();
      planner.reset();
      track.clear();
      track.accept(state.board_seq ?? 0);
      wireSequence.current = state.board_seq || null;
      cueStamp.current = new Map();
      eventStamp.current = new WeakMap();
      setSyncing(false);
      const verdict = matchResult(state);
      prevView.current = { phase: state.view.phase, turn: state.view.turn,
        winner: verdict?.kind === "win" ? verdict.player : null, finished: verdict != null };
      return;
    }
    if (sameNonce) {
      if (previousDelivery && samePresentation(previousDelivery, state)) {
        track.replaceState(previousDelivery, state);
        setPresented(previous => previous === previousDelivery ? state : previous);
      } else {
        gate.cancel();
        planner.reset();
        track.desync();
        setSyncing(true);
        controller.refetch?.();
      }
      return;
    }
    // The boards this push passed through, and the proof it continues from the one we
    // hold. A stream that does not add up means this client's board, log and animation queue are
    // describing a game the server never produced — freeze and re-fetch, never carry on because
    // it "looks about right".
    const heldBefore = track.heldSeq;
    const holdingViewer = track.tailViewer(presentedRef.current.view.viewer, (b) => b.view.viewer);
    const outgoing = state.view.viewer !== holdingViewer && state.handover?.view.viewer === holdingViewer
      ? state.handover : null;
    const legacy = !state.board_seq;
    const received = readBoardStream(wireSequence.current, outgoing ? { ...state, ...outgoing } : state);
    const stream = received.kind === "boards" && legacy ? { ...received, seq: (heldBefore ?? 0) + 1 } : received;
    if (stream.kind === "desync") {
      trace("board", `DESYNC (${stream.reason}) at seq ${heldBefore ?? "-"} — re-syncing`);
      gate.cancel();
      planner.reset();
      cueStamp.current = new Map();
      track.desync();
      setSyncing(true);
      controller.refetch?.();
      return;
    }
    const wasResyncing = track.resyncing;
    track.accept(stream.seq);
    wireSequence.current = legacy ? null : stream.seq;
    if (wasResyncing) setSyncing(false);
    // Only exact server projections may bridge seats; older deliveries keep the whole-push hold.
    const boards = outgoing || state.view.viewer === holdingViewer ? stream.boards : [];
    for (const b of boards) {
      // `board_seq` is overwritten so the table can tell WHICH board it is showing (MoveLayer
      // rotates its anchor snapshot on it). Everything else rides the push unchanged — the
      // decision and legal actions stay gated on `caughtUp`, which is identity-based.
      track.push({ seq: b.seq, state: { ...state, view: b.view, board_seq: b.seq } });
    }
    // The push's own board, ALWAYS queued — by identity, presenting this one is what `caughtUp`
    // means. A push that carried no intermediate boards queues just this one and it is released
    // when the whole push has been told: the legacy whole-push rule, falling out of the
    // same machinery instead of living beside it as a second path.
    if (outgoing) track.push({ seq: stream.seq, state: { ...state, view: outgoing.view } });
    track.push({ seq: stream.seq, state });
    const evs = state.events ?? [];
    const evBoards = eventBoards(evs.length, boards, stream.seq);
    for (let i = 0; i < evs.length; i++) {
      const ev = evs[i];
      if (ev == null) continue;
      eventStamp.current.set(ev, evBoards[i] ?? stream.seq);
    }
    const stampOf = (ev: ClientEvent) => eventStamp.current.get(ev);
    const stampCues = (batch: PresentationCue[]) => {
      const release = cueBoards(batch, legacy ? stream.seq : heldBefore ?? 0);
      for (const cue of batch) {
        const seq = release.get(cue.id) ?? stream.seq;
        cueStamp.current.set(cue.id, seq);
        cue.stage ??= seq;
      }
    };
    const v = state.view;
    const verdict = matchResult(state);
    const winner = verdict?.kind === "win" ? verdict.player : null;
    const finished = verdict != null;
    const chooser = state.decision?.chooser ?? state.pending_chooser ?? null;
    const announceable = chooser == null || chooser === v.turn;
    const prev = prevView.current;
    if (!prev) {
      prevView.current = { phase: v.phase, turn: v.turn, winner, finished };
      planner.reset();
      return;
    }
    if (reduced) {
      gate.cancel();
      planner.reset();
      prevView.current = { phase: v.phase, turn: v.turn, winner, finished };
      return;
    }
    if (prev.finished) {
      prevView.current = { phase: v.phase, turn: v.turn, winner, finished };
      return;
    }
    const side = (p: number): "you" | "opp" => (p === holdingViewer ? "you" : "opp");
    // A turn change is not an event, so the new turn's opening draw arrives inside the same batch
    // as the previous turn's last effects. Tell the planner to keep it in a cue of its own; the
    // announcement is then slotted between the two below.
    const turnChanged = announceable && prev.turn !== v.turn;
    const cues = planner.plan({
      events: state.events ?? [],
      gated: isGated(state),
      viewer: holdingViewer,
      viewerOwnsIid: (iid) => presentedRef.current.view.players[holdingViewer]?.battle.some((card) => card.iid === iid) ?? false,
      isolateDrawFor: turnChanged ? v.turn : undefined,
      stampOf: state.board_seq ? stampOf : undefined,
    });
    const eventCueIds = () => cues.map((cue) => cue.id);
    if (prev.winner == null && winner != null) {
      cues.push(
        planner.cutIn(
          {
            key: winner === v.viewer ? "victory" : "defeat",
            style: "slash",
            side: "neutral",
          },
          eventCueIds(),
        ),
      );
      stampCues(cues);
      gate.enqueue(cues);
      prevView.current = { phase: v.phase, turn: v.turn, winner, finished };
      return;
    }
    for (const ev of state.events ?? []) {
      if ("Moved" in ev) {
        const m = ev.Moved;
        if (isBreedingMove(m) && m.player !== v.viewer && prev.phase !== "Breeding") {
          cues.push(
            planner.cutIn(
              { key: "breeding", style: "slash", side: "opp" },
              eventCueIds(),
            ),
          );
        }
      }
    }
    let batch = cues;
    if (announceable && (prev.turn !== v.turn || prev.phase !== v.phase)) {
      const key = PHASE_CUTIN[v.phase];
      if (key) {
        const announce = planner.cutIn({ key, style: "slash", side: side(v.turn) }, []);
        // The outgoing departure board must be visible before the next turn's announcement.
        announce.stamp = (turnChanged ? boards.find((b) => b.kind === "TurnHandover")?.seq : undefined)
          ?? boards.find((b) => b.view.phase === v.phase)?.seq ?? stream.seq;
        // Before the new turn's opening draw, not after it — the announcement is what makes the
        // draw legible as "their turn started", and dealing the card first inverted that.
        batch = insertBarrier(cues, announce, isTurnDrawCue(v.turn));
      }
    }
    stampCues(batch);
    gate.enqueue(batch);
    if (announceable) prevView.current = { phase: v.phase, turn: v.turn, winner, finished };
  }, [nonce, state, reduced]); // eslint-disable-line react-hooks/exhaustive-deps
  // Declared AFTER the orchestration effect on the same deps, so when this flush runs the
  // plan+enqueue for `nonce` are already done — the ack `waitPlanned` promises the driver.
  useLayoutEffect(() => {
    const waiters = planWaiters.current;
    planWaiters.current = [];
    waiters.forEach((resolve) => resolve());
  }, [nonce, state, reduced]);

  // The board the player looks at (ADR-0001 in docs/architecture.md): it never moves past what has been explained.
  // Keeps that guarantee at a finer grain — instead of one jump per push, it steps
  // through the boards the engine actually settled on, releasing each as the cue explaining it
  // finishes.
  const [presented, setPresented] = useState(state);
  // Adopt snapshots before children commit, preserving drafts for an unchanged question.
  if (snapshot && presented !== state) setPresented(state);
  const caughtUp = presented === state;
  // Read during the orchestration effect, which is keyed on `nonce` and would otherwise close
  // over a stale board.
  const presentedRef = useRef(presented);
  presentedRef.current = presented;
  // The boards this client has been given but not yet shown (oldest first) AND the freeze that
  // stops them — one synchronous object, because the desync is noticed in one layout effect and
  // the board advances in another layout effect of the SAME commit (declaration order is what
  // orders them), with no render in between. See `createBoardTrack`.
  const track = useRef(createBoardTrack<MatchState>()).current;
  // Which board each cue is allowed to release once it finishes.
  const cueStamp = useRef<Map<number, number>>(new Map());
  // Which board each delivered event landed on. A WeakMap keyed on the event object because the
  // planner may hold an event back across pushes (a gated attack) — it must still release the
  // board it belonged to, not whichever push finally showed it.
  const eventStamp = useRef<WeakMap<object, number>>(new WeakMap());
  // RENDER ONLY: mirrors `track.resyncing` so the placeholder can appear. Every DECISION reads
  // the track — a state flag lags a commit behind, which is the whole reason the track exists.
  const [syncing, setSyncing] = useState(false);
  // How many pushes have landed while the board was still behind. Against our own bot this
  // stays at 0 (the driver waits for the board); against a person it is whatever they can do
  // in one turn, and it empties when their turn does. Presentation gives way in tiers rather
  // than letting the lag grow: play faster, then stop drawing decoration, then jump.
  const backlogRef = useRef(0);
  const lastSeenNonce = useRef(nonce);
  if (lastSeenNonce.current !== nonce) {
    backlogRef.current = caughtUp ? 0 : backlogRef.current + 1;
    lastSeenNonce.current = nonce;
  }
  if (caughtUp) backlogRef.current = 0;
  const lag = degradation({ backlog: controller.allowAnimationCatchUp ? backlogRef.current : 0 });
  const speed = (cutInSpeed ?? 1) * (lag.kind === "faster" ? lag.speed : 1);
  const truncating = lag.kind === "truncate";
  // A LAYOUT effect, declared after the orchestration pass (so this push is already planned) and
  // reading the runner rather than the render's snapshot (which is still pre-enqueue in this very
  // commit).
  //
  // Layout, not passive, because the board must move in the SAME paint as the ghost that finished
  // explaining it. A ghost's completion updates two things at once: the airborne set (a layout
  // effect in MoveLayer, so the tile it was speaking for stops being masked) and the runner's
  // pending list. Advancing the board a commit later would paint one frame in between with the
  // mask lifted and the old board still up — the departed card back on its square for ~16ms. That
  // gap is exactly what sticky `departed` set existed to paper over; closing it here is
  // what let the crutch go.
  useLayoutEffect(() => {
    if (truncating) {
      gate.cancel();
      planner.reset();
      track.clear();
      track.accept(state.board_seq ?? 0);
      wireSequence.current = state.board_seq || null;
      cueStamp.current = new Map();
      setSyncing(false);
      setPresented(state);
      return;
    }
    // A hotseat turn hand-over mirrors the whole board at once. Let the last card be seen where
    // it landed before doing that — see SEAT_SWAP_SETTLE_MS.
    const advance = (next: MatchState, why: string, after: () => void) => {
      if (presented.view.viewer !== next.view.viewer && !reduced) {
        trace("board", `settle ${SEAT_SWAP_SETTLE_MS}ms before seat ${presented.view.viewer}->${next.view.viewer}`);
        const settle = window.setTimeout(() => {
          after();
          traceAdvance(presented, next, `${why} after settle`);
          setPresented(next);
        }, SEAT_SWAP_SETTLE_MS);
        return () => window.clearTimeout(settle);
      }
      after();
      traceAdvance(presented, next, why);
      setPresented(next);
      return undefined;
    };
    // The newest board no outstanding cue still has to explain. Read from the runner,
    // not from the render's snapshot: cues enqueued in this very commit are live here, while the
    // snapshot still shows none.
    const unlocked = unlockedBoard(
      gate.pendingIdsNow().map((id) => cueStamp.current.get(id) ?? Number.POSITIVE_INFINITY),
    );
    let ready = track.ready(unlocked);
    // Show the outgoing seat's settled board before starting the swap dwell, even when both
    // projections of the final sequence become ready together.
    for (let i = 0; i <= ready; i++) {
      if (track.at(i)?.state.view.viewer !== presented.view.viewer) {
        ready = Math.max(0, i - 1);
        break;
      }
    }
    if (ready >= 0) {
      const next = track.at(ready);
      // Several cues can finish between two renders; the boards they released have all been
      // explained, so the queue jumps to the newest rather than replaying the ones in between.
      const drop = () => track.take(ready);
      if (next != null && next.state !== presented) {
        return advance(next.state, `board ${next.seq}`, drop);
      }
      // Already showing it (or the entry is gone): drop it and fall through, so the hold's
      // deadline below still gets armed — returning here would leave a stuck cue with no
      // watchdog and the board waiting forever.
      drop();
    }
    if (
      !track.resyncing && track.depth === 0 &&
      gate.pendingIdsNow().length === 0 && presented === state
    ) return;
    if (stagePaused) return;
    // A renderer that never reports completion used to cost one animation; with the board held
    // it would freeze the game instead. The hold therefore has a deadline: drop what is still
    // queued and show the truth. Only a bug gets here — legitimate sequences finish far inside
    // it — so it says so, loudly enough to find.
    const timer = window.setTimeout(() => {
      // While re-syncing this is the intended fallback, not a bug: the snapshot has not arrived,
      // and the authoritative board is right here. Otherwise only a bug gets here — legitimate
      // sequences finish far inside the deadline — so it says so, loudly enough to find.
      if (!track.resyncing) {
        console.warn(
          `[battle] the board stayed behind for ${HOLD_DEADLINE_MS}ms — a presentation cue never completed`,
        );
      }
      gate.cancel();
      planner.reset();
      track.clear();
      // Showing the truth ends the resync too: leaving the "paused" panel over a board that just
      // moved is the same contradiction the freeze exists to prevent.
      track.accept(state.board_seq ?? 0);
      wireSequence.current = state.board_seq || null;
      cueStamp.current = new Map();
      setSyncing(false);
      setPresented(state);
    }, HOLD_DEADLINE_MS);
    return () => window.clearTimeout(timer);
  }, [nonce, state, truncating, reduced, presented, gate.pending, gate.pendingIdsNow, gate.cancel, planner, stagePaused]);
  // The card DICTIONARY is not board state — it is display data that only ever grows, and a
  // ghost revealing a just-drawn card needs its face before the held board admits the card
  // exists. Merge it forward; the `view` (the board proper) stays held.
  const textReviewRequired = !!(controller.textReviewRequired || state.text_review_required || controller.log.text_review_required);
  const discardHeldText = useRef(false);
  // A later valid delivery cannot resurrect text quarantined in an unfinished animation.
  if (textReviewRequired) discardHeldText.current = true;
  else if (caughtUp) discardHeldText.current = false;
  const presentedState = useMemo(
    () =>
      actionsForViewer(
        textReviewRequired
          ? { ...(caughtUp ? state : presented), cards: {} }
          : caughtUp ? state : { ...presented, cards: { ...(discardHeldText.current ? {} : presented.cards), ...state.cards } },
      ),
    [caughtUp, presented, state, textReviewRequired],
  );
  const orient = useCallback((view: PlayerView): PlayerView => displayFlipped ? {
    ...view, viewer: 1 - view.viewer,
    players: [{ ...view.players[0], is_viewer: !view.players[0].is_viewer },
      { ...view.players[1], is_viewer: !view.players[1].is_viewer }],
  } : view, [displayFlipped]);
  const [peeling, setPeeling] = useState<{ stage: number | null; ids: ReadonlySet<number> }>({ stage: null, ids: new Set() });
  const displayJobs: PresentationCue[] = displayFlipped ? gate.active.map(cue => {
    if (cue.kind === "cutin") return { ...cue, fire: { ...cue.fire,
      key: cue.fire.key === "victory" ? "defeat" : cue.fire.key === "defeat" ? "victory" : cue.fire.key,
      side: cue.fire.side === "you" ? "opp" : cue.fire.side === "opp" ? "you" : "neutral" } };
    if (cue.kind === "attack-line") return { ...cue, attack: { ...cue.attack, mine: !cue.attack.mine } };
    return cue;
  }) : gate.active;
  const moveCue = gate.active.find(cue => cue.kind === "move");
  const onPeeling = useCallback((ids: readonly number[]) => {
    setPeeling(previous => previous.stage === presentationStage && previous.ids.size === ids.length && ids.every(id => previous.ids.has(id))
      ? previous : { stage: presentationStage, ids: new Set(ids) });
  }, [presentationStage]);
  const stageMotion = useRef<{ stage: number | null; view: PlayerView | null; events: ClientEvent[] }>({
    stage: null, view: null, events: [],
  });
  if (stageMotion.current.stage !== presentationStage) stageMotion.current = {
    stage: presentationStage, view: null, events: [],
  };
  const stageEvents = new Set(stageMotion.current.events);
  for (const cue of gate.pending) {
    if (cue.stage === gate.stage && "events" in cue) for (const event of cue.events) stageEvents.add(event);
  }
  if (stageEvents.size !== stageMotion.current.events.length) stageMotion.current.events = [...stageEvents];
  let arrivals: ReturnType<typeof arrivalLayout> = [];
  let moveReady = true;
  let motionView = presentedState.view;
  if (moveCue?.kind === "move" && !track.resyncing) {
    const stamp = cueStamp.current.get(moveCue.id);
    for (let i = 0; i < track.depth; i++) {
      const board = track.at(i);
      if (board && stamp != null && board.seq < stamp &&
          board.seq > (presentedState.board_seq ?? 0) && board.state.view.viewer === presentedState.view.viewer) {
        moveReady = false;
      }
      if (board && board.seq === stamp && board.state.view.viewer === presentedState.view.viewer) {
        motionView = board.state.view;
        arrivals = arrivalLayout(presentedState.view, motionView, moveCue.events, presentedState.cards);
        break;
      }
    }
  }
  if (moveCue?.kind === "move" && moveReady) {
    stageMotion.current.view = motionView;
  }
  if (stageMotion.current.view) {
    motionView = stageMotion.current.view;
    arrivals = arrivalLayout(presentedState.view, motionView, stageMotion.current.events, presentedState.cards);
  }
  const motionEvents = stageMotion.current.events;
  const displayBase = useMemo(() => orient(presentedState.view), [orient, presentedState.view]);
  const motion = useMemo(() => resolveMotion(displayBase, orient(motionView), motionEvents),
    [displayBase, orient, motionView, motionEvents]);
  const displayState = useMemo(() => {
    const view = peeling.stage === presentationStage ? projectPeeling(displayBase, motion.after, peeling.ids) : displayBase;
    return view === presentedState.view ? presentedState : { ...presentedState, view };
  }, [presentedState, displayBase, motion.after, peeling, presentationStage]);
  const handSide = handView(motion.handView, displayState.view);
  const nextHand = handNumbers(handSide, handSide.viewer);
  // Board-BOUND input (aiming at board objects, answering a decision about them) is unavailable
  // while the board is behind — the player would be aiming at a board that no longer exists.
  // Board-FREE input (hand sorting, inspecting, conceding) stays live: freezing everything for
  // the whole drain is what read as the game hanging unlocked it.
  // A spectator cannot act at all — a replay has no legal actions and its handlers are no-ops,
  // but "you may not act" is a different fact from "a request is resolving" and the two were
  // conflated. Saying `pending: true` to lock a replay's input also lit the resolving spinner for
  // the whole replay, which reads as a frozen viewer; saying it here instead separates them.
  const interactionsLocked = pending || controller.inputBlocked === true || spectator === true;
  const boardInputLocked = interactionsLocked || !caughtUp;

  const s = textReviewRequired ? { ...state, cards: {} } : state;
  const result = matchResult(s);
  const viewer = displayState.view.viewer;
  // The settings actions and the dead-board hint share their availability gate.
  const controlRowShown = !spectator && result == null;
  const exitControlShown = controlRowShown && onEndBattle != null;
  // The error line, when there is one. A board with no move left says so on its own — the server
  // marker only reports the one read that gave up, so it is gone by the next fetch while the dead
  // board is still there. That sentence needs two facts kept apart: `standalone` makes it TRUE
  // (nobody else will move this board — online hands over the same board on every opponent
  // turn), the exit control on screen makes it RENDERABLE (it names that control by its label).
  const inputErrorLine = inputErrorText(
    inputError,
    s,
    { standalone, exitControlShown, resolving: pending },
    t,
  );
  const errorLine = [...new Set([inputErrorLine, textReviewRequired ? t("play.cardTextReviewRequired") : null].filter(Boolean))].join(" ") || null;
  const syncControl = inputError?.startsWith("ai_operation_") && controller.refetch
    ? <button type="button" className="btn btn-ghost" onClick={() => controller.refetch?.()}>{t("play.aiSync")}</button> : null;
  const decisionNotice = syncControl ? <>{inputNotice}<div className="mb-3 flex flex-wrap items-center gap-2 text-sm text-danger-text">
    <p>{inputErrorLine}</p>{syncControl}
  </div></> : inputNotice;
  // A masked opponent decision still means "waiting"; older responses carry the chooser
  // on the decision itself. Only a standalone table can need the server's bot heal.
  const pendingChooser = s.pending_chooser ?? s.decision?.chooser;
  const foreignDecision = pendingChooser != null && pendingChooser !== viewer;
  const DecisionView = s.decision && typeof s.decision.kind === "object" && ("OrderCards" in s.decision.kind || ("ChooseNumber" in s.decision.kind && s.decision.prompt.intent === "DeDigivolve"))
    ? CardOrderDecision : DecisionModal;

  // Masking private intent must not renew the retry for unchanged public state.
  const healKey = foreignDecision ? JSON.stringify([
    s.match_id, viewer, pendingChooser, s.board_seq,
    s.view.turn_count, s.view.turn, s.view.phase, s.view.memory,
  ]) : null;
  const canHeal = standalone && !spectator && !pending && result == null;
  const { refetch } = controller;
  const healPoked = useRef<string | null>(null);
  useEffect(() => {
    if (healKey == null) {
      healPoked.current = null;
      return;
    }
    if (!canHeal || !refetch || healPoked.current === healKey) return;
    const timer = window.setTimeout(() => {
      // A cancelled timer has not spent the retry. Refetches of unchanged public state have.
      healPoked.current = healKey;
      refetch();
    }, 1200);
    return () => window.clearTimeout(timer);
  }, [healKey, canHeal, refetch]);
  // The breeding "hatch / move / nothing" prompt is rendered inline on the board, not as a
  // blocking modal — so suppress the decision modal for it.
  const breedingInline = breedingChoiceLabels(s) != null;
  // A blocking decision modal is open ⇒ clear any stale BOARD hover popup so it doesn't linger
  // over the new modal (the modal's own cards keep their hover — see BattleHoverProvider).
  const modalOpen = s.decision != null && !breedingInline;

  return (
    // Fill the viewport (main is the scroll owner) and lay the board out as a flex column so the
    // table fits the window without a page scroll — the board region below takes all leftover
    // height. Phase / whose-turn live in the board's centre HUD bar.
    <div className="mx-auto flex h-full min-h-0 w-full max-w-7xl flex-col gap-2 p-2 sm:p-3">
      {/* Hover-detail popup is a page concern: one provider wraps both the board and the decision
          modal so hand / board / option cards all share it (and the battleHoverDetail setting). */}
      <BattleHoverProvider cards={s.cards} view={modalOpen ? s.view : displayState.view} suppressed={modalOpen}>
        {controlRowShown && bothNamed(names, viewer) && (
          <div className="flex flex-none items-center justify-end gap-2">
            <span className="text-xs text-fg-muted">
              <span className="font-medium text-fg">{names?.[viewer]}</span>
              {" vs "}
              <span className="font-medium text-fg">{names?.[1 - viewer]}</span>
            </span>
          </div>
        )}
        {controlRowShown && (onConcede || exitControlShown) && (
          <SettingsActions>
            {/* The viewer remains the human seat while the bot is acting. */}
            {onConcede && <ConcedeButton onConcede={() => onConcede(viewer)} disabled={interactionsLocked} />}
            {exitControlShown && (
              <EndBattleButton onEndBattle={onEndBattle} disabled={interactionsLocked} />
            )}
          </SettingsActions>
        )}
        {/* The result is a CENTERED overlay dimming the table (was a thin top bar).
            "View board" hides it to inspect the final position; a floating button returns.
            The overlay waits for the queued verdict cue and its predecessors, so it cannot
            cover the attack/fate chain or the verdict cut-in. */}
        {result != null &&
          !cutBusy &&
          !verdictPending &&
          (resultHidden ? (
            <div className="fixed inset-x-0 bottom-6 z-[60] flex justify-center px-4">
              <button type="button" className="btn btn-accent" onClick={() => setResultHidden(false)}>
                {t("play.backToResult")}
              </button>
            </div>
          ) : (
            <>
              <div className="dm-scrim" aria-hidden="true" />
              <div className="dm-layer">
                <div className="panel w-full max-w-md border-accent p-8 text-center">
                  <p className={`text-2xl font-bold ${result.kind === "draw" ? "text-fg" : !spectator && result.player !== viewer ? "text-danger-text" : "text-accent-text"}`}>
                    {result.kind === "draw"
                      ? t("play.draw")
                      : spectator
                        ? t("replay.playerWins", {
                            name: names?.[result.player] ?? t("replay.playerN", { n: result.player + 1 }),
                          })
                        : result.player === viewer
                          ? t("play.youWin")
                          : t("play.youLose")}
                  </p>
                  <div className="mt-6 flex justify-center gap-3">
                    <button type="button" className="btn btn-ghost" onClick={() => setResultHidden(true)}>
                      {t("play.viewBoard")}
                    </button>
                    {/* A finished hotseat match returns its persisted replay id — offer it. */}
                    {!spectator && s.replay_id && (
                      <Link to={`/replay/${s.replay_id}`} className="btn btn-accent">
                        {t("replay.watch")}
                      </Link>
                    )}
                    {exitAction ? (
                      <button type="button" className="btn btn-ghost" disabled={controller.inputBlocked} onClick={exitAction.onClick}>
                        {exitAction.label}
                      </button>
                    ) : (
                      <Link to="/play" className="btn btn-ghost">
                        {t("play.exitMatch")}
                      </Link>
                    )}
                  </div>
                </div>
              </div>
            </>
          ))}

        {/* The board fills the remaining height and is a size container — card/zone sizes scale to
            its height (cqh) so every zone stays on-screen. */}
        {/* The board stream did not add up, so presentation is frozen until a full
            snapshot lands. The frozen board stays visible underneath — a placeholder that still
            shows the game, rather than a bare spinner over an empty rectangle. */}
        {syncing && (
          <div className="board-sync" role="status" aria-live="polite">
            <div className="panel hud-frame px-5 py-4 text-center">
              <p className="flex items-center justify-center gap-2 text-sm font-medium text-fg">
                {/* A frozen panel over a frozen board reads as a crash. The pulse is the only
                    thing on screen saying the client is still working — same idiom as the
                    maintenance veil and the resolving note. */}
                <span className="h-2 w-2 animate-pulse rounded-full bg-accent" aria-hidden="true" />
                {t("play.resyncing")}
              </p>
              <p className="mt-1 text-xs text-fg-muted">{t("play.resyncingHint")}</p>
            </div>
          </div>
        )}
        {/* Pointer input is already refused (the board is not caught up), but a keyboard or
            screen-reader user could still tab into cards on a board we have just declared
            untrustworthy. `inert` is the same answer MaintenanceOverlay gives. */}
        <div className="board-fit" inert={syncing}>
          <BattleTable
            state={displayState}
            arrivals={arrivals}
            motion={motion}
            onPeeling={onPeeling}
            presentationStage={presentationStage}
            nextHand={nextHand}
            oppHandCount={handCountOf(handSide.players[1 - handSide.viewer])}
            youHandCount={handCountOf(handSide.players[handSide.viewer])}
            onAct={onAct}
            onAnswer={onAnswer}
            disabled={boardInputLocked}
            resolving={pending}
            waitingOpponent={controller.waitingOpponent || foreignDecision}
            statusHint={statusHint}
            onCutInBusy={setCutBusy}
            nonce={nonce}
            boardSeq={presentedState.board_seq}
            cutInSpeed={speed}
            dropDecorative={lag.kind === "dropDecorative"}
            boardCatchingUp={!caughtUp && !stagePaused}
            resyncing={syncing}
            pendingAttack={caughtUp ? s.decision?.prompt.attack ?? null : null}
            presentationJobs={displayJobs.filter(cue => cue.kind !== "move" || moveReady)}
            onPresentationComplete={gate.complete}
          />
        </div>

        <GameLog
          fieldEffects={s.view.field_effects}
          entries={log.entries}
          inFlight={controller.inFlight}
          cards={textReviewRequired ? {} : { ...s.cards, ...log.cards }}
          iidTop={buildIidTop(s.view)}
          viewer={viewer}
          names={names}
        />

        {errorLine && <p role="status" className="text-sm text-danger-text">{errorLine}</p>}
        {syncControl}

        <EventSpotlight
          job={gate.active.find(
            (cue): cue is Extract<typeof cue, { kind: "spotlight" }> => cue.kind === "spotlight",
          )}
          onComplete={gate.complete}
          cards={s.cards}
          view={displayState.view}
          speed={speed}
        />

        {s.decision && !foreignDecision && result == null && !breedingInline && caughtUp && (
          <DecisionView
            notice={decisionNotice}
            automatic={!inputError}
            textReviewRequired={textReviewRequired}
            key={`${s.match_id}-${s.view.viewer}-${JSON.stringify(s.decision)}-${nonce}`}
            decision={s.decision}
            cards={s.cards}
            iidTop={buildIidTop(s.view)}
            view={s.view}
            cause={causeCard}
            disabled={interactionsLocked}
            resolving={pending}
            onAnswer={onAnswer}
          />
        )}
      </BattleHoverProvider>
    </div>
  );
}

export default function MatchView(props: Parameters<typeof MatchPresentation>[0]) {
  const { t } = useTranslation();
  const { state, controller } = props;
  const boundary = useRef({ id: state.match_id, nonce: controller.nonce, waiting: false });
  const previous = boundary.current;
  const snapshot = isPresentationSnapshot(state);
  const waiting = state.match_id !== previous.id
    ? controller.nonce === previous.nonce && !snapshot
    : previous.waiting && controller.nonce === previous.nonce && !snapshot;
  boundary.current = { id: state.match_id, nonce: controller.nonce, waiting };
  useEffect(() => { if (waiting) controller.refetch?.(); }, [waiting, state.match_id]);
  return waiting ? <p className="text-sm text-fg-muted" role="status">{t("play.resyncing")}</p>
    : <MatchPresentation key={state.match_id} {...props} />;
}
