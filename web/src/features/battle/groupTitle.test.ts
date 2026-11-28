// @vitest-environment jsdom
// A group heading arrives as one of two things and must never be read as the other. A `Key` is an
// i18n slug: looked up, and never printed raw when it is the only group (an untranslated slug
// reaching the player is what the tagged shape exists to make impossible). A `Text` is the four
// languages the engine already wrote — printed as-is, in the active language, no lookup. And a
// silent group, of either kind, prints no heading at all: a sole group under a card-authored
// prompt, which already states the condition — while a sole DigiXros slot under the engine's
// materials prompt keeps its heading (`headings_always`), because that heading is the only
// statement of the line's requirement.
import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { GroupLabel } from "../../types";
import { groupTitle } from "./DecisionModal";

// The two things `t` can do to a slug: answer with a translation, or hand back the default.
const translating = ((key: string, opts?: { defaultValue?: string }) =>
  key === "play.group.dnaTarget" ? "DNA digivolve into" : (opts?.defaultValue ?? key)) as unknown as TFunction;
const untranslated = ((_key: string, opts?: { defaultValue?: string }) =>
  opts?.defaultValue ?? "") as unknown as TFunction;
const refusing = (() => {
  throw new Error("engine-built text must not go through i18n");
}) as unknown as TFunction;

const REVEALED_ROLE: GroupLabel = {
  Text: {
    en: "level 3 Digimon card",
    ja: "Lv.3のデジモンカード",
    zh_hant: "Lv.3的數碼寶貝卡",
    zh_hans: "Lv.3的数码宝贝卡牌",
  },
};
const XROS: GroupLabel = {
  Text: {
    en: "Digimon card w/different names and [Dragon], [saur], or [Ceratopsian] in any trait",
    ja: "特徴に「竜」を含む名称の異なるデジモンカード",
    zh_hant: "含有「龍」特徵名稱不同的數碼寶貝卡",
    zh_hans: "特征中包含“龙”且名称不同的数码宝贝卡牌",
  },
};

describe("groupTitle", () => {
  it("reads the active language's field of a Text heading and asks i18n nothing", () => {
    expect(groupTitle(REVEALED_ROLE, "en", refusing, false)).toBe("level 3 Digimon card");
    expect(groupTitle(REVEALED_ROLE, "ja", refusing, false)).toBe("Lv.3のデジモンカード");
    expect(groupTitle(REVEALED_ROLE, "zh-Hant", refusing, false)).toBe("Lv.3的數碼寶貝卡");
    expect(groupTitle(REVEALED_ROLE, "zh-Hans", refusing, false)).toBe("Lv.3的数码宝贝卡牌");
    expect(groupTitle(XROS, "zh-Hant", refusing, false)).toBe("含有「龍」特徵名稱不同的數碼寶貝卡");
    // An unknown language falls back to English, same as every other PromptText read.
    expect(groupTitle(XROS, "ko", refusing, false)).toBe(
      "Digimon card w/different names and [Dragon], [saur], or [Ceratopsian] in any trait",
    );
  });

  it("localizes a Key heading through i18n", () => {
    expect(groupTitle({ Key: "dnaTarget" }, "en", translating, false)).toBe("DNA digivolve into");
  });

  it("prints no heading for a silent group, whatever its label", () => {
    // A card-authored prompt already states the condition; a Text heading would only repeat it.
    expect(groupTitle(REVEALED_ROLE, "en", refusing, true)).toBe("");
    // The sole DigiXros slot is not silent (headings_always): the caller passes false, and the
    // heading — the only statement of EX3-014's requirement — prints.
    expect(groupTitle(XROS, "ja", refusing, false)).toBe("特徴に「竜」を含む名称の異なるデジモンカード");
    // A Key heading — translated or not — is not asked for either.
    expect(groupTitle({ Key: "dnaTarget" }, "en", refusing, true)).toBe("");
    expect(groupTitle({ Key: "lv3Digimon" }, "ja", translating, true)).toBe("");
    expect(groupTitle({ Key: "USEREQTRAIT" }, "en", untranslated, true)).toBe("");
  });

  it("keeps an unknown slug as a last resort only with siblings", () => {
    // With siblings the slug still tells them apart.
    expect(groupTitle({ Key: "USEREQTRAIT" }, "en", untranslated, false)).toBe("USEREQTRAIT");
  });
});
