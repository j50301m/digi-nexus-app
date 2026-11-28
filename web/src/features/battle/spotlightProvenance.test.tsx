// @vitest-environment jsdom
// §4-3-5 (Comprehensive Rules): "A Digimon gains the link effects on its link card" — a link
// card is plugged in SIDEWAYS, unlike §4-3-3's inherited effects, which come "of the digivolution
// cards placed under it". The cut-in spotlight is the THIRD renderer reading that channel
// (after the log line and the decision pickers): with the inherited branch it fetched
// `inherited_effect`, which never holds the link box — null in all four languages on 63 of the 66
// shipped link cards, and a different, unrelated box on the other three — so the popup lost its
// effect text and its rich layout on 100% of link activations. Mounted for real: `notable` is
// module-private, and the defect is exactly what does (not) reach the screen.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ClientEvent, PlayerView } from "../../types";
import type { PresentationCue } from "./presentationPlan";
import type { CardMap } from "./format";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (k: string) => k, i18n: { language: "en" } }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({
  default: ({ text }: { text: string }) => text,
}));

import EventSpotlight from "./EventSpotlight";

const cards = {
  "BT24-071": { number: "BT24-071", name: "Host", effect: "[On Deletion] host box" },
  // A real link card's shape: the `[Link Effect]` box lives in the PRINTED effect and the
  // inherited box holds nothing that belongs to it.
  "BT24-036": {
    number: "BT24-036",
    name: "Link",
    effect_texts: { link: { text: "link box" }, granted: { text: "printed box" } },
    effect: "[On Deletion] printed box\n[Link Effect] [On Deletion] link box",
    inherited_effect: null,
  },
  "BT1-010": { number: "BT1-010", name: "Under", effect_texts: { inherited: { text: "inherited box" }, granted: { text: "printed" } }, effect: "printed", inherited_effect: "inherited box" },
} as unknown as CardMap;

const view = { viewer: 0 } as unknown as PlayerView;

const job = (over: Record<string, unknown>): Extract<PresentationCue, { kind: "spotlight" }> =>
  ({
    id: 1,
    kind: "spotlight",
    channel: "spotlight",
    after: [],
    events: [
      {
        EffectActivated: { source: { iid: 7, card: "BT24-071" }, owner: 0, timing: "OnDeletion", ...over },
      } as unknown as ClientEvent,
    ],
  }) as unknown as Extract<PresentationCue, { kind: "spotlight" }>;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  // jsdom ships no matchMedia; `false` keeps the popup on its normal (non-reduced) path, which
  // is the one that renders anything at all.
  window.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  })) as unknown as typeof window.matchMedia;
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  flushSync(() => root.unmount());
  host.remove();
});

const mount = (over: Record<string, unknown>) =>
  flushSync(() =>
    root.render(<EventSpotlight job={job(over)} onComplete={() => {}} cards={cards} view={view} />),
  );

describe("the cut-in spotlight sources a [Link Effect] from the link card's printed box", () => {
  it("quotes the link card's PRINTED effect and keeps the rich tile", () => {
    mount({ inherited_from: { card: "BT24-036" }, link: true, effect_ref: { card: "BT24-036", id: "link" } });
    const eff = host.querySelector(".spot-eff");
    expect(eff?.textContent).toContain("link box");
    expect(host.querySelector(".spot-card--rich")).not.toBeNull();
  });

  it("still quotes a digivolution source's INHERITED box", () => {
    mount({ inherited_from: { card: "BT1-010" }, effect_ref: { card: "BT1-010", id: "inherited" } });
    expect(host.querySelector(".spot-eff")?.textContent).toBe("inherited box");
  });

  it("keeps a granted box on the donor's quoted grant, link flag or not", () => {
    mount({ inherited_from: { card: "BT24-036" }, granted: true, link: true, effect_ref: { card: "BT24-036", id: "granted" } });
    // The reference selects the granted body independently of the link flag.
    expect(host.querySelector(".spot-eff")?.textContent).toContain("printed box");
  });
});
