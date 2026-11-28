// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PlayerSideView, PlayerView, PickGroup } from "../../types";
import DecisionModal from "./DecisionModal";

const side = (): PlayerSideView => ({
  is_viewer: true, trash: [], battle: [], breeding: [], hand: { Owned: [] },
  deck_count: 0, egg_deck_count: 0, security_count: 0, security_faceup: [], hidden_count: 0,
});
const view: PlayerView = {
  viewer: 0, turn: 0, phase: "Main", memory: 0, turn_count: 1, winner: null,
  players: [side(), side()],
};
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });
const tiles = () => [...host.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")];
const click = (index: number) => flushSync(() => tiles()[index].click());
const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
const counts = () => [...host.querySelectorAll(".opt-group-need")].map(node => node.textContent);
function render(combos?: number[][], groups: PickGroup[] = [
  { label: { Key: "a" }, eligible: [0, 1, 2], min: 0, max: 255 },
]) {
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseGrouped: {
      options: ["P-214", "ST2-01", "ST2-01"], groups, combos,
      zones: ["Under", "Under", "Under"], min_total: 0, allow_none: true,
    } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
}

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s counts the payable pair instead of its three context candidates", async language => {
  await i18n.changeLanguage(language);
  render([[1, 2]]);
  expect(counts()).toEqual(["0/2"]);
  expect(tiles()[0].disabled).toBe(true);
  expect(confirm().disabled).toBe(true);
  click(1);
  expect(counts()).toEqual(["1/2"]);
  expect(confirm().disabled).toBe(true);
  click(2);
  expect(counts()).toEqual(["2/2"]);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 2] });
});

it("uses the largest listed set while keeping smaller and empty selections legal", () => {
  render([[], [1], [1, 2]]);
  expect(counts()).toEqual(["0/2"]);
  click(1);
  expect(counts()).toEqual(["1/2"]);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1] });
});

it("counts each group's intersection with the listed combinations", () => {
  render([[0, 1], [1, 2]], [
    { label: { Key: "a" }, eligible: [0, 1], min: 0, max: 255 },
    { label: { Key: "b" }, eligible: [1, 2], min: 0, max: 255 },
  ]);
  expect(counts()).toEqual(["0/2", "0/2"]);
});

it("keeps the candidate cap when no combinations are listed", () => {
  render(undefined, [{ label: { Key: "a" }, eligible: [0, 1, 2], min: 0, max: 2 }]);
  expect(counts()).toEqual(["0/2"]);
  click(0);
  click(1);
  expect(counts()).toEqual(["2/2"]);
  expect(confirm().disabled).toBe(false);
});

it("uses each group's portion rather than the whole two-card combination", () => {
  render([[0, 1], [0, 2]], [
    { label: { Key: "a" }, eligible: [0], min: 0, max: 255 },
    { label: { Key: "b" }, eligible: [1, 2], min: 0, max: 255 },
  ]);
  expect(counts()).toEqual(["0/1", "0/1"]);
});

it("shows an empty-only combination as zero payable cards", () => {
  render([[]]);
  expect(counts()).toEqual(["0/0"]);
  expect(tiles().every(tile => tile.disabled)).toBe(true);
});
