// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createInstance } from "i18next";
import { I18nextProvider } from "react-i18next";
import en from "../../locales/en.json";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import DeclaredCards from "./DeclaredCards";
import { handCountOf } from "./BattleTable";
import { handNumbers } from "./format";

let root: Root, host: HTMLDivElement;
const inspect = vi.fn();
const i18n = createInstance();
await i18n.init({ lng: "en", resources: { en: { translation: en } }, interpolation: { escapeValue: false } });
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  inspect.mockReset();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); });

it("shows the same inspectable public declaration to both seats without adding a hand slot", () => {
  const state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  const side = state.view.players[0];
  side.hand = { Owned: ["OTHER"] };
  side.hand_count = 2;
  side.declared_cards = [{ card: FALLBACK_NUMS[0], from: "Hand" }];
  for (const seat of [0, 1]) {
    state.view.viewer = seat;
    act(() => root.render(<I18nextProvider i18n={i18n}>
      <DeclaredCards view={state.view} cards={FALLBACK_CARDS} onInspect={inspect} />
    </I18nextProvider>));
    const button = host.querySelector("button")!;
    expect(button.textContent).toContain("declared");
    expect(button.textContent).toContain(seat === 0 ? "You" : "Opponent");
    act(() => button.click());
    expect(inspect).toHaveBeenLastCalledWith({ kind: "card", number: FALLBACK_NUMS[0] });
  }
  expect(handCountOf(side)).toBe(2);
  expect(handNumbers(state.view, 0)).toEqual(["OTHER"]);
  side.hand = { Hidden: { count: 2 } };
  expect(handCountOf(side)).toBe(2);
});

it("reads older frozen hands and shows no invented declaration", () => {
  const state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  state.view.players[0].hand = { Owned: ["A", "B"] };
  state.view.players[1].hand = { Hidden: { count: 3 } };
  expect(handCountOf(state.view.players[0])).toBe(2);
  expect(handCountOf(state.view.players[1])).toBe(3);
  expect(handCountOf(undefined)).toBe(0);
  act(() => root.render(<I18nextProvider i18n={i18n}>
    <DeclaredCards view={state.view} cards={FALLBACK_CARDS} onInspect={inspect} />
  </I18nextProvider>));
  expect(host.childElementCount).toBe(0);
});
