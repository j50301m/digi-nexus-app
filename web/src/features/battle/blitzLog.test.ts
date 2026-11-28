import { expect, it } from "vitest";
import i18n from "../../i18n";
import { describeEvent } from "./format";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";

it.each([
  ["en", "＜Blitz＞"],
  ["ja", "≪進撃≫"],
  ["zh-Hant", "《進擊》"],
  ["zh-Hans", "《进击》"],
])("%s distinguishes Blitz from ordinary attacks and target switches", (lang, keyword) => {
  const attacker = { card: FALLBACK_NUMS[0], iid: 1 };
  const ctx = { cards: FALLBACK_CARDS, iidTop: new Map(), viewer: 0, t: i18n.getFixedT(lang), lang };
  const text = (flags: { by_blitz?: boolean; switched?: boolean }) =>
    describeEvent({ AttackDeclared: { attacker, target: null, ...flags } }, ctx).text;
  expect(text({ by_blitz: true })).toContain(keyword);
  expect(text({})).not.toContain(keyword);
  expect(text({ by_blitz: false })).toBe(text({}));
  expect(text({ by_blitz: true, switched: true })).toBe(text({ switched: true }));
  expect(text({ switched: true })).not.toBe(text({}));
});
