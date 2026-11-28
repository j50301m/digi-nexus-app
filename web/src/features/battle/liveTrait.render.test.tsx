// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { createInstance } from "i18next";
import { expect, it, vi } from "vitest";
import { ModifierChips } from "./CardInspector";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";

const locale = vi.hoisted(() => ({ language: "en" }));
vi.mock("react-i18next", () => ({ useTranslation: () => ({ i18n: locale }) }));

it.each([
  ["en", "Gains [Three Musketeers] trait"],
  ["ja", "特徴「三銃士」を得る"],
  ["zh-Hant", "獲得「三槍手」特徵"],
  ["zh-Hans", "获得“三枪手”特征"],
])("shows and removes the effective trait in %s", async (lang, expected) => {
  locale.language = lang;
  const i18n = createInstance();
  await i18n.init({ lng: lang, resources: {
    en: { translation: en }, ja: { translation: ja },
    "zh-Hant": { translation: zhHant }, "zh-Hans": { translation: zhHans },
  } });
  const host = document.createElement("div");
  const root = createRoot(host);
  try {
    flushSync(() => root.render(<ModifierChips t={i18n.t} modifiers={[
      { AddTrait: ["Three Musketeers", "三銃士", "三槍手", "三枪手"] }, { Dp: 2000 },
    ]} />));
    expect(host.textContent).toContain(expected);
    expect(host.textContent).toContain("+2000 DP");
    flushSync(() => root.render(<ModifierChips t={i18n.t} modifiers={[{ Dp: 2000 }]} />));
    expect(host.textContent).not.toContain(expected);
    expect(host.textContent).toContain("+2000 DP");
  } finally {
    flushSync(() => root.unmount());
  }
});
