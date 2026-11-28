// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import { SettingsProvider } from "../../hooks/useSettings";
import i18n from "../../i18n";
import MatchView from "./MatchView";
import type { MatchController } from "./controller";

vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./BattleTable", () => ({ handCountOf: () => 0, default: () => <div data-testid="board" /> }));
let root: Root, host: HTMLDivElement;
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear(); await i18n.changeLanguage("en");
  host = document.createElement("div"); host.id = "root"; document.body.appendChild(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("keeps synchronization operable inside a blocked decision popup in %s", async language => {
  await i18n.changeLanguage(language);
  const state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "mulligan");
  state.view.viewer = 0; state.to_act = 0; state.pending_chooser = 0;
  const sync = vi.fn(), answer = vi.fn();
  const controller: MatchController = { state, nonce: 1, log: { entries: [], cards: {} }, pending: false,
    inputBlocked: true, inputError: "ai_operation_uncertain", onAct() {}, onAnswer: answer, refetch: sync };
  act(() => root.render(<SettingsProvider><MemoryRouter><MatchView controller={controller} state={state} standalone /></MemoryRouter></SettingsProvider>));
  const dialog = host.querySelector<HTMLElement>('[role="dialog"][aria-modal="true"]');
  expect(dialog).not.toBeNull();
  expect(dialog?.textContent).toContain(i18n.t("play.aiUncertain"));
  const button = [...(dialog?.querySelectorAll<HTMLButtonElement>("button") ?? [])].find(b => b.textContent === i18n.t("play.aiSync"));
  expect(button).toBeDefined(); expect(button?.disabled).toBe(false);
  act(() => button?.click()); expect(sync).toHaveBeenCalledTimes(1); expect(answer).not.toHaveBeenCalled();
});
