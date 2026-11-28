// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { SettingsProvider } from "../../hooks/useSettings";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import type { ClientEvent, InstanceView, MatchState } from "../../types";
import type { MatchController } from "./controller";
import MatchView from "./MatchView";
import { applyDelta, boardHash } from "./boardDelta";

let root: Root;
let host: HTMLDivElement;
let state: MatchState;
let nonce = 1;
let reduced = false;
const onAct = vi.fn();
const instance = (iid: number, card = "M-4"): InstanceView => ({
  iid, suspended: false, played_this_turn: false, effective_dp: null, modifiers: [],
  stack: { Visible: { stack: [{ card, face_down: false }] } }, links: { Visible: [] },
});
const tile = (iid: number) => host.querySelector<HTMLElement>(`.board-card[title^="#${iid}"]`);
const land = () => document.querySelector<HTMLElement>(".move-ghost--land");
const controller = (): MatchController => ({ state, nonce, log: { entries: [], cards: state.cards },
  pending: false, inputError: null, onAct, onAnswer() {} });
function render() {
  act(() => root.render(<SettingsProvider><MemoryRouter>
    <MatchView controller={controller()} state={state} standalone />
  </MemoryRouter></SettingsProvider>));
}
function push(events: ClientEvent[], update: (s: MatchState) => void) {
  state = structuredClone(state);
  state.board_base_seq = state.board_seq;
  state.board_seq = (state.board_seq ?? 0) + 1;
  state.events = events;
  update(state);
  nonce++;
  render();
}
function finish(el: HTMLElement | null) {
  expect(el).not.toBeNull();
  act(() => el!.dispatchEvent(new Event("animationend", { bubbles: true })));
}
beforeEach(async () => {
  await i18n.changeLanguage("en");
  vi.useFakeTimers(); vi.clearAllMocks();
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  Object.defineProperty(HTMLElement.prototype, "getAnimations", { configurable: true, value: () => [] });
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal("matchMedia", () => ({ get matches() { return reduced; }, addEventListener() {}, removeEventListener() {} }));
  // Only platform geometry is supplied; the screen, cue runner and renderers are real.
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    if (this.matches(".board-card")) {
      const position = [...this.parentElement!.children].indexOf(this);
      const count = this.parentElement!.children.length;
      return new DOMRect(500 - count * 46 + position * 92, this.closest(".half--opp") ? 170 : 410, 80, 112);
    }
    if (this.matches(".player-hand")) return new DOMRect(150, 650, 600, 112);
    if (this.matches(".opp-hand-row")) return new DOMRect(150, 30, 600, 112);
    return new DOMRect(100, 20, 1000, 800);
  });
  vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockReturnValue(80);
  vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(800);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(1000);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(800);
  reduced = false; nonce = 1;
  state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  state.board_seq = 1; state.board_base_seq = 0; state.board_deltas = [];
  state.view.phase = "Main"; state.view.viewer = state.view.turn = state.to_act = 0;
  state.events = []; state.decision = null;
  state.legal_actions = ["Pass", { PlayFromHand: { player: 0, idx: 0 } }];
  state.view.players[0].hand = { Owned: ["M-4", "M-5"] };
  for (const p of state.view.players) { p.battle = []; p.breeding = []; }
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  render();
});
afterEach(() => {
  act(() => root.unmount()); host.remove();
  vi.useRealTimers(); vi.restoreAllMocks(); vi.unstubAllGlobals();
  Reflect.deleteProperty(HTMLElement.prototype, "getAnimations");
});

it("flies to a new instance before releasing the held screen", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(7)];
    s.view.players[0].hand = { Owned: ["M-5"] };
  });
  expect(land()).not.toBeNull();
  expect(tile(7)).toBeNull();
  const ghost = land()!;
  expect(ghost.style.getPropertyValue("--dx")).toBe("454px");
  expect(ghost.style.getPropertyValue("--dy")).toBe("410px");
  expect([...host.querySelectorAll<HTMLButtonElement>(".hud-btn")].some(button => button.disabled)).toBe(true);
  const measure = host.querySelector(".arrival-layout");
  expect(measure?.getAttribute("aria-hidden")).toBe("true");
  expect(measure?.hasAttribute("inert")).toBe(true);
  expect(measure?.textContent).toBe("");
  expect(measure?.querySelector("img,button,[tabindex],[role]")).toBeNull();
  act(() => vi.advanceTimersByTime(379));
  expect(land()).toBe(ghost); expect(tile(7)).toBeNull();
  finish(ghost);
  expect(land()).toBeNull(); expect(tile(7)).not.toBeNull();
  expect(host.querySelector(".arrival-layout")).toBeNull();
});

it("measures the future row after materials leave without moving the held sources", () => {
  state.view.players[0].battle = [instance(3), instance(4)]; render();
  const before = tile(3)!.getBoundingClientRect();
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(4), instance(7)];
  });
  expect(tile(3)!.getBoundingClientRect()).toEqual(before);
  const destination = Number.parseFloat(land()!.style.getPropertyValue("--dx"));
  finish(land());
  expect(tile(3)).toBeNull();
  expect(tile(7)!.getBoundingClientRect().x).toBe(destination);
});

it.each([0, 1])("lands a breeding move once and masks the original for player %s", player => {
  state.view.players[player].breeding = [instance(7)]; render();
  push([{ Moved: { player, from: "Breeding", to: "BattleArea", cards: ["M-4"], from_iid: 7 } }], s => {
    s.view.players[player].breeding = []; s.view.players[player].battle = [instance(7)];
  });
  expect(document.querySelectorAll(".move-ghost--land")).toHaveLength(1);
  expect(tile(7)!.classList.contains("is-presentation-hidden")).toBe(true);
  expect(tile(7)!.closest(".egg-pile")).not.toBeNull();
  finish(land());
  const cutin = document.querySelector<HTMLElement>(".ci");
  if (cutin) finish(cutin);
  expect(tile(7)!.closest(".egg-pile")).toBeNull();
  expect(tile(7)!.classList.contains("is-presentation-hidden")).toBe(false);
});

it.each([0, 1])("uses the security destination without a duplicate play for player %s", player => {
  push([
    { SecurityCardMoved: { player, card: "M-4", to: "BattleArea", to_iid: 7 } },
    { Played: { player, card: { iid: 7, card: "M-4" } } },
  ], s => { s.view.players[player].battle = [instance(7)]; });
  expect(document.querySelectorAll(".move-ghost--land")).toHaveLength(1);
  expect(land()!.style.getPropertyValue("--sy")).toBe("364px");
  expect(land()!.style.getPropertyValue("--dy")).toBe(player === 0 ? "410px" : "170px");
  finish(land()); expect(tile(7)).not.toBeNull();
});

it("keeps simultaneous arrivals in distinct final slots", () => {
  push([7, 8].map(iid => ({ Played: { player: 0, card: { iid, card: "M-4" } } })), s => {
    s.view.players[0].battle = [instance(7), instance(8)];
  });
  const ghosts = [...document.querySelectorAll<HTMLElement>(".move-ghost--land")];
  expect(ghosts.map(el => el.style.getPropertyValue("--dx"))).toEqual(["408px", "500px"]);
  finish(ghosts[0]); expect(tile(7)).toBeNull(); expect(tile(8)).toBeNull();
  finish(ghosts[1]); expect(tile(7)).not.toBeNull(); expect(tile(8)).not.toBeNull();
});

it("never reuses a removed arrival anchor for the same instance", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(7)];
  });
  finish(land());
  push([], s => { s.view.players[0].battle = [instance(2), instance(7)]; });
  const destination = tile(7)!.getBoundingClientRect().x;
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], () => {});
  expect(host.querySelector(".arrival-layout")).toBeNull();
  expect(Number.parseFloat(land()!.style.getPropertyValue("--dx"))).toBe(destination);
});

it("does not project an incoming seat into an outgoing seat's cue", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.viewer = 1;
    s.view.players[0].battle = [instance(7)];
  });
  expect(host.querySelector(".arrival-layout")).toBeNull();
  expect(land()).toBeNull(); expect(tile(7)).toBeNull();
});

it("uses the outgoing server projection through a handover", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(7)];
    s.handover = { view: structuredClone(s.view), board_deltas: [] };
    s.view.viewer = 1;
  });
  expect(land()!.style.getPropertyValue("--dy")).toBe("410px");
  finish(land());
  expect(tile(7)!.closest(".half--you")).not.toBeNull();
});

it("shows the settled card immediately under reduced motion", () => {
  act(() => root.unmount()); reduced = true; root = createRoot(host); render();
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(7)];
  });
  expect(land()).toBeNull(); expect(tile(7)).not.toBeNull();
  expect(host.querySelector(".arrival-layout")).toBeNull();
});


it("measures the cue's intermediate board instead of the final board", () => {
  const final = structuredClone(state);
  final.view.players[0].battle = [instance(8)];
  const intermediate = structuredClone(final.view);
  intermediate.players[0].battle = [instance(7), instance(8)];
  const patch = { set: intermediate };
  state = { ...final, board_base_seq: 1, board_seq: 3, events: [
    { Played: { player: 0, card: { iid: 7, card: "M-4" } } },
    { Deleted: { card: { iid: 7, card: "M-4" }, cause: "Battle" } },
  ], board_deltas: [{ seq: 2, base_seq: 3, events_len: 1, kind: "Settled", patch,
    board_hash: boardHash(applyDelta(final.view, patch)) }] };
  nonce++; render();
  expect(land()).not.toBeNull();
  expect(land()!.style.getPropertyValue("--dx")).toBe("408px");
  expect(tile(7)).toBeNull();
  finish(land());
  expect(tile(7)).not.toBeNull();
  expect(document.querySelector(".move-ghost--burst")).not.toBeNull();
});

it("discards destination measurements when a push breaks the board stream", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }], s => {
    s.view.players[0].battle = [instance(7)];
  });
  expect(land()).not.toBeNull();
  state = { ...structuredClone(state), board_base_seq: 77, board_seq: 78 };
  nonce++; render();
  expect(land()).toBeNull(); expect(tile(7)).toBeNull();
  expect(host.querySelector(".arrival-layout")).toBeNull();
  state = { ...state, board_base_seq: 0, board_deltas: [], events: [] };
  nonce++; render();
  expect(tile(7)).not.toBeNull(); expect(land()).toBeNull();
});

it.each([
  ["MOCK-TAMER", ".band-bottom"], ["MOCK-OPTION", ".option-zone"],
])("measures %s in its own lane", (card, lane) => {
  push([{ Played: { player: 0, card: { iid: 7, card } } }], s => {
    s.view.players[0].battle = [instance(7, card)];
  });
  expect(host.querySelector(`.half--you ${lane} .arrival-layout`)).not.toBeNull();
  expect(land()).not.toBeNull(); expect(tile(7)).toBeNull();
  finish(land()); expect(tile(7)!.closest(lane)).not.toBeNull();
});

it("adopts a same-nonce full snapshot immediately without replaying moves or waiting for a watchdog", () => {
  const pass = () => [...host.querySelectorAll<HTMLButtonElement>(".hud-btn")].find(button => button.textContent?.includes("Pass"))!;
  expect(pass().disabled).toBe(false);
  state = structuredClone(state);
  state.board_base_seq = 0; state.board_deltas = []; state.events = []; state.steps_committed = 0;
  state.view.memory = 3;
  render();
  expect(pass().disabled).toBe(false);
  expect(land()).toBeNull();
  expect(document.querySelector(".move-ghost")).toBeNull();
});

it("preserves a valid numeric draft through a same-question snapshot", () => {
  state.decision = { chooser: 0, kind: { ChooseNumber: { min: 1, max: 3, sense: "Position" } },
    prompt: { source: null, timing: null, intent: "Choose" } };
  render();
  const select = host.querySelector<HTMLInputElement>('input[type="number"]')!;
  expect(select).not.toBeNull();
  act(() => host.querySelectorAll<HTMLButtonElement>(".step-btn")[1].click());
  state = structuredClone(state);
  render();
  expect(host.querySelector('input[type="number"]')).toBe(select);
  expect(select.value).toBe("2");
});
