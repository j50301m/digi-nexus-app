// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PlayerView } from "../../types";
import type { CardMap } from "./format";
import DecisionModal from "./DecisionModal";

const cards = {
  A: { number: "A", name: "Option", colors: [] },
  H: { number: "H", name: "Rika", colors: [] },
} as unknown as CardMap;
const view = {
  viewer: 0, turn: 0, phase: "Main", players: [
    { hand: { Owned: ["A"] }, battle: [{ iid: 11 }, { iid: 22 }], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s distinguishes stored copies without numbering the hand", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseCards: {
      options: ["A", "A", "A", "A"], min: 1, max: 1,
      zones: ["Hand", "UnderTamer", "UnderTamer", "UnderTamer"],
      locations: [null, { iid: 11, position: 0 }, { iid: 22, position: 0 }, { iid: 22, position: 2 }],
    } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={cards} iidTop={new Map([[11, "H"], [22, "H"]])}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const options = [...host.querySelectorAll<HTMLButtonElement>('button.opt-pick')];
  expect(options).toHaveLength(4);
  expect(options[0].querySelector(".opt-name")?.textContent).toBe("Option");
  expect(options[0].querySelector(".opt-ordinal")).toBeNull();
  expect(options[0].querySelector(".opt-group-tag")).toBeNull();
  const labels = options.map(o => o.getAttribute("aria-label"));
  expect(new Set(labels).size).toBe(4);
  expect(options[1].closest("section")?.getAttribute("aria-label")).toContain("Rika #1");
  expect(options[2].closest("section")?.getAttribute("aria-label")).toContain("Rika #2");
  expect(options[3].closest("section")?.getAttribute("aria-label")).toContain("Rika #2");
  expect(options.slice(1).map(o => o.querySelector(".opt-ordinal")?.textContent)).toEqual(["1", "1", "3"]);
  expect(options.every(o => !o.querySelector(".opt-tag--location"))).toBe(true);
  expect(host.textContent).not.toMatch(/undefined|\{\{/);
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => options[3].click());
  const confirm = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === i18n.t("play.decision.confirm"));
  expect(confirm).toBeDefined();
  flushSync(() => confirm!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [3] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s identifies field copies in every instance picker", async language => {
  await i18n.changeLanguage(language);
  const kinds: Decision["kind"][] = [
    { ChooseDigimon: { options: [11, 22], min: 1, max: 1, allow_none: false } },
    { ChooseDigimonMulti: { options: [11, 22], count: 1, caps: [1, 1] } },
    { ChooseDigimonSumCapped: { options: [11, 22], values: [6000, 6000], dp_cap: 6000, axis: "Dp" } },
  ];
  for (const [index, kind] of kinds.entries()) {
    answer.mockClear();
    flushSync(() => root.render(<DecisionModal key={index} decision={{ chooser: 0, kind, prompt: { source: null, timing: null, intent: "Choose" } }}
      cards={cards} iidTop={new Map([[11, "H"], [22, "H"]])} view={view} onAnswer={answer} disabled={false} resolving={false} />));
    const options = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
    expect(options).toHaveLength(2);
    for (const [position, option] of options.entries()) {
      expect(option.textContent).toContain(i18n.t("play.decision.attackerLoc_you", { zone: i18n.t("play.zone.battle"), pos: position + 1 }));
    }
    expect(new Set(options.map(o => o.getAttribute("aria-label"))).size).toBe(2);
    flushSync(() => options[1].click());
    const confirm = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === i18n.t("play.decision.confirm"));
    expect(confirm).toBeDefined();
    flushSync(() => confirm!.click());
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Iids: [22] });
  }
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s positions field choices within the row drawn on the table", async language => {
  await i18n.changeLanguage(language);
  const rowCards = { ...cards, T: { name: "Tamer", card_type: "tamer", colors: [] }, O: { name: "Option", card_type: "option", colors: [] } } as CardMap;
  const rowView = { ...view, players: [{ ...view.players[0], battle: [{ iid: 9 }, { iid: 11 }, { iid: 10 }, { iid: 22 }] }, view.players[1]] } as PlayerView;
  flushSync(() => root.render(<DecisionModal decision={{ chooser: 0, kind: { ChooseDigimon: { options: [11, 22, 9, 10], min: 1, max: 1, allow_none: false } }, prompt: { source: null, timing: null, intent: "Choose" } }}
    cards={rowCards} iidTop={new Map([[9, "T"], [10, "O"], [11, "H"], [22, "H"]])} view={rowView} onAnswer={answer} disabled={false} resolving={false} />));
  const options = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
  for (const [index, [zone, pos]] of ([ ["battle", 1], ["battle", 2], ["tamer", 1], ["option", 1] ] as const).entries()) {
    expect(options[index].textContent).toContain(i18n.t("play.decision.attackerLoc_you", { zone: i18n.t(`play.zone.${zone}`), pos }));
  }
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps source metadata neutral and short only under the displayed host", async language => {
 await i18n.changeLanguage(language);
 const decision: Decision = {chooser:0, prompt:{source:"H",source_iid:11,timing:null,intent:"Choose"},
   kind:{ChooseMaterials:{options:["A","A"],zones:["Battle","Battle"],locations:[{iid:11,position:0},{iid:22,position:0}],
   requirements:[],min:1,constraints:{eligible:[[0],[0]],capacities:[1],wildcards:[],conflicts:[],limits:[]}}}};
 flushSync(() => root.render(<DecisionModal decision={decision} cards={cards} iidTop={new Map([[11,"H"],[22,"H"]])}
   view={view} onAnswer={answer} disabled={false} resolving={false}/>));
 const options = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
 expect(options[0].querySelector(".opt-tag--location")).toBeNull();
 expect(options.map(o => o.querySelector(".opt-ordinal")?.textContent)).toEqual(["1","1"]);
 expect(options[1].closest("section")?.getAttribute("aria-label")).toContain("Rika #2");
 expect(options.map(o => o.querySelectorAll(".opt-group-tag").length)).toEqual([0,0]);
 flushSync(() => options[0].click());
 expect(options[1].closest(".opt-frame")?.querySelector(".hint-lines")?.textContent).toContain(i18n.t("play.hints.short.materialNoCapacity"));
 expect(options[1].closest(".opt-frame")?.querySelector(".hint-popover")?.textContent).toContain(i18n.t("play.decision.materialNoCapacity"));
 expect(options[1].disabled).toBe(true);
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s numbers filtered digivolution cards from the full pile's bottom without changing answer indices", async language => {
 await i18n.changeLanguage(language);
 const decision: Decision = {chooser:0,prompt:{source:"H",source_iid:11,timing:null,intent:"Choose"},
   kind:{ChooseMaterials:{options:["BOTTOM","TOP"],zones:["Battle","Battle"],locations:[{iid:11,position:0},{iid:11,position:2}],
   requirements:[],min:1,constraints:{eligible:[[0],[0]],capacities:[1],wildcards:[],conflicts:[],limits:[]}}}};
 const pileView = {...view,players:[{...view.players[0],battle:[{iid:11,stack:{Visible:{stack:[
   {card:"BOTTOM",face_down:false},{face_down:true},{card:"TOP",face_down:false},{card:"H",face_down:false},
 ]}}}]},view.players[1]]} as unknown as PlayerView;
 flushSync(() => root.render(<DecisionModal decision={decision} cards={{...cards,H:{...cards.H,card_type:"digimon"}}} iidTop={new Map([[11,"H"]])}
   view={pileView} onAnswer={answer} disabled={false} resolving={false}/>));
 const options = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
 expect(options.map(o => o.querySelector(".opt-ordinal")?.textContent)).toEqual(["1","3"]);
 expect(options.map(o => o.querySelector(".opt-name")?.textContent)).toEqual(["BOTTOM","TOP"]);
 expect(host.querySelectorAll(".opt-tag--location")).toHaveLength(0);
 expect(host.querySelectorAll(".opt-ordinal--label")).toHaveLength(0);
 expect(host.textContent).toContain(i18n.t("play.decision.sourcePositionHint"));
 expect(options[0].getAttribute("aria-label")).toContain(i18n.t("play.inspect.source",{n:1}));
 flushSync(() => options[0].click());
 expect(options[0].querySelector(".opt-ordinal")?.textContent).toBe("1");
 const confirm = host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
 flushSync(() => confirm.click());
 expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[0]});
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps Link slots separate from digivolution positions", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = { chooser: 0, prompt: {source: "H", source_iid: 11, timing: null, intent: "Choose"},
    kind: { ChooseMaterials: { options: ["A", "A"], zones: ["Link", "Under"], locations: [{iid:11,position:0},{iid:11,position:0}], requirements: [], min:1,
      constraints:{eligible:[[0],[0]],capacities:[1],wildcards:[],conflicts:[],limits:[]}}}};
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{...cards,H:{...cards.H,card_type:"digimon"}}} iidTop={new Map([[11,"H"]])} view={view} onAnswer={answer} disabled={false} resolving={false}/>));
  const options=[...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
  expect(options[0].getAttribute("aria-label")).toContain(i18n.t("play.inspect.linkCard",{n:1}));
  expect(options[1].getAttribute("aria-label")).toContain(i18n.t("play.inspect.source",{n:1}));
  expect(options[0].closest("section")).not.toBe(options[1].closest("section"));
  flushSync(() => options[0].click());
  flushSync(() => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[0]});
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s labels simple Link choices by their original link slots", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = { chooser: 0, prompt: {source: "H", source_iid: 22, timing: null, intent: "Choose"},
    kind: { ChooseCards: { options: ["A", "A", "A"], min: 1, max: 1,
      zones: ["Link", "Link", "Under"], locations: [{iid:22,position:0},{iid:22,position:2},{iid:22,position:0}] } } };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{...cards,H:{...cards.H,card_type:"digimon"}}}
    iidTop={new Map([[11,"H"],[22,"H"]])} view={view} onAnswer={answer} disabled={false} resolving={false}/>));
  const options = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
  expect(options).toHaveLength(3);
  // Zone grouping may reorder tiles; the answer still uses the engine's index.
  const find = (label: string) => options.find(option => option.getAttribute("aria-label")?.includes(label));
  const first = find(i18n.t("play.inspect.linkCard", {n:1}));
  const third = find(i18n.t("play.inspect.linkCard", {n:3}));
  const under = find(i18n.t("play.inspect.source", {n:1}));
  expect(first).toBeDefined();
  expect(third).toBeDefined();
  expect(under).toBeDefined();
  expect(first!.getAttribute("aria-label")).not.toContain(i18n.t("play.inspect.source", {n:1}));
  expect([first, third, under].map(option => option!.querySelector(".opt-ordinal")?.textContent)).toEqual([
    i18n.t("play.inspect.linkCard", {n:1}), i18n.t("play.inspect.linkCard", {n:3}), "1",
  ]);
  expect(first!.closest("section")?.getAttribute("aria-label")).toContain("Rika #2");
  expect(first!.closest("section")).not.toBe(under!.closest("section"));
  flushSync(() => third!.click());
  flushSync(() => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({Indices:[1]});
});
