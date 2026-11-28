// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { InstanceView, PlayerView } from "../../types";
import { InspectorBody, NO_LABEL } from "./CardInspector";
import type { CardMap } from "./format";
import rawFixtures from "./fixtures/lasting-effects.json";
import { KeywordGlossaryProvider } from "../../components/KeywordGlossaryPopover";

vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../hooks/useSettings", () => ({ useSettings: () => ({ settings: { battleHoverDetail: false } }) }));
type Fixture = { inst: InstanceView; cards: CardMap; view: Pick<PlayerView, "viewer" | "turn_count"> };
const fixtures = rawFixtures as unknown as Record<string, Record<string, Fixture>>;
const languages = ["en", "ja", "zh-Hant", "zh-Hans"] as const;
const scheduled = { en: "At the end of this turn", ja: "このターン終了時", "zh-Hant": "這個回合結束時", "zh-Hans": "本回合结束时" };
const duration = { en: "Until", ja: "終了まで", "zh-Hant": "結束前", "zh-Hans": "结束前" };
let host: HTMLDivElement;
let root: Root;
beforeEach(() => { host = document.createElement("div"); document.body.append(host); root = createRoot(host); });
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });
function render(fixture: Fixture, interactive = true) {
  flushSync(() => root.render(<KeywordGlossaryProvider><InspectorBody subject={{kind:"instance",inst:fixture.inst}} view={fixture.view} cards={fixture.cards} actions={[]} describe={NO_LABEL} disabled interactive={interactive} onAct={()=>undefined} onInspect={()=>undefined} /></KeywordGlossaryProvider>));
}
function panel() {
  const summary = Array.from(host.querySelectorAll("summary")).find(item => item.textContent?.includes(i18n.t("play.lasting.title",{n:1}).replace(/[（(]1.*$/, "")));
  expect(summary).toBeDefined();
  summary!.click();
  expect(summary!.parentElement?.hasAttribute("open")).toBe(true);
  return summary!.parentElement!;
}

it.each(languages)("%s real evolved host names its original source and schedules processing AT turn end", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].p029);
  fixture.cards["P-029"].effect = "Wrong whole-card fallback";
  render(fixture);
  const detail = panel();
  expect(detail.textContent).toContain(scheduled[language]);
  expect(detail.textContent).toContain(fixture.cards["P-029"].name);
  expect(detail.textContent).not.toContain("Wrong whole-card fallback");
  expect(detail.textContent).toContain(fixture.cards["P-029"].effect_texts!["main-1"].text);
});

it.each(languages)("%s real independent restrictions keep both sources and their UNTIL deadlines", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].multiple);
  render(fixture);
  const detail = panel();
  expect(detail.querySelectorAll(":scope > ul > li")).toHaveLength(3);
  expect(detail.textContent).toContain(fixture.cards["P-052"].name);
  expect(detail.textContent).toContain(fixture.cards["P-056"].name);
  expect(detail.textContent).toContain(duration[language]);
});

it.each(languages)("%s seat changes and genuine expiry use the new presented frame", async language => {
  await i18n.changeLanguage(language);
  render(structuredClone(fixtures[language].next_turn));
  const detail = panel();
  expect(detail.textContent).toContain(i18n.t("play.lasting.thisTurnEnd", {side:i18n.t("play.dpCause.you")}));
  expect(detail.textContent).toContain(i18n.t("play.fieldEffects.source", {value:`${i18n.t("play.dpCause.opponent")} ${fixtures[language].next_turn.cards["P-052"].name} #2`}));
  render(structuredClone(fixtures[language].expired));
  expect(host.querySelectorAll("summary")).toHaveLength(0);
});

it.each(languages)("%s absent legacy provenance is not rebuilt from modifier chips", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].multiple);
  delete fixture.inst.lasting_effects;
  render(fixture);
  expect(host.textContent).toContain(i18n.t("play.restrict.Attack"));
  expect(host.querySelectorAll("summary")).toHaveLength(0);
});

it.each(languages)("%s readonly lasting detail adds no keyboard-focusable controls", async language => {
  await i18n.changeLanguage(language);
  render(structuredClone(fixtures[language].multiple), false);
  const region = host.querySelector("section[aria-label]");
  expect(region).not.toBeNull();
  expect(region!.querySelectorAll("button,summary,a,input,[tabindex]")).toHaveLength(0);
  expect(region!.textContent).toContain(fixtures[language].multiple.cards["P-052"].name);
});

it.each(languages)("%s readonly granted text preserves timing and translation labels without focus targets", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].multiple);
  const row = fixture.inst.lasting_effects![0];
  row.kind = "GrantedEffect";
  row.granted_effect = {card:"P-052",id:"main-1"};
  fixture.inst.lasting_effects = [row];
  const effect = fixture.cards["P-052"].effect_texts!["main-1"];
  effect.text = {en:"[On Deletion] Gain 2 memory.",ja:"【消滅時】メモリー+2。","zh-Hant":"【消滅時】記憶體+2。","zh-Hans":"【消灭时】内存值+2。"}[language];
  effect.origin = {kind:"unofficial_translation",reference:{card:"P-052",language:"ja",field:"effect",source_url:"https://digimoncard.com/",source_sha256:"test"},reviewed_by:"test",reviewed_at:"2026-10-16",text_sha256:"test"};
  render(fixture);
  expect(panel().querySelector("button.eff-term")).not.toBeNull();
  render(fixture,false);
  const region = host.querySelector("section[aria-label]")!;
  expect(region.textContent).toContain(effect.text);
  expect(region.textContent).toContain(i18n.t("cardRevision.unofficialTranslation"));
  expect(region.querySelectorAll("button,summary,a,input,[tabindex]")).toHaveLength(0);
});

it.each(languages)("%s granted programs name the actual actor and preserve a different granting source", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].multiple);
  const row = fixture.inst.lasting_effects![0];
  row.origin = {card:"P-052",controller:0,granter:1,actor:1,source_instance:null,granted:true,effect_ref:{card:"P-052",id:"main-1"},granted_by:[{card:"P-056",controller:1,actor:20,source_instance:20,effect_ref:{card:"P-056",id:"main-2"}}]};
  fixture.inst.lasting_effects = [row];
  render(fixture);
  const detail = panel();
  expect(detail.textContent).toContain(i18n.t("play.lasting.printedSource",{value:fixture.cards["P-052"].name}));
  expect(detail.textContent).toContain(i18n.t("play.lasting.actor",{side:i18n.t("play.dpCause.you"),n:1}));
  expect(detail.textContent).toContain(i18n.t("play.fieldEffects.source",{value:`${i18n.t("play.dpCause.opponent")} ${fixture.cards["P-056"].name} #20`}));
  expect(detail.textContent).toContain(fixture.cards["P-056"].effect_texts!["main-2"].text);
});

it.each(languages)("%s missing legacy controller does not erase known source text or invent a side", async language => {
  await i18n.changeLanguage(language);
  const fixture = structuredClone(fixtures[language].multiple);
  const row = fixture.inst.lasting_effects![0];
  row.origin = {card:"P-052",controller:null,actor:null,granted:true,effect_ref:{card:"P-052",id:"main-1"}};
  fixture.inst.lasting_effects = [row];
  render(fixture);
  const detail = panel();
  expect(detail.textContent).toContain(i18n.t("play.lasting.printedSource",{value:fixture.cards["P-052"].name}));
  expect(detail.textContent).toContain(i18n.t("play.lasting.controller",{side:i18n.t("play.lasting.unknownSide")}));
  expect(detail.textContent).toContain(fixture.cards["P-052"].effect_texts!["main-1"].text);
  render(fixture,false);
  expect(host.querySelector("section[aria-label]")!.querySelectorAll("button,summary,a,input,[tabindex]")).toHaveLength(0);
});
