// The two punctuation keys every list and clause join reads. With `fallbackLng: "zh-Hant"` and
// untyped keys, a missing or misspelled `en` entry fails nothing: i18next hands the English
// player the traditional-Chinese value and every list reads `1 banned、2 over the limit` again.
// The value is pinned per language here, and the retired feature-local copies are asserted
// absent — a second key with the same value is where the languages drift apart.
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const DIR = fileURLToPath(new URL(".", import.meta.url));
const LANGS = ["en", "ja", "zh-Hant", "zh-Hans"] as const;
type Lang = (typeof LANGS)[number];
type Locale = Record<string, unknown>;

const load = (lang: Lang): Locale => JSON.parse(readFileSync(`${DIR}${lang}.json`, "utf8")) as Locale;
const at = (obj: unknown, path: string): unknown =>
  path.split(".").reduce<unknown>((o, k) => (o && typeof o === "object" ? (o as Locale)[k] : undefined), obj);

const EXPECTED: Record<Lang, { list: string; clause: string }> = {
  en: { list: ", ", clause: "; " },
  ja: { list: "、", clause: "；" },
  "zh-Hant": { list: "、", clause: "；" },
  "zh-Hans": { list: "、", clause: "；" },
};

const KEYS = ["common.listSeparator", "common.clauseSeparator"] as const;

describe("list and clause separators are spelled per UI language", () => {
  for (const lang of LANGS) {
    it(`${lang}: both keys exist and carry the language's own punctuation`, () => {
      const locale = load(lang);
      for (const key of KEYS) expect(typeof at(locale, key), `${lang}: ${key}`).toBe("string");
      expect(at(locale, "common.listSeparator")).toBe(EXPECTED[lang].list);
      expect(at(locale, "common.clauseSeparator")).toBe(EXPECTED[lang].clause);
    });
  }

  it("en spells both in ASCII", () => {
    const locale = load("en");
    for (const key of KEYS) expect(at(locale, key), key).toMatch(/^[\x20-\x7e]+$/);
  });

  it("ja / zh-Hant / zh-Hans spell both full-width", () => {
    for (const lang of LANGS.filter((l) => l !== "en")) {
      const locale = load(lang);
      expect(at(locale, "common.listSeparator"), `${lang}: list`).toBe("、");
      expect(at(locale, "common.clauseSeparator"), `${lang}: clause`).toBe("；");
    }
  });

  it("keeps no feature-local copy of the list separator", () => {
    for (const lang of LANGS) {
      const locale = load(lang);
      expect(at(locale, "play.event.listSep"), `${lang}: play.event.listSep`).toBeUndefined();
      expect(at(locale, "restriction.listSeparator"), `${lang}: restriction.listSeparator`).toBeUndefined();
    }
  });
});
