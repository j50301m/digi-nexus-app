// Every feed line that lists cards, colours or changes joins them with the UI language's list
// separator. A battle-only copy of that punctuation drifts from the key every other list reads,
// so each list site is pinned to `common.listSeparator` here.
import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { ClientEvent } from "../../types";
import { describeEvent, type CardMap } from "./format";

const SEP = "<sep>";

// `t` echoes every key with its interpolations, except the separator, which answers with a
// sentinel no locale spells: the parts can only meet around it by reading that key.
const t = ((k: string, o?: Record<string, unknown>) =>
  k === "common.listSeparator"
    ? SEP
    : o
      ? `${k}(${Object.entries(o)
          .map(([a, b]) => `${a}=${String(b)}`)
          .join(",")})`
      : k) as unknown as TFunction;

const cards = {
  "ST1-03": { number: "ST1-03", name: "Agumon" },
  "ST2-03": { number: "ST2-03", name: "Gabumon" },
} as unknown as CardMap;

const two = ["ST1-03", "ST2-03"];
const names = `Agumon${SEP}Gabumon`;

/** One fixture per list site: the event, and the two parts the separator must sit between. */
const sites: { site: string; ev: unknown; joined: string }[] = [
  { site: "revealed", ev: { Revealed: { player: 0, cards: two } }, joined: names },
  { site: "stackTrashed", ev: { StackTrashed: { card: { card: "ST1-03" }, cards: two } }, joined: names },
  { site: "securityRevealedAll", ev: { SecurityRevealedAll: { player: 0, cards: two } }, joined: names },
  {
    site: "cardInfoColors",
    ev: { CardInfoChanged: { card: { card: "ST1-03" }, colors: ["Red", "Blue"] } },
    joined: `color.red(defaultValue=Red)${SEP}color.blue(defaultValue=Blue)`,
  },
  {
    site: "cardInfoChanged",
    ev: { CardInfoChanged: { card: { card: "ST1-03" }, name: "Renamed", dp: 1000 } },
    joined: `play.event.cardInfoName(name=Renamed)${SEP}play.event.cardInfoDp(dp=1000)`,
  },
  { site: "movedCards", ev: { Moved: { player: 0, from: "Hand", to: "Trash", cards: two } }, joined: names },
];

describe("a feed line that lists two things", () => {
  for (const { site, ev, joined } of sites) {
    it(`${site}: joins them with the UI language's list separator`, () => {
      const line = describeEvent(ev as ClientEvent, { cards, iidTop: new Map(), viewer: 0, t, lang: "en" });
      expect(line.text).toContain(joined);
    });
  }
});
