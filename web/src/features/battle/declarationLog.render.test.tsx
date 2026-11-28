// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { createInstance } from "i18next";
import { I18nextProvider } from "react-i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import hant from "../../locales/zh-Hant.json";
import hans from "../../locales/zh-Hans.json";
import type { ClientEvent, LogEntry } from "../../types";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import GameLog from "./GameLog";

const declaration: ClientEvent = { CardDeclared: { player: 1, card: "TARGET", from: "Hand" } };
const child: ClientEvent = { Played: { player: 0, card: { card: "CHILD", iid: 7 } } };
const cards = {
  TARGET: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Declared target", effect: "Declared effect text" },
  CHILD: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Child responder" },
};

for (const [lang, bundle] of [["en", en], ["ja", ja], ["zh-Hant", hant], ["zh-Hans", hans]] as const) {
  it(`opens real declaration details across the commit transition in ${lang}`, async () => {
    vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
    const locale = createInstance();
    await locale.init({ lng: lang, resources: { [lang]: { translation: bundle } }, interpolation: { escapeValue: false } });
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    const render = (entries: LogEntry[], pending: ClientEvent[]) => act(() => root.render(
      <I18nextProvider i18n={locale}><GameLog entries={entries} inFlight={pending}
        cards={cards} iidTop={new Map([[4, "CHILD"]])} viewer={0} /></I18nextProvider>,
    ));
    const cardButton = () => [...host.querySelectorAll<HTMLButtonElement>(".log-body button")]
      .find(button => button.textContent?.includes("Declared target"))!;
    try {
      render([], [declaration]);
      act(() => host.querySelector(".log-header")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })));
      act(() => { cardButton().focus(); cardButton().click(); });
      expect(document.querySelector(".inspector")?.textContent).toContain("Declared effect text");
      const entry: LogEntry = { seq: 1, turn_count: 0, actor: 1,
        action: { Digivolve: { player: 1, hand_idx: 0, target: 4 } }, events: [declaration, child] };
      render([entry], []);
      expect(document.querySelector(".inspector")?.textContent).toContain("Declared target");
      expect(host.querySelector(".log-entry")?.textContent).toContain("Child responder");
      const close = () => [...document.querySelectorAll<HTMLButtonElement>(".inspector button")]
        .find(button => button.textContent?.trim() === locale.t("play.inspect.close"))!;
      await act(async () => close().click());
      expect(document.querySelector(".inspector")).toBeNull();
      expect(document.activeElement).toBe(host.querySelector(".log-header"));
      act(() => { cardButton().focus(); cardButton().click(); });
      expect(document.querySelector(".inspector")?.textContent).toContain("Declared effect text");
      await act(async () => close().click());
      expect(document.activeElement).toBe(cardButton());
    } finally {
      act(() => root.unmount());
      host.remove();
      vi.unstubAllGlobals();
    }
  });
}
