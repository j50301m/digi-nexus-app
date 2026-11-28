// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { SettingsProvider } from "../../hooks/useSettings";
import { MATCH_POST_TIMEOUT_MS } from "../../api/client";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import type { InstanceView, MatchState } from "../../types";
import BattleTable from "./BattleTable";
import { resolveMotion } from "./motionState";
import type { PresentationCue } from "./presentationPlan";

let root: Root;
let host: HTMLDivElement;
let state: MatchState;
let disabled = false;
let resolving = false;
let nonce = 1;
let jobs: PresentationCue[] = [];
let availableHeight = 800;
let reduced = false;
let observers: { target: Element; notify: () => void }[];
const onAct = vi.fn();
const complete = vi.fn();
const rect = (x: number, y: number, w: number, h: number) => new DOMRect(x, y, w, h);
const slots = () => [...host.querySelectorAll<HTMLElement>(".player-hand [data-hand-index]")];
const slot = (index: number) => slots().find(el => Number(el.dataset.handIndex) === index)!;
const ghostCenters = () => [...document.querySelectorAll<HTMLElement>(".move-ghost--land")].map(el => [
  parseFloat(el.style.getPropertyValue("--sx")) + parseFloat(el.style.getPropertyValue("--w")) / 2,
  parseFloat(el.style.getPropertyValue("--sy")) + parseFloat(el.style.getPropertyValue("--h")) / 2,
]);
const instance = (iid: number, card: string): InstanceView => ({
  iid, suspended: false, played_this_turn: false, effective_dp: null, modifiers: [],
  stack: { Visible: { stack: [{ card, face_down: false }] } }, links: { Visible: [] },
});
function showPlay(iid = 7) {
  jobs = [{ id: iid, kind: "move", channel: "board", after: [],
    events: [{ Played: { player: 0, card: { iid, card: "M-4" } } }] }];
  render();
}

function render() {
  act(() => root.render(<SettingsProvider><div className="board-fit">
    <BattleTable state={state} nonce={nonce} disabled={disabled} resolving={resolving}
      onAct={onAct} onAnswer={() => {}} presentationJobs={jobs} onPresentationComplete={complete}
      motion={resolveMotion(state.view, state.view, jobs.flatMap(job => "events" in job ? job.events : []))}
      onPeeling={() => {}}
      nextHand={"Owned" in state.view.players[0].hand ? state.view.players[0].hand.Owned : []} />
  </div></SettingsProvider>));
}

it("shows the physical total while keeping reserved cards out of hand slots", () => {
  state.view.players[0].hand = { Owned: ["M-4"] };
  state.view.players[0].hand_count = 2;
  state.view.players[0].declared_cards = [{ card: "M-5", from: "Hand" }];
  render();
  expect(host.querySelector(".hud-status-row--you .hud-hand")?.textContent).toBe("2 Hand");
  expect(slots()).toHaveLength(1);
});

it("counts a reserved trash card without opening an empty selectable pile", () => {
  state.view.players[0].trash = [];
  state.view.players[0].trash_count = 1;
  state.view.players[0].declared_cards = [{ card: "M-5", from: "Trash" }];
  render();
  expect(host.querySelector('.half--you [title="Trash: 1"] .zone-stack-count')?.textContent).toBe("1");
  expect(host.querySelector('.half--you button[title="Trash: 1"]')).toBeNull();
});

it("holds the physical total with ambiguous hand motion and uses selectable arrival indices", () => {
  const before = structuredClone(state.view), after = structuredClone(state.view);
  before.players[0].hand = { Owned: ["A"] };
  before.players[0].hand_count = 2;
  after.players[0].hand = { Owned: ["A", "B"] };
  after.players[0].hand_count = 3;
  const draw = { Drew: { player: 0, n: 1 } };
  const motion = resolveMotion(before, after, [draw]);
  expect(motion.arrivals.get(draw)?.indices).toEqual([1]);
  expect(motion.handView.players[0].hand_count).toBe(3);
  after.players[0].hand = { Owned: ["DIFFERENT", "B"] };
  const uncertain = resolveMotion(before, after, [draw]);
  expect(uncertain.arrivals.size).toBe(0);
  expect(uncertain.handView.players[0].hand_count).toBe(2);
});

beforeEach(async () => {
  await i18n.changeLanguage("en");
  vi.useFakeTimers();
  vi.clearAllMocks();
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  observers = [];
  vi.stubGlobal("ResizeObserver", class {
    constructor(private callback: () => void) {}
    observe(target: Element) { observers.push({ target, notify: this.callback }); }
    unobserve(target: Element) { observers = observers.filter(item => item.target !== target); }
    disconnect() { observers = observers.filter(item => item.notify !== this.callback); }
  });
  vi.stubGlobal("PointerEvent", class extends MouseEvent {
    readonly pointerId = 1;
    readonly isPrimary = true;
    readonly pointerType = "mouse";
  });
  vi.stubGlobal("matchMedia", () => ({ get matches() { return reduced; }, addEventListener() {}, removeEventListener() {} }));
  // JSDOM has no layout; only browser measurements are supplied.
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    const scale = Number(host?.querySelector<HTMLElement>(".stage")?.style.getPropertyValue("--stage-scale") || 1);
    const scaled = (x: number, y: number, w: number, h: number) => rect(100 + x * scale, 20 + y * scale, w * scale, h * scale);
    if (this.matches(".player-hand [data-hand-index]")) {
      const position = [...this.parentElement!.children].indexOf(this);
      return scaled(120 + position * 100, 640, 80, 112);
    }
    if (this.matches(".player-hand")) return scaled(120, 640, 600, 112);
    if (this.matches(".opp-hand-row")) return scaled(120, 40, 600, 112);
    if (this.style.position === "fixed" && this.querySelector(".hand-drag-overlay")) {
      return rect(parseFloat(this.style.left), parseFloat(this.style.top),
        parseFloat(this.style.width), parseFloat(this.style.height));
    }
    if (this.matches(".hand-drag-overlay")) {
      return host.querySelector<HTMLElement>(".player-hand .is-dragging")?.getBoundingClientRect() ?? rect(0, 0, 80, 112);
    }
    if (this.matches(".half--you .battle-band > .group")) return scaled(200, 380, 400, 200);
    if (this.matches(".board-card--you")) return scaled(300, 400, 80, 112);
    return rect(100, 20, 1000, 800);
  });
  vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockReturnValue(80);
  vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(800);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(1000);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockImplementation(function (this: HTMLElement) {
    return this.matches(".board-fit") ? availableHeight : 800;
  });
  disabled = resolving = reduced = false; availableHeight = 800; nonce = 1; jobs = [];
  state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  state.legal_actions = [{ PlayFromHand: { player: 0, idx: 0 } }];
  state.action_costs = [{ min: 3, max: 3 }];
  state.view.players[0].hand = { Owned: ["M-4", "M-5", "M-6"] };
  state.view.players[0].battle = [];
  state.view.players[0].breeding = [];
  state.view.players[1].battle = [];
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  render();
});
afterEach(() => {
  act(() => root.unmount()); host.remove();
  vi.useRealTimers(); vi.restoreAllMocks(); vi.unstubAllGlobals();
});
async function pointer(target: EventTarget, type: string, x: number, y: number) {
  await act(async () => { target.dispatchEvent(new PointerEvent(type, {
    bubbles: true, cancelable: true, button: 0, clientX: x, clientY: y,
  })); });
}
async function startDrag(index = 0) {
  const source = slot(index); const from = source.getBoundingClientRect();
  const x = from.x + from.width / 2; const y = from.y + from.height / 2;
  await pointer(source, "pointerdown", x, y);
  await pointer(document, "pointermove", x + 10, y - 10);
  expect(source.classList.contains("is-dragging")).toBe(true);
}
async function drag(index = 0, x = 500, y = 480) {
  await startDrag(index);
  await moveTo(x, y);
  await pointer(document, "pointerup", x, y);
}
async function moveTo(x: number, y: number) {
  // Rect measurements and the hover target reach the sensor in separate commits.
  for (const offset of [-2, -1, 0]) await pointer(document, "pointermove", x + offset, y + offset);
}

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("keeps the original action, cost and drop point in %s", async lang => {
  await act(async () => { await i18n.changeLanguage(lang); });
  await startDrag();
  await moveTo(500, 480);
  expect(host.querySelector(".memory-readout")?.textContent).toContain("3");
  expect(host.querySelector(".memory-readout")?.textContent).toContain(i18n.t("play.memCost"));
  await pointer(document, "pointerup", 500, 480);
  expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  expect(slot(0).style.getPropertyValue("--pin-x")).toBe("240px");
  expect(slot(0).style.getPropertyValue("--pin-y")).toBe("-236px");
});

it("holds through a long pending response until the transport deadline", async () => {
  await drag(); disabled = resolving = true; render();
  act(() => { vi.advanceTimersByTime(8000); });
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  act(() => { vi.advanceTimersByTime(MATCH_POST_TIMEOUT_MS - 8001); });
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  act(() => { vi.advanceTimersByTime(1); });
  expect(slot(0).classList.contains("is-dropped")).toBe(false);
});

it("clears a reindexed neighbour on new state and leaves the drop origin for one later ghost", async () => {
  await drag(); disabled = resolving = true; render();
  state = structuredClone(state);
  state.view.players[0].hand = { Owned: ["M-5", "M-6"] };
  state.view.players[0].battle = [instance(7, "M-4"), instance(8, "M-4")];
  render();
  expect(nonce).toBe(1);
  expect(slot(0).classList.contains("is-dropped")).toBe(false);
  expect(slot(0).textContent).toContain("Digimon 5");
  showPlay();
  expect(ghostCenters()).toEqual([[500, 480]]);
  showPlay(8);
  expect(ghostCenters()).toEqual([[520, 716]]);
});

it("clears a rejected drop's origin before an unrelated flight", async () => {
  await drag();
  expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  disabled = resolving = true; render();
  disabled = resolving = false; render();
  expect(slot(0).classList.contains("is-dropped")).toBe(false);
  state = structuredClone(state); state.view.players[0].battle = [instance(7, "M-4")];
  showPlay();
  expect(ghostCenters()).toEqual([[520, 716]]);
});

it("rejects a release when board input became disabled during the gesture", async () => {
  await startDrag();
  disabled = resolving = true; render();
  await moveTo(500, 480);
  await pointer(document, "pointerup", 500, 480);
  expect(onAct).not.toHaveBeenCalled();
  expect(host.querySelector(".is-dropped")).toBeNull();
});

it("keeps local sorting separate from board input and canonical action indices", async () => {
  disabled = true; resolving = false; render();
  await drag(0, 460, 716);
  expect(slots().map(el => Number(el.dataset.handIndex))).toEqual([1, 2, 0]);
  expect(onAct).not.toHaveBeenCalled();
  disabled = false; render();
  await drag(0);
  expect(onAct).toHaveBeenCalledExactlyOnceWith({ PlayFromHand: { player: 0, idx: 0 } });
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
});

it("blocks sorting while a request is genuinely resolving", async () => {
  disabled = resolving = true; render();
  await pointer(slot(0), "pointerdown", 260, 716);
  await pointer(document, "pointermove", 460, 716);
  await pointer(document, "pointerup", 460, 716);
  expect(slots().map(el => Number(el.dataset.handIndex))).toEqual([0, 1, 2]);
  expect(onAct).not.toHaveBeenCalled();
});

it("uses the drag scale before a deferred viewport resize is applied", async () => {
  availableHeight = 400;
  act(() => { observers.filter(item => item.target.matches(".board-fit")).forEach(item => item.notify()); });
  await startDrag();
  availableHeight = 800;
  act(() => { observers.filter(item => item.target.matches(".board-fit")).forEach(item => item.notify()); });
  expect(host.querySelector<HTMLElement>(".stage")?.style.getPropertyValue("--stage-scale")).toBe("0.5");
  await moveTo(300, 260);
  await pointer(document, "pointerup", 300, 260);
  expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
  expect(slot(0).style.getPropertyValue("--pin-x")).toBe("240px");
  expect(host.querySelector<HTMLElement>(".stage")?.style.getPropertyValue("--stage-scale")).toBe("1");
  state = structuredClone(state); state.view.players[0].battle = [instance(7, "M-4")];
  showPlay();
  expect(ghostCenters()).toEqual([[300, 260]]);
});

it.each(["cancel", "choose"])("clears an ambiguous drop after %s before an unrelated play", async via => {
  state.view.players[0].battle = [instance(1, "M-3")];
  state.legal_actions = [{ Digivolve: { player: 0, hand_idx: 0, target: 1 } },
    { Link: { player: 0, source: 0, target: 1 } }];
  state.action_costs = [{ min: 2, max: 2 }, { min: 1, max: 1 }]; render();
  await drag(0, 440, 476);
  expect(onAct).not.toHaveBeenCalled();
  const dialog = host.querySelector('[role="dialog"]');
  expect(dialog).not.toBeNull();
  expect([...dialog!.querySelectorAll(".stat")].map(el => el.textContent)).toEqual(["−2", "−1"]);
  if (via === "cancel") {
    act(() => { window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); });
  } else {
    // dnd-kit suppresses clicks for 50 ms after pointerup.
    act(() => { vi.advanceTimersByTime(50); });
    act(() => dialog!.querySelector<HTMLButtonElement>(".btn-accent")!.click());
    expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
    state = structuredClone(state);
    jobs = [{ id: 1, kind: "move", channel: "board", after: [],
      events: [{ Digivolved: { card: { iid: 1, card: "M-4" } } }] }];
    render();
  }
  expect(host.querySelector('[role="dialog"]')).toBeNull();
  state = structuredClone(state); state.view.players[0].battle.push(instance(7, "M-4"));
  showPlay();
  expect(ghostCenters()).toEqual([[520, 716]]);
});

it("clears its request timer on state, refusal and unmount", async () => {
  const timeout = vi.spyOn(window, "setTimeout"); const clear = vi.spyOn(window, "clearTimeout");
  for (const via of ["state", "refusal", "unmount"]) {
    await drag();
    const pinCall = timeout.mock.calls.map(([, delay]) => delay).lastIndexOf(MATCH_POST_TIMEOUT_MS);
    expect(pinCall).toBeGreaterThanOrEqual(0);
    const timer = timeout.mock.results[pinCall].value;
    if (via === "state") { state = structuredClone(state); render(); }
    else if (via === "refusal") { disabled = true; render(); disabled = false; render(); }
    else act(() => root.render(null));
    expect(clear.mock.calls.some(([cleared]) => cleared === timer)).toBe(true);
  }
  act(() => { vi.advanceTimersByTime(MATCH_POST_TIMEOUT_MS); });
  expect(document.querySelector(".is-dropped")).toBeNull();
  expect(complete).not.toHaveBeenCalled();
});

it("preserves the drop contract with reduced motion", async () => {
  reduced = true;
  act(() => root.render(null)); render();
  await drag();
  expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  state = structuredClone(state); state.view.players[0].battle = [instance(7, "M-4")];
  showPlay();
  expect(slot(0).classList.contains("is-dropped")).toBe(false);
  expect(ghostCenters()).toEqual([]);
  expect(complete).toHaveBeenCalledWith(7);
});
