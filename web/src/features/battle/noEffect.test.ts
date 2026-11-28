import { describe, expect, it } from "vitest";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";
import type { ChoiceWarning, NoEffectReason } from "../../types";
import {
  consequencesByOption,
  noEffectKey,
  optionStateClass,
  warningLineKey,
  warningLines,
} from "./noEffect";

const inert = (option: number | null, reason: NoEffectReason, card = "BT1-001"): ChoiceWarning => ({
  option,
  kind: { NoEffect: reason },
  card,
});

describe("the counter window's extra sentence is keyed by WINDOW, not by reason", () => {
  it("names the forfeited counter ONLY inside that window", () => {
    // §11-3-2 (Q6850): one [Counter] per attack, and `choose_counter` is asked exactly once —
    // so an inert pick there really does cost the other counters. In the §15-4-3 pending picker
    // the same reason costs only the resolution order, and claiming otherwise would name a loss
    // that is not happening.
    expect(noEffectKey("ResolvesToNothing", true)).toBe("play.noEffect.ResolvesToNothingCounter");
    expect(noEffectKey("ResolvesToNothing", false)).toBe("play.noEffect.ResolvesToNothing");
  });

  it("does not let the counter window rewrite the other reasons", () => {
    for (const r of ["Immune", "BelowFloor", "NothingToPeel"] as NoEffectReason[]) {
      expect(noEffectKey(r, true)).toBe(`play.noEffect.${r}`);
    }
  });

  it("explains immediate reversal", () => {
    expect(noEffectKey("UndoneImmediately", false)).toBe("play.decision.reactionFutile");
    expect(noEffectKey("UndoneImmediately", true)).toBe("play.decision.reactionFutile");
  });
});

describe("warningLines", () => {
  it("adds no row for a mark that belongs on a candidate (使用者 2026-08-21: 不得多出任何一行)", () => {
    expect(warningLines([inert(0, "Immune"), inert(1, "BelowFloor")])).toEqual([]);
  });

  it("explains that the first operation will do nothing", () => {
    const lines = warningLines([inert(null, "UndoneImmediately")]);
    expect(lines).toHaveLength(1);
    expect(warningLineKey(lines[0])).toBe("play.decision.reactionFutile");
  });

  it("keeps each consequence on its answer, even for identical card names", () => {
    const first: ChoiceWarning = { option: 0, kind: "SourceLeaves", card: "BT1-001", source_zone: "Breeding" };
    const second: ChoiceWarning = { ...first, option: 1, source_zone: "BattleArea" };
    const died: ChoiceWarning = { option: 2, kind: "EnteredDies", card: "BT1-001" };
    const warnings = [first, first, second, died];
    expect(warningLines(warnings)).toEqual([]);
    expect([...consequencesByOption(warnings)]).toEqual([[0, [first]], [1, [second]], [2, [died]]]);
    expect(warningLines([{ ...first, option: null }, { ...first, option: null }])).toHaveLength(1);
  });

  it("keeps the §15-7-5 gate mark on the line above the menu, not on an option", () => {
    // A "by X, Y" gate whose Y is already known to do nothing: the mark answers the whole
    // question ("what does yes buy?"), so it has no option to be drawn on and must stay a line.
    const w = inert(null, "PaidForNothing");
    const lines = warningLines([w]);
    expect(lines).toHaveLength(1);
    expect(warningLineKey(lines[0])).toBe("play.noEffect.PaidForNothing");
    // The counter window must not rewrite it either — that sentence is keyed by window.
    expect(noEffectKey("PaidForNothing", true)).toBe("play.noEffect.PaidForNothing");
  });

  it("does not collapse two reasons onto one line just because they share a card", () => {
    // The old dedup key stringified `kind`; an object kind would have collapsed to
    // "[object Object]" and merged unrelated facts.
    const lines = warningLines([inert(null, "UndoneImmediately", "X"), inert(null, "ResolvesToNothing", "X")]);
    expect(lines).toHaveLength(2);
  });
});

describe("optionStateClass", () => {
  it("gives the two states two different classes", () => {
    // They shared `is-barred` at first. Grey + dashed then meant both "you cannot take this"
    // (the tile is disabled) and "you can, it just does nothing" — so the
    // option this spec exists to OFFER looked exactly like the ones a player has learned to skip.
    expect(optionStateClass(true, false)).toBe("is-barred");
    expect(optionStateClass(false, true)).toBe("is-inert");
    expect(optionStateClass(false, true)).not.toBe(optionStateClass(true, false));
  });

  it("says nothing about an ordinary option", () => {
    expect(optionStateClass(false, false)).toBe("");
  });

  it("lets barred win over inert — an option you cannot take says nothing about what it would do", () => {
    expect(optionStateClass(true, true)).toBe("is-barred");
  });
});

describe("the four languages are complete", () => {
  const locales = { en, ja, "zh-Hant": zhHant, "zh-Hans": zhHans };
  const keys = [
    "Immune",
    "BelowFloor",
    "NothingToPeel",
    "ResolvesToNothing",
    "ProcessingDoesNothing",
    "ResolvesToNothingCounter",
    "PaidForNothing",
  ] as const;

  it("every reason the modal can key has a non-empty string in all four", () => {
    for (const [lang, d] of Object.entries(locales)) {
      for (const k of keys) expect(d.play.noEffect[k], `${lang}.${k}`).toBeTruthy();
      expect(d.play.decision.reactionFutile, `${lang}.reactionFutile`).toBeTruthy();
    }
  });

  it("the counter sentence names [Counter] with the term that language's cards print", () => {
    // docs/official-terms.md: Counter timing = [Counter] / 【カウンター】 / 【反擊】 / 【反击】.
    // A coined term is a bug in this project, and this is the string most likely to grow one.
    expect(locales.en.play.noEffect.ResolvesToNothingCounter).toContain("[Counter]");
    expect(locales.ja.play.noEffect.ResolvesToNothingCounter).toContain("【カウンター】");
    expect(locales["zh-Hant"].play.noEffect.ResolvesToNothingCounter).toContain("【反擊】");
    expect(locales["zh-Hans"].play.noEffect.ResolvesToNothingCounter).toContain("【反击】");
  });

  it("the counter sentence says the [Counter] CANNOT be activated, in all four", () => {
    // The three CJK strings always carried an explicit prohibition (発動できない / 不能再發動 /
    // 不能再发动); the English had dropped its verb to "no other [Counter] after it", which reads
    // as a description of the board ("this is my only Counter") rather than as the cost of
    // clicking. The verb is the one 33 English card faces print — BT10-097: "You can't activate
    // this effect the turn this card enters play."
    expect(locales.en.play.noEffect.ResolvesToNothingCounter).toContain("can't activate");
    expect(locales.ja.play.noEffect.ResolvesToNothingCounter).toContain("発動できない");
    expect(locales["zh-Hant"].play.noEffect.ResolvesToNothingCounter).toContain("不能再發動");
    expect(locales["zh-Hans"].play.noEffect.ResolvesToNothingCounter).toContain("不能再发动");
  });

  it("zh-Hans writes the level floor the way its cards do", () => {
    // The corpus has 15 zh-Hans cards saying 等级不高于Lv.3 and ZERO saying Lv.3以下 — the
    // notation zh-Hant and ja use. Copying the neighbour here is exactly how a term gets coined.
    expect(locales["zh-Hans"].play.noEffect.BelowFloor).toBe("等级不高于Lv.3");
    expect(locales["zh-Hant"].play.noEffect.BelowFloor).toBe("Lv.3以下");
  });
});
