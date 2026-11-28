import { expect, it } from "vitest";
import i18n from "../../i18n";
import { describeEvent } from "./format";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s renders authorized inspection identities and count-only foreign facts", async lang => {
  await i18n.changeLanguage(lang);
  const number = FALLBACK_NUMS[0];
  const cards = { ...FALLBACK_CARDS, [number]: { ...FALLBACK_CARDS[number], name: "PrivateCard" } };
  const line = (visible: boolean) => describeEvent({ CardsInspected: {
    viewer: 0, player: 1, zone: "Security", cards: visible ? [number, number] : [null, null],
  } }, { cards, iidTop: new Map(), viewer: visible ? 0 : 1, t: i18n.t, lang });
  const own = line(true), foreign = line(false);
  expect(own.text).toContain(`PrivateCard${i18n.t("common.listSeparator")}PrivateCard`);
  expect(foreign.text).toContain("2");
  expect(foreign.text).not.toContain("PrivateCard");
  expect(foreign.text).not.toContain(number);
  expect(foreign.text).not.toContain("play.event.");
  if (lang.startsWith("zh")) { expect(own.text).toContain("查看"); expect(foreign.text).toContain("查看"); }
  expect(foreign.card).toBeUndefined();
});
