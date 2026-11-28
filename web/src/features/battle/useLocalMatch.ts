import { matchResult } from "../../lib/matchResult";
// The local hotseat transport: TanStack Query over the HTTP match endpoints.
import { useCallback, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { getMatchLog, getMatchState, postAction, postAnswer, postConcede, synchronizeAiOperation } from "../../api/client";
import type { Action, Answer, BotStep, ClientEvent, MatchLog, MatchState } from "../../types";
import { clearActiveMatch } from "../../lib/activeMatch";
import { CARD_TEXT_REVIEW_REQUIRED, EngineStepFailed, AiOperationUncertain, AiOperationRecovered } from "../../lib/serverError";
import { useAuth } from "../auth/AuthProvider";
import { useBotViewReporting } from "../status/useStatusReporting";
import { waitPushPresented, type MatchController, type PresentationGate } from "./controller";

/// Server answers that will never change on their own. Retrying them is not just wasted work:
/// a retrying query stays `pending`, so `error` never lands and the table renders its GENERIC
/// "unable to load" instead of the screen written for that exact case (match gone / session
/// expired / damaged record) — found all three were unreachable in practice.
/// Matched on the API's canonical bodies, the same way `PlayTable` picks its message.
const TERMINAL_ERRORS = new Set(["match not found", "unauthorized", "match record is damaged", "service_interrupted"]);

/// Keep the default 3 retries for transient failures; stop instantly on a terminal answer.
function retryUnlessTerminal(failureCount: number, error: unknown): boolean {
  if (error instanceof Error && TERMINAL_ERRORS.has(error.message)) return false;
  return failureCount < 3;
}

function appendMatchLog(old: MatchLog | undefined, delta: MatchLog, upTo = Infinity): MatchLog {
  const base = old?.viewer === delta.viewer ? old : undefined;
  const max = base?.entries.at(-1)?.seq ?? -1;
  const fresh = delta.entries.filter(e => e.seq > max && e.seq <= upTo);
  // A delta cannot revalidate text used only by older history; a full refetch can.
  const text_review_required = !!(base?.text_review_required || delta.text_review_required);
  return {
    viewer: delta.viewer,
    entries: [...(base?.entries ?? []), ...fresh],
    cards: text_review_required ? {} : { ...base?.cards, ...(fresh.length > 0 ? delta.cards : {}) },
    text_review_required,
  };
}

type MatchSession = { matchId: string | undefined; lang: string; token: string | null; active: boolean; generation: number };
type SessionReceipt = { session: MatchSession; generation: number };
type Operation<T> = SessionReceipt & { input: T };
type TextDelivery = { state: MatchState | undefined; query: object | undefined; revision: number };

export interface LocalMatch extends MatchController {
  isLoading: boolean;
  loadError: unknown;
  refetch: () => void;
  /** `seat` concedes (hotseat/bot only). */
  concede: (seat: number) => void;
}

/**
 * @param openingError A failure the CREATE response reported (the server abandoned a step of the
 * bot's opening). It has no mutation of its own to hang on, so the table hands it in and the hook
 * holds it until the player's next input replaces it — otherwise it would outlive the situation
 * it describes.
 */
export function useLocalMatch(
  matchId: string | undefined,
  openingError?: string | null,
): LocalMatch {
  const { i18n } = useTranslation();
  const lang = i18n.language;
  // Matches are member-owned (creation is gated); every call carries the session so the
  // server's ownership check passes. Absent for legacy/playground matches — still fine.
  const { token } = useAuth();
  const qc = useQueryClient();
  const session = useMemo<MatchSession>(() => ({ matchId, lang, token, active: false, generation: 0 }), [matchId, lang, token, qc]);
  const [uncertainOperation, setUncertainOperation] = useState<{ id: string; session: MatchSession } | null>(null);
  const uncertainOperationRef = useRef(uncertainOperation);
  uncertainOperationRef.current = uncertainOperation;
  const currentSession = useRef(session);
  currentSession.current = session;
  useLayoutEffect(() => {
    session.active = true;
    session.generation += 1;
    setOpeningFault(openingError ?? null);
    setTextRejectedFor(null);
    setInFlight([]);
    setReplaying(false);
    return () => { session.active = false; };
  }, [session]);
  const receipt = (): SessionReceipt => ({ session, generation: session.generation });
  const isCurrent = (owner: SessionReceipt): boolean => owner.session === currentSession.current &&
    owner.session.active && owner.generation === owner.session.generation;
  const [openingFault, setOpeningFault] = useState<string | null>(openingError ?? null);
  const [textRejectedFor, setTextRejectedFor] = useState<TextDelivery | null>(null);
  const key = ["match", matchId, lang] as const;
  const logKeyFor = (viewer: number | undefined) => ["matchLog", matchId, lang, viewer] as const;

  const { data, isLoading, error, refetch } = useQuery({
    queryKey: key,
    queryFn: () => getMatchState(matchId as string, lang, token ?? undefined),
    enabled: !!matchId,
    refetchOnWindowFocus: false,
    retry: retryUnlessTerminal,
  });
  useBotViewReporting(matchId, token, !!data && data.match_id === matchId && !matchResult(data));

  const cache = qc.getQueryCache();
  const subscribe = useCallback((notify: () => void) => cache.subscribe(event => {
    const k = event.query.queryKey;
    if ((event.type === "updated" || event.type === "added" || event.type === "removed") &&
      k.length === 3 && k[0] === "match" && k[1] === matchId && k[2] === lang) notify();
  }), [cache, matchId, lang]);
  const readQuery = useCallback(() => qc.getQueryState<MatchState>(["match", matchId, lang]), [qc, matchId, lang]);
  const queryState = useSyncExternalStore(subscribe, readQuery, readQuery);
  const query = cache.find({ queryKey: key, exact: true });
  const revision = queryState?.dataUpdateCount ?? 0;
  const delivery = useRef({ query, revision, nonce: 0 });
  if (delivery.current.query !== query || delivery.current.revision !== revision) {
    delivery.current = { query, revision, nonce: delivery.current.nonce + 1 };
  }
  const nonce = delivery.current.nonce;

  const viewer = data?.view.viewer;
  const logKey = logKeyFor(viewer);
  // The running history (server-authoritative). The query fetches the WHOLE log — on mount,
  // on reload, and on a language switch (the key carries `lang`) — so it always recovers the
  // full battle on its own. After each step we append just the new entries incrementally
  // (below), so the hot path ships only the delta.
  const { data: logData } = useQuery({
    queryKey: logKey,
    queryFn: () => getMatchLog(matchId as string, undefined, lang, token ?? undefined),
    enabled: !!matchId && viewer != null,
    refetchOnWindowFocus: false,
    retry: retryUnlessTerminal,
  });

  // After a step commits, fetch only the entries newer than the highest `seq` we hold and
  // append them via a functional cache update — append-only and seq-filtered, so it is
  // idempotent and can never regress the log even if two updates interleave.
  const appendLog = async (seat = qc.getQueryData<MatchState>(key)?.view.viewer, owner = receipt()) => {
    if (seat == null) return;
    const target = logKeyFor(seat);
    const since = qc.getQueryData<MatchLog>(target)?.entries.at(-1)?.seq;
    const delta = await getMatchLog(matchId as string, since, lang, token ?? undefined);
    if (!isCurrent(owner) || delta.viewer !== seat) return;
    qc.setQueryData<MatchLog>(target, old => appendMatchLog(old, delta));
  };

  // The events the CURRENT uncommitted action has delivered so far (each push carries only
  // its delta — `events_delivered` cursor server-side, so plain accumulation is exact). The
  // server log records committed actions only, so without this buffer an opponent action
  // that pauses on OUR decision would be invisible in the log. Cleared the
  // moment the action commits — its log entry then carries the full event list.
  const [inFlight, setInFlight] = useState<ClientEvent[]>([]);
  const inFlightViewer = useRef<number | undefined>(undefined);
  const clearInFlight = () => setInFlight((prev) => (prev.length > 0 ? [] : prev));
  const trackInFlight = (ms: MatchState) => {
    const sameSeat = inFlightViewer.current === ms.view.viewer;
    inFlightViewer.current = ms.view.viewer;
    if (ms.in_flight_events != null) { setInFlight(ms.in_flight_events); return; }
    // The server routes explicitly — `steps_committed` entries landed in the log
    // (their events are covered there; clear the buffer even on a zero-event commit), and
    // only `events[in_flight_from..]` belongs to the still-uncommitted action. Absent
    // fields (older server) degrade to the behavior: paused ⇒ all events in flight.
    const paused = ms.decision != null || ms.pending_chooser != null;
    const committed = (ms.steps_committed ?? 0) > 0;
    const tail = paused ? (ms.events ?? []).slice(ms.in_flight_from ?? 0) : [];
    setInFlight((prev) => {
      const base = committed || !paused || !sameSeat ? [] : prev;
      const next = tail.length > 0 ? [...base, ...tail] : base;
      return next.length === 0 && prev.length === 0 ? prev : next;
    });
  };

  // When a bot auto-played several steps server-side, the response carries each
  // step's player-perspective snapshot. Replay them one at a time (the board advances so the
  // animation layers play per step), locking input until the bot's turn is fully shown, then
  // settle on the final state. Honors prefers-reduced-motion (instant, no per-step pacing).
  const [replaying, setReplaying] = useState(false);
  // The mounted presentation layer's completion feedback (registered by MatchView).
  // Identity-stable so the view's registration effect runs once per mount, not per render.
  const presentation = useRef<PresentationGate | null>(null);
  const attachPresentation = useCallback((gate: PresentationGate | null) => {
    presentation.current = gate;
  }, []);

  // Land a state in the cache and pull whatever log entries it produced (a reload re-syncs the
  // full log; best-effort).
  const settle = (ms: MatchState, owner: SessionReceipt) => {
    if (!isCurrent(owner) || ms.match_id !== owner.session.matchId) return;
    qc.setQueryData(key, ms);
    trackInFlight(ms);
    // The match is decided — the play nav must stop pointing back into it (id-matched so
    // another tab's newer match pointer survives).
    if (matchResult(ms) != null && matchId) clearActiveMatch(matchId);
    void appendLog(ms.view.viewer, owner).catch(() => {});
  };

  const replayBotSteps = async (final: MatchState, steps: BotStep[], owner: SessionReceipt) => {
    inFlightViewer.current = final.view.viewer;
    setReplaying(true);
    const finalClean: MatchState = { ...final, bot_steps: undefined };
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    // The server already committed the whole bot turn — fetch its log delta up-front,
    // then REVEAL it step by step (each BotStep carries its committed log_seq) so the log stays
    // in lockstep with the board animation instead of arriving all at once afterwards.
    let logBuffer: MatchLog | null = null;
    try {
      const since = qc.getQueryData<MatchLog>(logKey)?.entries.at(-1)?.seq;
      logBuffer = await getMatchLog(matchId as string, since, lang, token ?? undefined);
    } catch {
      logBuffer = null; // best-effort; settle() re-syncs at the end either way
    }
    if (!isCurrent(owner)) return;
    const revealLog = (upTo: number | undefined) => {
      if (!logBuffer || logBuffer.viewer !== final.view.viewer) return;
      const buf = logBuffer;
      qc.setQueryData<MatchLog>(logKey, old => appendMatchLog(old, buf, upTo ?? -1));
    };
    revealLog(undefined);
    // The one entry (at most) the HUMAN's own input committed just before the bot drive:
    // reveal it right away and drop the in-flight buffer it absorbed — the drive's own
    // committed steps only account for the entries at their `log_seq`s.
    const botCommits = new Set(
      steps.filter((s) => s.committed && s.log_seq != null).map((s) => s.log_seq),
    );
    const pre = (logBuffer?.entries ?? []).filter((e) => !botCommits.has(e.seq));
    if (pre.length > 0) {
      revealLog(pre[pre.length - 1].seq);
      clearInFlight();
    }
    // Per-step log / in-flight bookkeeping. A COMMITTED step's entry-covered events live in
    // the revealed log; the step's uncommitted tail (`events[in_flight_from..]` —
    // a step can commit the bot's action AND pause inside the chained turn-opening) goes to
    // the in-flight buffer. `committed` stays an explicit server-side fact (stale log_seq).
    const bookkeep = (step: BotStep) => {
      const events = step.events ?? [];
      if (step.committed) {
        revealLog(step.log_seq);
        clearInFlight();
      }
      const tail = events.slice(step.in_flight_from ?? (step.committed ? events.length : 0));
      if (tail.length > 0) setInFlight((prev) => [...prev, ...tail]);
    };
    if (reduced) {
      // No pacing under reduced motion — but the log/in-flight bookkeeping still applies.
      for (const step of steps) bookkeep(step);
    } else {
      for (let i = 0; i < steps.length; i++) {
        const step = steps[i];
        if (!isCurrent(owner)) return; // unmounted mid-replay — stop touching the cache
        // Advance the board to this bot step. Clear decision/legal (the human can't act
        // mid-replay) and winner (so the win/lose banner + victory cut-in don't fire before the
        // final step); the step's events still animate the bot's moves.
        qc.setQueryData(key, {
          ...finalClean,
          view: step.view,
          // Each replayed step carries ITS OWN board stream. Inheriting the final
          // push's would hand the client patches computed against a board it is not showing —
          // every one of them would fail its hash and resync the match on every bot turn.
          board_seq: step.board_seq,
          board_base_seq: step.board_base_seq,
          board_deltas: step.board_deltas ?? [],
          events: step.events ?? [],
          decision: null,
          pending_attack: step.pending_attack ?? false,
          legal_actions: [],
          pending_chooser: null,
          pending_intent: null,
          winner: null,
          result: null,
        } satisfies MatchState);
        bookkeep(step);
        // `waitPushPresented` awaits MatchView's explicit planned-ack for this push (armed
        // synchronously HERE, before the re-render, and resolved by its orchestration pass),
        // THEN the runner's empty-queue idle — so a fast rAF can never observe the queue before
        // this step's cues exist. Calling `waitIdle` alone would sample an unplanned queue, read
        // "nothing pending", and skip the step's animation; the ack is not optional on this
        // path. No content dwell lives here; renderer completion is the advance signal.
        // No watchdog here on purpose: a stuck layer is caught by MatchView's board deadline,
        // whose `gate.cancel()` drains this very waiter on the way out. A second one here could
        // only ever fire on a healthy turn — measurement caught the flat 9s budget doing exactly
        // that, cutting off chains of 9.1s and 9.8s while every cue was still reporting.
        if (presentation.current) await waitPushPresented(presentation.current);
      }
    }
    if (!isCurrent(owner)) return;
    // Settle on the final state, but with NO events: the last step's events already animated in
    // the loop above, so re-emitting them here would double-play (duplicate ghosts / cut-in
    // restart) — and the in-flight buffer already holds them via bookkeep (settle's tracker
    // sees an empty list, appending nothing). The board, decision and winner are real.
    // Neutralize the tracker inputs too: bookkeep above already routed every step's events
    // (revealed log / in-flight buffer), so the settle must not clear or re-append.
    // The last replayed step already stood on this exact board, so the settle must
    // re-assert it rather than claim a predecessor — a base the client has already consumed
    // reads as a missed push. `board_base_seq: 0` is the same "re-base me" a snapshot sends.
    settle({
      ...finalClean,
      events: [],
      steps_committed: 0,
      in_flight_from: 0,
      board_base_seq: 0,
      board_deltas: [],
    }, owner);
    setReplaying(false);
  };

  // The POST returns the new state. A bot run replays step by step (B2); otherwise the state
  // lands straight away.
  const onState = (ms: MatchState, owner: SessionReceipt) => {
    if (!isCurrent(owner) || ms.match_id !== owner.session.matchId) return;
    const steps = ms.bot_steps ?? [];
    if (steps.length > 0) {
      // A throw anywhere in the replay would skip its closing `setReplaying(false)` and strand
      // `pending` true forever. That used to be cosmetic (a stuck spinner over a playable board);
      // now that the board is one-action-at-a-time, `pending` also freezes every drag, so the
      // same slip would lock the table with no in-app way out. `void` would have swallowed the
      // error silently too — the console line is what makes the next report diagnosable.
      void replayBotSteps(ms, steps, owner).catch((err) => {
        if (!isCurrent(owner)) return;
        console.error("[battle] bot replay threw — releasing the input lock", err);
        setReplaying(false);
      });
    } else {
      settle(ms, owner);
    }
  };
  // An abandoned engine step is a failure that STILL moved the board: the server keeps whatever
  // the step committed before giving up (a turn-ending action can commit and only then fault
  // inside the chained turn opening), so the board on screen is one the server no longer holds.
  // Adopt the recovered board the failure carries — or re-fetch when the answer has none — and
  // leave the error alone: the mutation's own error is what keeps the notice on screen.
  //
  // The recovered board goes through the SAME routing a success does. When the half that gave up
  // was the bot's, the failure carries the bot steps that DID run, and settling straight onto the
  // final board skips their whole animation AND lands several board-stream positions ahead of the
  // client — which reads as a missed push and resyncs the table on top of the error.
  const onStepError = (err: unknown, owner: SessionReceipt, delivery: TextDelivery | undefined) => {
    if (!isCurrent(owner)) return;
    if (err instanceof Error && err.message === CARD_TEXT_REVIEW_REQUIRED) {
      // Retain the notice on this board without re-stamping its presentation nonce.
      setTextRejectedFor(delivery ?? null);
      return;
    }
    if (err instanceof AiOperationRecovered) { onState(err.state, owner); return; }
    if (err instanceof AiOperationUncertain) {
      const unknown = { id: err.operationId, session: owner.session };
      uncertainOperationRef.current = unknown;
      setUncertainOperation(unknown);
      return;
    }
    if (err instanceof Error && ["ai_operation_stale", "ai_operation_running", "service_interrupted"].includes(err.message)) void refetch();
    if (!(err instanceof EngineStepFailed)) return;
    if (err.state) {
      onState(err.state, owner);
      return;
    }
    void refetch();
    void appendLog(undefined, owner).catch(() => {});
  };
  // The player has acted: whatever the server reported about a step they did not send is no
  // longer what the table is about. The READ's marker (below) is dismissed where it lives — in
  // the cached state — rather than mirrored into a second copy: an effect watching `data` would
  // add a render to every board push, and the bot replay is paced by those pushes.
  //
  // Avoid publishing a new delivery merely to dismiss an absent notice.
  const dropHeldFaults = (owner: SessionReceipt, keep: () => void): TextDelivery | undefined => {
    if (!isCurrent(owner)) return undefined;
    for (const mutation of mutationsRef.current) {
      if (mutation.reset !== keep && !mutation.isPending && mutation.error != null && !(mutation.error instanceof AiOperationUncertain)) mutation.reset();
    }
    setOpeningFault((prev) => (prev == null ? prev : null));
    if (qc.getQueryData<MatchState>(key)?.fault) {
      qc.setQueryData<MatchState>(key, (old) => (old ? { ...old, fault: null } : old));
    }
    const delivery = qc.getQueryState<MatchState>(key);
    return { state: delivery?.data, query: cache.find({ queryKey: key, exact: true }), revision: delivery?.dataUpdateCount ?? 0 };
  };
  const actMut = useMutation<MatchState, unknown, Operation<Action>, TextDelivery | undefined>({
    mutationFn: (op: Operation<Action>) => {
      if (!isCurrent(op)) throw new Error("Match session ended");
      const { input, session: s } = op;
      return postAction(s.matchId as string, input, s.lang, s.token ?? undefined, qc.getQueryData<MatchState>(["match", s.matchId, s.lang])?.view.viewer, qc.getQueryData<MatchState>(["match", s.matchId, s.lang])?.revision);
    },
    onMutate: (owner): TextDelivery | undefined => dropHeldFaults(owner, actMut.reset),
    onSuccess: onState,
    onError: onStepError,
  });
  const ansMut = useMutation<MatchState, unknown, Operation<Answer>, TextDelivery | undefined>({
    mutationFn: (op: Operation<Answer>) => {
      if (!isCurrent(op)) throw new Error("Match session ended");
      const { input, session: s } = op;
      return postAnswer(s.matchId as string, input, s.lang, s.token ?? undefined, qc.getQueryData<MatchState>(["match", s.matchId, s.lang])?.view.viewer, qc.getQueryData<MatchState>(["match", s.matchId, s.lang])?.revision);
    },
    onMutate: (owner): TextDelivery | undefined => dropHeldFaults(owner, ansMut.reset),
    onSuccess: onState,
    onError: onStepError,
  });
  const concedeMut = useMutation<MatchState, unknown, Operation<number>, TextDelivery | undefined>({
    mutationFn: (op: Operation<number>) => {
      if (!isCurrent(op)) throw new Error("Match session ended");
      const { input, session: s } = op;
      return postConcede(s.matchId as string, input, s.lang, s.token ?? undefined, qc.getQueryData<MatchState>(["match", s.matchId, s.lang])?.revision);
    },
    onMutate: (owner): TextDelivery | undefined => dropHeldFaults(owner, concedeMut.reset),
    onSuccess: onState,
    onError: onStepError,
  });
  const textReviewRequired = textRejectedFor != null && textRejectedFor.state === data && textRejectedFor.query === query && textRejectedFor.revision === revision;
  const mutationsRef = useRef([actMut, ansMut, concedeMut]);
  mutationsRef.current = [actMut, ansMut, concedeMut];
  const currentMutations = [actMut, ansMut, concedeMut].filter(m => m.variables != null && isCurrent(m.variables));
  const mutError = currentMutations.map(m => m.error).find(error => error != null &&
    (textReviewRequired || !(error instanceof Error && error.message === CARD_TEXT_REVIEW_REQUIRED)));
  const inputError = mutError ? mutError instanceof Error ? mutError.message : String(mutError) : (data?.fault?.error ?? openingFault);

  return {
    state: data,
    textReviewRequired,
    nonce,
    log: logData && logData.viewer === viewer ? logData : { entries: [], cards: {} },
    inputBlocked: uncertainOperation?.session === session,
    pending: currentMutations.some(m => m.isPending) || replaying,
    waitingOpponent: replaying,
    inFlight: (!replaying ? data?.in_flight_events : undefined) ?? (inFlightViewer.current === viewer ? inFlight : []),
    // A READ can report an abandoned step too: it heals a record stranded on the bot's own
    // decision by driving the bot on, and that drive can be given up on like any other. The
    // answer stays 200 — the board beside the marker is the recovered one — so the failure rides
    // in the body with no mutation to hang on. The newest server report wins: a heal's failure
    // describes the board on screen right now, the creation's how the table opened.
    inputError,
    attachPresentation,
    onAct: (input) => actMut.mutate({ input, ...receipt() }),
    onAnswer: (input) => ansMut.mutate({ input, ...receipt() }),
    isLoading,
    loadError: error,
    refetch: () => {
      if (uncertainOperation?.session !== session) { void refetch(); return; }
      const owner = receipt();
      void synchronizeAiOperation(uncertainOperation.id, lang, token ?? undefined, matchId).then(state => {
        if (!isCurrent(owner) || uncertainOperationRef.current?.id !== uncertainOperation.id) return;
        uncertainOperationRef.current = null;
        setUncertainOperation(null);
        for (const mutation of mutationsRef.current) {
          if (mutation.error instanceof AiOperationUncertain && mutation.error.operationId === uncertainOperation.id) mutation.reset();
        }
        onState(state, owner);
      }).catch(error => {
        if (!isCurrent(owner) || uncertainOperationRef.current?.id !== uncertainOperation.id) return;
        if (!(error instanceof AiOperationUncertain)) {
          uncertainOperationRef.current = null;
          setUncertainOperation(null);
          for (const mutation of mutationsRef.current) {
            if (mutation.error instanceof AiOperationUncertain && mutation.error.operationId === uncertainOperation.id) mutation.reset();
          }
          setOpeningFault(error instanceof Error ? error.message : String(error));
          if (error instanceof EngineStepFailed || error instanceof AiOperationRecovered) onStepError(error, owner, undefined);
          else void refetch();
        }
      });
    },
    concede: (input) => concedeMut.mutate({ input, ...receipt() }),
  };
}
