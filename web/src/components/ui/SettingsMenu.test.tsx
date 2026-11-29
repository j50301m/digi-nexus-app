// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { SettingsProvider } from "../../hooks/useSettings";
import SettingsMenu from "./SettingsMenu";

let host: HTMLDivElement;
let root: Root;
const automaticKeys = ["autoDeDigivolve", "autoCardOrder", "autoMinimumCost", "autoSkipIneffective"] as const;
const stored = () => JSON.parse(localStorage.getItem("settings")!);
function render() {
  act(() => root.render(<SettingsProvider><SettingsMenu actionsRef={null} /></SettingsProvider>));
  act(() => host.querySelector<HTMLButtonElement>('button[aria-haspopup="dialog"]')!.click());
}
function toggle(key: string) {
  return [...host.querySelectorAll<HTMLButtonElement>('[role="switch"]')]
    .find(button => button.getAttribute("aria-label") === i18n.t("settings." + key))!;
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear();
  await i18n.changeLanguage("en");
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("uses automatic labels and enabled defaults in %s", async language => {
  await i18n.changeLanguage(language);
  render();
  for (const key of automaticKeys) {
    expect(toggle(key).getAttribute("aria-checked")).toBe("true");
    expect(host.textContent).toContain(i18n.t("settings." + key + "Hint"));
  }
  expect(stored()).toEqual({ battleHoverDetail: true, autoCardOrder: true, autoDeDigivolve: true, autoMinimumCost: true, autoSkipIneffective: true });
});

it.each([true, false])("replaces legacy manual preferences (%s) and preserves unrelated settings", manual => {
  localStorage.setItem("settings", JSON.stringify({
    battleHoverDetail: false, manualCardOrder: manual, manualDeDigivolve: manual,
  }));
  localStorage.setItem("theme", "light");
  const language = localStorage.getItem("i18nextLng");
  render();
  expect(stored()).toEqual({ battleHoverDetail: false, autoCardOrder: true, autoDeDigivolve: true, autoMinimumCost: true, autoSkipIneffective: true });
  expect(toggle("battleHoverDetail").getAttribute("aria-checked")).toBe("false");
  expect(localStorage.getItem("theme")).toBe("light");
  expect(localStorage.getItem("i18nextLng")).toBe(language);
});

it("remembers explicit automatic off values after toggling and reloading", () => {
  render();
  for (const key of automaticKeys) {
    act(() => toggle(key).click());
    expect(toggle(key).getAttribute("aria-checked")).toBe("false");
    expect(stored()[key]).toBe(false);
  }
  act(() => root.unmount());
  root = createRoot(host);
  render();
  for (const key of automaticKeys) {
    expect(toggle(key).getAttribute("aria-checked")).toBe("false");
    act(() => toggle(key).click());
    expect(stored()[key]).toBe(true);
  }
});

it.each(["{broken", "null", '{"autoCardOrder":"false","autoDeDigivolve":0}'])(
  "uses defaults for invalid saved preferences %s", saved => {
    localStorage.setItem("settings", saved);
    render();
    for (const key of automaticKeys) expect(toggle(key).getAttribute("aria-checked")).toBe("true");
  },
);

it("returns focus to the opener when Escape closes settings", () => {
  render();
  const opener = host.querySelector<HTMLButtonElement>('button[aria-haspopup="dialog"]')!;
  act(() => toggle("autoCardOrder").focus());
  act(() => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
  expect(host.querySelector<HTMLDivElement>('[role="dialog"]')!.hidden).toBe(true);
  expect(document.activeElement).toBe(opener);
});

it("does not move focus back to the opener after an outside click", () => {
  render();
  const outside = document.createElement("button");
  document.body.append(outside);
  try {
    act(() => {
      outside.focus();
      outside.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    });
    expect(host.querySelector<HTMLDivElement>('[role="dialog"]')!.hidden).toBe(true);
    expect(document.activeElement).toBe(outside);
  } finally {
    outside.remove();
  }
});

it("bounds popup height after opening and resizing, then stops measuring when closed", () => {
  const height = window.innerHeight;
  const rect = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect")
    .mockReturnValue(new DOMRect(0, 200, 288, 300));
  try {
    Object.defineProperty(window, "innerHeight", { configurable: true, value: 320 });
    render();
    const panel = host.querySelector<HTMLDivElement>('[role="dialog"]')!;
    expect(panel.style.getPropertyValue("--popover-height")).toBe("112px");
    Object.defineProperty(window, "innerHeight", { configurable: true, value: 240 });
    act(() => window.dispatchEvent(new Event("resize")));
    expect(panel.style.getPropertyValue("--popover-height")).toBe("32px");
    act(() => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
    Object.defineProperty(window, "innerHeight", { configurable: true, value: 500 });
    act(() => window.dispatchEvent(new Event("resize")));
    expect(panel.style.getPropertyValue("--popover-height")).toBe("32px");
  } finally {
    rect.mockRestore();
    Object.defineProperty(window, "innerHeight", { configurable: true, value: height });
  }
});

it("keeps existing popup focus visible on resize without scrolling outside focus", () => {
  render();
  const control = toggle("battleHoverDetail");
  const scroll = vi.fn();
  control.scrollIntoView = scroll;
  act(() => control.focus());
  act(() => window.dispatchEvent(new Event("resize")));
  expect(scroll).toHaveBeenCalledWith({ block: "nearest", inline: "nearest" });
  expect(document.activeElement).toBe(control);
  const calls = scroll.mock.calls.length;
  const outside = document.createElement("button");
  const outsideScroll = vi.fn();
  outside.scrollIntoView = outsideScroll;
  document.body.append(outside);
  try {
    act(() => outside.focus());
    act(() => window.dispatchEvent(new Event("resize")));
    expect(scroll).toHaveBeenCalledTimes(calls);
    expect(outsideScroll).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(outside);
  } finally {
    outside.remove();
  }
});
