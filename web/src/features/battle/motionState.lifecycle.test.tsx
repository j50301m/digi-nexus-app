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
let speed = 1;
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
    <MatchView controller={controller()} state={state} standalone cutInSpeed={speed} />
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
    if (this.matches(".hand-slot")) {
      const position = [...this.parentElement!.children].indexOf(this);
      return new DOMRect(200 + position * 100, 650, 80, 112);
    }
    if (this.matches(".player-hand")) return new DOMRect(150, 650, 600, 112);
    if (this.matches(".opp-hand-row")) return new DOMRect(150, 30, 600, 112);
    return new DOMRect(100, 20, 1000, 800);
  });
  vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockReturnValue(80);
  vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(800);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(1000);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(800);
  reduced = false; nonce = 1; speed = 1;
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


it("control: ordinary own hand gain masks its airborne card", () => {
  push([{ Moved: { player: 0, from: "Trash", to: "Hand", cards: ["M-6"] } }], s => {
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6"] };
  });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(host.querySelectorAll(".hand-slot.is-drawing")).toHaveLength(1);
});
it("security-to-hand gain masks its airborne card", () => {
  push([{ SecurityCardMoved: { player: 0, card: "M-6", to: "Hand" } }], s => {
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6"] };
    s.view.players[0].security_count -= 1;
  });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(host.querySelectorAll(".hand-slot.is-drawing")).toHaveLength(1);
});
it("adding a source never hides its surviving host", () => {
  state.view.players[0].battle = [instance(7)]; render();
  push([{ DigivolutionAdded: { host: { iid: 7, card: "M-4" }, card: { card: "M-5" } } }], s => {
    s.view.players[0].battle[0].stack = { Visible: { stack: [
      { card: "M-5", face_down: false }, { card: "M-4", face_down: false }
    ] } };
  });
  expect(land()).not.toBeNull();
  expect(tile(7)).not.toBeNull();
  expect(tile(7)!.classList.contains("is-presentation-hidden")).toBe(false);
});
it("control: a departing card is hidden while its ghost owns it", () => {
  state.view.players[0].battle = [instance(7)]; render();
  push([{ LeftField: { card: { iid: 7, card: "M-4" }, to: "DeckBottom" } }], s => {
    s.view.players[0].battle = [];
  });
  expect(document.querySelector(".move-ghost--leave")).not.toBeNull();
  expect(tile(7)!.classList.contains("is-presentation-hidden")).toBe(true);
});

it("separate draws at one board boundary land in their own slots", () => {
  push([{ Drew: { player: 0, n: 1 } }, { Drew: { player: 0, n: 1 } }], s => {
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6", "M-7"] };
  });
  const ghosts = [...document.querySelectorAll<HTMLElement>(".move-ghost--draw")];
  expect(ghosts).toHaveLength(2);
  expect(ghosts.map(g => g.style.getPropertyValue("--dx"))).toEqual(["400px", "500px"]);
});
it("control: one draw of two cards lands in separate slots", () => {
  push([{ Drew: { player: 0, n: 2 } }], s => {
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6", "M-7"] };
  });
  const ghosts = [...document.querySelectorAll<HTMLElement>(".move-ghost--draw")];
  expect(ghosts.map(g => g.style.getPropertyValue("--dx"))).toEqual(["400px", "500px"]);
});
it("a draw uses its verified intermediate hand before a later discard", () => {
  const final = structuredClone(state);
  final.view.players[0].hand = { Owned: ["M-4", "M-5"] };
  const intermediate = structuredClone(final.view);
  intermediate.players[0].hand = { Owned: ["M-4", "M-5", "M-6"] };
  const patch = { set: intermediate };
  state = { ...final, board_base_seq: 1, board_seq: 3, events: [
    { Drew: { player: 0, n: 1 } },
    { Moved: { player: 0, from: "Hand", to: "Trash", cards: ["M-6"] } },
  ], board_deltas: [{ seq: 2, base_seq: 3, events_len: 1, kind: "Settled", patch,
    board_hash: boardHash(applyDelta(final.view, patch)) }] };
  nonce++; render();
  const ghost = document.querySelector<HTMLElement>(".move-ghost--draw");
  expect(ghost).not.toBeNull();
  expect(ghost!.querySelector(".mg-face")?.textContent).toContain("Digimon 6");
});

it.each(["Moved", "SecurityCardMoved"])("%s to the opposing hand waits for its ghost", kind => {
  state.view.players[1].hand = { Hidden: { count: 2 } }; render();
  const event: ClientEvent = kind === "Moved"
    ? { Moved: { player: 1, from: "Trash", to: "Hand", cards: ["M-6"] } }
    : { SecurityCardMoved: { player: 1, card: "M-6", to: "Hand" } };
  push([event], s => { s.view.players[1].hand = { Hidden: { count: 3 } }; });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(host.querySelectorAll(".opp-hand-card")).toHaveLength(2);
});
it("control: an opposing draw waits for its ghost", () => {
  state.view.players[1].hand = { Hidden: { count: 2 } }; render();
  push([{ Drew: { player: 1, n: 1 } }], s => { s.view.players[1].hand = { Hidden: { count: 3 } }; });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(host.querySelectorAll(".opp-hand-card")).toHaveLength(2);
});
it.each([0.5, 1, 2])("draw motion respects the requested playback speed %s", factor => {
  speed = factor;
  push([{ Drew: { player: 0, n: 1 } }], s => {
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6"] };
  });
  const ghost = document.querySelector<HTMLElement>(".move-ghost--draw");
  expect(ghost).not.toBeNull();
  expect(Number.parseFloat(ghost!.style.getPropertyValue("--dur"))).toBe(420 / factor);
});
it.each([12, 13])("mass deletion retains a flight for every card in a group of %s", count => {
  const ids = Array.from({ length: count }, (_, i) => i + 7);
  state.view.players[0].battle = ids.map(iid => instance(iid)); render();
  push(ids.map(iid => ({ Deleted: { card: { iid, card: "M-4" }, cause: "Effect" } })), s => {
    s.view.players[0].battle = [];
  });
  const bursts = [...document.querySelectorAll<HTMLElement>(".move-ghost--burst")];
  for (const burst of bursts) finish(burst);
  expect(document.querySelectorAll(".move-ghost--leave")).toHaveLength(count);
  expect(ids.every(iid => tile(iid)!.classList.contains("is-presentation-hidden"))).toBe(true);
});

it("peeling uses one verified instance for its face, DP target and source count", async () => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-5", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  push([{ StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-6", "M-5"], de_digivolve: true } }], s => {
    s.view.players[0].battle = [{ ...instance(7), effective_dp: 13000 }];
  });
  expect(document.querySelectorAll(".move-ghost--leave")).toHaveLength(2);
  expect(tile(7)?.textContent).toContain("Digimon 4");
  expect(tile(7)?.querySelector(".bc-badge-evo")).toBeNull();
  await act(async () => { await vi.advanceTimersByTimeAsync(350); });
  expect(document.querySelectorAll(".move-ghost--leave")).toHaveLength(2);
  expect(tile(7)?.querySelector(".bc-dp-num")?.textContent).toBe("13,000");
});

it("a draw and discard at one boundary never borrow a surviving old card's identity", () => {
  push([{ Drew: { player: 0, n: 1 } },
    { Moved: { player: 0, from: "Hand", to: "Trash", cards: ["M-6"] } }], () => {});
  const draw = document.querySelector<HTMLElement>(".move-ghost--draw");
  expect(draw).not.toBeNull();
  expect(draw!.querySelector(".mg-face")?.textContent ?? "").not.toContain("Digimon 5");
  expect(host.querySelector('[data-hand-index="1"]')?.classList.contains("is-drawing")).toBe(false);
});
it.each([0, 1])("two peels on one host stay on the same verified face when flight %s completes first", index => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-5", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  push([
    { StackTrashed: { card: { iid: 7, card: "M-5" }, cards: ["M-6"], de_digivolve: true } },
    { StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-5"], de_digivolve: true } },
  ], s => { s.view.players[0].battle = [{ ...instance(7), effective_dp: 13000 }]; });
  const ghosts = [...document.querySelectorAll<HTMLElement>(".move-ghost--leave")];
  expect(ghosts).toHaveLength(2);
  expect(tile(7)?.textContent).toContain("Digimon 4");
  finish(ghosts[index]);
  expect(document.querySelectorAll(".move-ghost--leave")).toHaveLength(1);
  expect(tile(7)?.textContent).toContain("Digimon 4");
  expect(tile(7)?.textContent).not.toContain("Digimon 6");
});
it("a peel followed by deletion does not duplicate the airborne former top", () => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  push([
    { StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-6"], de_digivolve: true } },
    { Deleted: { card: { iid: 7, card: "M-4" }, cause: "Effect" } },
  ], s => { s.view.players[0].battle = []; });
  const flight = [...document.querySelectorAll<HTMLElement>(".move-ghost--leave")]
    .find(ghost => ghost.textContent?.includes("Digimon 6"));
  expect(flight).not.toBeNull();
  const source = tile(7);
  expect(source == null || source.classList.contains("is-presentation-hidden") || !source.textContent?.includes("Digimon 6")).toBe(true);
});
it("inspection follows the same verified peeled instance as its tile", () => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  push([{ StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-6"], de_digivolve: true } }], s => {
    s.view.players[0].battle = [{ ...instance(7), effective_dp: 13000 }];
  });
  expect(tile(7)?.textContent).toContain("Digimon 4");
  act(() => tile(7)!.dispatchEvent(new MouseEvent("click", { bubbles: true })));
  expect(host.querySelector(".inspector h3")?.textContent).toBe("Digimon 4");
});


it("a completed peel keeps its verified face while a slower same-stage draw finishes", () => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  push([
    { StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-6"], de_digivolve: true } },
    { Drew: { player: 0, n: 2 } },
  ], s => {
    s.view.players[0].battle = [{ ...instance(7), effective_dp: 13000 }];
    s.view.players[0].hand = { Owned: ["M-4", "M-5", "M-8", "M-9"] };
  });
  expect(tile(7)?.textContent).toContain("Digimon 4");
  const draws = [...document.querySelectorAll<HTMLElement>(".move-ghost--draw")];
  const peel = document.querySelector<HTMLElement>(".move-ghost--leave");
  expect(draws).toHaveLength(2);
  finish(draws[0]);
  finish(peel);
  expect(document.querySelectorAll(".move-ghost--draw")).toHaveLength(1);
  expect(tile(7)?.textContent).toContain("Digimon 4");
});

it("keeps a completed departure hidden until slower moves in its stage finish", () => {
  state.view.players[0].battle = [instance(7)]; render();
  push([{ Deleted: { card: { iid: 7, card: "M-4" }, cause: "Effect" } }, { Drew: { player: 0, n: 2 } }], next => {
    next.view.players[0].battle = [];
    next.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6", "M-7"] };
  });
  finish(document.querySelector<HTMLElement>(".move-ghost--burst"));
  finish(document.querySelector<HTMLElement>(".move-ghost--draw"));
  finish(document.querySelector<HTMLElement>(".move-ghost--leave"));
  expect(document.querySelectorAll(".move-ghost--draw")).toHaveLength(1);
  expect(tile(7)?.classList.contains("is-presentation-hidden")).toBe(true);
  finish(document.querySelector<HTMLElement>(".move-ghost--draw"));
  expect(tile(7)).toBeNull();
});
it("retains a landed arrival until the stage releases its real board tile", () => {
  push([{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }, { Drew: { player: 0, n: 2 } }], next => {
    next.view.players[0].battle = [instance(7)];
    next.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6", "M-7"] };
  });
  finish(land());
  expect(land()).not.toBeNull();
  for (const draw of [...document.querySelectorAll<HTMLElement>(".move-ghost--draw")]) finish(draw);
  expect(land()).toBeNull();
  expect(tile(7)).not.toBeNull();
  expect(tile(7)?.classList.contains("is-presentation-hidden")).toBe(false);
});

it.each([false, true])("completed peeling stays coherent while same-stage spotlight remains=%s", spotlight => {
  state.view.players[0].battle = [{ ...instance(7), effective_dp: 16000,
    stack: { Visible: { stack: ["M-4", "M-6"].map(card => ({ card, face_down: false })) } } }];
  render();
  const events: ClientEvent[] = [{ StackTrashed: { card: { iid: 7, card: "M-4" }, cards: ["M-6"], de_digivolve: true } }];
  if (spotlight) events.push({ KeywordActivated: { attack_id: 1, card: { iid: 7, card: "M-4" }, keyword: "Engage" } });
  push(events, next => { next.view.players[0].battle = [{ ...instance(7), effective_dp: 13000 }]; });
  expect(tile(7)?.textContent).toContain("Digimon 4");
  finish(document.querySelector<HTMLElement>(".move-ghost--leave"));
  if (spotlight) expect(host.querySelector(".spot")).not.toBeNull();
  expect(tile(7)?.textContent).toContain("Digimon 4");
});

it.each([false, true])("completed landing remains represented while same-stage spotlight remains=%s", spotlight => {
  const events: ClientEvent[] = [{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }];
  if (spotlight) events.push({ EffectActivated: { source: { iid: 7, card: "M-4" }, owner: 0, timing: "OnPlay" } });
  push(events, next => {
    next.view.players[0].battle = [instance(7)];
    next.view.players[0].hand = { Owned: ["M-5"] };
  });
  finish(land());
  if (spotlight) expect(host.querySelector(".spot")).not.toBeNull();
  expect(tile(7) != null || land() != null).toBe(true);
});

it.each([false, true])("completed deletion stays hidden while same-stage OnDeletion remains=%s", spotlight => {
  state.view.players[0].battle = [instance(7)]; render();
  const events: ClientEvent[] = [{ Deleted: { card: { iid: 7, card: "M-4" }, cause: "Effect" } }];
  if (spotlight) events.push({ EffectActivated: { source: { iid: 7, card: "M-4" }, owner: 0, timing: "OnDeletion" } });
  push(events, next => { next.view.players[0].battle = []; });
  finish(document.querySelector<HTMLElement>(".move-ghost--burst"));
  finish(document.querySelector<HTMLElement>(".move-ghost--leave"));
  if (spotlight) expect(host.querySelector(".spot")).not.toBeNull();
  expect(tile(7) == null || tile(7)!.classList.contains("is-presentation-hidden")).toBe(true);
});


it("control: a verified boundary between play and its draw keeps hand progress monotonic", async () => {
  const final = structuredClone(state);
  final.view.players[0].battle = [instance(7)];
  final.view.players[0].hand = { Owned: ["M-5", "M-6"] };
  const middle = structuredClone(final.view);
  middle.players[0].hand = { Owned: ["M-5"] };
  const patch = { set: middle };
  state = { ...final, board_base_seq: 1, board_seq: 3, events: [
    { Played: { player: 0, card: { iid: 7, card: "M-4" } } },
    { EffectActivated: { source: { iid: 7, card: "M-4" }, owner: 0, timing: "OnPlay" } },
    { Drew: { player: 0, n: 1 } },
  ], board_deltas: [{ seq: 2, base_seq: 3, events_len: 1, kind: "Settled", patch,
    board_hash: boardHash(applyDelta(final.view, patch)) }] };
  nonce++; render();
  finish(land());
  expect(host.querySelector(".spot")).not.toBeNull();
  const titles = () => [...host.querySelectorAll(".player-hand .hand-slot")].map(n => n.getAttribute("title"));
  expect(titles()).not.toContain("Digimon 4");
  act(() => host.querySelector<HTMLElement>(".spot")!.click());
  await act(async () => { await vi.advanceTimersByTimeAsync(260); });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(titles()).not.toContain("Digimon 4");
});

it("later moves in one stage do not restore a hand card whose play was already shown", async () => {
  push([
    { Played: { player: 0, card: { iid: 7, card: "M-4" } } },
    { EffectActivated: { source: { iid: 7, card: "M-4" }, owner: 0, timing: "OnPlay" } },
    { Drew: { player: 0, n: 1 } },
  ], s => {
    s.view.players[0].battle = [instance(7)];
    s.view.players[0].hand = { Owned: ["M-5", "M-6"] };
  });
  finish(land());
  expect(host.querySelector(".spot")).not.toBeNull();
  const titles = () => [...host.querySelectorAll(".player-hand .hand-slot")].map(n => n.getAttribute("title"));
  const shownBeforeDraw = titles();
  act(() => host.querySelector<HTMLElement>(".spot")!.click());
  await act(async () => { await vi.advanceTimersByTimeAsync(260); });
  expect(document.querySelector(".move-ghost--draw")).not.toBeNull();
  expect(titles()).toEqual(shownBeforeDraw);
  finish(document.querySelector<HTMLElement>(".move-ghost--draw"));
  expect(titles()).toEqual(["Digimon 5", "Digimon 6"]);
});