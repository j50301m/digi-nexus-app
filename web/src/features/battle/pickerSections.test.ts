import { describe, expect, it } from "vitest";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";

const locales = { en, ja, zhHant, zhHans };
const keys = ["pendingSkipBatch", "pendingSkipScope", "pendingDefaultOrder"];

describe("pending batch skip wording", () => {
  it("names optional parts of the batch, preserving required work and fresh triggers", () => {
    const expected = {
      en: ["Skip optional parts", "Current batch only. Required processing and new effects still resolve."],
      ja: ["任意処理をスキップ", "今回の任意処理のみ。必須の処理と新たな効果は続きます。"],
      zhHant: ["略過可選處理", "僅略過本批可選處理；必做與新效果照常。"],
      zhHans: ["略过可选处理", "仅略过本批可选处理；必做与新效果照常。"],
    };
    for (const [lang, json] of Object.entries(locales)) {
      const dec = json.play.decision as Record<string, string>;
      expect([dec.pendingSkipBatch, dec.pendingSkipScope]).toEqual(expected[lang as keyof typeof expected]);
    }
  });
  it("provides skip and ordering controls in all four languages without rejected dashes", () => {
    for (const [lang, json] of Object.entries(locales)) {
      const dec = json.play.decision as Record<string, string>;
      for (const key of keys) {
        expect(dec[key], `${lang}.${key}`).toEqual(expect.any(String));
        expect(dec[key]?.trim().length, `${lang}.${key}`).toBeGreaterThan(0);
        expect(dec[key], `${lang}.${key}`).not.toMatch(/[\u2014\u2015\uff0d\u2500]/);
      }
    }
  });
  it("removes the obsolete section and whole-effect decline keys", () => {
    for (const [lang, json] of Object.entries(locales)) {
      const dec = json.play.decision as Record<string, string>;
      for (const key of ["pendingOrderHint", "pendingSkipActive", "pendingMandatorySection", "pendingOptionalSection", "pendingSkipSection", "mandatory", "pendingHint", "pendingSkipAll", "pendingAskEach"]) {
        expect(dec[key], `${lang}.${key}`).toBeUndefined();
      }
    }
  });
});
