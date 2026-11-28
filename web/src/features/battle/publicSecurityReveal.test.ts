import { describe, expect, it } from "vitest";
import { createInstance } from "i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import hant from "../../locales/zh-Hant.json";
import hans from "../../locales/zh-Hans.json";
import type { ClientEvent } from "../../types";
import { describeEvent } from "./format";
import { createPresentationPlanner } from "./presentationPlan";

const fact = { player: 1, card: { card: "ST1-03" }, source: { card: "P-078", iid: 7 }, controller: 0, effect_ref: { card: "P-078", id: "on-play-1" } };
const revealed: ClientEvent = { SecurityCardPubliclyRevealed: fact };
const returned: ClientEvent = { RevealedSecurityReturnedFaceDown: fact };

describe("temporary single Security reveal", () => {
  for (const [lang, bundle, top, down] of [
    ["en", en, "top security card", "face down"],
    ["ja", ja, "一番上", "裏向き"],
    ["zh-Hant", hant, "最上面", "背面朝上"],
    ["zh-Hans", hans, "最上方", "面朝下"],
  ] as const) {
    it(`shows public top then exact face-down return in ${lang}`, async () => {
      const i18n = createInstance();
      await i18n.init({ lng: lang, resources: { [lang]: { translation: bundle } }, interpolation: { escapeValue: false } });
      const ctx = { cards: {}, iidTop: new Map<number, string>(), viewer: 0, t: i18n.t, lang };
      const open = describeEvent(revealed, ctx);
      const close = describeEvent(returned, ctx);
      expect(open.text).toContain(top);
      for (const viewer of [0, 1]) {
        const projected = describeEvent(revealed, { ...ctx, viewer });
        const actor = i18n.t(viewer === 0 ? "play.event.you" : "play.event.opp");
        const owner = i18n.t(viewer === 1 ? "play.event.you" : "play.event.opp");
        expect(projected.text.startsWith(actor)).toBe(true);
        expect(projected.text.slice(actor.length)).toContain(owner);
      }
      if (lang === "zh-Hant") {
        expect(open.text).toContain("暫時翻開");
        expect(close.text).toContain("安全區上面");
      }
      if (lang === "zh-Hans") expect(open.text).toContain("暂时翻开");
      if (lang === "ja") expect(open.text).toContain("オープン");
      expect(open.text).toContain("ST1-03");
      expect(close.text).toContain(down);
      expect(close.text).toContain("ST1-03");
      expect(open.text).not.toContain("play.event.");
      expect(close.text).not.toContain("play.event.");
      const plan = createPresentationPlanner().plan({ events: [revealed, returned], gated: false, viewer: 0, viewerOwnsIid: () => false });
      const actual = plan.filter(cue => cue.kind === "spotlight").flatMap(cue => cue.events);
      expect(actual).toEqual([revealed, returned]);
      expect(plan.every(cue => cue.kind === "spotlight")).toBe(true);
    });
  }
});
