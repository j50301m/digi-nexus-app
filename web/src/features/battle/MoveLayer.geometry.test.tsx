// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import MoveLayer from "./MoveLayer";
import type { PresentationCue } from "./presentationPlan";

const layout = vi.hoisted(() => ({ x: 600, y: 700 }));
const anchors = vi.hoisted(() => ({
  getRect: (key: string) => key === "trash:you" ? { ...layout, w: 80, h: 112 } : null,
  getLastRect: () => null,
  snapshot: () => new Map(),
}));
vi.mock("./battleAnchors", () => ({ useAnchors: () => anchors }));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("./ghostPlan", () => ({ planGhosts: () => ({ ghosts: [{
  id: 1, kind: "leave", number: "M-4", sx: 100, sy: 100, dx: 560, dy: 644,
  w: 80, h: 112, delay: 0, dur: 440, destinationAnchor: "trash:you",
}], shakeAfterLanding: null }) }));
let host: HTMLDivElement, root: Root;
const complete = vi.fn();
const job: Extract<PresentationCue, { kind: "move" }> = { id: 1, kind: "move", channel: "board", after: [], events: [] };
beforeEach(() => {
  vi.useFakeTimers(); vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  layout.x = 600; layout.y = 700; complete.mockReset();
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.useRealTimers(); vi.unstubAllGlobals(); });
it("updates a flying destination after layout moves without restarting the cue", () => {
  act(() => root.render(<MoveLayer job={job} onComplete={complete} cards={{}} viewer={0} nonce={1} />));
  const ghost = document.querySelector<HTMLElement>(".move-ghost")!;
  expect(ghost.style.getPropertyValue("--dx")).toBe("560px");
  layout.x = 250; layout.y = 450;
  act(() => vi.advanceTimersToNextFrame());
  expect(document.querySelector(".move-ghost")).toBe(ghost);
  expect(ghost.style.getPropertyValue("--dx")).toBe("210px");
  expect(ghost.style.getPropertyValue("--dy")).toBe("394px");
  expect(complete).not.toHaveBeenCalled();
  act(() => root.render(null));
  act(() => vi.advanceTimersByTime(1000));
  expect(complete).not.toHaveBeenCalled();
});
