// @vitest-environment jsdom
// WHEN the held board moves — the one thing about it that unit tests of the arithmetic cannot see.
//
// The board advance and the renderer's "that ghost is gone" report describe the same instant, and
// they are two different components' state. They land in the same paint only because BOTH run in
// LAYOUT effects: a passive advance leaves a scheduling boundary in between, and the browser paints
// there — one frame with the departed card back on the board it has already left. That is exactly
// the frame sticky `departed` set existed to cover, and deleting the set is
// only safe while the advance stays in the layout phase.
//
// Nothing else in the suite can tell the two apart: with `useEffect` the whole file still passes.
// So this mounts the real `MatchView` and reads the DOM SYNCHRONOUSLY after the event that
// completes a cue — before any scheduler turn, which is where a passive effect would run.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { applyDelta, boardHash } from "./boardDelta";
import type { ClientEvent, MatchState, PlayerView } from "../../types";
import { isGated } from "./cutins";
import type { PresentationCue } from "./presentationPlan";
import type { MatchController, PresentationGate } from "./controller";

vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (k: string) => k }) }));
vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./DecisionModal", () => ({ default: () => null }));
vi.mock("./ConcedeButton", () => ({ default: () => null }));
vi.mock("./EndBattleButton", () => ({ default: () => null }));
vi.mock("./HoverDetail", () => ({
  BattleHoverProvider: ({ children }: { children?: unknown }) => children,
}));

/** Stands in for the table + its renderers. It reports the two facts the timing is about: which
 * board is on screen, and whether the tile a cue is speaking for is still hidden — the latter from
 * a LAYOUT effect, exactly like `MoveLayer`'s airborne report. */
vi.mock("./BattleTable", async () => {
  const { useLayoutEffect, useState } = await import("react");
  return {
    handCountOf: () => 0,
    default: ({
      state,
      presentationJobs,
      onPresentationComplete,
      disabled,
    }: {
      state: MatchState;
      presentationJobs: PresentationCue[];
      disabled: boolean;
      onPresentationComplete: (id: number) => void;
    }) => {
      const [hidden, setHidden] = useState(false);
      useLayoutEffect(() => {
        setHidden(presentationJobs.length > 0);
      }, [presentationJobs]);
      // Every COMMITTED render, in order — the frames a browser would have had the chance to
      // paint. The assertion is about which of them exist, not about when they happened.
      (globalThis as { __frames?: string[] }).__frames?.push(
        `${state.board_seq}:${hidden ? "hidden" : "shown"}`,
      );
      const job = presentationJobs[0];
      return (
        <div>
          <div
            data-testid="board"
            data-seq={String(state.board_seq)}
            data-viewer={state.view.viewer}
            data-cutin={presentationJobs.map((j) => ("fire" in j ? j.fire : undefined)).filter(Boolean).map((f) => `${f?.key}:${f?.side}`).join(",")}
            data-hidden={String(hidden)}
            data-disabled={String(disabled)}
            data-cards={Object.keys(state.cards).join(",")}
            data-events={presentationJobs.flatMap((j) => "events" in j ? j.events.map((e) => Object.keys(e)[0]) : []).join(",")}
            data-jobs={presentationJobs.map((j) => j.kind).join(",")}
          />
          <button
            type="button"
            data-testid="land"
            onClick={() => job && onPresentationComplete(job.id)}
          />
        </div>
      );
    },
  };
});

const { default: MatchView } = await import("./MatchView");

const side = (isViewer: boolean) => ({
  is_viewer: isViewer,
  hand: { Owned: [] as string[] },
  battle: [],
  breeding: [],
  trash: [],
  deck_count: 30,
  egg_deck_count: 0,
  security_count: 5,
  security_faceup: [],
  hidden: [],
  hidden_count: 0,
});

const view = (memory: number): PlayerView =>
  ({
    viewer: 0,
    turn: 0,
    phase: "Main",
    memory,
    turn_count: 3,
    winner: null,
    players: [side(true), side(false)],
  }) as unknown as PlayerView;

/** A card leaving the field: the planner turns it into a cue, which is what holds the board. */
const departure: ClientEvent = {
  Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Battle" },
} as unknown as ClientEvent;

const base = (over: Partial<MatchState>): MatchState =>
  ({
    match_id: "m",
    to_act: 0,
    view: view(3),
    decision: null,
    legal_actions: [],
    winner: null,
    cards: {},
    events: [],
    board_seq: 1,
    board_base_seq: 0,
    board_deltas: [],
    ...over,
  }) as unknown as MatchState;

const controllerFor = (state: MatchState, nonce: number): MatchController =>
  ({
    state,
    nonce,
    log: { entries: [], cards: {} },
    pending: false,
    inputError: null,
    onAct: () => {},
    onAnswer: () => {},
  }) as unknown as MatchController;

describe("the held board advances in the same commit as the cue that released it", () => {
  let host: HTMLDivElement;
  let root: Root;

  beforeEach(() => {
    // Deliberately NOT an act environment: `act` queues discrete-event updates and flushes them on
    // exit, which would hide the very difference under test (a passive advance would look
    // synchronous). The renders below are driven with `flushSync` instead.
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = false;
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    flushSync(() => root.unmount());
    host.remove();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  const board = () => host.querySelector('[data-testid="board"]') as HTMLElement;
  const settle = () => new Promise<void>((r) => setTimeout(r, 0));

  it.each(["controller", "state", "log"] as const)("%s text invalidation suppresses held metadata without changing the animation cursor", async (via) => {
    const card = { card_number: "P-009", name: "Old translation", card_type: "digimon", colors: [] };
    const first = base({ cards: { "P-009": card } });
    flushSync(() => root.render(<MatchView controller={controllerFor(first, 1)} state={first} standalone />));
    await settle();
    expect(board().dataset.cards).toBe("P-009");
    const second = base({ board_seq: 2, board_base_seq: 1, events: [departure], cards: {}, text_review_required: via === "state" });
    flushSync(() => root.render(<MatchView controller={controllerFor(second, 2)} state={second} standalone />));
    await settle();
    expect(board().dataset.cards).toBe(via === "state" ? "" : "P-009");
    expect(board().dataset.seq).toBe("1");
    const invalid = second;
    const controller = { ...controllerFor(invalid, 2), textReviewRequired: via === "controller",
      log: { entries: [], cards: {}, text_review_required: via === "log" } };
    flushSync(() => root.render(<MatchView controller={controller} state={invalid} standalone />));
    expect(board().dataset.cards).toBe("");
    expect(board().dataset.seq).toBe("1");
    const valid = { ...second, board_seq: 3, board_base_seq: 2, events: [], text_review_required: false };
    flushSync(() => root.render(<MatchView controller={controllerFor(valid, 3)} state={valid} standalone />));
    expect(board().dataset.cards).toBe("");
    expect(board().dataset.seq).toBe("1");
    host.querySelector('[data-testid="land"]')!.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    await settle();
    expect(board().dataset.seq).toBe("3");
    expect(board().dataset.disabled).toBe("false");
    expect(board().dataset.cards).toBe("");
  });

  it("does not wait for a scheduler turn — the ghost and the board move together", async () => {
    // Push one: whatever is on screen when the action arrives.
    const first = base({});
    flushSync(() =>
      root.render(<MatchView controller={controllerFor(first, 1)} state={first} standalone />),
    );
    await settle();
    expect(board().dataset.seq).toBe("1");

    // Push two: one event, and the board it settled on before the outcome. The intermediate board
    // has to verify, so its hash is taken the way the server takes it.
    const patch = { obj: { memory: { set: 9 } } } as const;
    const second = base({
      events: [departure],
      board_seq: 3,
      board_base_seq: 1,
      board_deltas: [
        {
          seq: 2,
          base_seq: 3,
          events_len: 1,
          kind: "Settled",
          patch,
          board_hash: boardHash(applyDelta(view(3), patch)),
        },
      ],
    });
    flushSync(() =>
      root.render(<MatchView controller={controllerFor(second, 2)} state={second} standalone />),
    );
    await settle();
    // Held: the cue explaining the departure has not finished, so neither board of this push may
    // be shown yet, and the tile it speaks for is hidden.
    expect(board().dataset.seq).toBe("1");
    expect(board().dataset.hidden).toBe("true");

    // From here on, record every committed render.
    const frames: string[] = [];
    (globalThis as { __frames?: string[] }).__frames = frames;

    // The ghost lands: the cue completes, and the tile it was speaking for stops being hidden.
    const land = host.querySelector('[data-testid="land"]') as HTMLElement;
    land.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    await settle();

    // Where it ends up is the easy half.
    expect(board().dataset.hidden).toBe("false");
    expect(board().dataset.seq).toBe("3");
    // And no committed render in between shows the card back on the board it has already left:
    // the un-hide and the new board arrive together.
    //
    // NOTE this half cannot, on its own, tell a layout advance from a passive one — jsdom never
    // paints, and React flushes pending passive effects before it starts the next render, so both
    // updates coalesce into one committed render either way. The phase is what a browser decides
    // on, and it is pinned by the guard below (with the measurement in the spec: `hide -` and the
    // board advance share a millisecond under a layout effect, and sit either side of a scheduling
    // boundary under a passive one).
    expect(frames).not.toContain("1:shown");
    expect(frames).toContain("3:shown");
  });

  it("does not arm a stalled-cue watchdog on an idle board", () => {
    vi.useFakeTimers();
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const state = base({});
    flushSync(() => root.render(
      <MatchView controller={controllerFor(state, 1)} state={state} standalone />,
    ));
    for (let i = 0; i < 3; i++) flushSync(() => vi.advanceTimersByTime(12000));
    expect(warn).not.toHaveBeenCalled();
  });

  it("still warns and releases a genuinely stalled cue, then stays idle", () => {
    vi.useFakeTimers();
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const first = base({});
    flushSync(() => root.render(<MatchView controller={controllerFor(first, 1)} state={first} standalone />));
    const second = base({ events: [departure], board_seq: 2, board_base_seq: 1 });
    flushSync(() => root.render(<MatchView controller={controllerFor(second, 2)} state={second} standalone />));
    expect(board().dataset.hidden).toBe("true");
    flushSync(() => vi.advanceTimersByTime(12000));
    expect(warn).toHaveBeenCalledTimes(1);
    expect(board().dataset.seq).toBe("2");
    expect(board().dataset.hidden).toBe("false");
    flushSync(() => vi.advanceTimersByTime(24000));
    expect(warn).toHaveBeenCalledTimes(1);
  });

  it("releases driver waiters when the battle screen unmounts", async () => {
    const attached: { gate: PresentationGate | null } = { gate: null };
    const state = base({});
    const controller = { ...controllerFor(state, 1), attachPresentation: (gate: PresentationGate | null) => { attached.gate = gate; } };
    flushSync(() => root.render(<MatchView controller={controller} state={state} standalone />));
    const planned = vi.fn();
    void attached.gate?.waitPlanned().then(planned);
    flushSync(() => root.render(null));
    await Promise.resolve();
    expect(planned).toHaveBeenCalledOnce();
    expect(attached.gate).toBeNull();
  });

  it.each(["timeout", "backlog"])("does not replay a held attack after %s recovery", (recovery) => {
    vi.useFakeTimers();
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const first = base({});
    flushSync(() => root.render(<MatchView controller={{ ...controllerFor(first, 1), allowAnimationCatchUp: true }} state={first} standalone />));
    const second = base({
      board_seq: 2, board_base_seq: 1, pending_chooser: 0,
      events: [
        { AttackDeclared: { attacker: { iid: 7, card: "ST1-02" }, target: null, attack_id: 1, owner: 0 } },
        { Drew: { player: 0, count: 1 } },
      ] as ClientEvent[],
    });
    flushSync(() => root.render(<MatchView controller={{ ...controllerFor(second, 2), allowAnimationCatchUp: true }} state={second} standalone />));
    expect(board().dataset.jobs).toBe("move");
    let seq = 2;
    if (recovery === "timeout") {
      flushSync(() => vi.advanceTimersByTime(12000));
    } else {
      for (seq = 3; seq <= 13; seq++) {
        const push = base({ board_seq: seq, board_base_seq: seq - 1, pending_chooser: 0 });
        flushSync(() => root.render(<MatchView controller={{ ...controllerFor(push, seq), allowAnimationCatchUp: true }} state={push} standalone />));
      }
      seq = 13;
    }
    const third = base({ board_seq: seq + 1, board_base_seq: seq });
    flushSync(() => root.render(<MatchView controller={{ ...controllerFor(third, seq + 1), allowAnimationCatchUp: true }} state={third} standalone />));
    expect(board().dataset.jobs).toBe("");
    expect(board().dataset.seq).toBe(String(seq + 1));
  });

  it.each([
    { mode: "hotseat", nextViewer: 1, masked: false },
    { mode: "fixed-seat watcher", nextViewer: 0, masked: true },
    { mode: "bot step", nextViewer: 0, masked: true },
  ])("finishes a paused Blitz attack before the next breeding choice ($mode)", ({ mode, nextViewer, masked }) => {
    vi.useFakeTimers();
    const first = base({});
    const render = (state: MatchState, nonce: number) => flushSync(() => root.render(
      <MatchView controller={controllerFor(state, nonce)} state={state} standalone />,
    ));
    render(first, 1);
    const paused = base({
      board_seq: 2, board_base_seq: 1,
      decision: { chooser: 0, kind: { ChooseCards: { options: [], min: 0, max: 1 } },
        prompt: { source: "BT5-019", timing: "OnDigivolve", intent: "Choose",
          attack: { attacker: 1, target: { Digimon: 2 } } } },
      events: [{ AttackDeclared: { attack_id: 1, owner: 0,
        attacker: { iid: 1, card: "BT5-019" }, target: { iid: 2, card: "ST1-09" }, by_blitz: true } }],
    });
    if (masked) { paused.decision = null; paused.pending_chooser = mode === "bot step" ? null : 0; paused.pending_attack = true; }
    render(paused, 2);
    expect(board().dataset.jobs).toBe("");
    const breeding = base({
      board_seq: 3, board_base_seq: 2,
      view: { ...view(1), viewer: nextViewer, turn: 1, phase: "Breeding" },
      decision: { chooser: 1, kind: { ChooseMode: { labels: [] } },
        prompt: { source: null, timing: null, intent: "Breeding" } },
      events: [{ AttackReady: { attack_id: 1, attacker: { iid: 1, card: "BT5-019" }, target: { iid: 2, card: "ST1-09" }, proceeds: true } },
        { Deleted: { card: { iid: 2, card: "ST1-09" }, cause: "Battle", attack_id: 1 } }],
    });
    if (masked) { breeding.decision = null; breeding.pending_chooser = mode === "bot step" ? null : 1; breeding.pending_attack = false; }
    render(breeding, 3);
    expect(board().dataset.cutin).toBe("attack:you");
    const events: string[] = [];
    for (let count = 0; board().dataset.jobs && count < 10; count++) {
      expect(board().dataset.viewer).toBe("0");
      expect(board().dataset.disabled).toBe("true");
      if (board().dataset.events) events.push(board().dataset.events!);
      flushSync(() => (host.querySelector('[data-testid="land"]') as HTMLElement).click());
    }
    expect(events).toEqual(["AttackDeclared", "Deleted"]);
    flushSync(() => vi.advanceTimersByTime(420));
    expect(board().dataset.seq).toBe("3");
    expect(board().dataset.viewer).toBe(String(nextViewer));
  });

  it.each([true, false])("shows the outgoing departure board with a current turn marker=%s", (turnMarker) => {
    vi.useFakeTimers();
    const first = base({ board_seq: 2, view: { ...view(3), turn: turnMarker ? 0 : 1 } });
    const render = (state: MatchState, nonce: number) => flushSync(() => root.render(
      <MatchView controller={controllerFor(state, nonce)} state={state} standalone />,
    ));
    render(first, 1);
    const outgoing = { ...view(1), turn: 1, phase: "Breeding" as const };
    const delta = (seq: number, kind: "Settled" | "TurnHandover", turn: number) => {
      const patch = { obj: { phase: { set: "Main" }, turn: { set: turn } } };
      return { seq, base_seq: 5, events_len: 1, kind, patch, board_hash: boardHash(applyDelta(outgoing, patch)) };
    };
    const second = base({
      board_seq: 5, board_base_seq: 2,
      view: { ...outgoing, viewer: 1 },
      handover: { view: outgoing, board_deltas: [delta(3, "Settled", turnMarker ? 0 : 1), delta(4, turnMarker ? "TurnHandover" : "Settled", 1)] },
      events: [departure, { Drew: { player: 1, n: 1 } }],
    });
    render(second, 2);
    expect(board().dataset.seq).toBe("2");
    flushSync(() => (host.querySelector('[data-testid="land"]') as HTMLElement).click());
    expect(board().dataset.seq).toBe(turnMarker ? "3" : "4");
    expect(board().dataset.viewer).toBe("0");
    for (let count = 0; board().dataset.jobs && count < 10; count++) {
      flushSync(() => (host.querySelector('[data-testid="land"]') as HTMLElement).click());
    }
    expect(board().dataset.seq).toBe("5");
    expect(board().dataset.viewer).toBe("0");
    expect(board().dataset.disabled).toBe("true");
    flushSync(() => vi.advanceTimersByTime(420));
    expect(board().dataset.seq).toBe("5");
    expect(board().dataset.viewer).toBe("1");
  });

  it("uses the public attack pause for masked choices in every phase", () => {
    for (const phase of ["Main", "Breeding", "Unsuspend", "Draw"] as const) {
      const state = base({ pending_chooser: 1, view: { ...view(3), phase } });
      expect(isGated({ ...state, pending_attack: true })).toBe(true);
      expect(isGated({ ...state, pending_attack: false })).toBe(false);
      expect(isGated(state)).toBe(true);
    }
    for (const intent of ["Block", "Choose", "ModeChoice"] as const) {
      const decision = { chooser: 0, kind: { ChooseMode: { labels: [] } },
        prompt: { source: null, timing: null, intent, attack: { attacker: 1, target: "Player" as const } } };
      expect(isGated(base({ decision }))).toBe(true);
      expect(isGated(base({ decision: { ...decision, prompt: { ...decision.prompt, attack: null } } }))).toBe(false);
    }
    expect(isGated(base({ pending_attack: true }))).toBe(true);
    expect(isGated(base({}))).toBe(false);
  });

  // The phase itself. A behavioural test cannot reach it (see the note above), and every other
  // test in the suite passes with the advance moved to `useEffect` — which is precisely how the
  // one-frame flicker removed would come back unnoticed. So the requirement is pinned
  // where it is decidable: the effect that consumes the board queue must be a LAYOUT effect, so
  // the board and the ghost that released it are committed with no paint in between.
  it("consumes the board queue from a layout effect, not a passive one", async () => {
    // Read through Vite's raw import: `node:fs` is not in this project's type lib, and the query
    // gives the module's own source with no transform applied.
    const src = (await import("./MatchView.tsx?raw")).default;
    const advance = src.indexOf("track.ready(unlocked)");
    expect(advance).toBeGreaterThan(0);
    // One reader of the queue, so the check cannot be diluted by a decoy copy elsewhere.
    expect(src.split("track.ready(unlocked)")).toHaveLength(2);
    const before = src.slice(0, advance);
    // The hook this code sits in is whichever one opened last before it.
    expect(before.lastIndexOf("useLayoutEffect(")).toBeGreaterThan(before.lastIndexOf("useEffect("));
  });
});
