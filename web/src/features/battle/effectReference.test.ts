import { expect, it } from "vitest";
import i18n from "../../i18n";
import { keywordPromptEffect, triggeredEffectHeading } from "./effectReference";
import type { EffectTiming } from "../../types";
it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s identifies the branch while retaining all printed headers", async language => {
  await i18n.changeLanguage(language);
  const families: EffectTiming[][] = [["OnPlay","OnDigivolve"],["OnPlay","OnDigivolve","WhenAttacking"],["OnDigivolve","WhenAttacking"],["OnPlay","WhenAttacking"],["EndOfAttack","EndOfOpponentTurn"],["OnDigivolve","EndOfAttack"]];
  for (const family of families) {
    const heading=family.map(key=>`[${i18n.t(`play.timing.${key}`)}]`).join("")+"[Once Per Turn]";
    for (const timing of family) {
      expect(triggeredEffectHeading(heading,timing,i18n.t)).toBe(`${heading} ${i18n.t("play.decision.actualTrigger",{timing:i18n.t(`play.timing.${timing}`)})}`);
    }
    expect(triggeredEffectHeading(heading,null,i18n.t)).toBe(heading);
  }
  const observer="[All Turns][Once Per Turn]";
  expect(triggeredEffectHeading(observer,"OnPlay",i18n.t)).toBe(observer);
  const single=`[${i18n.t("play.timing.Main")}]`;
  expect(triggeredEffectHeading(single,"Main",i18n.t)).toBe(single);
});

it.each(["＜Engage＞", "≪ヴォルテクス≫", "《執行》"])("looks up the explicitly leading %s with the shared glossary", token => {
  const result = keywordPromptEffect(`  ${token} choose an attack target`, "zh-Hant");
  expect(result?.heading).toBe(token);
  expect(result?.text).toBeTruthy();
});
it.each([undefined, "Choose ＜Engage＞", "[When Attacking] choose", "＜Unregistered ability＞ choose", "〔進化〕 choose"])(
  "does not annotate non-leading, unknown or non-keyword context %s", instruction => {
    expect(keywordPromptEffect(instruction, "en")).toBeUndefined();
  },
);
