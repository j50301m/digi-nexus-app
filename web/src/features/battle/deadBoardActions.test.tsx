// @vitest-environment jsdom
// What the table is handed to act on when the seat to act is not the one this client plays.
//
// `legal_actions` describes the acting seat only. On a bot table whose drive dead-ended with the
// bot still to act, the server's read carries the BOT's list (its `AdvancePhase`), and a table
// built from it drew a phase button for the human — pressing it submitted the bot's move as the
// player's and came back as a 500 on a board that was already dead. The boundary in `MatchView`
// is the one place every action list passes through, so it is asserted there.
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MatchController } from "./controller";
import type { Action, MatchState, PlayerView } from "../../types";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (k: string) => k }),
}));
vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./DecisionModal", () => ({ default: () => null }));
vi.mock("./EndBattleButton", () => ({ default: () => null }));
vi.mock("./ConcedeButton", () => ({ default: () => null }));
vi.mock("./HoverDetail", () => ({
  BattleHoverProvider: ({ children }: { children?: unknown }) => children,
}));
// The table under test is the PROP it receives, so the real table is replaced by a recorder.
const tableSaw = vi.fn<(actions: Action[]) => void>();
vi.mock("./BattleTable", () => ({
  handCountOf: () => 0,
  default: ({ state }: { state: MatchState }) => {
    tableSaw(state.legal_actions);
    return null;
  },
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

const state = (viewer: number, toAct: number): MatchState =>
  ({
    match_id: "m",
    to_act: toAct,
    view: {
      viewer,
      turn: toAct,
      phase: "Breeding",
      memory: 3,
      turn_count: 2,
      winner: null,
      players: [side(viewer === 0), side(viewer === 1)],
    } as unknown as PlayerView,
    decision: null,
    legal_actions: ["AdvancePhase"] as Action[],
    action_costs: [null],
    winner: null,
    cards: {},
    events: [],
    board_seq: 1,
    board_base_seq: 0,
    board_deltas: [],
  }) as unknown as MatchState;

const controllerFor = (s: MatchState): MatchController =>
  ({
    state: s,
    nonce: 1,
    log: { entries: [], cards: {} },
    pending: false,
    inputError: null,
    onAct: () => {},
    onAnswer: () => {},
  }) as unknown as MatchController;

describe("the actions the table is handed", () => {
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
    tableSaw.mockReset();
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  const render = (s: MatchState) =>
    act(() => {
      root.render(<MatchView controller={controllerFor(s)} state={s} standalone />);
    });

  // REVERT-PROOF: hand `state` straight through in `MatchView` and the table sees the bot's
  // AdvancePhase here.
  it("are none while the seat to act is the bot's", () => {
    render(state(0, 1));
    expect(tableSaw).toHaveBeenCalled();
    expect(tableSaw.mock.lastCall?.[0]).toEqual([]);
  });

  it("are the server's list while the seat to act is the viewer's", () => {
    render(state(0, 0));
    expect(tableSaw.mock.lastCall?.[0]).toEqual(["AdvancePhase"]);
  });
});
