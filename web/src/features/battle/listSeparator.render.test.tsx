// @vitest-environment jsdom
// Two rendered list sites outside the feed formatter also join card names: the log's merged
// "N cards suspended" line and the security stack's face-up title. Each is pinned to
// `common.listSeparator` here with a sentinel `t`.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LogEntry, SecurityFaceUp } from "../../types";
import type { CardMap } from "./format";

const SEP = "<sep>";

// `t` echoes every key with its interpolations, except the separator, which answers with a
// sentinel no locale spells: the names can only meet around it by reading that key.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (k: string, o?: Record<string, unknown>) =>
      k === "common.listSeparator"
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
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));

import GameLog from "./GameLog";
import SecurityStack from "./SecurityStack";

const cards = {
  "ST1-03": { number: "ST1-03", name: "Agumon" },
  "ST2-03": { number: "ST2-03", name: "Gabumon" },
} as unknown as CardMap;

const names = `Agumon${SEP}Gabumon`;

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

describe("a log line that lists the cards a run suspended", () => {
  it("joins their names with the UI language's list separator", () => {
    // Two same-direction SuspendChanged events collapse into one "suspended" line.
    const entry = {
      seq: 1,
      turn_count: 0,
      actor: 0,
      action: "AdvancePhase",
      events: [
        { SuspendChanged: { card: { card: "ST1-03" }, suspended: true } },
        { SuspendChanged: { card: { card: "ST2-03" }, suspended: true } },
      ],
    } as unknown as LogEntry;
    flushSync(() => root.render(<GameLog entries={[entry]} cards={cards} iidTop={new Map()} viewer={0} />));
    expect(host.textContent).toContain(`play.event.suspendedMany(cards=${names},count=2)`);
  });
});

describe("a security stack whose title lists its face-up cards", () => {
  it("joins their names with the UI language's list separator", () => {
    const faceup: SecurityFaceUp[] = [
      { from_top: 0, card: "ST1-03" },
      { from_top: 1, card: "ST2-03" },
    ];
    flushSync(() => root.render(<SecurityStack count={5} side="you" faceup={faceup} cards={cards} />));
    const title = host.querySelector(".security")?.getAttribute("title");
    expect(title).toContain(`play.zone.securityFaceUp: ${names}`);
  });
});
