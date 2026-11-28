// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import LoopCountPick from "./LoopCountPick";
import { describeEvent } from "./format";

let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });
function mount(disabled = false) {
  flushSync(() => root.render(<LoopCountPick t={i18n.t} disabled={disabled} onAnswer={answer} />));
  const input = host.querySelector("input")!;
  const button = host.querySelector("button")!;
  return { input, button };
}
function type(input: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!;
  flushSync(() => { setter.call(input, value); input.dispatchEvent(new Event("input", { bubbles: true })); });
}

it("keeps arbitrary precision and never submits negative, fractional or empty declarations", () => {
  const { input, button } = mount();
  for (const value of ["", "-1", "1.5", "1e3", " 1", "NaN"]) {
    type(input, value);
    expect(button.disabled).toBe(true);
    flushSync(() => button.click());
    expect(answer).not.toHaveBeenCalled();
  }
  const large = "9".repeat(500);
  type(input, `000${large}`);
  expect(button.disabled).toBe(false);
  flushSync(() => button.click());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ LoopCount: large });
});

it("disables declarations while the authoritative reply is pending", () => {
  const { input, button } = mount(true);
  expect(input.disabled).toBe(true);
  expect(button.disabled).toBe(true);
  flushSync(() => button.click());
  expect(answer).not.toHaveBeenCalled();
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s records the count and stopping player in the existing log", async language => {
  await i18n.changeLanguage(language);
  const ctx = { cards: {}, iidTop: new Map(), viewer: 0, t: i18n.t, lang: language };
  const text = describeEvent({ LoopStopped: { player: 1, repetitions: "9007199254740993" } }, ctx).text;
  expect(text).toContain("9007199254740993");
  expect(text).toContain(i18n.t("play.event.opp"));
  expect(text).not.toContain("{{");
  expect(text).not.toContain("play.event.loopStopped");
});
