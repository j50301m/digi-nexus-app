// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it } from "vitest";
import i18n from "../../i18n";
import type { FieldEffectView } from "../../types";
import GameLog from "./GameLog";
import { effectExpiryText } from "./EffectSourceDetails";

const effect: FieldEffectView = {
  kind: "aura", affected: [1], subject: "digimon", expiry: { TurnEnd: { turn_count: 3, player: 1 } },
  origin: { card: "EX7-049", controller: 0, effect_ref: null },
  modifiers: [{ Restrict: "Digivolve" }], conditions: [{ LevelAtMost: 4 }], value: null, granted_effect: null,
};

for (const lang of ["en", "ja", "zh-Hant", "zh-Hans"]) {
  it(`${lang}: field effects and log switch, remain collapsed on updates, and expire without a recipient`, async () => {
    await i18n.changeLanguage(lang);
    localStorage.clear();
    const host = document.createElement("div");
    const root = createRoot(host);
    const render = (effects: FieldEffectView[], viewer = 0) => flushSync(() => root.render(<GameLog entries={[]} fieldEffects={effects} cards={{}} iidTop={new Map()} viewer={viewer} />));
    try {
      render([]);
      expect(host.querySelector("section")?.classList.contains("is-collapsed")).toBe(true);
      render([effect]);
      expect(host.querySelector("section")?.classList.contains("is-collapsed")).toBe(true);
      const effectsButton = host.querySelector("button")!;
      flushSync(() => effectsButton.click());
      expect(effectsButton.getAttribute("aria-expanded")).toBe("true");
      expect(host.textContent).toContain(i18n.t("play.fieldEffects.LevelAtMost", { value: 4 }));
      expect(host.textContent).toContain(i18n.t("play.restrict.Digivolve"));
      expect(host.textContent).toContain(i18n.t("play.fieldEffects.turnEnd", { n: 4, side: i18n.t("play.dpCause.opponent") }));
      expect(host.textContent).not.toContain("play.fieldEffects.");
      render([effect], 1);
      expect(host.textContent).toContain(i18n.t("play.fieldEffects.turnEnd", { n: 4, side: i18n.t("play.dpCause.you") }));
      const log = host.querySelector('[role="button"]')!;
      flushSync(() => log.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })));
      expect(log.getAttribute("aria-expanded")).toBe("true");
      expect(effectsButton.getAttribute("aria-expanded")).toBe("false");
      expect(host.textContent).toContain(i18n.t("play.log.empty"));
      flushSync(() => effectsButton.click());
      render([]);
      expect(host.textContent).toContain(i18n.t("play.fieldEffects.empty"));
    } finally { flushSync(() => root.unmount()); }
  });
}

it("numeric keyword conditions and existing attack-permission labels share locale contracts", async () => {
  await i18n.changeLanguage("zh-Hant");
  const host = document.createElement("div");
  const root = createRoot(host);
  try {
    flushSync(() => root.render(<GameLog entries={[]} fieldEffects={[{ ...effect,
      modifiers: [{ Restrict: "AttackUnsuspendedNoDigivolution" }],
      conditions: [{ Any: [{ Keyword: { name: "SecurityAttack", value: 1 } }, { Color: "Green" }] }, "DigiBurst"],
    }]} cards={{}} iidTop={new Map()} viewer={0} />));
    flushSync(() => host.querySelector("button")!.click());
    expect(host.textContent).not.toContain("{{");
    expect(host.textContent).toContain(i18n.t("color.green"));
    expect(host.textContent).toContain(i18n.t("play.fieldEffects.digiburst"));
    expect(host.textContent).toContain(i18n.t("play.restrict.AttackUnsuspendedNoDigivolution"));
    expect(host.textContent).toContain(i18n.t("play.kw.SecurityAttack", { value: 1 }));
  } finally { flushSync(() => root.unmount()); }
});

it("Chinese field restrictions use the card's official phase, state and level terms", async () => {
  await i18n.changeLanguage("zh-Hant");
  expect(i18n.t("play.fieldEffects.nextUnsuspend", { side: "對方" })).toBe("對方下一次活動階段結束前");
  expect(i18n.t("play.fieldEffects.kind.nextUnsuspend")).toBe("下次活動階段無法變為活動狀態");
  await i18n.changeLanguage("zh-Hans");
  expect(i18n.t("play.fieldEffects.nextUnsuspend", { side: "对方" })).toBe("对方下次激活阶段结束前");
  expect(i18n.t("play.fieldEffects.kind.nextUnsuspend")).toBe("下次激活阶段无法变为活跃状态");
  expect(i18n.t("play.fieldEffects.unsuspended")).toBe("活跃状态");
  expect(i18n.t("play.fieldEffects.LevelAtMost", { value: 4 })).toBe("等级不高于Lv.4");
  expect(i18n.t("play.fieldEffects.LevelAtLeast", { value: 3 })).toBe("Lv.3或更高等级");
});

for (const [lang, text] of Object.entries({
  en: "[All Turns] When this Digimon becomes suspended, lose 1 memory.",
  ja: "【お互いのターン】このデジモンがレストしたとき、メモリー-1。",
  "zh-Hant": "【雙方回合】此數碼寶貝休息時，記憶體-1",
  "zh-Hans": "【双方的回合】当此数码宝贝转换为休息状态时，内存值-1。",
})) {
  it(`${lang}: the granted effect is readable before expanding the source text`, async () => {
    await i18n.changeLanguage(lang);
    localStorage.clear();
    const host = document.createElement("div");
    const root = createRoot(host);
    try {
      const cards = { "BT11-103": { name: "Poison Powder", card_type: "Option", colors: ["Green"],
        effect_texts: { "granted-1": { text }, "main-1": { text: "source main effect" } },
      } };
      flushSync(() => root.render(<GameLog entries={[]} fieldEffects={[{ ...effect,
        origin: { card: "BT11-103", controller: 0, effect_ref: { card: "BT11-103", id: "main-1" } },
        granted_effect: { card: "BT11-103", id: "granted-1" }, modifiers: [], conditions: [],
      }]} cards={cards} iidTop={new Map()} viewer={0} />));
      flushSync(() => host.querySelector("button")!.click());
      expect([...host.querySelectorAll("li > p")].some(p => p.textContent === text)).toBe(true);
      expect(host.querySelector("details")?.open).toBe(false);
      expect(host.querySelector("details")?.textContent).toContain("source main effect");
    } finally { flushSync(() => root.unmount()); }
  });
}

for (const [lang, label] of Object.entries({
  en: "Can't digivolve into Lv.7", ja: "Lv.7に進化できない",
  "zh-Hant": "無法進化為 Lv.7", "zh-Hans": "无法进化为 Lv.7",
})) {
  it(`${lang}: destination-level prohibition retains its level in the modifier chip`, async () => {
    await i18n.changeLanguage(lang);
    localStorage.clear();
    const host = document.createElement("div");
    const root = createRoot(host);
    try {
      flushSync(() => root.render(<GameLog entries={[]} fieldEffects={[{ ...effect,
        modifiers: [{ DigivolveToLevel: 7 }],
      }]} cards={{}} iidTop={new Map()} viewer={0} />));
      flushSync(() => host.querySelector("button")!.click());
      expect(host.textContent).toContain(label);
      expect(host.textContent).not.toContain("{{level}}");
    } finally { flushSync(() => root.unmount()); }
  });
}

for (const language of ["en", "ja", "zh-Hant", "zh-Hans"]) {
  it(`${language}: phase-wide DP restrictions show their live threshold`, async () => {
    await i18n.changeLanguage(language);
    localStorage.clear();
    const host = document.createElement("div");
    const root = createRoot(host);
    try {
      flushSync(() => root.render(<GameLog entries={[]} fieldEffects={[{ ...effect,
        kind: "nextUnsuspend", conditions: [{ DpAtMost: 5000 }], modifiers: [],
        expiry: { NextUnsuspend: { player: 1 } },
      }]} cards={{}} iidTop={new Map()} viewer={0} />));
      flushSync(() => host.querySelector("button")!.click());
      expect(host.textContent).toContain(i18n.t("play.lasting.ifDpAtMost", { value: 5000 }));
      expect(host.textContent).toContain(i18n.t("play.fieldEffects.kind.nextUnsuspend"));
      expect(host.textContent).not.toContain("play.fieldEffects.DpAtMost");
    } finally { flushSync(() => root.unmount()); }
  });
}

for (const { viewer, owner } of [
  { viewer: 0, owner: "opponent's" },
  { viewer: 1, owner: "your" },
  { viewer: undefined, owner: "Player 2's" },
]) {
  it("English phase expiry uses one possessive for " + owner, async () => {
    await i18n.changeLanguage("en");
    const until = { NextUnsuspend: { player: 1 } };
    expect(effectExpiryText(until, viewer, i18n.t)).toBe("Until the end of " + owner + " next unsuspend phase");
    expect(effectExpiryText(until, viewer, i18n.t, undefined, true)).toBe("During " + owner + " next unsuspend phase");
  });
}
