// @vitest-environment jsdom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import i18n from "../i18n";
import { buildMockState, FALLBACK_CARDS } from "../test/fixtures/battle";

const current = vi.hoisted(() => ({ read: (): ReturnType<typeof fixture> | null => null }));
vi.mock("../features/online/OnlineProvider", () => ({ useOnline: () => current.read(), OnlineSyncRetry: () => null }));
vi.mock("../features/auth/AuthProvider", () => ({ useAuth: () => ({ token: "member" }) }));
vi.mock("../features/battle/BattleTable", () => ({ default: () => null, handCountOf: () => 0 }));
vi.mock("../features/battle/GameLog", () => ({ default: () => null }));
vi.mock("../features/battle/EventSpotlight", () => ({ default: () => null }));
vi.mock("../features/battle/CardImg", () => ({ default: () => null }));
vi.mock("../features/battle/HoverDetail", () => ({
  BattleHoverProvider: ({ children }: { children: ReactNode }) => children,
  useBattleHover: () => ({ onEnter() {}, onLeave() {} }),
}));
import OnlinePlayPage from "./OnlinePlayPage";

function fixture() {
  const state = buildMockState([], FALLBACK_CARDS, "board");
  Object.assign(state, { match_id: "m", board_seq: 1, board_base_seq: 0, board_deltas: [], events: [], legal_actions: [] });
  state.decision = { chooser: 0, kind: { ChooseCards: { options: ["M-1", "M-2"], min: 1, max: 2 } },
    prompt: { source: null, timing: null, intent: "Choose" } };
  return {
    state: { conn: "open", sync: "ready", match: { matchId: "m", yourSeat: 0, state, nonce: 4 },
      room: null, log: { entries: [], cards: state.cards }, pending: false, inFlight: [], serviceEpoch: "same" },
    errorText: null, resync() {}, act() {}, answer: vi.fn(), leaveMatch() {}, exitMatch() {},
  };
}
let api: ReturnType<typeof fixture>;
let host: HTMLDivElement;
let root: Root;
const render = () => act(async () => root.render(
  <MemoryRouter initialEntries={["/online/m"]}><Routes><Route path="/online/:matchId" element={<OnlinePlayPage />} /></Routes></MemoryRouter>,
));
const picks = () => [...host.querySelectorAll<HTMLButtonElement>(".opt[aria-pressed]")];

beforeEach(async () => {
  await i18n.changeLanguage("en");
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
  api = fixture();
  current.read = () => api;
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each(["connecting", "closed"])("retains the unchanged decision draft after %s recovery", async conn => {
  await render();
  expect(picks()).toHaveLength(2);
  await act(async () => picks()[0].click());
  expect(picks()[0].getAttribute("aria-pressed")).toBe("true");
  api.state = { ...api.state, conn, sync: "synchronizing" };
  await render();
  expect(picks()[0].getAttribute("aria-pressed")).toBe("true");
  api.state = { ...api.state, conn: "open", sync: "ready" };
  await render();
  expect(picks()[0].getAttribute("aria-pressed")).toBe("true");
  expect(api.answer).not.toHaveBeenCalled();
});
