// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, InstanceView, PickZoneLimit, PlayerSideView, PlayerView } from "../../types";
import DecisionModal from "./DecisionModal";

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
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });
function render(zoneLimits?: PickZoneLimit[]) {
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseGrouped: {
      options: ["A-under", "A-trash", "B-under", "B-trash"],
      groups: [
        { label: { Key: "a" }, eligible: [0, 1], min: 0, max: 1 },
        { label: { Key: "b" }, eligible: [2, 3], min: 0, max: 1 },
      ],
      zones: ["UnderTamer", "Trash", "UnderTamer", "Trash"],
      zone_limits: zoneLimits, min_total: 1,
    } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
}
const tiles = () => [...host.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")];
const click = (i: number) => flushSync(() => tiles()[i].click());
const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s enforces source limits across groups and releases deselected capacity", async language => {
  await i18n.changeLanguage(language);
  render([{ zone: "UnderTamer", max: 1 }, { zone: "Trash", max: 1 }]);
  expect(confirm().disabled).toBe(true);
  click(0);
  expect(tiles()[2].disabled).toBe(true);
  expect(tiles()[2].getAttribute("aria-label")).toContain(i18n.t("play.hints.short.zoneLimitReached"));
  expect(tiles()[3].disabled).toBe(false);
  click(2);
  expect(tiles()[2].getAttribute("aria-pressed")).toBe("false");
  click(3);
  expect(confirm().disabled).toBe(false);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 3] });
  click(0);
  expect(tiles()[2].disabled).toBe(false);
  click(2);
  expect(tiles()[0].disabled).toBe(true);
});

it("preserves max-one replacement when the resulting source counts fit", () => {
  render([{ zone: "UnderTamer", max: 1 }, { zone: "Trash", max: 1 }]);
  click(0);
  click(1);
  expect(tiles()[0].getAttribute("aria-pressed")).toBe("false");
  expect(tiles()[1].getAttribute("aria-pressed")).toBe("true");
  expect(tiles()[2].disabled).toBe(false);
  expect(tiles()[3].disabled).toBe(true);
  click(2);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 2] });
});

it("retains legacy grouped picks without source limits", () => {
  render();
  click(0);
  expect(tiles()[2].disabled).toBe(false);
  click(2);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0, 2] });
});

it("allows an explicit zero cap without restricting another source", () => {
  render([{ zone: "UnderTamer", max: 0 }]);
  expect(tiles().map(tile => tile.disabled)).toEqual([true, false, true, false]);
  click(1);
  click(3);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 3] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s distinguishes the resolving card from its same-named trash copy", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseCards: {
      options: ["BT25-101", "BT25-101"], zones: ["Resolving", "Trash"], min: 1, max: 1,
    } },
    prompt: { source: "BT25-101", timing: "Security", intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={false} resolving={false} />));
  expect([...host.querySelectorAll(".pick-section__title")].map(el => el.textContent)).toEqual([
    i18n.t("play.zone.resolving"), i18n.t("play.zone.trash"),
  ]);
  expect(tiles()).toHaveLength(2);
  click(1);
  expect(tiles()[0].getAttribute("aria-pressed")).toBe("false");
  expect(tiles()[1].getAttribute("aria-pressed")).toBe("true");
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s identifies each same-number material's field host and real pile position", async language => {
  await i18n.changeLanguage(language);
  const instance = (iid: number, stack: string[]): InstanceView => ({
    iid, suspended: false, played_this_turn: false, effective_dp: null, modifiers: [],
    stack: { Visible: { stack: stack.map(card => ({ card, face_down: false })) } },
    links: { Visible: [] },
  });
  const board: PlayerView = { ...view, players: [{ ...side(), battle: [
    instance(10, ["MATERIAL"]), instance(20, ["MATERIAL"]),
    instance(30, ["FILLER", "MATERIAL", "TAMER"]), instance(40, ["MATERIAL", "TAMER"]),
  ] }, side()] };
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseGrouped: {
      options: ["MATERIAL", "MATERIAL", "MATERIAL", "MATERIAL"],
      zones: ["Battle", "Battle", "UnderTamer", "UnderTamer"],
      locations: [{ iid: 10, position: null }, { iid: 20, position: null }, { iid: 30, position: 1 }, { iid: 40, position: 0 }],
      groups: [{ label: { Key: "material" }, eligible: [0, 1, 2, 3], min: 0, max: 1 }],
      min_total: 0,
    } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map([[10, "MATERIAL"], [20, "MATERIAL"], [30, "TAMER"], [40, "TAMER"]])}
    view={board} onAnswer={answer} disabled={false} resolving={false} />));
  const names = tiles().map(tile => tile.getAttribute("aria-label"));
  expect(new Set(names).size).toBe(4);
  for (let i = 0; i < 4; i++) {
    const location = i < 2
      ? i18n.t("play.decision.attackerLoc_you", { zone: i18n.t("play.zone.battle"), pos: i + 1 })
      : i18n.t("play.hints.source_you", { zone: i18n.t("play.zone.battle"), name: "TAMER", pos: i + 1 });
    expect(names[i]).toContain(location);
    expect(i < 2 ? tiles()[i].textContent : tiles()[i].closest("section")?.querySelector("header")?.textContent).toContain(location);
  }
  expect(names[2]).toContain(i18n.t("play.inspect.source", { n: 2 }));
  expect(names[3]).toContain(i18n.t("play.inspect.source", { n: 1 }));
  for (let i = 0; i < 4; i++) {
    flushSync(() => tiles()[i].dispatchEvent(new MouseEvent("contextmenu", { bubbles: true })));
    const inspector = host.querySelector<HTMLElement>(".inspector")!;
    expect(inspector.textContent).toContain(`#${(i + 1) * 10}`);
    expect(inspector.textContent?.includes("FILLER")).toBe(i === 2);
    flushSync(() => inspector.querySelector<HTMLButtonElement>("button")!.click());
  }
  click(3);
  flushSync(() => confirm().click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [3] });
});
