// @vitest-environment jsdom
// The hotseat/bot transport is the OTHER side of the split made when the replay page stopped
// asking for the plan-ack. This driver pushes state and must keep asking: it arms its waiter
// synchronously between `setQueryData` and the re-render, so the view's nonce-keyed flush is
// still ahead of it and will release it. Drop the ack here and the bot's steps stop animating —
// the queue reads "nothing pending" because the view has not turned that push into cues yet,
// and a whole bot turn flashes past in one frame.
import { act, useEffect } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (k: string) => k, i18n: { language: "en" } }),
}));
vi.mock("../auth/AuthProvider", () => ({ useAuth: () => ({ token: null }) }));
vi.mock("../../lib/activeMatch", () => ({ clearActiveMatch: vi.fn() }));
vi.mock("../../api/client", () => ({
  getMatchState: vi.fn(),
  getMatchLog: vi.fn(),
  postAction: vi.fn(),
  postAnswer: vi.fn(),
  postConcede: vi.fn(),
  synchronizeAiOperation: vi.fn(),
}));

import { clearActiveMatch } from "../../lib/activeMatch";
import { getMatchLog, getMatchState, postAction, postAnswer, postConcede, synchronizeAiOperation } from "../../api/client";
import { useLocalMatch, type LocalMatch } from "./useLocalMatch";
import { stepFailureKey } from "./stepFailure";
import type { PresentationGate } from "./controller";
import type { Action, ClientEvent, MatchState, PlayerView } from "../../types";
import {
  ENGINE_OPENING_FAILED,
  CARD_TEXT_REVIEW_REQUIRED,
  ENGINE_STEP_FAILED,
  EngineStepFailed,
  AiOperationUncertain,
  AiOperationRecovered,
  createFault,
} from "../../lib/serverError";

const getMatchStateMock = vi.mocked(getMatchState);
const getMatchLogMock = vi.mocked(getMatchLog);
const postActionMock = vi.mocked(postAction);

const board = () =>
  ({ viewer: 0, turn: 0, phase: "Main", players: [{}, {}] }) as unknown as PlayerView;

/** A step's events are its fingerprint — which one the drive is parked on is the whole test. */
const marker = (tag: string): ClientEvent =>
  ({ Drew: { player: 0, card: { card: tag } } }) as unknown as ClientEvent;

const state = (events: ClientEvent[]): MatchState =>
  ({
    match_id: "m1",
    to_act: 0,
    view: board(),
    decision: null,
    legal_actions: [],
    pending_chooser: null,
    pending_intent: null,
    winner: null,
    cards: {},
    events,
  }) as unknown as MatchState;

/** What one step's cues "cost" here. */
const CUE_MS = 200;

/** The view's half of the gate: `waitPlanned` resolvers are released only by an explicit flush,
 * exactly as `MatchView`'s nonce-keyed layout effect releases them, and `waitIdle` takes as long
 * as the step's cues do.
 *
 * `waitIdle` deliberately does NOT resolve instantly — an always-instant queue would make
 * "awaits the ack THEN the cues" indistinguishable from "awaits the ack and nothing else". */
function matchViewGate() {
  let armed: (() => void)[] = [];
  const gate: PresentationGate = {
    waitPlanned: () => new Promise<void>((resolve) => armed.push(resolve)),
    waitIdle: () => new Promise<void>((resolve) => window.setTimeout(resolve, CUE_MS)),
  };
  return {
    gate,
    flush: () => {
      const waiters = armed;
      armed = [];
      waiters.forEach((resolve) => resolve());
    },
  };
}

let ui: LocalMatch | null = null;

function Attach({
  attach,
  gate,
}: {
  attach?: (g: PresentationGate | null) => void;
  gate: PresentationGate;
}) {
  useEffect(() => {
    attach?.(gate);
    return () => attach?.(null);
  }, [attach, gate]);
  return null;
}

function Harness({ gate, openingError }: { gate: PresentationGate; openingError?: string }) {
  const match = useLocalMatch("m1", openingError);
  ui = match;
  return <Attach attach={match.attachPresentation} gate={gate} />;
}

const eventTags = () =>
  (ui?.state?.events ?? []).map(
    (e) => (e as unknown as { Drew: { card: { card: string } } }).Drew.card.card,
  );

describe("bot step pacing", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  it("clears the active match pointer when an action ends in a draw", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockResolvedValue({ ...state([]), result: { kind: "draw" } });
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(10); });
    vi.mocked(clearActiveMatch).mockClear();
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.result).toEqual({ kind: "draw" });
    expect(clearActiveMatch).toHaveBeenCalledWith("m1");
  });

  it.each(["before", "after"])("clears an obsolete source rejection received %s a successful identical refetch", async ordering => {
    getMatchStateMock.mockResolvedValue(state([]));
    let reject!: (error: Error) => void;
    postActionMock.mockImplementationOnce(() => new Promise((_resolve, fail) => { reject = fail; }));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(10); });
    const held = ui?.state;
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    if (ordering === "before") {
      await act(async () => { reject(new Error(CARD_TEXT_REVIEW_REQUIRED)); await vi.advanceTimersByTimeAsync(10); });
      expect(ui?.textReviewRequired).toBe(true);
      expect(ui?.inputError).toBe(CARD_TEXT_REVIEW_REQUIRED);
    }
    await act(async () => { await qc.refetchQueries({ queryKey: ["match", "m1", "en"] }); await vi.advanceTimersByTimeAsync(10); });
    if (ordering === "after") {
      await act(async () => { reject(new Error(CARD_TEXT_REVIEW_REQUIRED)); await vi.advanceTimersByTimeAsync(10); });
    }
    expect(ui?.state).toBe(held);
    expect(ui?.textReviewRequired).toBe(false);
    expect(ui?.inputError).toBeNull();
  });

  it.each(["answer", "concede", "fault"] as const)("does not hide a newer %s error behind an obsolete source rejection", async kind => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockRejectedValueOnce(new Error(CARD_TEXT_REVIEW_REQUIRED));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(10); ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.textReviewRequired).toBe(true);
    await act(async () => { await qc.refetchQueries({ queryKey: ["match", "m1", "en"] }); await vi.advanceTimersByTimeAsync(10); });
    if (kind === "fault") {
      getMatchStateMock.mockResolvedValue({ ...state([]), fault: { error: "new engine fault" } });
      await act(async () => { await qc.refetchQueries({ queryKey: ["match", "m1", "en"] }); await vi.advanceTimersByTimeAsync(10); });
    } else {
      const send = vi.mocked(kind === "answer" ? postAnswer : postConcede);
      send.mockReset();
      send.mockRejectedValueOnce(new Error("new operation failure"));
      await act(async () => { if (kind === "answer") ui?.onAnswer({ Number: 0 }); else ui?.concede(0); await vi.advanceTimersByTimeAsync(10); });
    }
    expect(ui?.textReviewRequired).toBe(false);
    expect(ui?.inputError).toBe(kind === "fault" ? "new engine fault" : "new operation failure");
  });

  it.each(["action", "answer", "concede"] as const)("invalidates text on a rejected %s without replacing the board or its nonce", async kind => {
    const initial = state([]);
    getMatchStateMock.mockResolvedValue(initial);
    const send = kind === "action" ? postActionMock : kind === "answer" ? vi.mocked(postAnswer) : vi.mocked(postConcede);
    send.mockReset();
    send.mockRejectedValueOnce(new Error(CARD_TEXT_REVIEW_REQUIRED))
      .mockRejectedValueOnce(new Error("unrelated input failure"));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(10); });
    const held = ui?.state;
    const nonce = ui?.nonce;
    const submit = () => kind === "action" ? ui?.onAct("Pass") : kind === "answer" ? ui?.onAnswer({ Number: 0 }) : ui?.concede(0);
    await act(async () => { submit(); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.textReviewRequired).toBe(true);
    expect(ui?.state).toBe(held);
    expect(ui?.nonce).toBe(nonce);
    await act(async () => { submit(); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.inputError).toBe("unrelated input failure");
    expect(ui?.textReviewRequired).toBe(true);
    expect(ui?.nonce).toBe(nonce);
    await act(async () => { await ui?.refetch(); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state).toBe(held);
    expect(ui?.textReviewRequired).toBe(false);
  });

  it.each(["human", "bot", "bot without new history"])("keeps a log-only source invalidation through %s deltas until a full refetch", async mode => {
    const cached = { viewer: 0, entries: [{ seq: 0, turn_count: 0, actor: 0, events: [] }],
      cards: { TEST: { name: "Stale translation", colors: [], card_type: "digimon", effect: "Old text" } } };
    const invalid = { viewer: 0, entries: mode === "bot without new history" ? [] : [{ seq: 1, turn_count: 0, actor: 0, events: [] }],
      cards: {}, text_review_required: true };
    getMatchStateMock.mockResolvedValue(state([]));
    getMatchLogMock.mockResolvedValueOnce(cached).mockResolvedValueOnce(invalid).mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    postActionMock.mockResolvedValue(mode === "human" ? state([]) : {
      ...state([]), bot_steps: [{ view: board(), events: [], committed: true, log_seq: mode === "bot without new history" ? 0 : 1 }],
    });
    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(<QueryClientProvider client={qc}><Harness gate={gate} /></QueryClientProvider>);
      await vi.advanceTimersByTimeAsync(10);
    });
    await act(async () => { await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.log.cards).toEqual(cached.cards);
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.text_review_required).not.toBe(true);
    expect(ui?.log.text_review_required).toBe(true);
    expect(ui?.log.cards).toEqual({});
    expect(ui?.log.entries[0]).toEqual(cached.entries[0]);
    if (mode !== "human") {
      flush();
      await act(async () => { await vi.advanceTimersByTimeAsync(CUE_MS + 10); });
    }
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.log.text_review_required).toBe(true);
    expect(ui?.log.cards).toEqual({});
    getMatchLogMock.mockResolvedValue(cached);
    await act(async () => { await qc.refetchQueries({ queryKey: ["matchLog", "m1", "en", 0] }); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.log.text_review_required).not.toBe(true);
    expect(ui?.log.cards).toEqual(cached.cards);
  });

  it("isolates hotseat private logs and pending history, including a late previous-seat reply", async () => {
    const inspection: ClientEvent = { CardsInspected: { viewer: 0, player: 0, zone: "Security", cards: ["PRIVATE-544"] } };
    const hidden: ClientEvent = { CardsInspected: { viewer: 0, player: 0, zone: "Security", cards: [null] } };
    const own = { ...state([]), in_flight_events: [inspection] };
    const incoming = { ...state([]), to_act: 1, view: { ...board(), viewer: 1 }, in_flight_events: [hidden] };
    const entry = (event: ClientEvent) => ({ seq: 0, turn_count: 0, actor: 0, events: [event] });
    const ownLog = { viewer: 0, entries: [entry(inspection)], cards: {} };
    const foreignLog = { viewer: 1, entries: [entry(hidden)], cards: {} };
    let late!: (value: typeof ownLog) => void;
    getMatchStateMock.mockResolvedValue(own);
    getMatchLogMock.mockResolvedValue(foreignLog).mockResolvedValueOnce(ownLog)
      .mockImplementationOnce(() => new Promise(resolve => { late = resolve; }));
    postActionMock.mockResolvedValueOnce(own).mockResolvedValueOnce(incoming);
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const { gate } = matchViewGate();
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(10); });
    expect(JSON.stringify(ui?.log)).toContain("PRIVATE-544");
    expect(ui?.inFlight).toEqual([inspection]);
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(JSON.stringify(ui?.inFlight)).toContain("PRIVATE-544");
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.view.viewer).toBe(1);
    expect(JSON.stringify(ui?.log)).not.toContain("PRIVATE-544");
    expect(ui?.inFlight).toEqual([hidden]);
    expect(ui?.log.entries).toEqual(foreignLog.entries);
    await act(async () => { late(ownLog); await vi.advanceTimersByTimeAsync(10); });
    expect(JSON.stringify(ui?.log)).not.toContain("PRIVATE-544");
    expect(ui?.inFlight).toEqual([hidden]);
    expect(getMatchLogMock.mock.calls.slice(2).some(call => call[1] === undefined)).toBe(true);
  });

  it("keeps future private history out of a paced bot step and restores the final pending snapshot", async () => {
    const hidden: ClientEvent = { CardsInspected: { viewer: 1, player: 1, zone: "Security", cards: [null] } };
    const own: ClientEvent = { CardsInspected: { viewer: 0, player: 0, zone: "Security", cards: ["CURRENT-PRIVATE"] } };
    getMatchStateMock.mockResolvedValue({ ...state([]), in_flight_events: [] });
    postActionMock.mockResolvedValue({
      ...state([]), pending_chooser: 0, in_flight_events: [hidden, own],
      bot_steps: [
        { view: board(), events: [hidden], committed: false, in_flight_from: 0 },
        { view: board(), events: [own], committed: false, in_flight_from: 0 },
      ],
    } as unknown as MatchState);
    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness gate={gate} /></QueryClientProvider>));
    await act(async () => { await vi.advanceTimersByTimeAsync(0); });
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.inFlight).toEqual([hidden]);
    expect(JSON.stringify(ui?.inFlight)).not.toContain("CURRENT-PRIVATE");
    flush();
    await act(async () => { await vi.advanceTimersByTimeAsync(CUE_MS); });
    expect(ui?.inFlight).toEqual([hidden, own]);
    flush();
    await act(async () => { await vi.advanceTimersByTimeAsync(CUE_MS); });
    expect(ui?.pending).toBe(false);
    expect(ui?.inFlight).toEqual([hidden, own]);
  });

  it("holds each bot step until the view acknowledges it planned that push", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockResolvedValue({
      ...state([]),
      pending_attack: true,
      bot_steps: [
        { view: board(), events: [marker("step0")], pending_attack: true, committed: true, log_seq: 1 },
        { view: board(), events: [marker("step1")], pending_attack: false, committed: true, log_seq: 2 },
      ],
    } as unknown as MatchState);

    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1_000);
    });
    // Parked on the first step: the ack has not come. Without it in the wait, both steps would
    // already have gone by.
    expect(eventTags()).toEqual(["step0"]);
    expect(ui?.state?.pending_attack).toBe(true);

    // The ack lands, but the step's cues have not finished — the board must still be showing it.
    // Without this the test would also pass on a wait that dropped the queue half entirely.
    flush();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(eventTags()).toEqual(["step0"]);

    await act(async () => {
      await vi.advanceTimersByTimeAsync(CUE_MS);
    });
    expect(eventTags()).toEqual(["step1"]);
    expect(ui?.state?.pending_attack).toBe(false);
  });

  it("clears only the synchronized operation error when manual synchronization succeeds", async () => {
    getMatchStateMock.mockResolvedValue({ ...state([]), revision: 1 });
    postActionMock.mockRejectedValueOnce(new AiOperationUncertain("receipt-one"));
    vi.mocked(synchronizeAiOperation).mockResolvedValueOnce({ ...state([]), revision: 2 });
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => { root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.inputBlocked).toBe(true);
    expect(ui?.inputError).toBe("ai_operation_uncertain");
    await act(async () => { ui?.refetch(); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.revision).toBe(2);
    expect(ui?.inputBlocked).toBe(false);
    expect(ui?.inputError).toBeNull();
  });

  it("an older synchronization failure cannot unlock a newer unknown operation", async () => {
    getMatchStateMock.mockResolvedValue({ ...state([]), revision: 1 });
    postActionMock.mockRejectedValueOnce(new AiOperationUncertain("receipt-A"));
    let fast!: (error: Error) => void;
    let slow!: (error: Error) => void;
    vi.mocked(synchronizeAiOperation).mockReturnValueOnce(new Promise((_, reject) => { fast = reject; }))
      .mockReturnValueOnce(new Promise((_, reject) => { slow = reject; }));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => { root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.refetch(); ui?.refetch(); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { fast(new EngineStepFailed({ ...state([]), revision: 2 })); await vi.advanceTimersByTimeAsync(10); });
    postActionMock.mockRejectedValueOnce(new AiOperationUncertain("receipt-B"));
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.inputBlocked).toBe(true);
    await act(async () => { slow(new EngineStepFailed({ ...state([]), revision: 2 })); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.inputBlocked).toBe(true);
    expect(ui?.inputError).toBe("ai_operation_uncertain");
  });

  it("consumes one receipt synchronously so batched synchronization replies cannot roll the board back", async () => {
    getMatchStateMock.mockResolvedValue({ ...state([]), revision: 1 });
    postActionMock.mockRejectedValueOnce(new AiOperationUncertain("receipt-A"));
    let first!: (state: MatchState) => void;
    let second!: (state: MatchState) => void;
    vi.mocked(synchronizeAiOperation).mockReturnValueOnce(new Promise(resolve => { first = resolve; }))
      .mockReturnValueOnce(new Promise(resolve => { second = resolve; }));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => { root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.refetch(); ui?.refetch(); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { first({ ...state([]), revision: 5 }); second({ ...state([]), revision: 4 }); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.revision).toBe(5);
    expect(ui?.inputBlocked).toBe(false);
  });

  it("adopts a recovered board without blocking and clears its notice on the next input kind", async () => {
    getMatchStateMock.mockResolvedValue({ ...state([]), revision: 1 });
    postActionMock.mockRejectedValueOnce(new AiOperationRecovered({ ...state([]), revision: 2 }));
    vi.mocked(postAnswer).mockResolvedValueOnce({ ...state([]), revision: 3 });
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => { root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>); await vi.advanceTimersByTimeAsync(10); });
    await act(async () => { ui?.onAct("Pass"); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.revision).toBe(2);
    expect(ui?.inputBlocked).toBe(false);
    expect(ui?.inputError).toBe("ai_operation_synchronized");
    await act(async () => { ui?.onAnswer({ Number: 0 }); await vi.advanceTimersByTimeAsync(10); });
    expect(ui?.state?.revision).toBe(3);
    expect(ui?.inputError).toBeNull();
  });

  it.each(["action", "answer"] as const)("sends the current viewer with each %s", async (kind) => {
    const initial = { ...state([]), revision: 17, view: { ...board(), viewer: 1 } };
    getMatchStateMock.mockResolvedValue(initial);
    const send = kind === "action" ? postActionMock : vi.mocked(postAnswer);
    send.mockReset();
    send.mockResolvedValue(initial);
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(<QueryClientProvider client={qc}><Harness gate={matchViewGate().gate} /></QueryClientProvider>);
      await vi.advanceTimersByTimeAsync(0);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    await act(async () => {
      if (kind === "action") ui?.onAct({} as Action);
      else ui?.onAnswer({ Number: 0 });
    });
    expect(send).toHaveBeenCalledWith("m1", kind === "action" ? {} : { Number: 0 }, "en", undefined, 1, 17);
  });
});

describe("bot step board stream", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  /** A patch that would only ever verify against the board it was computed from. */
  const delta = (seq: number) =>
    ({ seq, base_seq: seq + 1, events_len: 1, kind: "Settled", patch: { obj: {} }, board_hash: `h${seq}` });

  // Each replayed step stands on its OWN board. Letting a step inherit the final push's stream
  // hands the client patches computed against a board it is not showing: every one fails its
  // hash, and a bot turn resyncs the match instead of animating.
  it("gives each replayed step its own board stream, never the final push's", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockResolvedValue({
      ...state([]),
      board_seq: 30,
      board_base_seq: 20,
      board_deltas: [delta(29)],
      bot_steps: [
        {
          view: board(),
          events: [marker("step0")],
          committed: true,
          log_seq: 1,
          board_seq: 10,
          board_base_seq: 5,
          board_deltas: [delta(9)],
        },
        {
          view: board(),
          events: [marker("step1")],
          committed: true,
          log_seq: 2,
          board_seq: 20,
          board_base_seq: 10,
          board_deltas: [delta(19)],
        },
      ],
    } as unknown as MatchState);

    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    await act(async () => {
      ui?.onAct({} as Action);
    });

    const stream = () => ({
      seq: ui?.state?.board_seq,
      base: ui?.state?.board_base_seq,
      deltas: (ui?.state?.board_deltas ?? []).map((d) => d.seq),
    });

    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(stream()).toEqual({ seq: 10, base: 5, deltas: [9] });

    flush();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(CUE_MS);
    });
    expect(stream()).toEqual({ seq: 20, base: 10, deltas: [19] });

    // The settle re-asserts the board the last step already stood on. Claiming a predecessor the
    // client has already consumed reads as a missed push and would resync every bot turn.
    flush();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(CUE_MS);
    });
    expect(ui?.state?.board_base_seq).toBe(0);
    expect(ui?.state?.board_deltas).toEqual([]);
  });
});

// An abandoned engine step is a failure that still moved the board: the server keeps whatever the
// step committed before giving up, so the pre-step board on screen is one it no longer holds.
// Before this, the hotseat driver only set `inputError` — the table stayed stale until a reload.
describe("an abandoned engine step", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  /** The half that committed: the turn passed to seat 1 before the chained opening faulted. */
  const committedHalf = () =>
    ({ ...state([]), view: { ...board(), turn: 1 } }) as unknown as MatchState;

  async function mount() {
    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    return { flush };
  }

  // REVERT-PROOF: drop `onError: onStepError` from the action mutation and the board stays on
  // turn 0 — the stale table this fixes.
  it("adopts the board the failure carries, without silencing the failure", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockRejectedValue(new EngineStepFailed(committedHalf()));
    await mount();
    expect(ui?.state?.view.turn).toBe(0);

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.state?.view.turn).toBe(1);
    // The player still has to be told the action did not resolve — a silent recovery would read
    // as "my click did nothing".
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);
  });

  // A server that sends the bare marker (no state, or one it could not assemble) must not leave
  // the table stale either: the client goes and asks for the board.
  it("re-fetches the board when the failure carries none", async () => {
    getMatchStateMock.mockResolvedValueOnce(state([])).mockResolvedValue(committedHalf());
    postActionMock.mockRejectedValue(new EngineStepFailed());
    await mount();
    expect(ui?.state?.view.turn).toBe(0);

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.state?.view.turn).toBe(1);
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);
  });

  // The server sends the bot steps that DID run before its own half gave up, precisely so the
  // client can animate its way to the recovered board. Settling straight onto that board threw
  // the whole bot turn away and, because the board stream had moved on several positions, read
  // as a missed push — the table resynced on top of the error line.
  //
  // REVERT-PROOF: put `settle(err.state)` back in `onStepError` and the state jumps to the final
  // push (its own events, not the step's) in one go → the parked-on-the-bot-step assertion fails.
  it("replays the bot steps the failure carries instead of skipping the turn", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockRejectedValue(
      new EngineStepFailed({
        ...committedHalf(),
        events: [marker("final")],
        bot_steps: [
          {
            view: { ...board(), turn: 1 },
            events: [marker("botstep")],
            committed: true,
            log_seq: 1,
            board_seq: 10,
            board_base_seq: 0,
            board_deltas: [],
          },
        ],
      } as unknown as MatchState),
    );
    const { flush } = await mount();
    expect(ui?.state?.view.turn).toBe(0);

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(eventTags()).toEqual(["botstep"]);
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);

    // …and the replay still settles on the recovered board, with the failure still on screen.
    flush();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(CUE_MS);
    });
    expect(ui?.state?.view.turn).toBe(1);
    expect(ui?.state?.board_base_seq).toBe(0);
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);
    expect(getMatchStateMock).toHaveBeenCalledTimes(1); // no resync refetch
  });
});

// Creating a match drives the bot's opening server-side, and that drive can be abandoned. The
// answer stays 201 — the match exists — so the failure travels in the body; without carrying it
// onto the table the player opened on a board that could not be played and was told nothing.
describe("a bot opening the server abandoned", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  // REVERT-PROOF: drop `fault` from `createFault`, or `openingFault` from the hook's
  // `inputError`, and the table opens with no error line → the first assertion fails.
  it("shows the create response's fault, until the player acts", async () => {
    // The wire shape `POST /v1/matches` answers with when the bot's opening is abandoned. The
    // server has ONE marker for every abandoned step; the creation channel re-tags it, because
    // the table says something different about a step the player never sent.
    const created = { ...state([]), fault: { error: ENGINE_STEP_FAILED } } as unknown as MatchState;
    expect(createFault(created)).toBe(ENGINE_OPENING_FAILED);

    getMatchStateMock.mockResolvedValue(state([]));
    postActionMock.mockResolvedValue(state([]));
    const { gate } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} openingError={createFault(created) ?? undefined} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.inputError).toBe(ENGINE_OPENING_FAILED);

    // It describes the creation, not the table: the player's own step replaces it.
    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.inputError).toBeNull();
  });

  // A clean creation carries no marker, so the table opens quiet.
  it("stays quiet when the creation reported nothing", () => {
    expect(createFault(state([]))).toBeNull();
  });
});

// Reading a match HEALS a record stranded on the bot's own decision by driving the bot on, and
// that drive can be abandoned like any other. The answer stays 200 — a read is not the player's
// move, and failing it would deny them the board the heal recovered — so the failure travels in
// the body, and the table has to say so.
describe("a heal the server abandoned", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  // REVERT-PROOF: drop `readFault` from the hook's `inputError` and the table shows nothing at
  // all on a board the player cannot move on → the first two assertions fail.
  it("shows the read's fault as the stuck sentence, until the player acts", async () => {
    // The wire shape `GET /v1/matches/{id}` answers with when the heal gave up: the recovered
    // board — here one the human cannot move on (the bot is to act, nothing pending) — plus the
    // marker every abandoned step sends.
    const healed = {
      ...state([]),
      to_act: 1,
      fault: { error: ENGINE_STEP_FAILED },
    } as unknown as MatchState;
    getMatchStateMock.mockResolvedValue(healed);
    postActionMock.mockResolvedValue(state([]));
    const { gate } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);
    // A dead board gets the sentence that names the way out, not the generic one.
    expect(
      stepFailureKey(ui?.inputError ?? null, ui?.state, {
        standalone: true,
        exitControlShown: true,
        resolving: false,
      }),
    ).toBe("play.engineStepStuck");

    // It describes a step the player never sent: their own input replaces it.
    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.inputError).toBeNull();
  });

  // A read that reports nothing leaves the table quiet.
  it("stays quiet when the read reported nothing", async () => {
    getMatchStateMock.mockResolvedValue(state([]));
    const { gate } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(ui?.inputError).toBeNull();
  });
});

// `onMutate` runs on EVERY input, so what it does to the cache sits on the hot path. A cache
// write is not the same thing as a change of contents: TanStack stamps `dataUpdatedAt` for any
// updater that does not return `undefined`, and the view's orchestration is keyed on that stamp.
describe("dismissing a held fault", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getMatchStateMock.mockReset();
    getMatchLogMock.mockReset();
    postActionMock.mockReset();
    getMatchLogMock.mockResolvedValue({ viewer: 0, entries: [], cards: {} });
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  const key = ["match", "m1", "en"] as const;

  /** Mount the hook on `first` and hand back the client its cache lives in. The action never
   * settles: this is about `onMutate` alone, and a success would re-stamp the cache for real. */
  const mounted = async (first: MatchState) => {
    getMatchStateMock.mockResolvedValue(first);
    postActionMock.mockReturnValue(new Promise<MatchState>(() => {}));
    const { gate } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} />
        </QueryClientProvider>,
      );
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    return qc;
  };

  // REVERT-PROOF: write the cache unconditionally (drop the `getQueryData(...)?.fault` guard)
  // and the stamp moves on an input that changed nothing → both assertions fail.
  it("leaves the cache alone when there is no marker to drop", async () => {
    const qc = await mounted(state([]));
    const stamp = qc.getQueryState(key)?.dataUpdatedAt;
    const nonce = ui?.nonce;
    expect(stamp).toBeGreaterThan(0);
    // Move the clock first, so a write would show up as a DIFFERENT stamp, not the same number.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1_000);
    });

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(qc.getQueryState(key)?.dataUpdatedAt).toBe(stamp);
    // The stamp is the view's orchestration key: a fresh one replays the push the table has
    // already consumed, which the board stream reads as a missed push.
    expect(ui?.nonce).toBe(nonce);
  });

  it("drops the marker a read left behind, on the player's next input", async () => {
    const withFault = { ...state([]), fault: { error: ENGINE_STEP_FAILED } } as unknown as MatchState;
    const qc = await mounted(withFault);
    expect(ui?.inputError).toBe(ENGINE_STEP_FAILED);

    await act(async () => {
      ui?.onAct({} as Action);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(qc.getQueryData<MatchState>(key)?.fault).toBeNull();
    expect(ui?.inputError).toBeNull();
  });
});
