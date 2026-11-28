// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import type { MatchState } from "../../types";
import type { PresentationCue } from "./presentationPlan";
import { buildMockState, FALLBACK_NUMS, FALLBACK_CARDS } from "../../test/fixtures/battle";
import MatchView from "./MatchView";

vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (key: string) => key, i18n: { language: "en" } }) }));
vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./DecisionModal", () => ({ default: () => null }));
vi.mock("./HoverDetail", () => ({ BattleHoverProvider: ({ children }: { children: unknown }) => children }));
const captures = vi.hoisted(() => ({ jobs: [] as PresentationCue[], complete: (_id: number) => {} }));
vi.mock("./BattleTable", () => ({ handCountOf: () => 0,
  default: ({ state, presentationJobs, onPresentationComplete }: {
    state: MatchState; presentationJobs: PresentationCue[]; onPresentationComplete: (id: number) => void;
  }) => {
    captures.jobs = presentationJobs; captures.complete = onPresentationComplete;
    return <div data-memory={state.view.memory} />;
  },
}));
let host: HTMLDivElement, root: Root;
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each([false, true])("releases each received legacy board before the next stage (buffered=%s)", async buffered => {
  let current = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  delete current.board_seq; delete current.board_base_seq; delete current.board_deltas;
  current.events = []; current.decision = null; current.view.memory = 1;
  let nonce = 1;
  const render = () => act(async () => root.render(<MatchView state={current} controller={{
    state: current, nonce, log: { entries: [], cards: current.cards }, pending: false,
    inputError: null, onAct() {}, onAnswer() {},
  }} standalone />));
  const push = async (memory: number) => {
    current = structuredClone(current); current.view.memory = memory;
    current.events = [{ Drew: { player: 0, n: 1 } }, { MemoryChanged: { to: memory } }];
    const hand = current.view.players[0].hand;
    if ("Owned" in hand) hand.Owned.push("M-4");
    current.view.players[0].deck_count -= 1;
    nonce++; await render();
  };
  await render(); await push(2);
  const first = captures.jobs[0].id;
  if (buffered) await push(3);
  await act(async () => captures.complete(first));
  if (!buffered) await push(3);
  expect(host.querySelector("[data-memory]")?.getAttribute("data-memory")).toBe("2");
});
