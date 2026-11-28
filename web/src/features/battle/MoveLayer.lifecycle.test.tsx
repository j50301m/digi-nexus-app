// @vitest-environment jsdom
import { StrictMode } from "react";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import MoveLayer from "./MoveLayer";
import { BoardAnchorProvider } from "./battleAnchors";
import { planGhosts, type Ghost } from "./ghostPlan";
import type { PresentationCue } from "./presentationPlan";

vi.mock("./ghostPlan", () => ({ planGhosts: vi.fn() }));
vi.mock("./CardImg", () => ({ default: () => null }));
const ghost = (id: number, rest: Partial<Ghost> = {}): Ghost => ({
  id, kind: "lunge", number: null, sourceIid: 7,
  sx: 0, sy: 0, dx: 10, dy: 10, w: 10, h: 10, delay: 0, dur: 100,
  ...rest,
});
const move = (id: number): Extract<PresentationCue, { kind: "move" }> => ({
  id, kind: "move", channel: "board", after: [], events: [],
});
let root: Root;
let host: HTMLDivElement;
const complete = vi.fn();
const sources = vi.fn();
const hand = vi.fn();
const oppHand = vi.fn();
const hatch = vi.fn();
const peels = vi.fn();
let reduced = false;
let listeners: Set<() => void>;
const render = (job: ReturnType<typeof move> | null) => flushSync(() => root.render(
  <BoardAnchorProvider>
    <MoveLayer job={job} onComplete={complete} cards={{}} viewer={0} nonce={1}
      onSourceGhosts={sources} onHandDraw={hand} onOppHandDraw={oppHand}
      onHatching={hatch} onPeeledFaces={peels} />
  </BoardAnchorProvider>,
));
beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  reduced = false;
  listeners = new Set();
  window.matchMedia = vi.fn(() => ({
    get matches() { return reduced; },
    addEventListener: (_: string, cb: () => void) => listeners.add(cb),
    removeEventListener: (_: string, cb: () => void) => listeners.delete(cb),
  })) as unknown as typeof window.matchMedia;
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
  vi.mocked(planGhosts).mockImplementation((_events, ctx) => {
    const first = ctx.nextId();
    return { ghosts: [ghost(first, { handDraw: true, handIndex: 2 }), ghost(ctx.nextId(), { after: first })], shakeAfterLanding: null };
  });
});
afterEach(() => {
  flushSync(() => root.unmount());
  host.remove();
  vi.useRealTimers();
});
it("cancellation removes ghosts and masks without releasing their successors", () => {
  render(move(1));
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(1);
  expect(sources.mock.lastCall?.[0]).toHaveLength(1);
  render(null);
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
  expect(sources.mock.lastCall?.[0]).toEqual([]);
  expect(hand.mock.lastCall?.[0]).toEqual([]);
  flushSync(() => vi.runAllTimers());
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
  expect(complete).not.toHaveBeenCalled();
  render(move(2));
  flushSync(() => vi.runAllTimers());
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
  expect(complete).toHaveBeenCalledExactlyOnceWith(2);
});
it("reduced motion clears live ghosts so later work cannot resurrect them", () => {
  render(move(1));
  flushSync(() => { reduced = true; listeners.forEach(cb => cb()); });
  expect(hand.mock.lastCall?.[0]).toEqual([]);
  expect(sources.mock.lastCall?.[0]).toEqual([]);
  render(null);
  flushSync(() => { reduced = false; listeners.forEach(cb => cb()); });
  render(move(2));
  flushSync(() => vi.runAllTimers());
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
  expect(sources.mock.lastCall?.[0]).toEqual([]);
});

it("restarting effects keeps a completion path when animationend is unavailable", () => {
  flushSync(() => root.render(
    <StrictMode><BoardAnchorProvider>
      <MoveLayer job={move(1)} onComplete={complete} cards={{}} viewer={0} nonce={1} onSourceGhosts={sources} />
    </BoardAnchorProvider></StrictMode>,
  ));
  flushSync(() => vi.runAllTimers());
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
  expect(sources.mock.lastCall?.[0]).toEqual([]);
  expect(complete).toHaveBeenCalledExactlyOnceWith(1);
});
it("unmount releases every reported mask and cancels successor timers", () => {
  vi.mocked(planGhosts).mockReturnValue({ ghosts: [
    ghost(0, { handDraw: true, handIndex: 2 }), ghost(1, { oppHandDraw: true }),
    ghost(2, { kind: "hatch", side: "you" }),
    ghost(3, { peel: { iid: 8, face: "ST1-03" } }), ghost(4, { after: 0 }),
  ], shakeAfterLanding: null });
  render(move(1));
  expect(hatch.mock.lastCall?.[0]).toEqual(["you"]);
  expect(peels.mock.lastCall?.[0]).toHaveLength(1);
  flushSync(() => root.render(null));
  expect(sources.mock.lastCall?.[0]).toEqual([]);
  expect(hand.mock.lastCall?.[0]).toEqual([]);
  expect(oppHand.mock.lastCall?.[0]).toBe(0);
  expect(hatch.mock.lastCall?.[0]).toEqual([]);
  expect(peels.mock.lastCall?.[0]).toEqual([]);
  flushSync(() => vi.runAllTimers());
  expect(complete).not.toHaveBeenCalled();
});
it("ignores a completed predecessor's fallback while its successor is still flying", () => {
  render(move(1));
  flushSync(() => vi.advanceTimersByTime(100));
  flushSync(() => document.querySelector(".move-ghost")?.dispatchEvent(new Event("animationend", { bubbles: true })));
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(1);
  expect(complete).not.toHaveBeenCalled();
  flushSync(() => vi.advanceTimersByTime(250));
  expect(complete).not.toHaveBeenCalled();
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(1);
  flushSync(() => vi.advanceTimersByTime(100));
  expect(complete).toHaveBeenCalledExactlyOnceWith(1);
  expect(document.querySelectorAll(".move-ghost")).toHaveLength(0);
});
