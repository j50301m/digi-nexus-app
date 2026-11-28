// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import TurnstileChallenge from "./TurnstileChallenge";
let host: HTMLDivElement; let root: Root;
const onToken = vi.fn();
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  await i18n.changeLanguage("en");
  onToken.mockClear(); delete window.turnstile;
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount()); host.remove();
  document.querySelectorAll('script[data-turnstile]').forEach(script => script.remove());
  delete window.turnstile; vi.useRealTimers(); vi.unstubAllGlobals();
});
it("replaces a hung script when retrying its timeout", async () => {
  vi.useFakeTimers();
  act(() => root.render(<TurnstileChallenge siteKey="site" onToken={onToken} />));
  const oldScript = document.querySelector('script[data-turnstile]')!;
  await act(async () => { await vi.advanceTimersByTimeAsync(10_000); });
  expect(host.textContent).toContain(i18n.t("auth.error.verificationUnavailable"));
  act(() => host.querySelector<HTMLButtonElement>("button")!.click());
  const nextScript = document.querySelector('script[data-turnstile]')!;
  expect(nextScript).not.toBe(oldScript);
  expect(nextScript.getAttribute("src")).not.toBe(oldScript.getAttribute("src"));
  const render = vi.fn(() => "widget");
  window.turnstile = { render, remove: vi.fn() };
  act(() => nextScript.dispatchEvent(new Event("load")));
  expect(render).toHaveBeenCalledOnce();
});
it.each([["en","en"],["ja","ja"],["zh-Hant","zh-tw"],["zh-Hans","zh-cn"]])("uses the site's %s language and compact layout", async (site, widgetLanguage) => {
  const render = vi.fn(() => "widget");
  window.turnstile = { render, remove: vi.fn() };
  await i18n.changeLanguage(site);
  act(() => root.render(<TurnstileChallenge siteKey="site" onToken={onToken} />));
  expect(render).toHaveBeenLastCalledWith(expect.any(HTMLElement), expect.objectContaining({
    language: widgetLanguage,
    size: "compact",
    action: "register",
    appearance: "always",
  }));
});
