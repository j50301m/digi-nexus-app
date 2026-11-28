// @vitest-environment jsdom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { SettingsProvider } from "../hooks/useSettings";
import i18n from "../i18n";
import DisclaimerModal from "./DisclaimerModal";

const fixture = `<main data-default-lang="en" data-important="update">
  <article id="update"><section lang="en"><h2>Latest update</h2><p>Full content</p></section></article>
</main>`;
const storageKey = "dtcg:disclaimerShownOn";
const escape = () => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
let host: HTMLElement;
let root: Root;
let client: QueryClient;

function mount() {
  act(() => root.render(<QueryClientProvider client={client}><SettingsProvider><MemoryRouter>
    <DisclaimerModal />
  </MemoryRouter></SettingsProvider></QueryClientProvider>));
}

async function waitForView(assertion: () => void) {
  // Query completion and React's observer notification run on separate turns.
  await vi.waitFor(async () => {
    await act(async () => {});
    assertion();
  });
}

beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  localStorage.clear();
  await i18n.changeLanguage("en");
  client = new QueryClient();
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  client.clear();
  host.remove();
  vi.unstubAllGlobals();
});

it("waits for a slow notice before allowing dismissal, then stays closed for that day", async () => {
  let respond!: (response: Response) => void;
  vi.stubGlobal("fetch", () => new Promise<Response>((resolve) => { respond = resolve; }));
  mount();
  const button = host.querySelector<HTMLButtonElement>(".btn-accent")!;
  expect(button.disabled).toBe(true);
  act(escape);
  act(() => host.querySelector<HTMLElement>(".modal-scrim")!.click());
  expect(localStorage.getItem(storageKey)).toBeNull();
  await act(async () => { respond(new Response(fixture)); });
  await waitForView(() => expect(host.querySelector('a[href="/announcements#notice-update"]')).not.toBeNull());
  expect(button.disabled).toBe(false);
  act(() => button.click());
  expect(host.querySelector('[role="dialog"]')).toBeNull();
  expect(localStorage.getItem(storageKey)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  act(() => root.unmount());
  root = createRoot(host);
  mount();
  expect(host.querySelector('[role="dialog"]')).toBeNull();
  act(() => root.unmount());
  localStorage.setItem(storageKey, "2000-01-01");
  root = createRoot(host);
  mount();
  expect(host.querySelector<HTMLAnchorElement>('a[href="/announcements#notice-update"]')).not.toBeNull();
});

it("allows dismissal when the notice file is unavailable", async () => {
  vi.stubGlobal("fetch", async () => new Response(null, { status: 503 }));
  mount();
  await waitForView(() => expect(host.querySelector<HTMLButtonElement>(".btn-accent")?.disabled).toBe(false));
  act(escape);
  expect(host.querySelector('[role="dialog"]')).toBeNull();
  expect(localStorage.getItem(storageKey)).not.toBeNull();
});
