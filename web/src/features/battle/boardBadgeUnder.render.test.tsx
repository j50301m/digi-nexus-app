// @vitest-environment jsdom
// The board tile's pile badge counts one thing and NAMES two.
//
// A field instance has one ordered pile, and a Tamer's stored face-down cards are slots of it
// like any digivolution card. But §4-3-2/§4-8 only call the cards under a DIGIMON digivolution
// cards; under a Tamer they are "cards under this card" (BT25-088 「このテイマーの下」). The badge
// used to say 進化元卡 over every pile, which told a Kyo Sawashiro player their stored cards were
// something they are not — and something no card text would ever let them spend as such. The
// inspector already makes this distinction; the tile has to agree with it.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CardDisplay, InstanceView, StackSlotView } from "../../types";
import type { CardMap } from "./format";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (k: string) => k, i18n: { language: "en" } }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));
vi.mock("@dnd-kit/core", () => ({
  useDraggable: () => ({ setNodeRef: () => {}, listeners: {}, attributes: {}, transform: null }),
  useDroppable: () => ({ setNodeRef: () => {}, isOver: false }),
}));

const { default: InstanceCard } = await import("./InstanceCard");

const up = (card: string): StackSlotView => ({ card, face_down: false });
const down = (card?: string): StackSlotView => ({ card, face_down: true });

const inst = (slots: StackSlotView[]): InstanceView => ({
  iid: 1,
  suspended: false,
  played_this_turn: false,
  stack: { Visible: { stack: slots } },
  links: { Visible: [] },
  effective_dp: null,
  modifiers: [],
});

const card = (card_type: string): CardDisplay => ({ name: card_type, colors: ["red"], card_type });
const CARDS: CardMap = {
  "ST1-07": card("Digimon"),
  "ST1-12": card("Tamer"),
  "ST1-13": card("Option"),
};

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  // jsdom ships no matchMedia; the DP counter asks it for reduced-motion on every mount.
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

function mount(slots: StackSlotView[]) {
  flushSync(() =>
    root.render(
      <InstanceCard inst={inst(slots)} cards={CARDS} owner="you" onInspect={() => {}} />,
    ),
  );
  return host.querySelector(".bc-badge-evo");
}

describe("the pile badge on a board tile", () => {
  it("names a Digimon's pile digivolution cards", () => {
    const badge = mount([down("ST1-13"), up("ST1-12"), up("ST1-07")]);
    expect(badge?.textContent).toBe("2");
    expect(badge?.getAttribute("title")).toBe("play.badge.digivolution");
  });

  it("names a Tamer's stored cards cards-under-this-card, not digivolution cards", () => {
    // Kyo Sawashiro's board: two cards placed face down under the Tamer (BT25-088).
    const badge = mount([down(), down(), up("ST1-12")]);
    expect(badge?.textContent).toBe("2");
    expect(badge?.getAttribute("title")).toBe("play.badge.under");
  });

  it("an Option's pile reads the same way — a digivolution card sits under a Digimon", () => {
    const badge = mount([down(), up("ST1-13")]);
    expect(badge?.getAttribute("title")).toBe("play.badge.under");
  });

  it("a face-down top falls back to the digivolution wording, the only count the engine names", () => {
    // §17-1-2-2 leaves a face-down top mid-processing: nothing says what the pile is, and the
    // Digimon case is the one the board's own count is about.
    const badge = mount([up("ST1-07"), down()]);
    expect(badge?.getAttribute("title")).toBe("play.badge.digivolution");
  });
});
