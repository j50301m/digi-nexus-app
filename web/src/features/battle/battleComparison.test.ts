import { describe, expect, it } from "vitest";
import { createInstance } from "i18next";
import { describeEvent } from "./format";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import hant from "../../locales/zh-Hant.json";
import hans from "../../locales/zh-Hans.json";

describe("effect battle comparison", () => {
  for (const [language, bundle, term] of [
    ["en", en, "digivolution card count"],
    ["ja", ja, "進化元枚数"],
    ["zh-Hant", hant, "進化元卡張數"],
    ["zh-Hans", hans, "进化源张数"],
  ] as const) {
    it(`names the explicit comparison in ${language}`, async () => {
      const i18n = createInstance();
      await i18n.init({ lng: language, resources: { [language]: { translation: bundle } } });
      const opts = { cards: {}, iidTop: new Map<number, string>(), viewer: 0, t: i18n.t, lang: language };
      const refs = { attacker: { iid: 1, card: "EX13-076" }, target: { iid: 2, card: "BT1-084" } };
      expect(describeEvent({ BattleByEffect: { ...refs, comparison: "DigivolutionCards" } }, opts).text).toContain(term);
      const ordinary = describeEvent({ BattleByEffect: { ...refs, comparison: "Rules" } }, opts);
      expect(ordinary.text).not.toContain(term);
      expect(ordinary.text).toContain("EX13-076");
      expect(ordinary.card).toBe("EX13-076");
    });
  }
});
