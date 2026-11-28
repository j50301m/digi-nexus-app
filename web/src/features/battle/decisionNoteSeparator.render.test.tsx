// @vitest-environment jsdom
// The reveal note under a decision joins one card's clauses ("also level 6", "already taken")
// with the UI language's clause separator. A full-width semicolon written into the dialog reads
// `A；B` to an English player, so the join is pinned to `common.clauseSeparator` here.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Decision, PlayerView } from "../../types";
import type { CardMap } from "./format";

const SEP = "<sep>";

// `t` echoes every key with its interpolations, except the clause separator, which answers with
// a sentinel no locale spells: the clauses can only meet around it by reading that key.
vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    t: (k: string, o?: Record<string, unknown>) =>
      k === "common.clauseSeparator"
        ? "<sep>"
        : o
          ? `${k}(${Object.entries(o)
              .map(([a, b]) => `${a}=${String(b)}`)
              .join(",")})`
          : k,
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));
vi.mock("./CardInspector", () => ({
  default: () => null,
  NO_LABEL: {},
  useInspector: () => ({ open: () => {}, close: () => {}, subject: null }),
}));
vi.mock("./useInspectGesture", () => ({ useInspectGesture: () => ({}) }));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));

import DecisionModal from "./DecisionModal";

const cards = {
  "ST1-03": { number: "ST1-03", name: "Agumon", effect: "printed" },
  "BT17-068": { number: "BT17-068", name: "Twofold" },
} as unknown as CardMap;

const view = {
  viewer: 0,
  players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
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

describe("a revealed card that carries two notes", () => {
  it("joins them with the UI language's clause separator", () => {
    // A yes/no gate over one revealed card that is both "also level 6" and already taken by an
    // earlier pick: the smallest state with two clauses on one note line.
    const decision = {
      chooser: 0,
      kind: "YesNo",
      prompt: {
        source: "ST1-03",
        timing: "OnDeletion",
        intent: "Target",
        revealed: [{ card: "BT17-068", also_level: 6, taken: true, unavailable: true }],
      },
    } as unknown as Decision;
    flushSync(() =>
      root.render(
        <DecisionModal
          decision={decision}
          cards={cards}
          iidTop={new Map()}
          view={view}
          onAnswer={() => {}}
          disabled={false}
          resolving={false}
        />,
      ),
    );
    const note = host.querySelector("ul.dlg-hint li");
    expect(note?.textContent).toContain(`play.decision.alsoLevel(level=6)${SEP}play.decision.alreadyTaken`);
  });
});
