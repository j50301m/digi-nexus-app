// @vitest-environment jsdom
import { act, StrictMode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import Layout from "../../components/Layout";
import { SettingsProvider } from "../../hooks/useSettings";
import i18n from "../../i18n";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import type { MatchController } from "./controller";
import MatchView from "./MatchView";

vi.mock("../auth/UserMenu", () => ({ default: () => null }));
vi.mock("../../components/DisclaimerModal", () => ({ default: () => null }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./DecisionModal", () => ({ default: () => null }));
vi.mock("./BattleTable", () => ({ handCountOf: () => 0, default: () => <div data-testid="board" /> }));
vi.mock("./HoverDetail", () => ({ BattleHoverProvider: ({ children }: { children: React.ReactNode }) => children }));

let root: Root;
let host: HTMLDivElement;
let state: ReturnType<typeof buildMockState>;
const concede = vi.fn();
const end = vi.fn();
function render({ pending = false, blocked = false, online = false, spectator = false, opening = false } = {}) {
  const controller: MatchController = { state, nonce: 1, log: { entries: [], cards: {} }, pending,
    inputBlocked: blocked, inputError: null, onAct() {}, onAnswer() {} };
  act(() => root.render(<StrictMode><SettingsProvider><MemoryRouter initialEntries={["/play/m"]}>
    <Routes><Route element={<Layout />}>
      <Route path="/play/:matchId" element={<MatchView state={state} controller={controller}
        standalone={!online} spectator={spectator} onConcede={opening ? undefined : concede}
        onEndBattle={online ? undefined : end} names={online ? { 0: "Alice", 1: "Bob" } : undefined} />} />
      <Route path="/" element={<p>Search page</p>} />
    </Route></Routes>
  </MemoryRouter></SettingsProvider></StrictMode>));
}
const menu = () => host.querySelector<HTMLDivElement>('header [role="dialog"]')!;
const modal = () => document.querySelector<HTMLDivElement>('[aria-modal="true"]')!;
const click = (el: HTMLElement) => act(() => {
  el.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  el.focus();
  el.click();
});
function button(scope: ParentNode, key: string) {
  const result = [...scope.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === i18n.t(key));
  if (!result) throw new Error(`Missing ${key}`);
  return result;
}
function openSettings() {
  click(host.querySelector<HTMLButtonElement>('header button[aria-haspopup="dialog"]')!);
  expect(menu().hidden).toBe(false);
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear();
  await i18n.changeLanguage("en");
  concede.mockReset(); end.mockReset();
  state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  state.view.viewer = 0; state.to_act = 1;
  host = document.createElement("div"); host.id = "root"; document.body.appendChild(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("keeps both local actions inside settings in %s", async language => {
  await i18n.changeLanguage(language);
  render();
  expect(menu().hidden).toBe(true);
  const boardButtons = [...host.querySelectorAll("main button")].map(b => b.textContent);
  expect(boardButtons).not.toContain(i18n.t("play.concede"));
  expect(boardButtons).not.toContain(i18n.t("play.endBattle"));
  openSettings();
  expect(button(menu(), "play.concede").disabled).toBe(false);
  expect(button(menu(), "play.endBattle").disabled).toBe(false);
  expect(concede).not.toHaveBeenCalled(); expect(end).not.toHaveBeenCalled();
  act(() => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
  expect(menu().hidden).toBe(true);
  openSettings();
  expect(button(menu(), "play.concede")).toBeTruthy();
});

it("keeps both surrender confirmations outside the popover and concedes the viewer's seat", () => {
  render(); openSettings();
  click(button(menu(), "play.concede"));
  expect(menu().contains(modal())).toBe(false);
  expect(host.contains(modal())).toBe(true);
  expect(modal().textContent).toContain(i18n.t("play.concedeConfirm"));
  expect(document.activeElement).toBe(button(modal(), "play.concedeNo"));
  act(() => document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true })));
  expect(document.activeElement).toBe(button(modal(), "play.concedeYes"));
  click(button(modal(), "play.concedeYes"));
  expect(concede).not.toHaveBeenCalled();
  expect(modal().textContent).toContain(i18n.t("play.concedeConfirm2"));
  click(button(modal(), "play.concedeYes"));
  expect(concede).toHaveBeenCalledExactlyOnceWith(0);
});

it("cancels with Escape or the cancel button and retains the local end-battle confirmation", () => {
  render(); openSettings();
  click(button(menu(), "play.concede"));
  act(() => document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
  expect(modal()).toBeNull();
  expect(document.activeElement).toBe(button(menu(), "play.concede"));
  expect(menu().hidden).toBe(false);
  click(button(menu(), "play.endBattle"));
  expect(menu().contains(modal())).toBe(false);
  expect(host.contains(modal())).toBe(true);
  expect(modal().textContent).toContain(i18n.t("play.endBattleWarning"));
  click(button(modal(), "play.concedeNo"));
  expect(end).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(button(menu(), "play.endBattle"));
  click(button(menu(), "play.endBattle"));
  click(button(modal(), "play.endBattle"));
  expect(end).toHaveBeenCalledTimes(1);
});

it.each(["pending", "blocked"])("retains %s input locks, including an already-open confirmation", kind => {
  render(); openSettings(); click(button(menu(), "play.concede"));
  render({ [kind]: true });
  expect(button(menu(), "play.concede").disabled).toBe(true);
  expect(button(menu(), "play.endBattle").disabled).toBe(true);
  expect(button(modal(), "play.concedeYes").disabled).toBe(true);
  click(button(modal(), "play.concedeYes"));
  expect(concede).not.toHaveBeenCalled();
});

it("shows only surrender online, hides unavailable pre-opening surrender, and clears actions on navigation", () => {
  render({ online: true }); openSettings();
  expect(menu().textContent).toContain(i18n.t("play.concede"));
  expect(menu().textContent).not.toContain(i18n.t("play.endBattle"));
  expect(host.querySelector("main")?.textContent).toContain("Alice vs Bob");
  render({ opening: true });
  expect(menu().textContent).not.toContain(i18n.t("play.concede"));
  click(button(menu(), "play.endBattle"));
  const link = host.querySelector<HTMLAnchorElement>('nav a[href="/"]')!;
  act(() => link.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true })));
  expect(modal()).toBeNull();
  expect(menu().textContent).not.toContain(i18n.t("play.endBattle"));
  expect(host.textContent).toContain("Search page");
});

it.each(["replay", "finished"])("offers neither action on a %s board", kind => {
  if (kind === "finished") state.result = { kind: "win", player: 0 };
  render({ spectator: kind === "replay" }); openSettings();
  expect(menu().textContent).not.toContain(i18n.t("play.concede"));
  expect(menu().textContent).not.toContain(i18n.t("play.endBattle"));
});
