// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider, focusManager } from "@tanstack/react-query";
import { createInstance } from "i18next";
import { I18nextProvider } from "react-i18next";
import { expect, it, vi } from "vitest";
import en from "../locales/en.json";
import ja from "../locales/ja.json";
import hant from "../locales/zh-Hant.json";
import hans from "../locales/zh-Hans.json";
import type { ReplayListItem } from "../types";

vi.mock("../features/auth/AuthProvider", () => ({ useAuth: () => ({ token: "member", openLogin: vi.fn() }) }));
vi.mock("../api/replays", () => ({ listReplays: vi.fn() }));

import { listReplays } from "../api/replays";
import ReplayHistoryPage from "./ReplayHistoryPage";

const row = (id: string, status?: ReplayListItem["status"]): ReplayListItem => ({
  id, status, player0_name: "First player", player1_name: "Second player", winner: 0,
  result: { kind: "win", player: 0 }, turn_count: 7, created_at: 1_700_000_000_000,
});

for (const [language, bundle] of [["en", en], ["ja", ja], ["zh-Hant", hant], ["zh-Hans", hans]] as const) {
  it(`keeps pending games visible and unplayable, then updates the same row in ${language}`, async () => {
    vi.useFakeTimers();
    vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
    focusManager.setFocused(true);
    const locale = createInstance();
    await locale.init({ lng: language, resources: { [language]: { translation: bundle } }, interpolation: { escapeValue: false } });
    const pending = row("pending", "pending");
    const mock = vi.mocked(listReplays);
    mock.mockReset();
    const interrupted = row("stopped", "interrupted");
    mock.mockResolvedValueOnce([row("legacy"), pending, row("failed", "unavailable"), interrupted]);
    const client = new QueryClient({ defaultOptions: { queries: { retry: false, gcTime: Infinity } } });
    const host = document.createElement("div");
    document.body.append(host);
    const root = createRoot(host);
    const flush = async () => act(async () => { await vi.advanceTimersByTimeAsync(1); });
    try {
      await act(async () => root.render(
        <I18nextProvider i18n={locale}><QueryClientProvider client={client}>
          <MemoryRouter><ReplayHistoryPage /></MemoryRouter>
        </QueryClientProvider></I18nextProvider>,
      ));
      await flush();
      expect(mock).toHaveBeenCalledTimes(1);
      expect([...host.querySelectorAll("a")].map((link) => link.getAttribute("href"))).toEqual(["/replay/legacy"]);
      expect(host.textContent).toContain(locale.t("replay.preparing"));
      expect(host.textContent).toContain(locale.t("replay.unavailable"));
      const stopped = host.querySelectorAll("li")[3];
      expect(stopped.textContent).toContain(locale.t("replay.interrupted"));
      expect(stopped.querySelector("a")).toBeNull();
      expect(stopped.textContent).not.toContain(locale.t("replay.winnerOf", { name: "First player" }));
      const original = host.querySelectorAll("li")[1];
      const date = original.querySelector(".stat")?.textContent;
      mock.mockRejectedValueOnce(new Error("temporary storage outage"));
      await act(async () => { await vi.advanceTimersByTimeAsync(5000); });
      await flush();
      expect(host.querySelectorAll("li")).toHaveLength(4);
      expect(host.textContent).toContain(locale.t("replay.preparing"));
      mock.mockResolvedValueOnce([row("legacy"), { ...pending, status: "ready" }, row("failed", "unavailable"), interrupted]);
      await act(async () => { await vi.advanceTimersByTimeAsync(5000); });
      await flush();
      expect(mock).toHaveBeenCalledTimes(3);
      expect(host.querySelectorAll("li")[1]).toBe(original);
      expect(original.querySelector(".stat")?.textContent).toBe(date);
      expect(original.querySelector("a")?.getAttribute("href")).toBe("/replay/pending");
      expect(host.querySelector("a[href='/replay/failed']")).toBeNull();
      await act(async () => { await vi.advanceTimersByTimeAsync(10_000); });
      expect(mock).toHaveBeenCalledTimes(3);
    } finally {
      act(() => root.unmount());
      client.clear();
      host.remove();
      focusManager.setFocused(undefined);
      vi.useRealTimers();
      vi.unstubAllGlobals();
    }
  });
}
