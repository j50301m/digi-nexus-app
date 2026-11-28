// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import LoginModal from "./LoginModal";
import { AuthApiError, getAuthConfig } from "../../api/auth";

const register = vi.fn();
const closeLogin = vi.fn();
const login = vi.fn();
vi.mock("./AuthProvider", () => ({ useAuth: () => ({ loginOpen: true, closeLogin, register, login }) }));
vi.mock("../../api/auth", async original => ({ ...await original<typeof import("../../api/auth")>(), getAuthConfig: vi.fn(), requestReset: vi.fn() }));
let host: HTMLDivElement; let root: Root; let cache: QueryClient;
let widget: Parameters<NonNullable<Window["turnstile"]>["render"]>[1];
const removeWidget = vi.fn();
const renderWidget = vi.fn();
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.resetAllMocks();
  await i18n.changeLanguage("en");
  register.mockResolvedValue("unavailable");
  vi.mocked(getAuthConfig).mockResolvedValue({ turnstile_site_key: "public-site-key" });
  window.turnstile = { render: renderWidget.mockImplementation((_container, options) => { widget = options; return "widget-1"; }), remove: removeWidget };
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  cache = new QueryClient({ defaultOptions: { queries: { retry: false } } });
});
afterEach(async () => { await act(async () => root.unmount()); cache.clear(); host.remove(); delete window.turnstile; vi.unstubAllGlobals(); });
const button = (label: string) => [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent?.trim() === label)!;
async function mountRegistration() {
  await act(async () => root.render(<QueryClientProvider client={cache}><LoginModal /></QueryClientProvider>));
  await act(async () => button(i18n.t("auth.register")).click());
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
}
const submit = async () => { await act(async () => host.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }))); };

it("does not submit registration before a token, and preserves the created account on mail failure", async () => {
  await mountRegistration();
  await submit(); expect(register).not.toHaveBeenCalled();
  act(() => widget.callback("verified-once"));
  await submit();
  expect(register).toHaveBeenCalledExactlyOnceWith("", "", "", "verified-once");
  expect(host.textContent).toContain(i18n.t("auth.registeredMailPending"));
  expect(closeLogin).not.toHaveBeenCalled();
  expect(host.querySelector("form")).toBeNull();
});

it("a rejected or expired token must be replaced before retry", async () => {
  await mountRegistration();
  act(() => widget.callback("old-token"));
  register.mockRejectedValueOnce(new AuthApiError(400, "verification_failed"));
  await submit();
  expect(host.textContent).toContain(i18n.t("auth.error.verificationFailed"));
  expect(removeWidget).toHaveBeenCalledWith("widget-1");
  await submit(); expect(register).toHaveBeenCalledTimes(1);
  act(() => widget.callback("new-token"));
  act(() => widget["expired-callback"]());
  await submit(); expect(register).toHaveBeenCalledTimes(1);
  act(() => widget.callback("fresh-token"));
  register.mockResolvedValueOnce("sent");
  await submit();
  expect(register).toHaveBeenLastCalledWith("", "", "", "fresh-token");
  expect(host.textContent).toContain(i18n.t("auth.registeredVerify"));
});

it("challenge failure blocks registration but leaves login available", async () => {
  await mountRegistration();
  act(() => widget["error-callback"]());
  expect(host.textContent).toContain(i18n.t("auth.error.verificationUnavailable"));
  await submit(); expect(register).not.toHaveBeenCalled();
  act(() => button(i18n.t("auth.login")).click());
  await submit(); expect(login).toHaveBeenCalledOnce();
});

it("missing public configuration cannot silently disable the challenge", async () => {
  vi.mocked(getAuthConfig).mockRejectedValue(new Error("offline"));
  await mountRegistration();
  expect(host.textContent).toContain(i18n.t("auth.error.verificationUnavailable"));
  await submit(); expect(register).not.toHaveBeenCalled();
});

it("development configuration explicitly without Turnstile still permits registration", async () => {
  vi.mocked(getAuthConfig).mockResolvedValue({ turnstile_site_key: "" });
  await mountRegistration(); await submit();
  expect(register).toHaveBeenCalledExactlyOnceWith("", "", "", undefined);
  expect(renderWidget).not.toHaveBeenCalled();
});

it("malformed public configuration does not turn off verification", async () => {
  vi.mocked(getAuthConfig).mockResolvedValue(JSON.parse("{}"));
  await mountRegistration(); await submit();
  expect(register).not.toHaveBeenCalled();
  expect(host.textContent).toContain(i18n.t("auth.error.verificationUnavailable"));
});
