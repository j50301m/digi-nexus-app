// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PlayerView, PromptText } from "../../types";
import DecisionModal from "./DecisionModal";

const hoverLeave = vi.hoisted(() => vi.fn());
vi.mock("./HoverDetail", () => ({
  useBattleHover: () => ({ onEnter: () => {}, onLeave: hoverLeave }),
}));

const view = {
  viewer: 0, turn: 0, phase: "Main",
  players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  hoverLeave.mockClear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); vi.useRealTimers(); });
function namedButton(text: string) {
  const button = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent?.trim() === text);
  expect(button, text).toBeDefined();
  return button!;
}
function viewAndReturn() {
  flushSync(() => namedButton(i18n.t("play.decision.viewArea")).click());
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => namedButton(`← ${i18n.t("play.decision.backToDecision")}`).click());
  expect(answer).not.toHaveBeenCalled();
}
function renderChoice(kind: Decision["kind"], prompt: Partial<Decision["prompt"]> = {}, chooser = 0) {
  const decision: Decision = { chooser, kind, prompt: { source: null, timing: null, intent: "Choose", ...prompt } };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map([[11, "A"], [22, "B"]])}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
}
function render(unavailable?: boolean | null, disabled = false) {
  const decision: Decision = {
    chooser: 0, kind: "YesNo",
    prompt: { source: null, timing: null, intent: "MayActivate", unavailable_bool_answer: unavailable },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={disabled} resolving={false} />));
  const buttons = [...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
  expect(buttons).toHaveLength(2);
  expect(host.querySelector('[role="alert"]')).toBeNull();
  return buttons;
}

it.each([
  ["en", true], ["ja", false], ["zh-Hant", false], ["zh-Hans", false],
] as const)("%s explains only the server-proven unpayable answer", async (language, unavailable) => {
  await i18n.changeLanguage(language);
  const buttons = render(unavailable);
  const blocked = buttons[unavailable ? 1 : 0];
  const allowed = buttons[unavailable ? 0 : 1];
  expect(blocked.disabled).toBe(true);
  expect(allowed.disabled).toBe(false);
  const reason = document.getElementById(blocked.getAttribute("aria-describedby")!);
  expect(reason?.textContent).toBe(i18n.t("play.decision.unpayableAnswer", { answer: blocked.textContent }));
  expect(reason?.textContent).not.toContain("{{");
  expect(allowed.hasAttribute("aria-describedby")).toBe(false);
  flushSync(() => blocked.click());
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => allowed.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Bool: !unavailable });
});

it.each([undefined, null])("keeps both answers available without a server restriction (%s)", (unavailable) => {
  const buttons = render(unavailable);
  expect(buttons.every(b => !b.disabled && !b.hasAttribute("aria-describedby"))).toBe(true);
  flushSync(() => buttons.forEach(b => b.click()));
  expect(answer.mock.calls).toEqual([[{ Bool: false }], [{ Bool: true }]]);
});

it("preserves the modal's overall disabled state", () => {
  const buttons = render(false, true);
  flushSync(() => buttons.forEach(b => b.click()));
  expect(buttons.every(b => b.disabled)).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});

it.each([
  ["en", "en"], ["ja", "ja"], ["zh-Hant", "zh_hant"], ["zh-Hans", "zh_hans"],
] as const)("%s preserves requirement labels and legacy cost captions", async (language, field) => {
  await i18n.changeLanguage(language);
  const requirement: PromptText = {
    en: "Requirement: Red Lv.4 → 3", ja: "進化条件: 赤 Lv.4 → 3",
    zh_hant: "進化條件: 紅 Lv.4 → 3", zh_hans: "进化条件: 红 Lv.4 → 3",
  };
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseMode: { labels: [{ en: "2", ja: "2", zh_hant: "2", zh_hans: "2" }, requirement] } },
    prompt: { source: null, timing: null, intent: "DigivolveCost" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const buttons = [...host.querySelectorAll<HTMLButtonElement>("button")];
  const numeric = buttons.find(button => button.textContent === i18n.t("play.mode.cost", { n: "2" }));
  const descriptive = buttons.find(button => button.textContent === requirement[field]);
  expect(numeric).toBeDefined();
  expect(descriptive).toBeDefined();
  flushSync(() => descriptive!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
});


it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s explains rejected target selections and allows retry", async (language) => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0, kind: { ChooseDigimon: { options: [2, 3], min: 1, max: 1 } },
    prompt: { source: null, timing: null, intent: "MayActivate", answer_rejection: "CannotCompletePayment" },
  };
  const draw = () => flushSync(() => root.render(<DecisionModal decision={decision} cards={{}}
    iidTop={new Map()} view={view} onAnswer={answer} disabled={false} resolving={false} />));
  draw();
  expect(host.querySelector('[role="alert"]')?.textContent).toBe(`⚠ ${i18n.t("play.hints.short.paymentRejected")}`);
  const targets = host.querySelectorAll<HTMLButtonElement>('button[aria-pressed]');
  expect(targets).toHaveLength(2);
  expect([...targets].every(b => !b.disabled)).toBe(true);
  flushSync(() => targets[1].click());
  const confirm = host.querySelector<HTMLButtonElement>(".dlg-actions button")!;
  expect(confirm.disabled).toBe(false);
  flushSync(() => confirm.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Iids: [3] });
  delete decision.prompt.answer_rejection;
  draw();
  expect(host.querySelector('[role="alert"]')).toBeNull();
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps an untrashable source inspectable but unselectable", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseCards: { options: ["BT9-109", "A", "B"], min: 2, max: 2, piles: [1, 1, 1], positions: [0, 1, 2] } },
    prompt: { source: null, timing: null, intent: "Choose", untrashable_options: [0] },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const tiles = [...host.querySelectorAll<HTMLButtonElement>('.opt[aria-pressed]')];
  expect(tiles[0].getAttribute("aria-disabled")).toBe("true");
  expect(tiles[0].closest(".opt-frame")?.textContent).toContain(i18n.t("play.hints.short.cannotTrash"));
  flushSync(() => tiles[0].click());
  expect(tiles[0].getAttribute("aria-pressed")).toBe("false");
  flushSync(() => tiles[0].dispatchEvent(new MouseEvent("contextmenu", { bubbles: true })));
  expect(host.querySelector('.inspector')).not.toBeNull();
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s lets the player decline a single activation payment", async (language) => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseCards: { options: ["BT26-010"], min: 1, max: 1, allow_none: true } },
    prompt: { source: "BT26-010", timing: null, intent: "MayActivate" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  expect(answer).not.toHaveBeenCalled();
  const buttons = [...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
  const decline = buttons.find(button => button.textContent === i18n.t("play.mode.decline"));
  expect(decline).toBeDefined();
  expect(buttons.find(button => button.textContent === i18n.t("play.decision.confirm"))?.disabled).toBe(true);
  flushSync(() => decline!.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s submits the selected card and acceptance together without preselection", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { Optional: { selection: { ChooseCards: { options: ["BT10-084"], min: 1, max: 1 } } } },
    prompt: { source: "BT10-084", timing: null, intent: "MayActivate" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const buttons = [...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
  expect(buttons.map(button => button.textContent)).toEqual([i18n.t("play.decision.decline"), i18n.t("play.decision.confirm")]);
  expect(buttons[1].disabled).toBe(true);
  expect(answer).not.toHaveBeenCalled();
  const option = host.querySelector<HTMLButtonElement>(".opt");
  expect(option).not.toBeNull();
  flushSync(() => option!.click());
  expect(buttons[1].disabled).toBe(false);
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => buttons[1].click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Optional: { Indices: [0] } });
});

it("keeps declining distinct from accepting a zero-card selection", () => {
  const decision: Decision = {
    chooser: 0,
    kind: { Optional: { selection: { ChooseCards: { options: ["BT10-084"], min: 0, max: 1 } } } },
    prompt: { source: "BT10-084", timing: null, intent: "OptionalStep" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const buttons = [...host.querySelectorAll<HTMLButtonElement>(".dlg-actions button")];
  flushSync(() => buttons.find(button => button.textContent === i18n.t("play.decision.decline"))!.click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: null });
  flushSync(() => buttons.find(button => button.textContent === i18n.t("play.decision.chooseNone"))!.click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: { Indices: [] } });
});

const placementKinds = {
  cards: { ChooseCards: { options: ["A", "B", "HOST"], min: 3, max: 3 } },
  materials: { ChooseMaterials: {
    options: ["A", "B", "HOST"], zones: ["Hand", "Hand", "Battle"], locations: [null, null, null], min: 3, requirements: [],
    constraints: { eligible: [[0], [0], [1]], capacities: [2, 1], wildcards: [], conflicts: [], limits: [] },
  } },
  grouped: { ChooseGrouped: {
    options: ["A", "B", "HOST"], groups: [
      { label: { Key: "cards" }, eligible: [0, 1], min: 2, max: 2 },
      { label: { Key: "target" }, eligible: [2], min: 1, max: 1 },
    ],
  } },
  roles: { ChooseRevealedRoles: { options: ["A", "B", "HOST"], roles: [
    { label: { en: "Cards", ja: "カード", zh_hant: "卡片", zh_hans: "卡牌" }, groups: [
      { label: { Key: "cards" }, eligible: [0, 1], min: 2, max: 2 },
    ] },
    { label: { en: "Target", ja: "置き先", zh_hant: "放置目標", zh_hans: "放置目标" }, groups: [
      { label: { Key: "target" }, eligible: [2], min: 1, max: 1 },
    ] },
  ] } },
} satisfies Record<string, Decision["kind"]>;

it.each(["en", "ja", "zh-Hant", "zh-Hans"].flatMap(language =>
  Object.entries({ ...placementKinds, revealedCards: placementKinds.cards }).map(([kind, selection]) => ({ language, kind, selection })),
))("$language $kind preserves reverse placement order after viewing the board", async ({ language, kind, selection }) => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0, kind: selection,
    prompt: { source: null, timing: null, intent: "Choose", selection_order: [0, 1], revealed: [
      { card: "A", ordinal: 7, option_index: 0 }, { card: "B", ordinal: 8, option_index: 1 },
    ] },
  };
  if (kind !== "roles" && kind !== "revealedCards") delete decision.prompt.revealed;
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const tiles = () => [...host.querySelectorAll<HTMLButtonElement>('.opt[aria-pressed]')].filter(b => b.getAttribute('aria-disabled') !== 'true');
  const confirm = () => [...host.querySelectorAll<HTMLButtonElement>('.dlg-actions button')].find(b => b.textContent === i18n.t('play.decision.confirm'))!;
  expect(host.textContent).toContain(i18n.t('play.decision.selectionPlacementOrder'));
  expect(tiles()).toHaveLength(3);
  expect(tiles().every(b => b.getAttribute('aria-pressed') === 'false')).toBe(true);
  expect(confirm().disabled).toBe(true);
  flushSync(() => tiles()[2].click());
  flushSync(() => tiles()[1].click());
  expect(tiles()[2].querySelector('.opt-check--ordered')).toBeNull();
  expect(tiles()[1].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 1');
  flushSync(() => tiles()[0].click());
  expect(tiles()[0].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 2');
  expect(confirm().disabled).toBe(false);
  if (kind === 'roles' || kind === 'revealedCards') {
    expect(tiles()[0].querySelector('.opt-ordinal')?.textContent).toBe('7');
    expect(tiles()[1].querySelector('.opt-ordinal')?.textContent).toBe('8');
  }
  viewAndReturn();
  expect(confirm().disabled).toBe(false);
  expect(tiles()[0].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 2');
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith(kind === 'roles' ? { RoleIndices: [[1, 0], [2]] } : { Indices: [2, 1, 0] });
  flushSync(() => tiles()[1].click());
  expect(tiles()[0].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 1');
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s requires exactly nine levels and preserves reverse return order", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { Optional: { selection: { ChooseCardsSumCapped: {
      options: ["SIX", "FIVE", "THREE"], values: [6, 5, 3], cap: 9, min_total: 9, axis: "Level",
    } } } },
    prompt: { source: null, timing: null, intent: "OptionalStep", selection_order: [0, 1, 2] },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  const tiles = () => [...host.querySelectorAll<HTMLButtonElement>('.opt[aria-pressed]')];
  const buttons = () => [...host.querySelectorAll<HTMLButtonElement>('.dlg-actions button')];
  expect(buttons().map(b => b.textContent)).toEqual([i18n.t('play.decision.decline'), i18n.t('play.decision.confirm')]);
  expect(host.textContent).toContain(i18n.t('play.decision.sumRequired', { range: '9' }));
  expect(buttons()[1].disabled).toBe(true);
  flushSync(() => tiles()[2].click());
  flushSync(() => tiles()[1].click());
  expect(host.textContent).toContain(i18n.t('play.decision.sumCapLevel', { sum: '8', cap: '9' }));
  expect(buttons()[1].disabled).toBe(true);
  flushSync(() => tiles()[1].click());
  flushSync(() => tiles()[0].click());
  expect(tiles()[2].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 1');
  expect(tiles()[0].querySelector('.opt-check--ordered')?.textContent).toBe('✓ 2');
  expect(host.textContent).toContain(i18n.t('play.decision.sumCapLevel', { sum: '9', cap: '9' }));
  expect(buttons()[1].disabled).toBe(false);
  viewAndReturn();
  expect(buttons()[1].disabled).toBe(false);
  expect(host.textContent).toContain(i18n.t('play.decision.sumCapLevel', { sum: '9', cap: '9' }));
  flushSync(() => buttons()[1].click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Optional: { Indices: [2, 0] } });
  flushSync(() => buttons()[0].click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: null });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s retains repeated targets and their order while viewing", async language => {
  await i18n.changeLanguage(language);
  renderChoice({ ChooseDigimonMulti: { options: [11, 22], count: 3, caps: [2, 2] } });
  const tiles = () => [...host.querySelectorAll<HTMLButtonElement>(".opt[aria-pressed]")];
  const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
  flushSync(() => tiles()[1].click());
  flushSync(() => tiles()[0].click());
  flushSync(() => tiles()[0].click());
  expect(confirm().disabled).toBe(false);
  viewAndReturn();
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Iids: [22, 11, 11] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s retains manual card ordering while viewing", async language => {
  await i18n.changeLanguage(language);
  renderChoice({ OrderCards: {
    ...placementKinds.materials.ChooseMaterials,
    constraints: { eligible: [[0], [0], [0]], capacities: [3], wildcards: [], conflicts: [], limits: [] },
    selected: [0, 1, 2],
  } });
  const tiles = () => [...host.querySelectorAll<HTMLButtonElement>(".opt[aria-pressed]")];
  const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
  for (const index of [2, 1, 0]) flushSync(() => tiles()[index].click());
  expect(confirm().disabled).toBe(false);
  viewAndReturn();
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [2, 1, 0] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s retains a private inspection pick without answering", async language => {
  await i18n.changeLanguage(language);
  renderChoice({ ChooseCards: { options: ["A", "B"], min: 0, max: 1 } }, {
    inspection: { zone: "Security", cards: [{ card: "A", option_index: 0 }, { card: "B", option_index: 1 }] },
  });
  const tiles = () => [...host.querySelectorAll<HTMLButtonElement>(".opt[aria-pressed]")];
  flushSync(() => tiles()[1].click());
  viewAndReturn();
  const confirm = namedButton(i18n.t("play.decision.inspectionConfirm"));
  expect(confirm.disabled).toBe(false);
  flushSync(() => confirm.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1] });
});

it("focuses visible controls, releases the trap and clears hover while viewing", async () => {
  await i18n.changeLanguage("en");
  renderChoice({ ChooseCards: { options: ["A", "B"], min: 1, max: 1 } });
  const trigger = namedButton(i18n.t("play.decision.viewArea"));
  trigger.focus();
  flushSync(() => trigger.click());
  const back = namedButton("← " + i18n.t("play.decision.backToDecision"));
  expect(document.activeElement).toBe(back);
  expect(hoverLeave).toHaveBeenCalledOnce();
  const hidden = host.querySelector(".dm")?.closest("[hidden]");
  expect(hidden).not.toBeNull();
  expect(hidden?.hasAttribute("inert")).toBe(true);
  const outside = document.createElement("button");
  host.append(outside);
  outside.focus();
  const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
  document.dispatchEvent(tab);
  expect(tab.defaultPrevented).toBe(false);
  flushSync(() => back.click());
  expect(document.activeElement).toBe(trigger);
  const shiftTab = new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true, cancelable: true });
  document.dispatchEvent(shiftTab);
  expect(shiftTab.defaultPrevented).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});

it("removes private inspection content when the chooser changes while viewing", async () => {
  await i18n.changeLanguage("en");
  const kind: Decision["kind"] = { ChooseCards: { options: ["PRIVATE-A"], min: 0, max: 1 } };
  const prompt: Partial<Decision["prompt"]> = {
    inspection: { zone: "Security", cards: [{ card: "PRIVATE-A", option_index: 0 }] },
  };
  renderChoice(kind, prompt);
  expect(host.textContent).toContain("PRIVATE-A");
  flushSync(() => namedButton(i18n.t("play.decision.viewArea")).click());
  renderChoice(kind, prompt, 1);
  expect(host.textContent).toBe("");
  expect(answer).not.toHaveBeenCalled();
});

it.each(["viewing", "released", "active"] as const)("keeps delayed inspection within the active decision (%s)", async mode => {
  await i18n.changeLanguage("en");
  vi.useFakeTimers();
  renderChoice({ ChooseCards: { options: ["A", "B"], min: 1, max: 1 } });
  const tile = host.querySelector<HTMLButtonElement>(".opt[aria-pressed]")!;
  flushSync(() => tile.dispatchEvent(new MouseEvent("pointerdown", { button: 0, bubbles: true })));
  if (mode === "released") {
    flushSync(() => tile.dispatchEvent(new MouseEvent("pointerup", { button: 0, bubbles: true })));
  }
  if (mode !== "active") flushSync(() => namedButton(i18n.t("play.decision.viewArea")).click());
  flushSync(() => vi.advanceTimersByTime(450));
  expect(host.querySelector(".inspector") != null).toBe(mode === "active");
  if (mode !== "active") {
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    document.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(false);
    flushSync(() => namedButton(`← ${i18n.t("play.decision.backToDecision")}`).click());
    expect(host.querySelector(".inspector")).toBeNull();
  }
  expect(answer).not.toHaveBeenCalled();
});

it.each([false, true])("cancels a pending long press across a quick view and return (focused=%s)", async focused => {
  await i18n.changeLanguage("en");
  vi.useFakeTimers();
  renderChoice({ ChooseCards: { options: ["A", "B"], min: 1, max: 1 } });
  const tile = host.querySelector<HTMLButtonElement>(".opt[aria-pressed]")!;
  if (focused) tile.focus();
  flushSync(() => tile.dispatchEvent(new MouseEvent("pointerdown", { button: 0, bubbles: true })));
  flushSync(() => namedButton(i18n.t("play.decision.viewArea")).click());
  flushSync(() => vi.advanceTimersByTime(100));
  flushSync(() => namedButton(`← ${i18n.t("play.decision.backToDecision")}`).click());
  flushSync(() => vi.advanceTimersByTime(350));
  expect(host.querySelector(".inspector")).toBeNull();
  expect(document.activeElement).toBe(namedButton(i18n.t("play.decision.viewArea")));
  expect(answer).not.toHaveBeenCalled();
});
