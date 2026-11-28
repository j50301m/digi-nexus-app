// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { PlayerView, ClientEvent } from "../../types";
import type { PresentationCue } from "./presentationPlan";
vi.mock("react-i18next", () => ({ useTranslation: () => ({
  t: (key: string, opts?: Record<string, unknown>) => opts ? `${key}:${JSON.stringify(opts)}` : key,
  i18n: { language: "en" },
}) }));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));
import EventSpotlight from "./EventSpotlight";

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });

it.each([3, 4, 6])("reports any cards omitted from a %i-card reveal", (count) => {
  const events: ClientEvent[] = [{ Revealed: { player: 0, cards: Array.from({ length: count }, (_, n) => `ST1-${String(n + 1).padStart(2, "0")}`) } }];
  const job: Extract<PresentationCue, { kind: "spotlight" }> = { id: 1, kind: "spotlight", channel: "spotlight", after: [], events };
  flushSync(() => root.render(<EventSpotlight job={job} cards={{}} view={{ viewer: 0 } as PlayerView} onComplete={() => {}} />));
  expect(host.querySelectorAll(".spot-card")).toHaveLength(3);
  if (count === 3) expect(host.querySelector(".spot-kill")).toBeNull();
  else expect(host.querySelector(".spot-kill")?.textContent).toBe(`play.spotlight.andMore:${JSON.stringify({ count: count - 3 })}`);
});
