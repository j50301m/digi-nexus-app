// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import MoveLayer from "./MoveLayer";
import type { PresentationCue } from "./presentationPlan";

const layout = vi.hoisted(() => ({ x: 600, y: 700, w: 80, h: 112 }));
const anchors = vi.hoisted(() => ({
  getRect: (key: string) => key === "arrival:7" ? { ...layout } : null,
  getLastRect: () => null,
  snapshot: () => new Map(),
}));
vi.mock("./battleAnchors", () => ({ useAnchors: () => anchors }));
vi.mock("./CardImg", () => ({ default: () => null }));
let host: HTMLDivElement, root: Root;
const complete = vi.fn();
const job: Extract<PresentationCue, { kind: "move" }> = { id: 1, kind: "move", channel: "board", after: [], events: [{ Played: { player: 0, card: { iid: 7, card: "M-4" } } }] };
beforeEach(() => {
  vi.useFakeTimers(); vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  layout.x = 600; layout.y = 700; layout.w = 80; layout.h = 112; complete.mockReset();
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.useRealTimers(); vi.unstubAllGlobals(); });

it.each([false, true])("uses the current target footprint after shrinkThenGrow=%s", shrink => {
  act(() => root.render(<MoveLayer job={job} onComplete={complete} cards={{}} viewer={0} nonce={1} playOriginRef={{ current: { x: 140, y: 156, w: 80, h: 112 } }} />));
  const ghost = document.querySelector<HTMLElement>(".move-ghost")!;
  expect(ghost.style.getPropertyValue("--w")).toBe("80px");
  if (shrink) {
    layout.w = 40; layout.h = 56;
    act(() => vi.advanceTimersToNextFrame());
    expect(ghost.style.getPropertyValue("--w")).toBe("40px");
  }
  layout.w = 80; layout.h = 112;
  act(() => vi.advanceTimersToNextFrame());
  expect(document.querySelector(".move-ghost")).toBe(ghost);
  expect(ghost.style.getPropertyValue("--w")).toBe("80px");
  expect(complete).not.toHaveBeenCalled();
});
