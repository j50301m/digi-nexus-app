import { expect, it } from "vitest";
import i18n from "../../i18n";
import { describeEvent } from "./format";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";

it.each([
  ["en", "Host has no DP"],
  ["ja", "HostはDPを持たない"],
  ["zh-Hant", "Host 沒有 DP"],
  ["zh-Hans", "Host 没有 DP"],
])("%s distinguishes absent DP from numeric zero without consulting the later board", async (lang, absent) => {
  await i18n.changeLanguage(lang);
  const number = FALLBACK_NUMS[0];
  const cards = { ...FALLBACK_CARDS, [number]: { ...FALLBACK_CARDS[number], name: "Host" } };
  const context = { cards, iidTop: new Map(), viewer: 0, t: i18n.t, lang };
  const card = { iid: 5, card: number };
  expect(describeEvent({ DpChanged: { card, to: null } }, context).text).toBe(absent);
  expect(describeEvent({ DpChanged: { card, to: 0 } }, context).text).toBe("Host → 0 DP");
  expect(describeEvent({ DpChanged: { card, to: 2000 } }, context).text).toBe("Host → 2000 DP");
});
