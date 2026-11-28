// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { SettingsProvider } from "../../hooks/useSettings";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import type { MatchState } from "../../types";
import MatchView from "./MatchView";
import { MemoryRouter } from "react-router-dom";

let root: Root;
let host: HTMLDivElement;
let state: MatchState;
let resolving = false;
let nonce = 1;
let availableHeight = 800;
let reduced = false;
let observers: { target: Element; notify: () => void }[];
const onAct = vi.fn();
const rect = (x: number, y: number, w: number, h: number) => new DOMRect(x, y, w, h);
const slots = () => [...host.querySelectorAll<HTMLElement>(".player-hand [data-hand-index]")];
const slot = (index: number) => slots().find(el => Number(el.dataset.handIndex) === index)!;
function render() {
  const controller = { state, nonce, log: { entries: [], cards: state.cards }, pending: resolving,
    inputError: null, onAct, onAnswer() {} };
  act(() => root.render(<SettingsProvider><MemoryRouter><MatchView controller={controller}
    state={state} standalone /></MemoryRouter></SettingsProvider>));
}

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
  resolving = reduced = false; availableHeight = 800; nonce = 1;
  state = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  state.view.phase = "Main"; state.view.turn = state.view.viewer = state.to_act = 0;
  state.decision = null; state.events = []; state.board_seq = 1; state.board_base_seq = 0; state.board_deltas = [];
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


it.each([false, true])("keeps the dropped hand card until a new board arrives (newBoard=%s)", async newBoard => {
  await drag();
  expect(onAct).toHaveBeenCalledExactlyOnceWith(state.legal_actions[0]);
  expect(slot(0).classList.contains("is-dropped")).toBe(true);
  resolving = true;
  if (newBoard) state = structuredClone(state);
  render();
  expect(slot(0).classList.contains("is-dropped")).toBe(!newBoard);
});
