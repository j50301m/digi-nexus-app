// @vitest-environment jsdom
// Choosing a digivolution card from someone else's pile: the face-down positions are candidates
// like any other (§4-3-2), but the chooser may not identify them (§4-7-9/10 — only the owner may
// look). The engine marks those options `hidden` and sends the placeholder `"?"` in their place,
// so the window must draw a card BACK with the position it is offering — never the placeholder
// as if it were a card number — and the tile must stay selectable: the player is choosing a
// position, not a card.
//
// This mounts the WHOLE `DecisionModal` from a `DecisionKind`, not the pick component with a
// hand-fed option list: what the branch PASSES is the thing under test.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Answer, Decision, DecisionKind, PlayerView } from "../../types";

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    t: (k: string, o?: Record<string, unknown>) => (o && o.n !== undefined ? `${k}#${String(o.n)}` : k),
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

const optionTiles = () => [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")];
const sectionTitles = () => [...host.querySelectorAll(".pick-section__title")].map((e) => e.textContent);
const ordinalsOf = () => optionTiles().map((el) => el.querySelector(".opt-ordinal")?.textContent);

// Two hosts on the board: a Digimon (whose pile is digivolution cards) and a Tamer (whose pile
// is not, §4-3-2/§4-8). `iidTop` + `cards` are how the window resolves a `piles` iid to a name
// and a card type, exactly as the board feeds it.
const CARDS = {
  "EX9-031": { name: "Etemon", colors: ["yellow"], card_type: "Digimon" },
  "BT25-088": { name: "Kyo Sawashiro", colors: ["yellow"], card_type: "Tamer" },
} as unknown as Record<string, never>;
const IID_TOP = new Map([
  [7, "EX9-031"],
  [9, "BT25-088"],
]);

function mount(kind: DecisionKind, onAnswer: (a: Answer) => void = () => {}) {
  const decision: Decision = {
    chooser: 0,
    kind,
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() =>
    root.render(
      <DecisionModal
        decision={decision}
        cards={CARDS}
        iidTop={IID_TOP}
        view={view}
        onAnswer={onAnswer}
        disabled={false}
        resolving={false}
      />,
    ),
  );
}

describe("a pick offering a card the chooser may not identify", () => {
  it("draws the hidden option as a selectable card back named by its position", () => {
    const answers: Answer[] = [];
    // The engine lists an instance's pile bottom first, so option 0 is position #1 (the bottom).
    // Here #1 and #3 are face down; #2 is a face-up card the chooser can read.
    mount(
      {
        ChooseCards: {
          options: ["?", "BT1-010", "?"],
          min: 1,
          max: 1,
          hidden: [true, false, true],
          piles: [7, 7, 7],
        },
      },
      (a) => answers.push(a),
    );

    const tiles = optionTiles();
    expect(tiles).toHaveLength(3);
    // The placeholder never reaches the screen as a card number; the position does — on the
    // tile's number badge, and in its accessible name, because a truncated label would drop it.
    expect(host.textContent).not.toContain("?");
    expect(tiles[0]?.textContent).toContain("play.decision.facedownDigivolution");
    // EVERY tile of a pile pick is numbered, face-down or not — the window and the inspector are
    // the same list, and the wording is the inspector's ("Source n", #1 = the bottom) so a player
    // told to trash the bottom card can line the two up. A bare digit named nothing.
    expect(ordinalsOf()).toEqual(["1", "2", "3"]);
    // One host ⇒ a flat grid, no section headers.
    expect(sectionTitles()).toHaveLength(1);
    expect(tiles[0]?.getAttribute("aria-label")).toContain("play.inspect.source#1 · play.decision.facedownDigivolution");
    expect(tiles[1]?.getAttribute("aria-label")).toContain("play.inspect.source#2 · BT1-010");
    // Card backs for the hidden ones, the ordinary art slot for the visible one.
    expect(tiles[0]?.querySelector(".opt-art__back")).not.toBeNull();
    expect(tiles[2]?.querySelector(".opt-art__back")).not.toBeNull();
    expect(tiles[1]?.querySelector(".opt-art__back")).toBeNull();

    // Selectable: clicking marks it, and confirming answers with its index.
    expect(tiles[0]?.disabled).toBe(false);
    flushSync(() => tiles[0]?.click());
    expect(optionTiles()[0]?.classList.contains("is-sel")).toBe(true);
    const confirm = [...host.querySelectorAll<HTMLButtonElement>("button")].find((b) =>
      b.textContent?.includes("play.decision.confirm"),
    );
    expect(confirm?.disabled).toBe(false);
    flushSync(() => confirm?.click());
    expect(answers).toEqual([{ Indices: [0] }]);
  });

  it("an all-visible pick is untouched — no backs, real card names", () => {
    // `hidden` is absent on every pick that has nothing to hide; the branch must not start
    // drawing backs for them.
    mount({ ChooseCards: { options: ["BT1-010", "BT1-011"], min: 1, max: 1 } });
    const tiles = optionTiles();
    expect(tiles).toHaveLength(2);
    expect(host.querySelector(".opt-art__back")).toBeNull();
    expect(tiles[0]?.textContent).toContain("BT1-010");
    // Not a pile: an ordinary zone pick numbers nothing (its tiles are cards, not positions).
    expect(host.querySelector(".opt-ordinal")).toBeNull();
  });
});

describe("a pile pick", () => {
  it("numbers each host's cards from ITS OWN bottom, under a section named for that host", () => {
    // "Any 2 digivolution cards among your opponent's Digimon" (EX7-023 / BT14-026 / BT22-077):
    // two cards under #7, one under #9. Numbering straight through the window would call #9's
    // only card "3" — a position that host does not have, and one a "trash the bottom" cost
    // could never mean.
    mount({
      ChooseCards: {
        options: ["BT1-010", "BT1-011", "?"],
        min: 1,
        max: 2,
        hidden: [false, false, true],
        piles: [7, 7, 9],
      },
    });
    expect(sectionTitles()).toEqual(["Etemon #7", "Kyo Sawashiro #9"]);
    expect(ordinalsOf()).toEqual([
      "1",
      "2",
      // A Tamer's pile restarts at 1 AND changes word (§4-8).
      "play.inspect.underCard#1",
    ]);
    // Still one flat answer space: the third tile is option index 2 wherever it is drawn.
    const tiles = optionTiles();
    expect(tiles[2]?.getAttribute("aria-label")).toBe(
      "play.inspect.underCard#1 · play.decision.facedownUnderCard · Kyo Sawashiro #9",
    );
  });

  it("a Tamer host never calls its cards digivolution cards", () => {
    // BT25-088 stores cards face down UNDER the Tamer; nothing there is a digivolution card.
    mount({
      ChooseCards: { options: ["?", "?"], min: 1, max: 1, hidden: [true, true], piles: [9, 9] },
    });
    expect(host.textContent).not.toContain("play.inspect.source");
    expect(host.textContent).not.toContain("play.decision.facedownDigivolution");
    expect(ordinalsOf()).toEqual(["play.inspect.underCard#1", "play.inspect.underCard#2"]);
    expect(optionTiles()[0]?.textContent).toContain("play.decision.facedownUnderCard");
  });

  it("still numbers when nothing is masked — `piles` alone makes it a pile pick", () => {
    // The owner picking from their own pile sees every card's name, so the engine sends no
    // `hidden` at all. The positions are what a bottom-up cost is about, so they still show.
    mount({
      ChooseCards: { options: ["BT1-010", "BT1-010"], min: 1, max: 1, piles: [7, 7] },
    });
    expect(host.querySelector(".opt-art__back")).toBeNull();
    expect(ordinalsOf()).toEqual(["1", "2"]);
  });

  it("a `piles` list that is not parallel to the options numbers nothing", () => {
    // A shorter list would number the wrong tiles; no numbering beats wrong numbering.
    mount({
      ChooseCards: { options: ["BT1-010", "BT1-011"], min: 1, max: 1, piles: [7] },
    });
    expect(host.querySelector(".opt-ordinal")).toBeNull();
    expect(sectionTitles()).toHaveLength(0);
  });
});

it.each([
  { ChooseCards: { options: ["A", "B", "C"], min: 1, max: 3 } },
  { ChooseCards: { options: ["A", "B", "C"], min: 1, max: 3, zones: ["Hand", "Trash", "Hand"] } },
  { ChooseCards: { options: ["A", "B", "C"], min: 1, max: 3, piles: [7, 7, 7] } },
  { ChooseCardsSumCapped: { options: ["A", "B", "C"], values: [1, 1, 1], cap: 3 } },
] satisfies DecisionKind[])("puts click order in the check while preserving original positions: %j", kind => {
  const answers: Answer[] = [];
  mount(kind, answer => answers.push(answer));
  const originalPositions = ordinalsOf();
  const tile = (name: string) => optionTiles().find(el => el.querySelector(".opt-name")?.textContent === name)!;
  const click = (name: string) => flushSync(() => tile(name).click());
  click("C");
  click("A");
  expect(tile("C").querySelector(".opt-check")?.textContent).toBe("✓ 1");
  expect(tile("A").querySelector(".opt-check")?.textContent).toBe("✓ 2");
  expect(tile("A").getAttribute("aria-label")).toContain("play.decision.materialOrderPosition#2");
  expect(ordinalsOf()).toEqual(originalPositions);
  click("C");
  expect(tile("A").querySelector(".opt-check")?.textContent).toBe("✓ 1");
  expect(tile("C").getAttribute("aria-pressed")).toBe("false");
  click("B");
  const confirm = [...host.querySelectorAll<HTMLButtonElement>("button")].find(el => el.textContent === "play.decision.confirm")!;
  flushSync(() => confirm.click());
  expect(answers).toEqual([{ Indices: [0, 1] }]);
});
