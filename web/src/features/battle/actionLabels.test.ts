import { describe, expect, it } from "vitest";
import { createInstance } from "i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";
import type { Action } from "../../types";
import { describeAction, type CardMap } from "./format";

const names = {
  "en": {
    "EX10-016": "Mirrormon",
    "ST5-02": "Jazamon",
    "BT12-092": "Marcus Damon",
    "BT13-020": "ShineGreymon: Burst Mode"
  },
  "ja": {
    "EX10-016": "ミラーモン",
    "ST5-02": "ジャザモン",
    "BT12-092": "大門大",
    "BT13-020": "シャイングレイモン：バーストモード"
  },
  "zh-Hant": {
    "EX10-016": "鏡子獸",
    "ST5-02": "機鳥獸",
    "BT12-092": "大門大",
    "BT13-020": "閃光暴龍獸：爆裂型態"
  },
  "zh-Hans": {
    "EX10-016": "镜面兽",
    "ST5-02": "机鸟兽",
    "BT12-092": "大门大",
    "BT13-020": "闪光暴龙兽：爆裂形态"
  }
} as const;

describe("field action identities", () => {
  it.each(["en", "ja", "zh-Hant", "zh-Hans"] as const)("matches same-name choices to their actual piles in %s", async language => {
    const local = createInstance();
    await local.init({ lng: language, resources: {
      en: { translation: en }, ja: { translation: ja },
      "zh-Hant": { translation: zhHant }, "zh-Hans": { translation: zhHans },
    } });
    const cards: CardMap = Object.fromEntries(Object.entries(names[language]).map(([number, name]) => [number, {
      name, colors: [], card_type: "Digimon",
    }]));
    const ctx = { cards, iidTop: new Map([[1, "EX10-016"], [2, "EX10-016"], [10, "ST5-02"], [11, "ST5-02"], [3, "BT12-092"], [4, "BT12-092"]]), hand: ["BT13-020"], trash: [], t: local.t };
    const pairs: Action[][] = [
      [{ Link: { player: 0, source: { battle: 1 }, target: 2 } }, { Link: { player: 0, source: { battle: 2 }, target: 1 } }],
      [{ Link: { player: 0, source: 0, target: 1 } }, { Link: { player: 0, source: 0, target: 2 } }],
      [{ Attack: { attacker: 1, target: "Player" } }, { Attack: { attacker: 2, target: "Player" } }],
      [{ Attack: { attacker: 1, target: { Digimon: 10 } } }, { Attack: { attacker: 1, target: { Digimon: 11 } } }],
      [{ ActivateMain: { iid: 1 } }, { ActivateMain: { iid: 2 } }],
      [{ Digivolve: { player: 0, hand_idx: 0, target: 1 } }, { Digivolve: { player: 0, hand_idx: 0, target: 2 } }],
      [{ BurstDigivolve: { player: 0, hand_idx: 0, target: 1, tamer: 3 } }, { BurstDigivolve: { player: 0, hand_idx: 0, target: 2, tamer: 3 } }],
      [{ BurstDigivolve: { player: 0, hand_idx: 0, target: 1, tamer: 3 } }, { BurstDigivolve: { player: 0, hand_idx: 0, target: 1, tamer: 4 } }],
    ];
    const before = JSON.stringify(pairs);
    for (const pair of pairs) {
      const labels = pair.map(action => describeAction(action, ctx));
      expect(new Set(labels).size).toBe(2);
      expect(labels.every(label => label.includes(names[language]["EX10-016"]))).toBe(true);
    }
    const opposite = pairs[0].map(action => describeAction(action, ctx));
    expect(opposite[0]).toContain(`${names[language]["EX10-016"]} #1 → ${names[language]["EX10-016"]} #2`);
    expect(opposite[1]).toContain(`${names[language]["EX10-016"]} #2 → ${names[language]["EX10-016"]} #1`);
    const targets = pairs[3].map(action => describeAction(action, ctx));
    expect(targets[0]).toContain(`${names[language]["ST5-02"]} #10`);
    expect(targets[1]).toContain(`${names[language]["ST5-02"]} #11`);
    expect(JSON.stringify(pairs)).toBe(before);
    expect(describeAction({ ActivateMain: { iid: 777 } }, ctx)).toBe(`${local.t("play.act.activate")}: #777`);
    expect(describeAction({ PlayFromHand: { player: 0, idx: 0 } }, ctx)).toBe(`${local.t("play.act.play")}: ${names[language]["BT13-020"]}`);
  });
});
