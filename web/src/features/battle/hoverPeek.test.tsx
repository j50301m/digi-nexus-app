// @vitest-environment jsdom
// Round-5 B2 / round-6 ruling — the REAL hover-popup path (no HoverDetail mock):
// after the dwell delay, `BattleHoverProvider` floats a pointer-events-none `InspectorBody`.
// pointer-events blocks clicks but NOT keyboard focus/Enter, so that surface must carry NO
// peek buttons and NO click invites — and per the user ruling 2026-08-25 (b) the face-down
// piles render as COVERED tiles: backs by default, click to flip, on every surface — a
// surface that cannot click never flips. Pins the `interactive={false}` wiring end that
// lens-1's mutation G (flipping it to true) proved unpinned.
import { useRef } from "react";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { InstanceView } from "../../types";
import { BattleHoverProvider, useBattleHover } from "./HoverDetail";
import { buildMockState } from "../../test/fixtures/battle";
import type { InspectSubject } from "./CardInspector";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (k: string, opts?: Record<string, unknown>) =>
      opts && opts.n !== undefined ? `${k}#${String(opts.n)}` : k,
    i18n: { language: "en" },
  }),
}));
vi.mock("../../hooks/useSettings", () => ({
  useSettings: () => ({ settings: { battleHoverDetail: true } }),
}));

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  // The provider checks `(hover: hover) and (pointer: fine)` at mount; jsdom has no
  // matchMedia, so a hover-capable stub stands in.
  vi.stubGlobal("matchMedia", (query: string): MediaQueryList => {
    return {
      matches: true,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    } as unknown as MediaQueryList;
  });
  vi.useFakeTimers();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(() => {
  root.unmount();
  host.remove();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** Stands in for a hovered board card: clicking it hands the provider a subject, the way a
 * real card's onMouseEnter would. A click (not a mount effect) because the provider's own
 * mount effect clears any pending hover — entering during mount would be wiped. */
function Probe({ subject }: { subject: InspectSubject }) {
  const { onEnter } = useBattleHover();
  const ref = useRef<HTMLButtonElement>(null);
  return (
    <button type="button" ref={ref} onClick={() => ref.current && onEnter(subject, ref.current)}>
      probe
    </button>
  );
}

describe("hover preview respects the covered board", () => {
  it("after the dwell delay the popup shows covered piles and order facts — no buttons, no invites, no identities", () => {
    const owner: InstanceView = {
      iid: 1,
      suspended: false,
      played_this_turn: false,
      // Bottom → top: two face-down digivolution cards the owner may see, a face-up source,
      // then the active top card.
      stack: {
        Visible: {
          stack: [
            { card: "EX9-002", face_down: true },
            { card: "EX9-001", face_down: true },
            { card: "ST1-03", face_down: false },
            { card: "ST1-07", face_down: false },
          ],
        },
      },
      links: { Visible: [] },
      effective_dp: null,
      modifiers: [],
    };
    const view = buildMockState([], {}, "board").view;
    view.players[0].battle = [owner];
    flushSync(() => {
      root.render(
        <BattleHoverProvider cards={{}} view={view}>
          <Probe subject={{ kind: "instance", inst: owner }} />
        </BattleHoverProvider>,
      );
    });
    // Enter the probe (after mount — the provider's mount effect clears earlier hovers).
    flushSync(() => host.querySelector("button")?.click());
    // Nothing yet — the popup waits out the dwell delay.
    expect(host.querySelector('[role="tooltip"]')).toBeNull();
    // The state update fires from a (faked) timer callback; flushSync makes it commit here.
    flushSync(() => {
      vi.advanceTimersByTime(400);
    });

    const popup = host.querySelector('[role="tooltip"]');
    expect(popup).not.toBeNull();
    // Read-only: no peek buttons (Enter would really flip), no flip machinery — and no
    // explanation block anywhere (the acceptance ruling 2026-08-25 removed it outright).
    expect(popup?.querySelector("button.fd-peek")).toBeNull();
    expect(popup?.querySelector(".fd-flip")).toBeNull();
    // COVERED, not faces (ruling (b)): the pile identities never render — two card backs
    // for the two face-down positions, with their numbers intact.
    expect(popup?.textContent).not.toContain("EX9-001");
    expect(popup?.querySelectorAll(".card-back")).toHaveLength(2);
    expect(popup?.textContent).toContain("play.inspect.source#1");
  });
});
