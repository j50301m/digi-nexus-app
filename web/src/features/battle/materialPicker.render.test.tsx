// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, MaterialChoice, PlayerSideView, PlayerView } from "../../types";
import DecisionModal from "./DecisionModal";
import CardInspector, {type InspectSubject} from "./CardInspector";
import BattleDecision from "./BattleDecision";
import { SettingsProvider } from "../../hooks/useSettings";

const side = (): PlayerSideView => ({
  is_viewer: true, trash: [], battle: [], breeding: [], hand: { Owned: [] },
  deck_count: 0, egg_deck_count: 0, security_count: 0, security_faceup: [], hidden_count: 0,
});
const view: PlayerView = {
  viewer: 0, turn: 0, phase: "Main", memory: 10, turn_count: 1, winner: null,
  players: [side(), side()],
};
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  localStorage.clear();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });

const choice: MaterialChoice = {options: ["BT10-061", "BT10-061", "BT7-058"], zones: ["Trash", "Trash", "Hand"], locations: [null, null, null],
 constraints: {eligible: [[0,1], [0,1], [0]], capacities: [1,1], wildcards: [], conflicts: [], limits: []}};
const props = {cards: {}, iidTop: new Map<number,string>(), view, onAnswer: answer, disabled: false, resolving: false};
const question = (order: boolean): Decision => ({chooser: 0, prompt: {source: "BT10-104", timing: "Main", intent: "Choose"}, kind: order
 ? {OrderCards: {...choice, selected: [0,1]}} : {ChooseMaterials: {...choice, min: 1, requirements: []}}});
const tiles = () => [...host.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")];
const click = (i: number) => flushSync(() => tiles()[i].click());
const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions button")!;
it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s shows each copy once and unlocks capacity after deselection", async lang => {
 await i18n.changeLanguage(lang);
 flushSync(() => root.render(<DecisionModal {...props} decision={question(false)}/>));
 expect(tiles()).toHaveLength(3); expect(confirm().disabled).toBe(true);
 expect(tiles()[0].getAttribute("aria-label")).toContain(i18n.t("play.zone.trash"));
 expect(tiles()[2].getAttribute("aria-label")).toContain(i18n.t("play.zone.hand"));
 click(0); click(1);
 expect(tiles()[2].disabled).toBe(true);
 expect(tiles()[2].getAttribute("aria-label")).toContain(i18n.t("play.decision.materialNoCapacity"));
 expect(tiles()[2].closest(".opt-frame")?.querySelector(".hint-popover")?.textContent).toContain(i18n.t("play.decision.materialNoCapacity"));
 click(0); expect(tiles()[2].disabled).toBe(false); click(2);
 flushSync(() => confirm().click()); expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[1,2]});
});
it.each([null, {battleHoverDetail:false}])("defaults automatic choices on for saved settings %j", saved => {
 if (saved) localStorage.setItem("settings", JSON.stringify(saved));
 else localStorage.removeItem("settings");
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={question(true)}/></SettingsProvider>));
 expect(JSON.parse(localStorage.getItem("settings")!)).toMatchObject({autoCardOrder:true,autoDeDigivolve:true,autoMinimumCost:true,autoSkipIneffective:true});
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[0,1]});
});
it("disabling automatic order allows a manual order prefix to be undone", () => {
 localStorage.setItem("settings", JSON.stringify({autoCardOrder:false}));
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={question(true)}/></SettingsProvider>));
 expect(answer).not.toHaveBeenCalled(); click(1); click(0);
 expect(tiles()[1].getAttribute("aria-label")).toContain(i18n.t("play.decision.materialOrderPosition", {n:1}));
 expect(tiles()[1].querySelector(".opt-check")?.textContent).toBe("✓ 1");
 click(1); expect(confirm().disabled).toBe(true);
 click(1); click(0); flushSync(() => confirm().click());
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[1,0]});
});
it("saved automatic ordering submits one legal recorded answer, without a modal", () => {
 localStorage.setItem("settings", JSON.stringify({autoCardOrder:true}));
 const decision = question(true);
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[0,1]});
 expect(tiles()).toHaveLength(0);
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).toHaveBeenCalledTimes(1);
});

it("source review holds automatic ordering and explains missing text inside the modal", () => {
 localStorage.setItem("settings", JSON.stringify({autoCardOrder:true}));
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} textReviewRequired decision={question(true)}/></SettingsProvider>));
 expect(answer).not.toHaveBeenCalled();
 expect(host.querySelector('[role="dialog"] [role="alert"]')?.textContent).toContain(i18n.t("play.cardTextReviewRequired"));
 expect(tiles()).toHaveLength(2);
});

it("a failed automatic submission returns a usable manual decision", () => {
 localStorage.setItem("settings", JSON.stringify({autoCardOrder:true}));
 const decision = question(true);
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).toHaveBeenCalledTimes(1);
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} automatic={false} decision={decision}/></SettingsProvider>));
 click(0); click(1); flushSync(() => confirm().click());
 expect(answer).toHaveBeenLastCalledWith({Indices:[0,1]});
});

it("fixed order restrictions explain the disabled next card visibly", () => {
 const decision: Decision = {...question(true), kind:{OrderCards:{...choice, selected:[0,1], constraints:{...choice.constraints, eligible:[[0],[1]], capacities:[1,1]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(tiles()[1].disabled).toBe(true);
 expect(tiles()[1].closest(".opt-frame")?.textContent).toContain(i18n.t("play.decision.materialOrderBlocked"));
 click(0); expect(tiles()[1].disabled).toBe(false);
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s requires the full Assembly and shows engine cost, destination and a separate decline", async lang => {
 await i18n.changeLanguage(lang);
 const c = {options: ["EX9-048", "EX9-048"], zones: ["Trash", "Trash"] as const, locations: [null, null],
   constraints: {eligible:[[0],[0]], capacities:[2], wildcards:[], conflicts:[], limits:[]}};
 const decision: Decision = {chooser:0, prompt:{source:"EX9-047", timing:"Main", intent:"Choose"}, kind:{ChooseMaterials:{
   ...c, zones:[...c.zones], min:2, optional:true, requirements:[], preview:{costs:[5,5,2], destination:"Breeding"}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 const buttons = () => [...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
 expect(buttons()[0].textContent).toBe(i18n.t("play.decision.declineAssembly"));
 expect(buttons()[1].disabled).toBe(true);
 expect(host.textContent).toContain(i18n.t("play.decision.materialCost", {n:5}));
 expect(host.textContent).toContain(i18n.t("play.zone.breeding"));
 click(0); expect(buttons()[1].disabled).toBe(true);
 click(1); expect(buttons()[1].disabled).toBe(false);
 expect(host.textContent).toContain(i18n.t("play.decision.materialCost", {n:2}));
 flushSync(() => buttons()[0].click()); expect(answer).toHaveBeenLastCalledWith({Indices:[]});
 if (typeof decision.kind === "string" || !("ChooseMaterials" in decision.kind)) throw Error("material question");
 const free: Decision = {...decision, kind:{ChooseMaterials:{...decision.kind.ChooseMaterials, preview:{costs:[null,null,null], destination:"Breeding"}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={free}/>));
 expect(host.textContent).toContain(i18n.t("play.decision.materialFree"));
 flushSync(() => buttons()[1].click()); expect(answer).toHaveBeenLastCalledWith({Indices:[0,1]});
});


it("Japanese Assembly capacity feedback names materials rather than DigiXros", async () => {
 await i18n.changeLanguage("ja");
 const c = {options:["EX9-048","EX9-048","EX9-048"], zones:["Trash","Trash","Trash"] as const,
 locations:[null,null,null], constraints:{eligible:[[0],[0],[0]], capacities:[2], wildcards:[], conflicts:[], limits:[]}};
 const decision: Decision = {chooser:0, prompt:{source:"EX9-047",timing:"Main",intent:"Choose"},
 kind:{ChooseMaterials:{...c,zones:[...c.zones],min:2,optional:true,requirements:[]}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 click(0); click(1);
 expect(tiles()[2].disabled).toBe(true);
 expect(tiles()[2].closest(".opt-frame")?.querySelector(".hint-popover")?.textContent).toContain("この素材を置ける条件が残っていません");
 expect(tiles()[2].getAttribute("aria-label")).not.toContain("デジクロス");
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s attributes availability to the actual source of the play candidate", async lang => {
 await i18n.changeLanguage(lang);
 const note = {en:"need four",ja:"4枚必要",zh_hant:"需要四張",zh_hans:"需要四张"};
 const decision: Decision = {...question(false), prompt:{...question(false).prompt,assembly_notes:[["EX9-047","Trash",note]]}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(host.textContent).toContain(i18n.t("play.decision.assemblyAvailability"));
 expect(host.textContent).toContain(i18n.t("play.zone.trash"));
});


it("hand availability stays with the own-hand copy as inspection changes origin", async () => {
 await i18n.changeLanguage("en");
 const handAdvisory = {en:"Hand Assembly unavailable",ja:"",zh_hant:"",zh_hans:""};
 const subjects: InspectSubject[] = [
   {kind:"card",number:"EX9-047",origin:{zone:"hand",owner:"you",index:0}},
   {kind:"card",number:"EX9-047",origin:{zone:"hand",owner:"opp",index:0}},
   {kind:"card",number:"EX9-047",origin:{zone:"trash",owner:"opp",index:0}},
   {kind:"card",number:"EX9-047",origin:{zone:"trash",owner:"you",index:0}},
   {kind:"card",number:"EX9-047"},
 ];
 subjects.forEach((subject,index) => {
   flushSync(() => root.render(<CardInspector subject={subject} handAdvisory={handAdvisory}
     cards={{}} actions={[]} describe={()=>""} onAct={()=>{}} onInspect={()=>{}} onClose={()=>{}} disabled={false}/>));
   expect(host.textContent?.includes(handAdvisory.en)).toBe(index===0);
 });
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s previews an adjusted final order before confirming", async lang => {
 await i18n.changeLanguage(lang);
 const decision: Decision = {...question(false), kind:{ChooseMaterials:{...choice,
   min:2, requirements:[], preview:{costs:[4,3,2],destination:"BattleArea"}, constraints:{...choice.constraints,eligible:[[0],[1],[0]],capacities:[1,1]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 click(1); click(0);
 expect(host.textContent).toContain(i18n.t("play.decision.automaticOrder"));
 expect(host.textContent).toContain("1 BT10-061 → 2 BT10-061");
 expect(host.textContent).toContain(i18n.t("play.hints.short.orderAdjusted"));
 expect(answer).not.toHaveBeenCalled();
 flushSync(() => confirm().click());
 expect(answer).toHaveBeenCalledWith({Indices:[1,0]});
});

const deDigivolve = (): Decision => ({chooser:0, prompt:{source:"BT2-066",timing:"OnPlay",intent:"DeDigivolve"},
 kind:{ChooseNumber:{min:1,max:3,sense:"AgainstOpponent"}}});
it("disabling automatic De-Digivolve restores manual selection", () => {
 localStorage.setItem("settings", JSON.stringify({autoDeDigivolve:false}));
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={deDigivolve()}/></SettingsProvider>));
 expect(answer).not.toHaveBeenCalled();
 expect(host.querySelector('[role="dialog"]')).not.toBeNull();
});
it("default automatic De-Digivolve waits for presentation and submits the legal maximum once", () => {
 localStorage.setItem("settings", JSON.stringify({autoCardOrder:false}));
 const decision=deDigivolve();
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} resolving decision={decision}/></SettingsProvider>));
 expect(answer).not.toHaveBeenCalled();
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).toHaveBeenCalledExactlyOnceWith({Number:3});
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).toHaveBeenCalledTimes(1);
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision} automatic={false}/></SettingsProvider>));
 expect(host.querySelector('[role="dialog"]')).not.toBeNull();
});
it("does not auto-answer unrelated number decisions or expose anonymous cards", () => {
 localStorage.setItem("settings", JSON.stringify({autoDeDigivolve:true,autoCardOrder:false}));
 const decision={...deDigivolve(),prompt:{...deDigivolve().prompt,intent:"Choose" as const}};
 flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision}/></SettingsProvider>));
 expect(answer).not.toHaveBeenCalled();
 const hidden: Decision = {...question(true),kind:{OrderCards:{options:["",""],zones:["Deck","Deck"],locations:[null,null],
 constraints:{eligible:[[0],[0]],capacities:[2],conflicts:[],wildcards:[],limits:[]},selected:[0,1]}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={hidden}/>));
 expect(tiles()).toHaveLength(2);
 expect(tiles().every(tile=>tile.textContent?.includes(i18n.t("play.inspect.facedown")))).toBe(true);
 click(1); click(0); flushSync(()=>confirm().click());
 expect(answer).toHaveBeenCalledWith({Indices:[1,0]});
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s labels egg-deck placement without claiming a reveal", async lang => {
 await i18n.changeLanguage(lang);
 const decision: Decision = {...question(true), prompt:{...question(true).prompt,
   revealed:[{card:"ST1-01", ordinal:1, option_index:0}]},
   kind:{OrderCards:{...choice, options:["ST1-01", "BT10-061", "BT7-058"], zones:["EggDeck", "Trash", "Hand"], selected:[0,1]}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(tiles()[0].getAttribute("aria-label")).toContain(i18n.t("play.zone.eggDeck"));
 expect(tiles()[0].getAttribute("aria-label")).not.toContain("EggDeck");
 expect(host.textContent).toContain(i18n.t("play.decision.placementOrdinalHint"));
 expect(host.textContent).not.toContain(i18n.t("play.decision.ordinalHint"));
});


it("numbers only selected hand materials in final placement order and renumbers after deselection", async () => {
 await i18n.changeLanguage("zh-Hant");
 const decision: Decision = {...question(false), kind:{ChooseMaterials:{...choice,
   zones:["Hand","Hand","Hand"], min:1, requirements:[{Text:{en:"A",ja:"A",zh_hant:"A",zh_hans:"A"}},{Text:{en:"B",ja:"B",zh_hant:"B",zh_hans:"B"}}],
   preview:{costs:[9,7,5],destination:"BattleArea"},
   constraints:{...choice.constraints,eligible:[[0],[1],[0]],capacities:[1,1]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(host.querySelectorAll(".opt-ordinal")).toHaveLength(0);
 expect(host.querySelectorAll(".opt-check--ordered")).toHaveLength(0);
 expect(host.textContent).toContain("至少選 1 張 · 預估消耗 9");
 expect(host.textContent).not.toContain("A × B");
 expect(host.textContent).not.toContain("登場至戰鬥區");
 click(1);
 expect(tiles()[1].querySelector(".opt-check")?.textContent).toBe("✓ 1");
 click(0);
 expect(tiles()[0].querySelector(".opt-check")?.textContent).toBe("✓ 1");
 expect(tiles()[1].querySelector(".opt-check")?.textContent).toBe("✓ 2");
 expect(tiles()[1].getAttribute("aria-label")).toContain("第 2 張");
 expect(host.textContent).toContain("至少選 1 張 · 預估消耗 5");
 expect(host.textContent).toContain("順序已調整");
 click(0);
 expect(tiles()[0].getAttribute("aria-pressed")).toBe("false");
 expect(tiles()[0].querySelector(".opt-check--ordered")).toBeNull();
 expect(tiles()[1].querySelector(".opt-check")?.textContent).toBe("✓ 1");
 expect(host.textContent).not.toContain("順序已調整");
});

it("keeps separate DigiXros decline after selecting a material", () => {
 const decision: Decision = {...question(false), kind: {ChooseMaterials: {...choice, min: 0, requirements: []}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 const confirmButton = host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
 expect(confirmButton.disabled).toBe(true);
 expect(confirmButton.textContent).toBe(i18n.t("play.decision.confirm"));
 click(0); expect(confirmButton.disabled).toBe(false);
 const decline = host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost")!;
 expect(decline).not.toBeNull();
 flushSync(() => decline.click());
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices: []});
});

it("keeps the explicit material order ahead of placement-subset metadata", async () => {
 await i18n.changeLanguage("en");
 const decision = question(true);
 decision.prompt.selection_order = [1];
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(host.textContent).not.toContain(i18n.t("play.decision.selectionPlacementOrder"));
 click(0); click(1);
 expect(tiles()[0].querySelector(".opt-check--ordered")?.textContent).toBe("✓ 1");
 expect(tiles()[1].querySelector(".opt-check--ordered")?.textContent).toBe("✓ 2");
 flushSync(() => confirm().click());
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[0,1]});
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s counts overlapping roles once without repeating requirements on tiles", async lang => {
 await i18n.changeLanguage(lang);
 const labels = [
   {Text:{en:"Blue Lv.4",ja:"青Lv.4",zh_hant:"藍Lv.4",zh_hans:"蓝Lv.4"}},
   {Text:{en:"Green Lv.4",ja:"緑Lv.4",zh_hant:"綠Lv.4",zh_hans:"绿Lv.4"}},
 ];
 const decision: Decision = {...question(false), kind:{ChooseMaterials:{...choice, min:2, requirements:labels,
   constraints:{...choice.constraints, eligible:[[0,1],[0],[1]]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 const counts = () => [...host.querySelectorAll(".opt-group-need .stat")].map(n => n.textContent);
 expect(counts()).toEqual(["0/1", "0/1"]);
 expect(host.querySelectorAll(".opt-tag--reason")).toHaveLength(0);
 expect(host.textContent).not.toContain(i18n.t("play.decision.materialRequired",{n:2}));
 click(0); expect(counts()).toEqual(["1/1", "0/1"]);
 click(1); expect(counts()).toEqual(["1/1", "1/1"]);
 expect(host.querySelectorAll(".opt-group-need.is-met")).toHaveLength(2);
 click(0); expect(counts()).toEqual(["1/1", "0/1"]);
 expect(host.querySelectorAll(".opt-group-need.is-met")).toHaveLength(1);
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s distinguishes alternative destinations for the same card with neutral labels", async lang => {
 await i18n.changeLanguage(lang);
 const text = (label:string) => ({Text:{en:label,ja:label,zh_hant:label,zh_hans:label}});
 const decision: Decision = {...question(false), kind:{ChooseMaterials:{...choice, options:["BT10-061","BT10-061"],
 zones:["Trash","Trash"], locations:[null,null],min:1,requirements:[text("Top"),text("Bottom")],
 constraints:{eligible:[[0],[1]],capacities:[1,1],wildcards:[],limits:[{indices:[0,1],max:1}],conflicts:[[0,1]]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(tiles()[0].textContent).toContain("Top"); expect(tiles()[1].closest(".opt-frame")?.textContent).toContain("Bottom");
 expect(tiles()[0].getAttribute("aria-label")).toContain("Top"); expect(tiles()[1].getAttribute("aria-label")).toContain("Bottom");
 expect(host.querySelectorAll(".opt-tag--reason")).toHaveLength(0);
 click(1); flushSync(() => confirm().click()); expect(answer).toHaveBeenCalledWith({Indices:[1]});
});


it("bounds unlimited material capacity by the actual eligible cards", () => {
 const text = {Text:{en:"Material",ja:"Material",zh_hant:"Material",zh_hans:"Material"}};
 const decision: Decision = {...question(false),kind:{ChooseMaterials:{...choice,min:0,requirements:[text],
   constraints:{...choice.constraints,eligible:[[0],[0],[]],capacities:[255],wildcards:[2]}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 const counter = () => host.querySelector(".opt-group-need .stat")?.textContent;
 expect(counter()).toBe("0/3"); expect(host.textContent).not.toContain("255");
 click(0);click(1);click(2);expect(counter()).toBe("3/3");
 expect(host.querySelectorAll(".opt-group-need.is-met")).toHaveLength(1);
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps explicit Assembly order separate from matching roles and preview", async lang => {
 await i18n.changeLanguage(lang);
 const decision: Decision = {chooser:0, prompt:{source:"BT26-017",timing:"Main",intent:"Choose",selection_order:[0,1]}, kind:{ChooseMaterials:{
 options:["EX12-006","EX12-063"], zones:["Trash","Trash"], locations:[null,null], min:2, optional:true, requirements:[],
 constraints:{eligible:[[0],[1]],capacities:[1,1],wildcards:[],conflicts:[],limits:[{indices:[0,1],min:2,max:2}]}, preview:{costs:[12,12,8],destination:"BattleArea"}}}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 click(1); click(0);
 expect(tiles()[1].querySelector(".opt-check")?.textContent).toBe("✓ 1");
 expect(tiles()[0].querySelector(".opt-check")?.textContent).toBe("✓ 2");
 expect(host.textContent).toContain(i18n.t("play.decision.materialCost",{n:8}));
 expect(host.textContent).not.toContain(i18n.t("play.decision.automaticOrder"));
 const buttons=[...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
 flushSync(() => buttons[1].click()); expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[1,0]});
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s shows the action labels for two modes on the same Digimon", async lang => {
 await i18n.changeLanguage(lang);
 const first = {en:"Stop before suspending",ja:"レストする前に停止",zh_hant:"休息前停止",zh_hans:"休眠前停止"};
 const second = {en:"Suspend, then stop",ja:"レストさせてから停止",zh_hant:"休息後停止",zh_hans:"休眠后停止"};
 const decision: Decision = {chooser:0,prompt:{source:null,timing:null,intent:"Choose"},kind:{ChooseMode:{labels:[first,second],target_iids:[7,7]}}};
 flushSync(() => root.render(<DecisionModal {...props} iidTop={new Map([[7,"BT10-061"]])} decision={decision}/>));
 const key = lang === "zh-Hant" ? "zh_hant" : lang === "zh-Hans" ? "zh_hans" : lang as "en" | "ja";
 const rows = tiles();
 expect(rows).toHaveLength(2);
 expect(rows[0].textContent).toContain(first[key]);
 expect(rows[1].textContent).toContain(second[key]);
 expect(rows[0].getAttribute("aria-label")).toContain(first[key]);
 expect(rows[1].getAttribute("aria-label")).toContain(second[key]);
 expect(answer).not.toHaveBeenCalled();
 flushSync(() => rows[1].click());
 expect(answer).toHaveBeenCalledExactlyOnceWith({Number:1});
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s explains payment and recipient separately without counting both as material cards", async lang => {
 await i18n.changeLanguage(lang);
 const label = (value: string) => ({Text: {en: value, ja: value, zh_hant: value, zh_hans: value}});
 const decision: Decision = {chooser: 0, prompt: {source: "P-096", timing: "Main", intent: "Choose"}, kind: {ChooseMaterials: {
  options: ["BT12-075", "BT12-076", "BT12-074"], zones: ["Under", "Under", "Battle"], locations: [null, null, null], min: 2,
  requirements: [label("Pay up to 2 material cards"), label("Choose 1 recipient")],
  constraints: {eligible: [[0], [0], [1]], capacities: [2, 1], wildcards: [], conflicts: [],
   limits: [{indices: [0, 1], min: 1, max: 2}, {indices: [2], min: 1, max: 1}]},
 }}};
 flushSync(() => root.render(<DecisionModal {...props} decision={decision}/>));
 expect(host.textContent).not.toContain(i18n.t("play.decision.materialRequired", {n: 2}));
 expect(host.textContent).toContain("Pay up to 2 material cards");
 expect(host.textContent).toContain("Choose 1 recipient");
 click(0); expect(confirm().disabled).toBe(true);
 click(2); expect(confirm().disabled).toBe(false);
 flushSync(() => confirm().click()); expect(answer).toHaveBeenCalledExactlyOnceWith({Indices: [0, 2]});
});

it("offers a manual answer when a snapshot repeats an attempted automatic decision", () => {
 localStorage.setItem("settings", JSON.stringify({autoDeDigivolve:true,autoCardOrder:false}));
 const decision=deDigivolve();
 const mount=(resolving=false) => flushSync(() => root.render(<SettingsProvider><BattleDecision {...props} decision={decision} resolving={resolving}/></SettingsProvider>));
 mount(); expect(answer).toHaveBeenCalledExactlyOnceWith({Number:3});
 mount(true); expect(host.querySelector('[role="dialog"]')).toBeNull();
 mount(); expect(host.querySelector('[role="dialog"]')).not.toBeNull();
 expect(answer).toHaveBeenCalledTimes(1);
});

const label = (text: string) => ({ en: text, ja: text, zh_hant: text, zh_hans: text });

function renderBattleDecision(decision: Decision, automatic?: boolean) {
  flushSync(() => root.render(<SettingsProvider>
    <BattleDecision key={JSON.stringify(decision)} {...props} decision={decision} automatic={automatic} />
  </SettingsProvider>));
}

it.each([0, 3])("automatically chooses the first legal evolution condition at cost %s", cost => {
  const decision: Decision = {
    chooser: 0,
    prompt: { source: "BT25-008", timing: null, intent: "DigivolveCost", minimum_cost_option: 0 },
    kind: { ChooseMode: { labels: [label(`Red Lv.2 → ${cost}`), label(`TS Lv.2 → ${cost ? cost + 1 : 0}`)] } },
  };
  renderBattleDecision(decision);
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 0 });
  expect(host.querySelector('[role="dialog"]')).toBeNull();
  renderBattleDecision(decision, false);
  expect(host.querySelector('[role="dialog"]')).not.toBeNull();
  expect(answer).toHaveBeenCalledTimes(1);
});

it("offers both evolution conditions when the cost setting is off", () => {
  localStorage.setItem("settings", JSON.stringify({ autoMinimumCost: false }));
  renderBattleDecision({
    chooser: 0,
    prompt: { source: "BT25-008", timing: null, intent: "DigivolveCost", minimum_cost_option: 0 },
    kind: { ChooseMode: { labels: [label("Red Lv.2 → 0"), label("TS Lv.2 → 0")] } },
  });
  const buttons = [...host.querySelectorAll<HTMLButtonElement>("button")];
  flushSync(() => buttons.find(button => button.textContent === "TS Lv.2 → 0")!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
});

function pendingChoices(ineffectiveOptions: number[]): Decision {
  return {
    chooser: 0,
    kind: { ChoosePendingEffect: { options: [{ card: "BT26-078" }, { card: "BT25-008" }] } },
    prompt: {
      source: null, timing: null, intent: "Choose",
      pending_skip: { active: false, can_skip: true, ineffective_options: ineffectiveOptions },
      warnings: [
        { option: 0, kind: { NoEffect: "PaidForNothing" } },
        { option: 1, kind: { NoEffect: "ResolvesToNothing" } },
      ],
    },
  };
}

it("hides only engine-approved rows and retains the original answer indices", () => {
  renderBattleDecision(pendingChoices([0]));
  const shown = host.querySelectorAll<HTMLButtonElement>(".pending-opt");
  expect(shown).toHaveLength(1);
  expect(shown[0].textContent).toContain("BT25-008");
  expect(host.textContent).not.toContain(i18n.t("play.decision.pendingDefaultOrder"));
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => shown[0].click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
  renderBattleDecision(pendingChoices([]));
  expect(host.querySelectorAll(".pending-opt")).toHaveLength(2);
});

it("continues in default order when every row can be hidden", () => {
  renderBattleDecision(pendingChoices([0, 1]));
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 2 });
  expect(host.querySelector('[role="dialog"]')).toBeNull();
});

it("allows the ineffective row to be chosen when automatic skipping is off", () => {
  localStorage.setItem("settings", JSON.stringify({ autoSkipIneffective: false }));
  renderBattleDecision(pendingChoices([0]));
  const shown = host.querySelectorAll<HTMLButtonElement>(".pending-opt");
  expect(shown).toHaveLength(2);
  flushSync(() => shown[0].click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 0 });
});

it("declines a fixed optional payment with no benefit", () => {
  renderBattleDecision({
    chooser: 0, kind: { Optional: { selection: "Confirm" } },
    prompt: {
      source: "BT26-078", timing: "OnPlay", intent: "MayActivate",
      warnings: [{ kind: { NoEffect: "PaidForNothing" } }],
    },
  });
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Optional: null });
  expect(host.querySelector('[role="dialog"]')).toBeNull();
});

it("keeps evolution routes the engine has not recommended for automatic use", () => {
  renderBattleDecision({
    chooser: 0,
    prompt: { source: "BT18-011", timing: null, intent: "DigivolveCost" },
    kind: { ChooseMode: { labels: [label("Tamer → 2"), label("Treated as Digimon → 3")] } },
  });
  expect(host.querySelector('[role="dialog"]')).not.toBeNull();
  expect(answer).not.toHaveBeenCalled();
});

it.each([true, false])("declines a single-card cost only when all choices are ineffective (%s)", allIneffective => {
  renderBattleDecision({
    chooser: 0, kind: { Optional: { selection: { ChooseCards: { options: ["BT25-008", "BT26-078"], min: 1, max: 1 } } } },
    prompt: {
      source: "ST16-12", timing: "WhenAttacking", intent: "MayActivate",
      warnings: (allIneffective ? [0, 1] : [0]).map(option => ({ option, kind: { NoEffect: "PaidForNothing" } })),
    },
  });
  if (allIneffective) {
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Optional: null });
  } else {
    expect(host.querySelector('[role="dialog"]')).not.toBeNull();
    expect(answer).not.toHaveBeenCalled();
  }
});
