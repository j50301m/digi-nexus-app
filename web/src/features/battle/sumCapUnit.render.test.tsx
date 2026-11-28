// @vitest-environment jsdom
// A sum-capped window states the unit it is adding up, and the cap line and the per-option badge
// take it from the SAME place. `ChooseCardsSumCapped` (BT24-078 "play cost totalling 4 or less",
// EX8-064 totalling 10) sums PRINTED PLAY COSTS, and the window used to label every one of them
// "N DP" under a "Total DP 0 / 4" heading — a card with 11000 DP shown as "3 DP".
//
// The VALUES the window adds up come from the engine too (`values`, parallel to `options`), on
// both kinds. `ChooseDigimonSumCapped` used to take each candidate's `effective_dp` whatever the
// axis was, so a play-cost budget of 15 or a level budget of 4 met candidates "worth" 5000 each —
// every tile disabled, "decline" the only button left (BT8-105, BT17-051).
//
// This mounts the WHOLE `DecisionModal` from a `DecisionKind`, not `SumCappedPick` with a
// hand-fed `unit` / `sumValue`: the bugs were what the branch PASSES, so a test that supplies
// those itself cannot see them. Both sum-capped kinds are pinned, since they differ only in
// those arguments.
import { act } from "react";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Decision, DecisionKind, InstanceView, PlayerView, SumAxis } from "../../types";

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    // Echo key + interpolation so a line can be checked for the NUMBER it carries (formatted
    // total, remaining budget), not only for the key it reaches for.
    t: (k: string, o?: Record<string, unknown>) => (o ? `${k}(${JSON.stringify(o)})` : k),
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: () => null }));
vi.mock("./CardInspector", () => ({
  default: () => null,
  NO_LABEL: {},
  useInspector: () => ({ open: () => {}, close: () => {}, subject: null }),
}));
vi.mock("./useInspectGesture", () => ({ useInspectGesture: () => ({ handlers: {}, longPressed: () => false }) }));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));

import DecisionModal from "./DecisionModal";

const side = (is_viewer: boolean) => ({
  is_viewer,
  trash: [],
  battle: [],
  breeding: [],
  hand: { Owned: [] },
  deck_count: 30,
  egg_deck_count: 0,
  security_count: 5,
  security_faceup: [],
  hidden_count: 0,
});

const view = {
  viewer: 0,
  turn: 0,
  phase: "Main",
  memory: 3,
  turn_count: 3,
  winner: null,
  players: [side(true), side(false)],
} as unknown as PlayerView;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  flushSync(() => root.unmount());
  host.remove();
});

// Seat 1's field: three Digimon at 5000 DP each — far above any play-cost or level cap, so a
// window that sums DP instead of the engine's values cannot offer a single one of them.
const foe = (iid: number): InstanceView => ({
  iid,
  suspended: false,
  played_this_turn: false,
  stack: { Visible: { stack: [{ card: "BT1-010", face_down: false }] } },
  links: { Visible: [] },
  effective_dp: 5000,
  modifiers: [],
});
const boardView = {
  ...view,
  players: [side(true), { ...side(false), battle: [foe(10), foe(11), foe(12)] }],
} as unknown as PlayerView;

const optionTiles = () => [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];

// `t` echoes the key, so a window that reaches for the DP wording while summing play costs
// shows up as the wrong key rather than as identical English.
function mount(kind: DecisionKind, v: PlayerView = view) {
  const decision: Decision = {
    chooser: 0,
    kind,
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() =>
    root.render(
      <DecisionModal
        key={JSON.stringify(kind)}
        decision={decision}
        cards={{}}
        iidTop={new Map()}
        view={v}
        onAnswer={() => {}}
        disabled={false}
        resolving={false}
      />,
    ),
  );
}

describe("a sum-capped window names its own unit", () => {
  it("labels a play-cost budget as play cost, in the cap line AND on the option", () => {
    mount({ ChooseCardsSumCapped: { options: ["BT1-010"], values: [3], cap: 4 } });
    expect(host.textContent).toContain("play.decision.sumCapPlayCost");
    expect(host.textContent).toContain("play.decision.sumValuePlayCost");
    expect(host.textContent).not.toContain("play.decision.sumCapDp");
    expect(host.textContent).not.toContain("play.decision.sumValueDp");
  });

  it("still labels a DP budget as DP", () => {
    mount({ ChooseDigimonSumCapped: { options: [], values: [], dp_cap: 4000, axis: "Dp" } });
    expect(host.textContent).toContain("play.decision.sumCapDp");
    expect(host.textContent).not.toContain("play.decision.sumCapPlayCost");
  });
});

describe("a field sum-capped window adds up the engine's values, not the candidates' DP", () => {
  it("keeps every candidate clickable under a play-cost cap far below their DP", () => {
    mount(
      { ChooseDigimonSumCapped: { options: [10, 11, 12], values: [3, 4, 5], dp_cap: 7, axis: "PrintedPlayCost" } },
      boardView,
    );
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, false, false]);
    // The cap line and every badge speak play cost — none of them DP.
    expect(host.textContent).toContain("play.decision.sumCapPlayCost");
    expect(host.textContent).toContain("play.decision.sumValuePlayCost");
    expect(host.textContent).not.toContain("play.decision.sumCapDp");
    expect(host.textContent).not.toContain("play.decision.sumValueDp");
  });

  it("blocks a candidate only once its value would push the total over the cap", () => {
    mount(
      { ChooseDigimonSumCapped: { options: [10, 11, 12], values: [3, 4, 5], dp_cap: 7, axis: "PrintedPlayCost" } },
      boardView,
    );
    // Take the 3: 3 + 4 = 7 still fits, 3 + 5 = 8 does not.
    act(() => optionTiles()[0].click());
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, false, true]);
  });

  it("labels a level budget as Lv. and blocks the candidate above the cap outright", () => {
    mount({ ChooseDigimonSumCapped: { options: [10, 11], values: [3, 5], dp_cap: 4, axis: "Level" } }, boardView);
    expect(host.textContent).toContain("play.decision.sumCapLevel");
    expect(host.textContent).toContain("play.decision.sumValueLevel");
    expect(host.textContent).not.toContain("play.decision.sumValueDp");
    // Lv.3 fits under 4; Lv.5 never can.
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, true]);
  });
});

describe("a candidate the running total has priced out says so, not only by greying", () => {
  it("bars the tile and states that it exceeds the displayed budget", () => {
    mount(
      { ChooseDigimonSumCapped: { options: [10, 11, 12], values: [3, 4, 5], dp_cap: 7, axis: "PrintedPlayCost" } },
      boardView,
    );
    // Nothing is priced out before the first pick.
    expect(optionTiles().map((b) => b.classList.contains("is-barred"))).toEqual([false, false, false]);
    // Take the 3: 4 of the 7 remain, so the 5 no longer fits.
    act(() => optionTiles()[0].click());
    const tiles = optionTiles();
    expect(tiles.map((b) => b.classList.contains("is-barred"))).toEqual([false, false, true]);
    expect(tiles[2].getAttribute("aria-label")).toContain("play.hints.short.sumOverCap");
    // The tiles that still fit carry no such reason.
    expect(tiles[0].getAttribute("aria-label") ?? "").not.toContain("play.decision.sumOverCap");
    expect(tiles[1].getAttribute("aria-label") ?? "").not.toContain("play.decision.sumOverCap");
  });
});

describe("a step without per-candidate values badges nothing and bars nothing", () => {
  // An older engine's step carries no `values`; a fallback of 0 would badge every candidate as
  // worth nothing — a fake reading — so the window shows no badge and leaves the answer to the
  // engine's own validation.
  it("treats an empty `values` as absent, not as every candidate worth 0", () => {
    mount({ ChooseDigimonSumCapped: { options: [10, 11, 12], values: [], dp_cap: 7, axis: "PrintedPlayCost" } }, boardView);
    expect(host.textContent).not.toContain("play.decision.sumValue");
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, false, false]);
    act(() => optionTiles()[0].click());
    expect(optionTiles().map((b) => b.classList.contains("is-barred"))).toEqual([false, false, false]);
  });

  it("treats a missing `values` the same way", () => {
    mount(
      { ChooseDigimonSumCapped: { options: [10, 11], dp_cap: 7, axis: "PrintedPlayCost" } } as unknown as DecisionKind,
      boardView,
    );
    expect(host.textContent).not.toContain("play.decision.sumValue");
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, false]);
  });

  it("holds for a zone-card sum-capped pick too", () => {
    mount({ ChooseCardsSumCapped: { options: ["BT1-010", "BT1-011"], values: [], cap: 4 } });
    expect(host.textContent).not.toContain("play.decision.sumValue");
    expect(optionTiles().map((b) => b.disabled)).toEqual([false, false]);
  });
});

describe("a step without an axis is labelled as the DP cap it always was", () => {
  it("falls back to the DP unit instead of printing a raw key", () => {
    mount({ ChooseDigimonSumCapped: { options: [10], values: [3000], dp_cap: 4000 } } as unknown as DecisionKind, boardView);
    expect(host.textContent).toContain("play.decision.sumCapDp");
    expect(host.textContent).toContain("play.decision.sumValueDp");
    expect(host.textContent).not.toContain("play.decision.sumCapundefined");
  });

  // The other direction: a NEWER engine may add an axis before this client has a unit for it.
  // Guarding only the missing field lets that lookup return `undefined` and the cap line print
  // `play.decision.sumCapundefined`; the guard has to sit on the lookup's result.
  it("falls back to the DP unit for an axis this client does not know", () => {
    mount(
      { ChooseDigimonSumCapped: { options: [10], values: [3], dp_cap: 7, axis: "SomethingNew" as unknown as SumAxis } },
      boardView,
    );
    expect(host.textContent).toContain("play.decision.sumCapDp");
    expect(host.textContent).not.toContain("play.decision.sumCapundefined");
  });
});

describe("the cap line is set like the badges", () => {
  it("formats the total and the cap with digit grouping, as the badges already do", () => {
    mount({ ChooseDigimonSumCapped: { options: [10, 11], values: [12000, 3000], dp_cap: 15000, axis: "Dp" } }, boardView);
    act(() => optionTiles()[0].click());
    expect(host.textContent).toContain('play.decision.sumCapDp({"sum":"12,000","cap":"15,000"})');
    expect(host.textContent).toContain('play.decision.sumValueDp({"value":"12,000"})');
  });

  it("is mono + tabular so the figures hold still while the total changes", () => {
    mount({ ChooseDigimonSumCapped: { options: [10], values: [3], dp_cap: 7, axis: "PrintedPlayCost" } }, boardView);
    const hint = host.querySelector("p.dlg-hint");
    expect(hint?.classList.contains("stat")).toBe(true);
  });
});


describe("mixed-source budget and count", () => {
  it("groups hand and both players' trash while retaining one shared cap", () => {
    mount({ ChooseCardsSumCapped: {
      options: ["A", "B", "A"], values: [3, 5, 3], cap: 8,
      zones: ["Hand", "Trash", "Trash"], owners: [0, 0, 1],
    } });
    const sections = [...host.querySelectorAll(".pick-section")];
    expect(sections).toHaveLength(3);
    expect(sections[0].getAttribute("aria-label")).toContain("play.you");
    expect(sections[2].getAttribute("aria-label")).toContain("play.opponent");
    act(() => optionTiles()[0].click());
    act(() => optionTiles()[1].click());
    expect(optionTiles()[2].disabled).toBe(true);
    expect(host.textContent).toContain('"sum":"8"');
  });

  it("requires the complete count even when a smaller set fills the exact sum", () => {
    mount({ ChooseCardsSumCapped: {
      options: ["A", "ZERO", "B"], values: [3, 0, 5], cap: 8, min_total: 8,
      min_count: 3, max_count: 3,
    } });
    const confirm = () => [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "play.decision.confirm")!;
    act(() => optionTiles()[0].click());act(() => optionTiles()[2].click());
    expect(confirm().disabled).toBe(true);
    act(() => optionTiles()[1].click());expect(confirm().disabled).toBe(false);
    expect(host.textContent).not.toContain("play.decision.decline");
  });

  it("bars extra zero-cost cards when the card count is full", () => {
    mount({ ChooseCardsSumCapped: {
      options: ["A", "B"], values: [0, 0], cap: 8, min_count: 1, max_count: 1,
    } });
    act(() => optionTiles()[0].click());expect(optionTiles()[1].disabled).toBe(true);
    act(() => optionTiles()[0].click());expect(optionTiles()[1].disabled).toBe(false);
  });
});


describe("required field sum selections and optional processing", () => {
  it("requires a card on every field axis and keeps the whole optional step skippable", () => {
    for (const axis of ["Dp", "PrintedPlayCost", "Level"] as const) {
      const selection = { ChooseDigimonSumCapped: { options: [10], values: [3], dp_cap: 7, axis } };
      mount(selection, boardView);
      expect([...host.querySelectorAll("button")].some(b => b.textContent === "play.decision.decline")).toBe(false);
      expect(host.querySelector<HTMLButtonElement>("button.btn-accent")?.disabled).toBe(true);
      act(() => optionTiles()[0].click());
      expect(host.querySelector<HTMLButtonElement>("button.btn-accent")?.disabled).toBe(false);
      mount({ Optional: { selection } }, boardView);
      expect([...host.querySelectorAll("button")].some(b => b.textContent === "play.decision.decline")).toBe(true);
      expect([...host.querySelectorAll("button")].some(b => b.textContent === "play.decision.chooseNone")).toBe(false);
    }
  });
});
