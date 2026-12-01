// @vitest-environment jsdom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AiOperationUncertain } from "../lib/serverError";

const mocks = vi.hoisted(() => ({ token: "account-A" as string | null, navigate: vi.fn(), active: vi.fn(), previous: null as { matchId: string; startedAt: number } | null, getState: vi.fn(), concede: vi.fn(), create: vi.fn(), sync: vi.fn() }));
vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (key: string) => key, i18n: { language: "en" } }) }));
vi.mock("react-router-dom", () => ({ useNavigate: () => mocks.navigate }));
vi.mock("../features/auth/AuthProvider", () => ({ useAuth: () => ({ token: mocks.token }) }));
vi.mock("../features/auth/MemberGate", () => ({ default: ({ children }: { children: ReactNode }) => children }));
vi.mock("../features/deck/useDeckChoices", () => ({ useDeckChoices: () => ({ decks: [], drafts: [], hasAccount: !!mocks.token, loading: false, error: false, retry: vi.fn() }) }));
vi.mock("../features/deck/SavedDeckStatus", () => ({ default: () => null }));
vi.mock("../hooks/useRulesMeta", () => ({ useRulesMeta: () => ({ data: undefined }) }));
vi.mock("../lib/activeMatch", () => ({ getActiveMatch: () => mocks.previous, setActiveMatch: mocks.active, clearActiveMatch: vi.fn() }));
vi.mock("../api/aiOperations", () => ({ getAiOperation: () => Promise.resolve(null) }));
vi.mock("../api/client", () => ({ createMatch: mocks.create, synchronizeAiOperation: mocks.sync, decodeDeck: vi.fn(), fetchCardMeta: vi.fn(), getMatchState: mocks.getState, postConcede: mocks.concede }));
vi.mock("../features/deck/DeckCodeInput", () => ({ default: ({ label, onCommit }: { label: string; onCommit: (code: string) => void }) => <button type="button" onClick={() => onCommit(label)}>pick-{label}</button> }));
import PlayPage from "./PlayPage";
let host: HTMLDivElement, root: Root, mounted: boolean, client: QueryClient;
const flush = async () => { await new Promise(resolve => setTimeout(resolve, 0)); };
const button = (text: string): HTMLButtonElement => {
  const found = [...host.querySelectorAll("button")].find(item => item.textContent === text);
  if (!found) throw new Error(`missing ${text}`);
  return found;
};
async function render() { await act(async () => { root.render(<QueryClientProvider client={client}><PlayPage /></QueryClientProvider>); await flush(); }); }
async function start() {
  await act(async () => { button("pick-play.start.deckA").click(); button("pick-play.start.deckB").click(); });
  await act(async () => { button("play.start.start").click(); await flush(); });
}
beforeEach(async () => {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  mocks.token = "account-A"; mocks.previous = null; mocks.getState.mockReset(); mocks.concede.mockReset(); mocks.create.mockReset(); mocks.sync.mockReset(); mocks.navigate.mockClear(); mocks.active.mockClear();
  host = document.createElement("div"); document.body.appendChild(host); root = createRoot(host); mounted = true;
  client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  await render();
});
afterEach(() => { if (mounted) act(() => root.unmount()); client.clear(); host.remove(); });

it("keeps an unknown creation locked until its original receipt synchronizes", async () => {
  mocks.create.mockRejectedValueOnce(new AiOperationUncertain("receipt-A"));
  await start();
  expect(button("play.start.start").disabled).toBe(true);
  expect(host.textContent).toContain("play.aiUncertain");
  mocks.sync.mockResolvedValueOnce({ match_id: "created-A" });
  await act(async () => { button("play.aiSync").click(); await flush(); });
  expect(mocks.create).toHaveBeenCalledTimes(1);
  expect(mocks.active).toHaveBeenCalledWith(expect.objectContaining({ matchId: "created-A" }));
  expect(mocks.navigate).toHaveBeenCalledWith("/play/created-A", undefined);
});

it("does not navigate or replace the active pointer when an old synchronization resolves after an account switch", async () => {
  mocks.create.mockRejectedValueOnce(new AiOperationUncertain("receipt-A")); await start();
  let resolve!: (value: { match_id: string }) => void;
  mocks.sync.mockReturnValueOnce(new Promise(done => { resolve = done; }));
  await act(async () => { button("play.aiSync").click(); await flush(); });
  mocks.token = "account-B"; await render();
  await act(async () => { resolve({ match_id: "created-A" }); await flush(); });
  expect(mocks.navigate).not.toHaveBeenCalled(); expect(mocks.active).not.toHaveBeenCalled();
  expect(button("play.start.start").disabled).toBe(false);
});

it("discards a creation reply after its form is unmounted", async () => {
  let resolve!: (value: { match_id: string }) => void;
  mocks.create.mockReturnValueOnce(new Promise(done => { resolve = done; })); await start();
  act(() => root.unmount()); mounted = false;
  await act(async () => { resolve({ match_id: "created-A" }); await flush(); });
  expect(mocks.navigate).not.toHaveBeenCalled(); expect(mocks.active).not.toHaveBeenCalled();
});

it("discards a synchronization reply after leaving the page", async () => {
  mocks.create.mockRejectedValueOnce(new AiOperationUncertain("receipt-A")); await start();
  let resolve!: (value: { match_id: string }) => void;
  mocks.sync.mockReturnValueOnce(new Promise(done => { resolve = done; }));
  await act(async () => { button("play.aiSync").click(); await flush(); });
  act(() => root.unmount()); mounted = false;
  await act(async () => { resolve({ match_id: "created-A" }); await flush(); });
  expect(mocks.navigate).not.toHaveBeenCalled(); expect(mocks.active).not.toHaveBeenCalled();
});

it("only allows a fresh creation after an uncertain request is confirmed not accepted", async () => {
  mocks.create.mockRejectedValueOnce(new AiOperationUncertain("receipt-A")); await start();
  mocks.sync.mockRejectedValueOnce(new Error("ai_operation_not_accepted"));
  await act(async () => { button("play.aiSync").click(); await flush(); });
  expect(button("play.start.start").disabled).toBe(false);
  expect(host.textContent).toContain("play.aiNotAccepted"); expect(mocks.navigate).not.toHaveBeenCalled();
});

it("does not concede the previous game when creating a new game is refused", async () => {
  mocks.previous = { matchId: "previous", startedAt: 1 };
  mocks.getState.mockResolvedValue({ view: { viewer: 0 }, result: null });
  mocks.create.mockRejectedValueOnce(new Error("resource_busy"));
  await start();
  expect(mocks.getState).not.toHaveBeenCalled(); expect(mocks.concede).not.toHaveBeenCalled();
  expect(mocks.active).not.toHaveBeenCalled(); expect(mocks.navigate).not.toHaveBeenCalled();
});

it("keeps the new game reachable when retiring the previous game is uncertain", async () => {
  mocks.previous = { matchId: "previous", startedAt: 1 };
  mocks.create.mockResolvedValueOnce({ match_id: "created-A" });
  mocks.getState.mockResolvedValueOnce({ view: { viewer: 0 }, result: null });
  mocks.concede.mockRejectedValueOnce(new AiOperationUncertain("old-concession"));
  await start();
  expect(mocks.create).toHaveBeenCalledTimes(1);
  expect(mocks.active).toHaveBeenCalledWith(expect.objectContaining({ matchId: "created-A" }));
  expect(host.textContent).toContain("play.previousGameUnconfirmed");
  expect(button("play.start.start").disabled).toBe(true);
  await act(async () => { button("play.start.backToMatch").click(); });
  expect(mocks.navigate).toHaveBeenCalledWith("/play/created-A");
});
