// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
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

it("a breeding Digimon with DP is not presented as summoning sick", () => {
  const card = { ...inst([up("ST1-07")]), effective_dp: 10000, played_this_turn: true };
  flushSync(() => root.render(<InstanceCard inst={card} inBreeding cards={CARDS} owner="you" onInspect={() => {}} />));
  expect(host.querySelector(".board-card")?.classList.contains("is-noattack")).toBe(false);
  expect(host.textContent).toContain("10,000");
  flushSync(() => root.render(<InstanceCard inst={card} cards={CARDS} owner="you" onInspect={() => {}} />));
  expect(host.querySelector(".board-card")?.classList.contains("is-noattack")).toBe(true);
});
