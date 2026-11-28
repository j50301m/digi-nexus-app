// @vitest-environment jsdom
// The controls a player leaves a table with, and what the table says when it hands them a board
// they cannot play.
//
// WHICH seat surrenders: a hotseat table's viewer IS the acting seat, so the two agree there; a
// bot table pins the viewer to the human, and the bot can be the acting seat — passing the acting
// seat then surrenders the BOT and hands the human the win.
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MatchController } from "./controller";
import type { MatchState, PlayerView } from "../../types";
import { ENGINE_STEP_FAILED } from "../../lib/serverError";

// `t` echoes its key and its interpolation, so a test can read WHICH sentence was chosen and
// what was threaded into it.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (k: string, o?: Record<string, string>) => (o ? `${k}(${JSON.stringify(o)})` : k),
  }),
}));
vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./DecisionModal", () => ({ default: () => null }));
vi.mock("./EndBattleButton", () => ({
  default: ({ onEndBattle, disabled }: { onEndBattle: () => void; disabled?: boolean }) => (
    <button type="button" data-testid="end-battle" disabled={disabled} onClick={onEndBattle} />
  ),
}));
vi.mock("./HoverDetail", () => ({
  BattleHoverProvider: ({ children }: { children?: unknown }) => children,
}));
vi.mock("./BattleTable", () => ({ handCountOf: () => 0, default: () => null }));
// The real control guards itself with two confirms; the seat it forwards is the question here.
vi.mock("./ConcedeButton", () => ({
  default: ({ onConcede }: { onConcede: () => void }) => (
    <button type="button" data-testid="concede" onClick={onConcede} />
  ),
}));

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

const state = (viewer: number, toAct: number, over: Partial<MatchState> = {}): MatchState =>
  ({
    match_id: "m",
    to_act: toAct,
    view: {
      viewer,
      turn: toAct,
      phase: "Main",
      memory: 3,
      turn_count: 3,
      winner: null,
      players: [side(viewer === 0), side(viewer === 1)],
    } as unknown as PlayerView,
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

const controllerFor = (
  s: MatchState,
  inputError: string | null = null,
  over: Partial<MatchController> = {},
): MatchController =>
  ({
    state: s,
    nonce: 1,
    log: { entries: [], cards: {} },
    pending: false,
    inputError,
    onAct: () => {},
    onAnswer: () => {},
    ...over,
  }) as unknown as MatchController;

describe("the seat that surrenders", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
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
    act(() => root.unmount());
    host.remove();
  });

  it("waits for synchronization before leaving a finished online table", () => {
    const finished = state(0, 0, { result: { kind: "win", player: 0 } });
    const leave = vi.fn();
    const render = (inputBlocked: boolean) => act(() => root.render(<MatchView
      state={finished} controller={controllerFor(finished, null, { inputBlocked })} standalone={false}
      exitAction={{ label: "Back to lobby", onClick: leave }} />));
    const button = () => [...host.querySelectorAll<HTMLButtonElement>("button")]
      .find(el => el.textContent === "Back to lobby")!;
    render(true);
    expect(button().disabled).toBe(true);
    act(() => button().click());
    expect(leave).not.toHaveBeenCalled();
    render(false);
    expect(button().disabled).toBe(false);
    act(() => button().click());
    expect(leave).toHaveBeenCalledTimes(1);
  });

  const concede = (s: MatchState) => {
    const spy = vi.fn();
    act(() => {
      root.render(<MatchView controller={controllerFor(s)} state={s} standalone onConcede={spy} />);
    });
    const button = host.querySelector('[data-testid="concede"]') as HTMLButtonElement;
    act(() => button.click());
    return spy;
  };

  // REVERT-PROOF: pass `s.to_act` again and this surrenders seat 1 — the bot — so the human wins
  // by pressing surrender.
  it("is the human's own seat while the bot is the one to act", () => {
    expect(concede(state(0, 1))).toHaveBeenCalledWith(0);
  });

  it("is the acting seat on a hotseat table, where the viewer follows it", () => {
    expect(concede(state(1, 1))).toHaveBeenCalledWith(1);
  });
});

describe("a board the engine left the player no move on", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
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
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  /** The bot is to act, nothing is pending, and the step the player sent was abandoned. */
  const dead = state(0, 1);

  it("still offers the way out the message points at", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead, ENGINE_STEP_FAILED)}
          state={dead}
          standalone
          onEndBattle={() => {}}
        />,
      );
    });
    const exit = host.querySelector('[data-testid="end-battle"]') as HTMLButtonElement;
    expect(exit).not.toBeNull();
    expect(exit.disabled).toBe(false);
  });

  it("says there is no move left, and names the control by its own label", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead, ENGINE_STEP_FAILED)}
          state={dead}
          standalone
          onEndBattle={() => {}}
        />,
      );
    });
    const line = host.textContent ?? "";
    expect(line).toContain("play.engineStepStuck");
    expect(line).toContain("play.endBattle");
  });

  it("keeps the retry wording on a board that is still the player's to act", () => {
    const own = state(0, 0);
    act(() => {
      root.render(
        <MatchView controller={controllerFor(own, ENGINE_STEP_FAILED)} state={own} standalone />,
      );
    });
    expect(host.textContent ?? "").toContain("play.engineStepFailed");
  });

  // The marker belongs to the one read that gave up. That read healed the record, so the next
  // one has nothing to heal and sends no marker — and a reload would otherwise hand the player a
  // board they cannot move on with nothing said about it at all.
  // REVERT-PROOF: drop the board-driven branch from `stepFailureKey` and this fails.
  it("says it again after a reload, when the marker is long gone", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead)}
          state={dead}
          standalone
          onEndBattle={() => {}}
        />,
      );
    });
    const line = host.textContent ?? "";
    expect(line).toContain("play.engineStepStuck");
    expect(line).toContain("play.endBattle");
  });

  it("says nothing on a playable board nobody reported anything about", () => {
    const own = state(0, 0);
    act(() => {
      root.render(
        <MatchView controller={controllerFor(own)} state={own} standalone onEndBattle={() => {}} />,
      );
    });
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  it("says nothing while the opponent's turn is still playing out", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead, null, { pending: true })}
          state={dead}
          standalone
          onEndBattle={() => {}}
        />,
      );
    });
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  it("says nothing on a table someone else still has to move", () => {
    // Online and replay hand this exact board over on every opponent turn: there it is someone
    // else's turn, not a dead board.
    act(() => {
      root.render(<MatchView controller={controllerFor(dead)} state={dead} standalone={false} />);
    });
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  // Whether the board is dead is a fact about the TABLE; whether the exit control is on screen is
  // a fact about the SCREEN. Reading the first off the second only works while every table that
  // renders the control is also one nobody else moves.
  // REVERT-PROOF: derive `standalone` from `onEndBattle` again and this fails — an online table
  // that grew an end-battle control would announce a dead board on every opponent turn.
  it("says nothing on a table someone else still has to move, even beside an exit control", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead)}
          state={dead}
          standalone={false}
          onEndBattle={() => {}}
        />,
      );
    });
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  it("says nothing without the exit control it would name", () => {
    act(() => {
      root.render(<MatchView controller={controllerFor(dead)} state={dead} standalone />);
    });
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  // A spectator's screen has no controls, whatever handlers the mount point passed. Whether the
  // control is on screen is a fact about the SCREEN, and is read off it — not off the prop.
  // REVERT-PROOF: derive `exitControlShown` from `onEndBattle` alone and this fails — the
  // sentence would name a button that is not there.
  it("says nothing to a spectator, whose screen has no exit control to name", () => {
    act(() => {
      root.render(
        <MatchView
          controller={controllerFor(dead)}
          state={dead}
          standalone
          spectator
          onEndBattle={() => {}}
        />,
      );
    });
    expect(host.querySelector('[data-testid="end-battle"]')).toBeNull();
    expect(host.textContent ?? "").not.toContain("play.engineStep");
  });

  it("heals a masked bot decision once per public state, without its payload", () => {
    vi.useFakeTimers();
    const refetch = vi.fn();
    const masked = state(0, 1, { pending_chooser: 1, pending_intent: null });
    const render = (s: MatchState, nonce: number) => act(() => {
      root.render(<MatchView controller={controllerFor(s, null, { refetch, nonce })}
        state={s} standalone onEndBattle={() => {}} />);
    });
    render(masked, 1);
    expect(masked.decision).toBeNull();
    expect(host.textContent).not.toContain("play.engineStepStuck");
    act(() => vi.advanceTimersByTime(1199));
    expect(refetch).not.toHaveBeenCalled();
    // A new HTTP response must not cancel the only scheduled retry or buy another retry.
    render({ ...masked }, 2);
    act(() => vi.advanceTimersByTime(1));
    expect(refetch).toHaveBeenCalledTimes(1);
    render({ ...masked, events: [] }, 3);
    act(() => vi.advanceTimersByTime(10000));
    expect(refetch).toHaveBeenCalledTimes(1);
    render({ ...masked, board_seq: 2 }, 4);
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).toHaveBeenCalledTimes(2);
    // Finishing that pending window permits a later one, even with identical public metadata.
    render(state(0, 0), 5);
    render(masked, 6);
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).toHaveBeenCalledTimes(3);
  });

  it("keeps the legacy foreign-decision heal without using its private payload as a key", () => {
    vi.useFakeTimers();
    const refetch = vi.fn();
    const legacy = state(0, 1, {
      decision: { chooser: 1, kind: "YesNo", prompt: { source: null, timing: null, intent: "Choose" } },
    });
    act(() => root.render(<MatchView controller={controllerFor(legacy, null, { refetch })}
      state={legacy} standalone />));
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).toHaveBeenCalledTimes(1);
    const masked = { ...legacy, decision: null, pending_chooser: 1, pending_intent: null };
    act(() => root.render(<MatchView controller={controllerFor(masked, null, { refetch, nonce: 2 })}
      state={masked} standalone />));
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).toHaveBeenCalledTimes(1);
  });

  it.each([
    { standalone: false, spectator: false, pending: false, winner: null },
    { standalone: true, spectator: true, pending: false, winner: null },
    { standalone: true, spectator: false, pending: true, winner: null },
    { standalone: true, spectator: false, pending: false, winner: 1 },
  ])("does not heal online, replay, resolving or finished tables: %j", (table) => {
    vi.useFakeTimers();
    const refetch = vi.fn();
    const masked = state(0, 1, { pending_chooser: 1, winner: table.winner });
    for (let nonce = 1; nonce <= 3; nonce++) {
      act(() => root.render(<MatchView
        controller={controllerFor(masked, null, { refetch, nonce, pending: table.pending })}
        state={masked} standalone={table.standalone} spectator={table.spectator} />));
      act(() => vi.advanceTimersByTime(5000));
    }
    expect(refetch).not.toHaveBeenCalled();
  });

  it("does not spend a retry when an in-flight request cancels its timer", () => {
    vi.useFakeTimers();
    const refetch = vi.fn();
    const masked = state(0, 1, { pending_chooser: 1 });
    const render = (pending: boolean) => act(() => root.render(<MatchView
      controller={controllerFor(masked, null, { refetch, pending })} state={masked} standalone />));
    render(false);
    act(() => vi.advanceTimersByTime(600));
    render(true);
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).not.toHaveBeenCalled();
    render(false);
    act(() => vi.advanceTimersByTime(1200));
    expect(refetch).toHaveBeenCalledTimes(1);
  });

});
