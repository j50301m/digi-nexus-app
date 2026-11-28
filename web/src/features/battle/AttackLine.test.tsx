// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import AttackLine from "./AttackLine";
import type { AttackContext } from "../../types";
import type { PresentationCue } from "./presentationPlan";

const geometry = vi.hoisted(() => ({ x: 300 }));
const anchors = vi.hoisted(() => ({
  getCenter: (key: string) => ({ x: key === "inst:1" ? 100 : key === "inst:3" ? geometry.x : 700, y: 100 }),
}));
vi.mock("./battleAnchors", () => ({ useAnchors: () => anchors }));
const job: Extract<PresentationCue, { kind: "attack-line" }> = {
  id: 1, kind: "attack-line", channel: "line", after: [],
  attack: { attackId: 1, attacker: 1, target: null, mine: true },
};
const pending: AttackContext = { attacker: 1, target: { Digimon: 3 } };
let host: HTMLDivElement, root: Root;
const done = vi.fn();
function render(attack: AttackContext | null, flash = false) {
  act(() => root.render(<AttackLine pending={attack} mine job={flash ? job : undefined}
    onComplete={done} label="Attack" reduced={false} />));
}
beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  geometry.x = 300; done.mockReset();
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.useRealTimers(); vi.unstubAllGlobals(); });

it("redirects one visible path without reviving the earlier transient target", () => {
  render(null, true);
  expect(host.querySelectorAll(".board-arrow")).toHaveLength(1);
  render(pending, true);
  expect(host.querySelectorAll(".board-arrow")).toHaveLength(1);
  expect(done).toHaveBeenCalledExactlyOnceWith(1);
  render(null, true);
  expect(host.querySelectorAll(".board-arrow")).toHaveLength(0);
});
it("tracks target movement while the attack identity stays unchanged", () => {
  render(pending);
  const oldPath = host.querySelector(".board-arrow")?.getAttribute("d");
  geometry.x = 500;
  act(() => vi.advanceTimersToNextFrame());
  expect(host.querySelector(".board-arrow")?.getAttribute("d")).not.toBe(oldPath);
});
it("cleans up geometry and completion work on cancellation", () => {
  render(null, true);
  render(null);
  act(() => vi.advanceTimersByTime(2000));
  expect(host.querySelectorAll(".board-arrow")).toHaveLength(0);
  expect(done).not.toHaveBeenCalled();
});
