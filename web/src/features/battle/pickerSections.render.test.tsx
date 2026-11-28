// @vitest-environment jsdom
import { createInstance } from "i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Decision, DecisionPrompt, PendingEffectView, PlayerView } from "../../types";
import type { CardMap } from "./format";

const translate = vi.hoisted(() => vi.fn((key: string, _options?: Record<string, unknown>) => key));

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({ t: translate, i18n: { language: "en" } }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));

import DecisionModal from "./DecisionModal";

const view = {
  viewer: 0, players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;
const options: PendingEffectView[] = [{ card: "A" }, { card: "B" }, { card: "A" }];
const key = (suffix: string) => `play.decision.pending${suffix}`;
const answer = vi.fn();
let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  answer.mockClear();
  translate.mockImplementation((key, opts) => /short.SourceLeaves/.test(key) ? String(opts?.defaultValue) : key);
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });

function mount(skip?: DecisionPrompt["pending_skip"], config: {
  disabled?: boolean; resolving?: boolean; remount?: string; kind?: Decision["kind"];
  intent?: DecisionPrompt["intent"]; counterWindow?: boolean;
  options?: PendingEffectView[]; warnings?: DecisionPrompt["warnings"];
  cards?: CardMap; view?: PlayerView;
} = {}) {
  const decision: Decision = {
    chooser: 0,
    kind: config.kind ?? { ChoosePendingEffect: { options: config.options ?? options } },
    prompt: { source: null, timing: null, intent: config.intent ?? "Choose", counter_window: config.counterWindow, pending_skip: skip, warnings: config.warnings },
  };
  flushSync(() => root.render(<DecisionModal key={config.remount} decision={decision} cards={config.cards ?? {}} iidTop={new Map()} view={config.view ?? view} onAnswer={answer} disabled={config.disabled ?? false} resolving={config.resolving ?? false} />));
}
function findButton(text: string) {
  return [...host.querySelectorAll("button")].find(button => button.textContent === text);
}
function click(text: string) {
  const button = findButton(text);
  expect(button, text).toBeDefined();
  flushSync(() => button!.click());
}
function clickRow(index: number) {
  const row = host.querySelectorAll<HTMLButtonElement>("button.pending-opt")[index];
  expect(row).toBeDefined();
  flushSync(() => row.click());
}

describe("pending ordering and server-owned batch skip", () => {
  it.each(["pending", "reaction"])("distinguishes the exact same-card boxes in the %s picker", picker => {
    const boundCards = {
      A: { number: "A", name: "Same card", effect: "Wrong generic text", effect_texts: {
        draw: { heading: "[On Play] [When Digivolving]", text: "First exact box" },
        delete: { heading: "[On Play] [When Digivolving]", text: "Second exact box" },
      } },
    } as unknown as CardMap;
    const boundOptions = ["draw", "delete"].map(id => ({ card: "A", effect_ref: { card: "A", id }, timing: "OnPlay" as const }));
    mount(undefined, { cards: boundCards, warnings: [{ option: 1, card: "A", kind: { NoEffect: "ResolvesToNothing" } }], kind: picker === "pending"
      ? { ChoosePendingEffect: { options: boundOptions } }
      : { ChooseReaction: { options: boundOptions.map(o => ({ ...o, label: { Effect: "OnPlay" as const } })) } },
    });
    expect([...host.querySelectorAll(".pending-opt__eff")].map(el => el.textContent)).toEqual(["First exact box", "Second exact box"]);
    expect(host.textContent).not.toContain("Wrong generic text");
    expect([...host.querySelectorAll(".pending-opt__top .dlg-tag")].map(el => el.textContent)).toEqual(["[On Play] [When Digivolving]", "[On Play] [When Digivolving]"]);
    expect(host.querySelectorAll("details")).toHaveLength(0);
    expect(host.querySelectorAll(".pending-opt")[1].classList.contains("is-inert")).toBe(true);
    expect(host.querySelectorAll(".pending-opt-row")[1].querySelector(".hint-lines")?.textContent).toContain("play.hints.short.ResolvesToNothing");
    const description = host.querySelectorAll(".pending-opt")[1].getAttribute("aria-describedby");
    expect(description).toBeTruthy();
    expect(document.getElementById(description!)?.textContent).toContain("play.hints.short.ResolvesToNothing");
    expect(host.textContent).not.toContain("Draw a card");
    expect(host.textContent).not.toContain("Delete a Digimon");
    expect(answer).not.toHaveBeenCalled();
    clickRow(1);
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
  });

  it("renders one list in wire order, preserving duplicate option indices", () => {
    mount({ active: false, can_skip: true });
    expect(host.querySelector("#decision-title")?.textContent).toBe(key("Title"));
    expect(host.querySelectorAll(".pending-opts")).toHaveLength(1);
    expect(host.querySelectorAll(".pending-section")).toHaveLength(0);
    expect([...host.querySelectorAll(".pending-opt__name")].map(node => node.textContent)).toEqual(["A", "B", "A"]);
    expect(host.textContent).not.toContain(key("OrderHint"));
    clickRow(2); clickRow(1);
    expect(answer.mock.calls).toEqual([[{ Number: 2 }], [{ Number: 1 }]]);
  });

  it.each([
    [undefined, false, false],
    [null, false, false],
    [{ active: false, can_skip: false }, false, false],
    [{ active: false, can_skip: true }, false, true],
    [{ active: true, can_skip: false }, true, false],
    [{ active: true, can_skip: true }, true, true],
  ] as const)("renders only the supplied authorization state: %j", (skip, active, canSkip) => {
    mount(skip);
    expect(Boolean(findButton(key("SkipBatch")))).toBe(canSkip);
    expect(host.querySelector('[role="status"]')).toBeNull();
    expect(Boolean(host.querySelector("#pending-skip-scope"))).toBe(active || canSkip);
    expect(Boolean(findButton(key("DefaultOrder")))).toBe(true);
    expect(host.querySelectorAll("button.pending-opt")).toHaveLength(3);
    expect(answer).not.toHaveBeenCalled();
  });

  it("sends only the skip sentinel, then retains ordering without re-offering active skip", () => {
    mount({ active: false, can_skip: true });
    click(key("SkipBatch"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 4 });
    mount({ active: true, can_skip: false }, { remount: "server-ack" });
    expect(findButton(key("SkipBatch"))).toBeUndefined();
    expect(host.querySelectorAll("button.pending-opt")).toHaveLength(3);
    expect(answer).toHaveBeenCalledTimes(1);
    clickRow(2);
    click(key("DefaultOrder"));
    expect(answer.mock.calls).toEqual([[{ Number: 4 }], [{ Number: 2 }], [{ Number: 3 }]]);
    expect(host.querySelector('[role="status"]')).toBeNull();
  });

  it("reflects server revocation without submitting anything or retaining local authorization", () => {
    mount({ active: true, can_skip: false });
    mount({ active: false, can_skip: true });
    expect(host.querySelector('[role="status"]')).toBeNull();
    expect(findButton(key("SkipBatch"))).toBeDefined();
    expect(answer).not.toHaveBeenCalled();
    click(key("SkipBatch"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 4 });
  });

  it("uses the current option count for a newly authorized batch", () => {
    mount({ active: true, can_skip: false });
    mount({ active: true, can_skip: true }, { options: [{ card: "C" }, { card: "D" }] });
    click(key("SkipBatch"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 3 });
  });

  it.each([{ disabled: true }, { resolving: true }])("blocks all answers while locked: %j", config => {
    mount({ active: true, can_skip: true }, config);
    clickRow(0); click(key("SkipBatch")); click(key("DefaultOrder"));
    expect(answer).not.toHaveBeenCalled();
  });

  it("does not put pending controls on another decision kind", () => {
    mount({ active: true, can_skip: true }, { kind: "YesNo" });
    expect(host.querySelector("#decision-title")?.textContent).toBe("play.intent.Choose");
    expect(findButton(key("SkipBatch"))).toBeUndefined();
    expect(host.textContent).not.toContain(key("SkipActive"));
  });

  it("keeps card inspection separate from selecting the next effect", () => {
    mount({ active: true, can_skip: false });
    const info = host.querySelector<HTMLButtonElement>(".pending-opt__info")!;
    expect(info.tagName).toBe("BUTTON");
    expect(info.closest(".pending-opt-row")?.querySelector("button.pending-opt")).not.toBeNull();
    expect(info.parentElement?.closest("button")).toBeNull();
    flushSync(() => info.click());
    expect(host.querySelector('[aria-label="play.inspect.title"]')).not.toBeNull();
    expect(answer).not.toHaveBeenCalled();
    click("play.inspect.close");
    clickRow(0);
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 0 });
  });
});


describe("scoped choice consequences", () => {
  describe.each([false, true])("shared processing warning with Optional=%s", optional => {
    it.each([
      ["en", en, "Due to Pomumon’s [All Turns] effect, cards cannot be played by effects."],
      ["ja", ja, "Pomumonの【お互いのターン】効果により、効果で登場できません。"],
      ["zh-Hant", zhHant, "因Pomumon【雙方回合】效果，無法以效果登場。"],
      ["zh-Hans", zhHans, "因Pomumon【双方的回合】效果，无法因效果登场。"],
    ] as const)("renders the supplied blocking source and action in %s", async (lng, locale, text) => {
      const i18n = createInstance();
      await i18n.init({ lng, resources: { [lng]: { translation: locale } } });
      translate.mockImplementation((key, options) => i18n.t(key, options));
      const selection = { ChooseCards: { options: ["A", "B"], min: 1, max: 1 } };
      mount(undefined, { intent: "MayActivate",
        kind: optional ? { Optional: { selection } } : selection,
        cards: { P: { number: "P", name: "Pomumon" } } as unknown as CardMap,
        warnings: [0, 1].map(option => ({ option, kind: { NoEffect: "ResolvesToNothing" }, blocked: {
          action: "EffectPlay", source: { card: "P", turn: "Always" },
        } })),
      });
      expect(host.querySelectorAll(".decision-warning")).toHaveLength(2);
      expect([...host.querySelectorAll(".hint-lines")].map(el => el.textContent)).toEqual([`⚠ ${locale.play.hints.short.EffectPlay}`, `⚠ ${locale.play.hints.short.EffectPlay}`]);
      expect([...host.querySelectorAll(".hint-popover")].map(el => el.textContent)).toEqual([text, text]);
      expect(host.querySelector(".opt-tag--reason")).toBeNull();
      expect(host.textContent).not.toContain(locale.play.noEffect.ResolvesToNothingCounter);
    });
  });

  it("keeps payment permission and uses only the supplied cause", async () => {
    const i18n = createInstance();
    await i18n.init({ lng: "zh-Hant", resources: { "zh-Hant": { translation: zhHant } } });
    translate.mockImplementation((key, options) => i18n.t(key, options));
    mount(undefined, { kind: "YesNo", warnings: [{ kind: { NoEffect: "PaidForNothing" }, blocked: {
      action: "DigivolveCostReduction", source: { card: "可愛獸", turn: "OpponentTurn" },
    } }] });
    expect(host.querySelector(".decision-warning")?.textContent).toBe("⚠ 可支付・進化不減費");
    mount(undefined, { kind: "YesNo", warnings: [{ kind: { NoEffect: "PaidForNothing" }, blocked: { action: "EffectPlay" } }] });
    expect(host.querySelector(".decision-warning")?.textContent).toBe("⚠ 可支付・無法登場");
    expect(host.textContent).not.toContain("可愛獸");
  });

  it("keeps identical warnings on each candidate without blocking selection", () => {
    mount(undefined, { kind: { ChooseCards: { options: ["A", "B"], min: 1, max: 1 } }, warnings: [
      { option: 0, card: "A", kind: { NoEffect: "ResolvesToNothing" } },
      { option: 1, card: "B", kind: { NoEffect: "ResolvesToNothing" } },
    ] });
    const warning = host.querySelector(".decision-warning");
    expect(warning?.textContent).toBe("⚠ play.hints.short.ResolvesToNothing");
    expect(host.querySelectorAll(".decision-warning")).toHaveLength(2);
    expect(warning?.closest(".opt-frame")).not.toBeNull();
    const candidate = host.querySelector<HTMLButtonElement>(".opt")!;
    expect(candidate.closest(".opt-frame")?.contains(warning!)).toBe(true);
    expect(candidate.disabled).toBe(false);
    flushSync(() => candidate.click());
    click("play.decision.confirm");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
  });

  it.each([
    ["en", en, "A will leave the breeding area", "A will leave the battle area", "A will leave the field"],
    ["ja", ja, "Aが育成エリアを離れます", "Aがバトルエリアを離れます", "Aが場を離れます"],
    ["zh-Hant", zhHant, "A將離開育成區", "A將離開戰鬥區", "A將離場"],
    ["zh-Hans", zhHans, "A将离开养成区", "A将离开战斗区", "A将离场"],
  ] as const)("names the actual source area in %s", async (lng, locale, breeding, battle, unknown) => {
    const i18n = createInstance();
    await i18n.init({ lng, resources: { [lng]: { translation: locale } } });
    translate.mockImplementation((key, options) => i18n.t(key, options));
    for (const [source_zone, expected] of [["Breeding", breeding], ["BattleArea", battle], [undefined, unknown]] as const) {
      mount(undefined, { kind: { ChooseCards: { options: ["A"], min: 1, max: 1 } }, warnings: [{ option: 0, kind: "SourceLeaves", card: "A", source_zone }] });
      expect(host.querySelector(".opt-frame .hint-lines .text-fg-muted")?.textContent).toBe(expected);
      expect(host.querySelector(".opt")?.textContent).not.toContain("⚠");
    }
  });

  it.each(["cards", "digimon", "mode"])("keeps neutral departure on only its %s option before selection", picker => {
    const kind: Decision["kind"] = picker === "cards"
      ? { ChooseCards: { options: ["A", "A"], min: 1, max: 1 } }
      : picker === "digimon" ? { ChooseDigimon: { options: [1, 2], min: 1, max: 1 } }
      : { ChooseMode: { labels: ["Self", "Other"].map(en => ({ en, ja: en, zh_hant: en, zh_hans: en })) } };
    mount(undefined, { kind, warnings: [{ option: 0, kind: "SourceLeaves", card: "A", source_zone: "Breeding" }] });
    const candidates = [...host.querySelectorAll<HTMLButtonElement>(picker === "mode" ? ".btn-accent" : ".opt")];
    const firstHint = picker === "mode" ? document.getElementById(candidates[0].getAttribute("aria-describedby") ?? "") : candidates[0].closest(".opt-frame");
    expect(firstHint?.textContent).toContain("play.warn.SourceLeavesFrom");
    expect(candidates[1].textContent).not.toContain("play.warn.SourceLeavesFrom");
    if (picker === "mode") {
      expect(candidates[1].hasAttribute("aria-describedby")).toBe(false);
      expect(candidates[0].contains(firstHint)).toBe(false);
    }
    expect(candidates[0].textContent).not.toContain("⚠");
    expect(candidates[0].classList.contains("is-inert")).toBe(false);
    expect(candidates[0].disabled).toBe(false);
    if (picker !== "mode") expect(candidates[0].getAttribute("aria-label")).toContain("play.warn.SourceLeavesFrom");
    expect(host.textContent?.match(/play.warn.SourceLeavesFrom/g)).toHaveLength(1);
    expect(answer).not.toHaveBeenCalled();
  });

  it("keeps immediate deletion as a warning on only the affected option", () => {
    mount(undefined, { kind: { ChooseCards: { options: ["A", "B"], min: 0, max: 1 } }, warnings: [{ option: 1, card: "B", kind: "EnteredDies" }] });
    const options = host.querySelectorAll<HTMLButtonElement>(".opt");
    expect(options[0].textContent).not.toContain("play.warn.EnteredDies");
    expect(options[1].closest(".opt-frame")?.textContent).toContain("⚠ play.hints.short.EnteredDies");
    expect(options[1].disabled).toBe(false);
    expect(options[1].classList.contains("is-inert")).toBe(false);
  });

  it("uses an unqualified neutral sentence when the source area is unavailable", () => {
    mount(undefined, { kind: "YesNo", warnings: [{ kind: "SourceLeaves", card: "A" }] });
    expect(host.textContent).toContain("play.warn.SourceLeaves");
    expect(host.textContent).not.toContain("play.warn.SourceLeavesFrom");
    expect(host.textContent).not.toContain("⚠");
  });
});

describe("optional fixed-count selection", () => {
  it.each(["cards", "digimon"])("offers skip without preselection and never submits a partial %s answer", picker => {
    const kind: Decision["kind"] = picker === "cards"
      ? { ChooseCards: { options: ["A", "B", "C"], min: 2, max: 2, allow_none: true } }
      : { ChooseDigimon: { options: [1, 2, 3], min: 2, max: 2, allow_none: true } };
    mount(undefined, { kind });
    const tiles = [...host.querySelectorAll<HTMLButtonElement>(".opt")];
    const confirm = findButton("play.decision.confirm")!;
    const skip = findButton("play.decision.decline")!;
    expect(tiles.every(tile => tile.getAttribute("aria-pressed") === "false")).toBe(true);
    expect(confirm.disabled).toBe(true);
    expect(skip.disabled).toBe(false);
    expect(answer).not.toHaveBeenCalled();
    flushSync(() => tiles[0].click());
    expect(confirm.disabled).toBe(true);
    expect(host.querySelector('[role="status"]')?.textContent).toBe("play.decision.pickRemaining");
    flushSync(() => skip.click());
    expect(answer).toHaveBeenLastCalledWith(picker === "cards" ? { Indices: [] } : { Iids: [] });
    answer.mockClear();
    flushSync(() => tiles[1].click());
    expect(confirm.disabled).toBe(false);
    flushSync(() => confirm.click());
    expect(answer).toHaveBeenCalledExactlyOnceWith(picker === "cards" ? { Indices: [0, 1] } : { Iids: [1, 2] });
  });

  it("keeps the only candidate unselected and exposes its decline separately", () => {
    mount(undefined, { kind: { ChooseCards: { options: ["A"], min: 0, max: 1 } } });
    const tile = host.querySelector<HTMLButtonElement>(".opt")!;
    expect(tile.getAttribute("aria-pressed")).toBe("false");
    expect(findButton("play.decision.confirm")?.disabled).toBe(true);
    expect(findButton("play.decision.decline")?.disabled).toBe(false);
    expect(answer).not.toHaveBeenCalled();
  });
});

describe("optional grouped and mode selection", () => {
  const label = (text: string) => ({ en: text, ja: text, zh_hant: text, zh_hans: text });
  it("requires both roles, keeps sole candidates unselected, and skips a partial group", () => {
    mount(undefined, { kind: { ChooseGrouped: {
      options: ["A", "B"], allow_none: true,
      groups: [
        { label: { Text: label("Tamer") }, eligible: [0], min: 1, max: 1 },
        { label: { Text: label("Digimon") }, eligible: [1], min: 1, max: 1 },
      ],
    } } });
    const tiles = [...host.querySelectorAll<HTMLButtonElement>(".opt")];
    const confirm = findButton("play.decision.confirm")!;
    expect(tiles.every(tile => tile.getAttribute("aria-pressed") === "false")).toBe(true);
    expect(confirm.disabled).toBe(true);
    flushSync(() => tiles[0].click());
    expect(confirm.disabled).toBe(true);
    click("play.decision.decline");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
    answer.mockClear();
    flushSync(() => tiles[1].click());
    expect(confirm.disabled).toBe(false);
    flushSync(() => confirm.click());
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 1] });
  });

  it("keeps an optional mode pending until confirm and allows skip after selection", () => {
    mount(undefined, { kind: { ChooseMode: { labels: [label("top"), label("bottom"), label("decline")], decline: 2 } } });
    const confirm = findButton("play.decision.confirm")!;
    expect(confirm.disabled).toBe(true);
    const top = findButton("play.mode.top")!;
    const bottom = findButton("play.mode.bottom")!;
    expect(top.classList.contains("btn-ghost")).toBe(true);
    expect(bottom.classList.contains("btn-ghost")).toBe(true);
    click("play.mode.bottom");
    expect(bottom.classList.contains("btn-accent")).toBe(true);
    expect(bottom.querySelector('[aria-hidden="true"]')?.textContent).toBe("✓");
    expect(top.classList.contains("btn-ghost")).toBe(true);
    expect(answer).not.toHaveBeenCalled();
    expect(confirm.disabled).toBe(false);
    click("play.decision.decline");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 2 });
    answer.mockClear();
    flushSync(() => confirm.click());
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
  });
});

it("marks an inert Counter box without disabling the player's choice", () => {
  const label = (en: string) => ({ en, ja: en, zh_hant: en, zh_hans: en });
  mount(undefined, {
    intent: "MayActivate", counterWindow: true,
    kind: { ChooseMode: { labels: [label("live counter"), label("inert counter")] } },
    warnings: [{ option: 1, kind: { NoEffect: "ResolvesToNothing" } }],
  });
  const warning = host.querySelector(".decision-warning");
  expect(warning?.textContent).toContain("play.hints.short.ResolvesToNothingCounter");
  const inert = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent?.includes("inert counter"))!;
  expect(inert.disabled).toBe(false);
  expect(inert.getAttribute("aria-describedby")).toContain(warning?.id);
  flushSync(() => inert.click());
  expect(answer).toHaveBeenCalledWith({ Number: 1 });
});

it.each(["cards", "mode"])("preserves the explicit counter consequence for the %s menu", picker => {
  const label = (en: string) => ({ en, ja: en, zh_hant: en, zh_hans: en });
  mount(undefined, {
    counterWindow: true,
    // The display contract is independent of intent.
    intent: "Choose",
    kind: picker === "cards"
      ? { ChooseCards: { options: ["A", "B"], min: 0, max: 1 } }
      : { ChooseMode: { labels: [label("first counter"), label("second counter")] } },
    warnings: [0, 1].map(option => ({ option, kind: { NoEffect: "ResolvesToNothing" } })),
  });
  expect(host.textContent).not.toContain("play.noEffect.ProcessingDoesNothing");
  expect(host.textContent?.match(/play.hints.short.ResolvesToNothingCounter/g)).toHaveLength(2);
});

it.each([undefined, false])("does not claim a counter was spent without explicit metadata: %s", counterWindow => {
  mount(undefined, {
    counterWindow, intent: "MayActivate",
    kind: { Optional: { selection: { ChooseCards: { options: ["A", "B"], min: 1, max: 1 } } } },
    warnings: [{ option: 1, kind: { NoEffect: "ResolvesToNothing" } }],
  });
  expect(host.querySelectorAll(".decision-warning")).toHaveLength(1);
  expect(host.querySelector(".decision-warning")?.textContent).toBe("⚠ play.hints.short.ResolvesToNothing");
  expect(host.textContent).not.toContain("play.noEffect.ResolvesToNothingCounter");
});

it("shows each field target's current state without excluding either orientation", () => {
  const target = (iid: number, suspended: boolean) => ({
    iid, suspended, played_this_turn: false, effective_dp: 2000, modifiers: [],
    stack: { Visible: { stack: [{ card: "ST1-03", face_down: false }] } },
    links: { Visible: [] },
  });
  const board: PlayerView = { ...view, players: [
    { ...view.players[0], battle: [target(1, false), target(2, true)] },
    view.players[1],
  ] };
  mount(undefined, { view: board, kind: { ChooseDigimon: { options: [1, 2], min: 1, max: 1, allow_none: false } } });
  const candidates = [...host.querySelectorAll<HTMLButtonElement>('button.opt-pick')];
  expect(candidates).toHaveLength(2);
  expect(host.textContent).toContain("play.fieldEffects.unsuspended");
  expect(host.textContent).toContain("play.fieldEffects.suspended");
  expect(candidates.every(candidate => !candidate.disabled)).toBe(true);
});
