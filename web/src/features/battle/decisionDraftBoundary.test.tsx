// @vitest-environment jsdom
import type { ReactNode } from "react";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { MatchState } from "../../types";
import type { MatchController } from "./controller";
import { buildMockState, FALLBACK_CARDS } from "../../test/fixtures/battle";

vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./BattleTable", () => ({ default: () => null, handCountOf: () => 0 }));
vi.mock("./GameLog", () => ({ default: () => null }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./ConcedeButton", () => ({ default: () => null }));
vi.mock("./EndBattleButton", () => ({ default: () => null }));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("./HoverDetail", () => ({
  BattleHoverProvider: ({ children }: { children: ReactNode }) => children,
  useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }),
}));

import MatchView from "./MatchView";

let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(async () => {
  await i18n.changeLanguage("en");
  answer.mockClear();
  vi.stubGlobal("matchMedia", (query: string): MediaQueryList => ({
    matches: true, media: query, onchange: null,
    addListener: () => {}, removeListener: () => {},
    addEventListener: () => {}, removeEventListener: () => {}, dispatchEvent: () => true,
  }));
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => {
  flushSync(() => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
});

function state(): MatchState {
  const result = buildMockState([], FALLBACK_CARDS, "board");
  result.match_id = "first";
  result.board_seq = 1;
  result.board_base_seq = 1;
  result.board_deltas = [];
  result.legal_actions = [];
  result.decision = {
    chooser: 0, kind: { ChooseCards: { options: ["M-1", "M-2"], min: 1, max: 2 } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  return result;
}
function mount(state: MatchState, nonce = 1) {
  const controller: MatchController = {
    state, nonce, log: { entries: [], cards: state.cards }, pending: false,
    inputError: null, onAct: () => {}, onAnswer: answer,
  };
  flushSync(() => root.render(<MatchView controller={controller} state={state} standalone />));
}
const picks = () => [...host.querySelectorAll<HTMLButtonElement>(".opt[aria-pressed]")];
function selectFirst() {
  expect(picks().length).toBeGreaterThan(0);
  flushSync(() => picks()[0].click());
  expect(picks()[0].getAttribute("aria-pressed")).toBe("true");
}

it("keeps the draft when the same question rerenders without a delivery", () => {
  const first = state();
  mount(first);
  selectFirst();
  mount(first);
  expect(picks()[0].getAttribute("aria-pressed")).toBe("true");
  expect(answer).not.toHaveBeenCalled();
});

it.each(["candidates", "limits", "delivery", "match"] as const)("clears the draft when %s changes", change => {
  const first = state();
  mount(first);
  selectFirst();
  const next = structuredClone(first);
  if (change === "match") next.match_id = "second";
  if (typeof next.decision?.kind === "object" && "ChooseCards" in next.decision.kind) {
    if (change === "candidates") next.decision.kind.ChooseCards.options = ["M-2"];
    if (change === "limits") next.decision.kind.ChooseCards.max = 1;
  }
  if (change === "match") {
    mount(next, 1);
    expect(picks()).toHaveLength(0);
  }
  mount(next, 2);
  expect(picks().length).toBeGreaterThan(0);
  expect(picks().every(pick => pick.getAttribute("aria-pressed") === "false")).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});

it("unmounts a private chooser draft when the viewer changes", () => {
  const first = state();
  first.cards["M-1"].name = "Private inspected card";
  if (first.decision) first.decision.prompt.inspection = {
    zone: "Security", cards: [{ card: "M-1", option_index: 0 }, { card: "M-2", option_index: 1 }],
  };
  mount(first);
  selectFirst();
  const next = structuredClone(first);
  next.view.viewer = 1;
  mount(next);
  expect(picks()).toHaveLength(0);
  expect(host.textContent).not.toContain("Private inspected card");
  mount(first, 2);
  expect(picks().length).toBeGreaterThan(0);
  expect(picks().every(pick => pick.getAttribute("aria-pressed") === "false")).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});

function groupedState(): MatchState {
  const result = state();
  result.decision = {
    chooser: 0,
    kind: { ChooseGrouped: {
      options: ["M-1", "M-2"], min_total: 1,
      groups: [{ label: { Key: "cards" }, eligible: [0, 1], min: 0, max: 2 }],
    } },
    prompt: { source: null, timing: null, intent: "Choose", selection_order: [0, 1] },
  };
  return result;
}
function motionPreference(reduced: boolean) {
  vi.stubGlobal("matchMedia", (query: string): MediaQueryList => ({
    matches: reduced && query.includes("prefers-reduced-motion"), media: query, onchange: null,
    addListener: () => {}, removeListener: () => {},
    addEventListener: () => {}, removeEventListener: () => {}, dispatchEvent: () => true,
  }));
}
function button(label: string) {
  const found = [...host.querySelectorAll<HTMLButtonElement>("button")]
    .find(el => el.textContent?.trim() === label);
  expect(found, label).toBeDefined();
  return found!;
}

it.each([false, true])("preserves a grouped draft and order while viewing the board (reduced=%s)", reduced => {
  motionPreference(reduced);
  const first = groupedState();
  mount(first);
  flushSync(() => picks()[1].click());
  flushSync(() => picks()[0].click());
  mount(first);
  flushSync(() => button(i18n.t("play.decision.viewArea")).click());
  const hidden = host.querySelector<HTMLElement>("[hidden]");
  expect(hidden?.hasAttribute("inert")).toBe(true);
  expect(answer).not.toHaveBeenCalled();
  flushSync(() => button("← " + i18n.t("play.decision.backToDecision")).click());
  expect(picks().every(pick => pick.getAttribute("aria-pressed") === "true")).toBe(true);
  expect(picks()[1].querySelector(".opt-check--ordered")?.textContent).toBe("✓ 1");
  expect(picks()[0].querySelector(".opt-check--ordered")?.textContent).toBe("✓ 2");
  flushSync(() => button(i18n.t("play.decision.confirm")).click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 0] });
});

it.each([false, true].flatMap(reduced =>
  (["delivery", "candidates", "limits"] as const).map(change => ({ reduced, change })),
))("resets a grouped draft on $change (reduced=$reduced)", async ({ reduced, change }) => {
  motionPreference(reduced);
  const first = groupedState();
  mount(first);
  selectFirst();
  const next = structuredClone(first);
  if (next.decision && typeof next.decision.kind === "object" && "ChooseGrouped" in next.decision.kind) {
    const choice = next.decision.kind.ChooseGrouped;
    if (change === "candidates") {
      choice.options = ["M-2"];
      choice.groups[0].eligible = [0];
    }
    if (change === "limits") choice.groups[0].max = 1;
  }
  mount(next, change === "delivery" ? 2 : 1);
  if (change !== "delivery") {
    expect(picks()).toHaveLength(0);
    mount(next, 2);
  }
  await vi.waitFor(() => expect(picks().length).toBeGreaterThan(0));
  expect(picks().every(pick => pick.getAttribute("aria-pressed") === "false")).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});

it.each([false, true])("removes a grouped draft when its chooser changes (reduced=%s)", async reduced => {
  motionPreference(reduced);
  const first = groupedState();
  mount(first);
  selectFirst();
  const next = structuredClone(first);
  if (next.decision) next.decision.chooser = 1;
  mount(next, 2);
  expect(picks()).toHaveLength(0);
  mount(first, 3);
  await vi.waitFor(() => expect(picks().length).toBeGreaterThan(0));
  expect(picks().every(pick => pick.getAttribute("aria-pressed") === "false")).toBe(true);
  expect(answer).not.toHaveBeenCalled();
});
