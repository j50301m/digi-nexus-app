// Rust verifies that the keys cover all compiled rename declarations; these tests check
// corpus freshness and the frontend lookup in every language.
import { describe, expect, it } from "vitest";
import { fileURLToPath } from "node:url";
import { buildTable } from "../../../tools/gen-card-names.mjs";
import { renamedTo } from "./card-name-override";
import CARD_NAMES from "./card-names.json";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));

describe("card-names.json", () => {
  it("keeps each translation aligned with the official corpus", () => {
    // Catches both halves: a name the table is missing, and a value that drifted after a re-scrape.
    expect(CARD_NAMES, "run `node tools/gen-card-names.mjs`").toEqual(buildTable(ROOT, Object.keys(CARD_NAMES)));
  });

  it("gives all four languages for each name", () => {
    for (const [name, tr] of Object.entries(CARD_NAMES as Record<string, Record<string, string>>)) {
      expect(Object.keys(tr).sort(), name).toEqual(["en", "ja", "zh-Hans", "zh-Hant"]);
    }
  });

  it("is keyed by the printed Japanese name the engine compares", () => {
    for (const [name, tr] of Object.entries(CARD_NAMES as Record<string, Record<string, string>>)) {
      expect(tr.ja, name).toBe(name);
    }
  });
});

describe("renamedTo", () => {
  it("answers in the language it was asked for", () => {
    expect(renamedTo("スカモン", "zh-Hant")).toBe("大便獸");
    expect(renamedTo("スカモン", "zh-Hans")).toBe("大便兽");
    expect(renamedTo("スカモン", "ja")).toBe("スカモン");
    expect(renamedTo("スカモン", "en")).toBe("Sukamon");
  });

  it("keeps the identifier when it cannot do better", () => {
    // Wrong-but-present beats a blank: the same degrade chose for reveal aliases.
    expect(renamedTo("ノーサッチモン", "zh-Hant")).toBe("ノーサッチモン");
  });

  it("still resolves a token name, which has no corpus row at all", () => {
    // §4-21 tokens are engine-only, so their names are hand-copied off the creator card. One
    // resolver, two sources — a third surface must not grow a third table.
    expect(renamedTo("EX12-Kotenken", "zh-Hant")).toBe("哮天犬");
  });
});
