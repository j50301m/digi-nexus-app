// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { expect, it, vi } from "vitest";
import i18n from "../i18n";
import { CardHoverProvider, useCardHover } from "./CardHoverPreview";
import type { CardDetail, TextOrigin } from "../types";
import { getCardDetail } from "../api/client";
import { CARD_TEXT_REVIEW_REQUIRED } from "../lib/serverError";

vi.mock("../api/client", async importOriginal => ({
  ...await importOriginal<typeof import("../api/client")>(), getCardDetail: vi.fn(),
}));

it("the deck hover carries translation origins for all three text fields without interactive links", async () => {
  vi.useFakeTimers();
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const origin: TextOrigin = { kind: "unofficial_translation", reference: {
    card: "TEST", language: "ja", field: "effect", source_url: "https://digimoncard.com/", source_sha256: "hash",
  }, reviewed_by: "reviewer", reviewed_at: "2026-10-05", text_sha256: "hash" };
  const card: CardDetail = { card_number: "TEST", colors: [], card_type: "digimon", digivolve_requirements: [],
    localizations: [{ language: "zh-Hant", parallel_id: 0, name: "TEST", digi_types: [],
      effect: "Main text", inherited_effect: "Inherited text", security_effect: "Security text",
      text_origins: { effect: origin, inherited_effect: origin, security_effect: origin } }] };
  const query = new QueryClient();
  query.setQueryData(["card", "TEST"], card);
  function Tile() {
    const hover = useCardHover();
    return <button onMouseEnter={event => hover.onEnter("TEST", event.currentTarget)}>Card</button>;
  }
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  try {
    await i18n.changeLanguage("zh-Hant");
    flushSync(() => root.render(<QueryClientProvider client={query}><CardHoverProvider><Tile /></CardHoverProvider></QueryClientProvider>));
    flushSync(() => host.querySelector("button")!.dispatchEvent(new MouseEvent("mouseover", { bubbles: true })));
    flushSync(() => vi.advanceTimersByTime(121));
    const tooltip = host.querySelector('[role="tooltip"]')!;
    expect(tooltip.textContent?.split(i18n.t("cardRevision.unofficialTranslation")).length).toBe(4);
    expect(tooltip.querySelector("a")).toBeNull();
  } finally {
    flushSync(() => root.unmount()); host.remove(); query.clear(); vi.useRealTimers(); vi.unstubAllGlobals();
  }
});

it("hides a warm hover after the shared detail query rejects its source", async () => {
  vi.useFakeTimers();
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const query = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  query.setQueryData(["card", "TEST"], { card_number: "TEST", colors: [], card_type: "digimon", digivolve_requirements: [],
    localizations: [{ language: "en", parallel_id: 0, name: "TEST", digi_types: [], effect: "Stale translated text" }] } satisfies CardDetail);
  vi.mocked(getCardDetail).mockRejectedValue(new Error(CARD_TEXT_REVIEW_REQUIRED));
  function Tile() {
    const hover = useCardHover();
    return <button onMouseEnter={event => hover.onEnter("TEST", event.currentTarget)}>Card</button>;
  }
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  try {
    await i18n.changeLanguage("en");
    flushSync(() => root.render(<QueryClientProvider client={query}><CardHoverProvider><Tile /></CardHoverProvider></QueryClientProvider>));
    flushSync(() => host.querySelector("button")!.dispatchEvent(new MouseEvent("mouseover", { bubbles: true })));
    flushSync(() => vi.advanceTimersByTime(121));
    expect(host.textContent).toContain("Stale translated text");
    await query.refetchQueries({ queryKey: ["card", "TEST"] });
    flushSync(() => vi.advanceTimersByTime(10));
    expect(query.getQueryData(["card", "TEST"])).toBeDefined();
    expect(host.textContent).not.toContain("Stale translated text");
  } finally {
    flushSync(() => root.unmount()); host.remove(); query.clear(); vi.useRealTimers(); vi.unstubAllGlobals();
  }
});
