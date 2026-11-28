// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { useCountUp } from "./useCountUp";

const preference = vi.hoisted(() => ({ reduced: false }));
vi.mock("./usePrefersReducedMotion", () => ({ usePrefersReducedMotion: () => preference.reduced }));
let host: HTMLDivElement, root: Root;
let tick: FrameRequestCallback;
function Counter({ value }: { value: number }) { return <span>{useCountUp(value)}</span>; }
const render = (value: number) => act(() => root.render(<Counter value={value} />));
beforeEach(() => {
  preference.reduced = false;
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { tick = callback; return 1; });
  vi.stubGlobal("cancelAnimationFrame", vi.fn());
  vi.spyOn(performance, "now").mockReturnValue(100);
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("does not overshoot when the first frame timestamp precedes the effect start", () => {
  render(16000); render(13000);
  act(() => tick(99));
  expect(host.textContent).toBe("16000");
  act(() => tick(400));
  expect(host.textContent).toBe("13000");
});
it("settles an active counter when reduced motion is enabled", () => {
  render(16000); render(13000);
  preference.reduced = true;
  render(13000);
  expect(host.textContent).toBe("13000");
});
