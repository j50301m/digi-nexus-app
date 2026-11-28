// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PickGroup, PlayerSideView, PlayerView, SelectionKind } from "../../types";
import DecisionModal from "./DecisionModal";

type Choice = Extract<SelectionKind, { ChooseGrouped: unknown }>["ChooseGrouped"];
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
beforeEach(async () => {
  await i18n.changeLanguage("en");
  answer.mockClear();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });

function group(eligible: number[], min: number, max: number): PickGroup {
  return { label: { Key: "cards" }, eligible, min, max };
}
function mount(choice: Choice, optional = false, selectionOrder?: number[]) {
  const decision: Decision = {
    chooser: 0,
    kind: optional ? { Optional: { selection: { ChooseGrouped: choice } } } : { ChooseGrouped: choice },
    prompt: { source: null, timing: null, intent: "Choose", selection_order: selectionOrder },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
}
const sections = () => [...host.querySelectorAll<HTMLElement>(".pick-sections > .pick-section")];
const tiles = (g = 0) => [...sections()[g].querySelectorAll<HTMLButtonElement>("button[aria-pressed]")];
const click = (i: number, g = 0) => flushSync(() => tiles(g)[i].click());
const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
const counts = () => [...host.querySelectorAll(".opt-group-need")].map(el => el.textContent);
const met = () => [...host.querySelectorAll(".opt-group-need")].map(el => el.classList.contains("is-met"));
const selected = (g = 0) => tiles(g).map(el => el.getAttribute("aria-pressed") === "true");
function namedButton(label: string) {
  const button = [...host.querySelectorAll<HTMLButtonElement>("button")]
    .find(el => el.textContent?.trim() === label);
  expect(button, label).toBeDefined();
  return button!;
}

it("counts one shared forced card once and lets the player change its owning group", () => {
  mount({ options: ["A"], groups: [group([0], 1, 1), group([0], 1, 1)] });
  expect(selected(0)).toEqual([true]);
  expect(selected(1)).toEqual([false]);
  expect(counts()).toEqual(["1/1", "0/1"]);
  expect(met()).toEqual([true, false]);
  expect(confirm().disabled).toBe(false);
  expect(tiles(1)[0].disabled).toBe(true);
  expect(tiles(1)[0].getAttribute("aria-label")).toContain(i18n.t("play.hints.short.takenOtherRole"));
  click(0, 1);
  expect(selected(0)).toEqual([true]);
  click(0);
  expect(confirm().disabled).toBe(true);
  click(0, 1);
  expect(selected(1)).toEqual([true]);
  expect(met()).toEqual([false, true]);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
});

it("requires the maximum matching without moving the player's assignment", () => {
  mount({ options: ["A", "B"], groups: [group([0, 1], 1, 1), group([0], 1, 1)] });
  expect(selected(0)).toEqual([false, false]);
  expect(selected(1)).toEqual([true]);
  expect(confirm().disabled).toBe(true);
  expect(tiles(0)[0].disabled).toBe(true);
  click(1);
  expect(counts()).toEqual(["1/1", "1/1"]);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 1] });
});

it("appends a replacement and allows more than the total minimum", () => {
  mount({ options: ["A", "B", "C"], min_total: 1,
    groups: [group([0, 1], 0, 1), group([2], 0, 1)] });
  click(0);
  click(0, 1);
  click(1);
  expect(selected()).toEqual([false, true]);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [2, 1] });
});

it("leaves an extra tile enabled in a full multi-card group but treats its click as a no-op", () => {
  mount({ options: ["A", "B", "C"], groups: [group([0, 1, 2], 1, 2)], min_total: 2 });
  click(0);
  click(1);
  expect(tiles()[2].disabled).toBe(false);
  expect(tiles()[2].classList.contains("is-barred")).toBe(false);
  click(2);
  expect(selected()).toEqual([true, true, false]);
  expect(counts()).toEqual(["2/2"]);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 1] });
});

it("caps the total requirement at the eligible pool and keeps context cards unselectable", () => {
  mount({ options: ["A", "CONTEXT"], groups: [group([0], 0, 5)], min_total: 9 });
  expect(confirm().disabled).toBe(true);
  expect(tiles(1)[0].disabled).toBe(true);
  click(0);
  expect(counts()).toEqual(["1/1"]);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
});

it("greys an unreachable combination without marking it as a barred card", () => {
  mount({ options: ["A", "B", "C"], groups: [group([0, 1, 2], 0, 3)], combos: [[0, 2], [1]] });
  click(0);
  expect(tiles()[1].disabled).toBe(true);
  expect(tiles()[1].classList.contains("is-barred")).toBe(false);
  expect(tiles()[2].disabled).toBe(false);
  expect(confirm().disabled).toBe(true);
  click(2);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 2] });
});

it("evaluates combination reachability after a single-choice replacement", () => {
  mount({ options: ["A", "B"], groups: [group([0, 1], 0, 1)], combos: [[0], [1]] });
  click(0);
  expect(tiles()[1].disabled).toBe(false);
  click(1);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps color restrictions and their reason ahead of source limits", async language => {
  await i18n.changeLanguage(language);
  mount({ options: ["RED", "RED2", "MULTI", "UNKNOWN"], min_total: 1,
    groups: [group([0, 1, 2, 3], 0, 2)],
    color_sets: [["red"], ["red"], ["red", "blue"], []],
    zones: ["Trash", "Trash", "Hand", "Hand"], zone_limits: [{ zone: "Trash", max: 1 }],
  });
  click(0);
  expect(tiles()[1].disabled).toBe(true);
  expect(tiles()[1].classList.contains("is-barred")).toBe(true);
  expect(tiles()[1].getAttribute("aria-label")).toContain(i18n.t("play.hints.short.sameColor"));
  expect(tiles()[1].getAttribute("aria-label")).not.toContain(i18n.t("play.hints.short.zoneLimitReached"));
  expect(tiles()[2].disabled).toBe(false);
  expect(tiles()[3].disabled).toBe(false);
  click(2);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 2] });
});

it("does not relax same-mono-color restrictions for a single-choice replacement", () => {
  mount({ options: ["RED", "RED2", "MULTI"], min_total: 1,
    groups: [group([0, 1, 2], 0, 1)], color_sets: [["red"], ["red"], ["red", "blue"]] });
  click(0);
  expect(tiles()[1].disabled).toBe(true);
  expect(tiles()[2].disabled).toBe(false);
  click(2);
  expect(tiles()[0].disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [2] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s distinguishes declining a grouped step from accepting zero cards", async language => {
  await i18n.changeLanguage(language);
  mount({ options: ["A"], groups: [group([0], 0, 1)] }, true);
  expect(confirm().disabled).toBe(true);
  flushSync(() => namedButton(i18n.t("play.decision.decline")).click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: null });
  flushSync(() => namedButton(i18n.t("play.decision.chooseNone")).click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: { Indices: [] } });
  click(0);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenLastCalledWith({ Optional: { Indices: [0] } });
});

it.each(["optional", "ordering"] as const)("keeps forced choices manual when %s is available", mode => {
  mount({ options: ["A"], groups: [group([0], 1, 1)] }, mode === "optional",
    mode === "ordering" ? [0] : undefined);
  expect(selected()).toEqual([false]);
  expect(confirm().disabled).toBe(true);
  click(0);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith(mode === "optional" ?
    { Optional: { Indices: [0] } } : { Indices: [0] });
});
