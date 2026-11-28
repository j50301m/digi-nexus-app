import { expect, it } from "vitest";
import i18n from "../../i18n";
import type { ClientEvent } from "../../types";
import { describeEvent } from "./format";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";

it.each([
  ["en", "[On Play][When Digivolving]", "Dynasmon activates its [On Play][When Digivolving] effect", "Dynasmon activates its (On Play) effect", "Dynasmon activates its effect"],
  ["ja", "【登場時】【進化時】", "Dynasmonが【登場時】【進化時】効果を発揮", "Dynasmonが【登場時】効果を発揮", "Dynasmonが効果を発揮"],
  ["zh-Hant", "【登場時】【進化時】", "Dynasmon 發動【登場時】【進化時】效果", "Dynasmon 發動【登場時】效果", "Dynasmon 發動效果"],
  ["zh-Hans", "【登场时】【进化时】", "Dynasmon 发动【登场时】【进化时】效果", "Dynasmon 发动【登场时】效果", "Dynasmon 发动效果"],
])("%s keeps printed brackets once and puts timing before effect", async (lang, heading, expected, legacy, untimed) => {
  await i18n.changeLanguage(lang);
  const number = FALLBACK_NUMS[0];
  const cards = { ...FALLBACK_CARDS, [number]: { ...FALLBACK_CARDS[number], name: "Dynasmon", effect_texts: { main: { heading, text: "Exact text" } } } };
  const activation = { source: { card: number }, owner: 0, timing: "OnPlay" as const, effect_ref: { card: number, id: "main" } };
  const line = (event: ClientEvent) => describeEvent(event, { cards, iidTop: new Map(), viewer: 0, t: i18n.t, lang });
  const actual = i18n.t("play.decision.actualTrigger", { timing: i18n.t("play.timing.OnPlay") });
  expect(line({ EffectActivated: activation }).text).toBe(expected.replace(heading, `${heading} ${actual}`));
  expect(line({ EffectActivated: { ...activation, effect_ref: null } }).text).toBe(legacy);
  expect(line({ EffectActivated: { ...activation, effect_ref: null, timing: null } }).text).toBe(untimed);
  for (const relation of [
    { inherited_from: { card: number } },
    { inherited_from: { card: number }, link: true },
    { inherited_from: { card: number }, granted: true },
    { invoked_from: { card: number } },
  ]) {
    const result = line({ EffectActivated: { ...activation, ...relation } });
    expect(result.text).toContain(heading);
    expect(result.text).toContain(actual);
    expect(result.text).not.toContain(`【${heading}】`);
    expect(result.text).not.toContain(`(${heading})`);
    expect(result.text).toContain(lang === "en" ? `${heading} ${actual} effect` : lang === "ja" ? `${heading} ${actual}効果` : `${heading} ${actual}效果`);
    expect(result.detail).toBe("Exact text");
  }
});

it.each([
  ["en", "Host activates ＜Detach＞ to prevent leaving the battle area"],
  ["ja", "Host が ≪分離≫ を発揮し、バトルエリアから離れることを防いだ"],
  ["zh-Hant", "Host 發動 ＜分離＞，阻止離開戰鬥區"],
  ["zh-Hans", "Host 发动 ＜分离＞，阻止离开战斗区"],
])("%s describes Detach prevention without claiming the cause was deletion", async (lang, expected) => {
  await i18n.changeLanguage(lang);
  const number = FALLBACK_NUMS[0];
  const cards = { ...FALLBACK_CARDS, [number]: { ...FALLBACK_CARDS[number], name: "Host" } };
  const result = describeEvent({ EffectActivated: {
    source: { card: number }, owner: 0, timing: "Prevent", prevent_kw: "Detach",
  } }, { cards, iidTop: new Map(), viewer: 0, t: i18n.t, lang });
  expect(result.text).toBe(expected);
  expect(result.detail).toBeTruthy();
  // Protectors are the sacrificed source, not the Digimon that remains.
  for (const tag of ["Guard", "Decoy"]) {
    const protectedLine = describeEvent({ EffectActivated: {
      source: { card: number }, owner: 0, timing: "Prevent", prevent_kw: tag,
    } }, { cards, iidTop: new Map(), viewer: 0, t: i18n.t, lang });
    expect(protectedLine.text).toBe(expected.replace(i18n.t("play.kw.Detach"), i18n.t(`play.kw.${tag}`)));
  }
});


it.each([
  ["en", "Lotosmon (inherited from Bastemon) activates its effect", "Lotosmon (inherited from Bastemon) activated Decode"],
  ["ja", "Lotosmon（進化元：Bastemon）が効果を発揮", "Lotosmon（進化元：Bastemon）が デコード を発動"],
  ["zh-Hant", "Lotosmon（進化元：Bastemon）發動效果", "Lotosmon（進化元：Bastemon）發動 解碼"],
  ["zh-Hans", "Lotosmon（进化源：Bastemon）发动效果", "Lotosmon（进化源：Bastemon）发动 解码"],
])("%s names the acting Digimon before its inherited donor", async (lang, effect, keyword) => {
  await i18n.changeLanguage(lang);
  const [actor, donor] = FALLBACK_NUMS;
  const cards = {
    ...FALLBACK_CARDS,
    [actor]: { ...FALLBACK_CARDS[actor], name: "Lotosmon" },
    [donor]: { ...FALLBACK_CARDS[donor], name: "Bastemon" },
  };
  const context = { cards, iidTop: new Map(), viewer: 0, t: i18n.t, lang };
  expect(describeEvent({ EffectActivated: {
    source: { iid: 1, card: actor }, owner: 0, timing: null,
    inherited_from: { card: donor },
  } }, context).text).toBe(effect);
  expect(describeEvent({ KeywordActivated: {
    card: { iid: 1, card: actor }, keyword: "Decode",
    inherited_from: { card: donor },
  } }, context).text).toBe(keyword);
});
