// §4-3-5: "A Digimon gains the link effects on its link card" — a link card is plugged in
// SIDEWAYS and is never placed under the Digimon, unlike §4-3-3's inherited effects, which come
// "of the digivolution cards placed under it". The engine carries both relations through the same
// `inherited_from` channel, so without the `link` flag every `[Link Effect]` (BT24-036/057/071,
// 66 card files with `ActiveAt::Link`) was worded as a digivolution source — and the detail text
// was fetched from the link card's `inherited_effect`, which link cards do not have.
import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { ClientEvent } from "../../types";
import { describeEvent, type CardMap } from "./format";

// `t` echoes the key, so a link line worded as an inherited one shows up as the wrong key
// rather than as similar-looking English.
const t = ((k: string) => k) as TFunction;

const cards = {
  "BT24-071": { number: "BT24-071", name: "Host", effect: "[On Deletion] host box" },
  // A link card: its `[Link Effect]` box lives in the PRINTED effect, never in the inherited
  // one — the shape of every real link card.
  "BT24-036": {
    number: "BT24-036",
    name: "Link",
    effect_texts: { link: { text: "link box" }, granted: { text: "printed box" } },
    effect: "[On Deletion] printed box\n[Link Effect] [On Deletion] link box",
    inherited_effect: null,
  },
  "BT1-010": { number: "BT1-010", name: "Under", effect_texts: { inherited: { text: "inherited box" }, granted: { text: "printed" } }, effect: "printed", inherited_effect: "inherited box" },
} as unknown as CardMap;

const activated = (over: Record<string, unknown>): ClientEvent =>
  ({
    EffectActivated: {
      source: { iid: 7, card: "BT24-071" },
      owner: 0,
      timing: "OnDeletion",
      ...over,
    },
  }) as unknown as ClientEvent;

const line = (ev: ClientEvent) =>
  describeEvent(ev, { cards, iidTop: new Map(), viewer: 0, t, lang: "en" });

describe("a [Link Effect] is not reported as a digivolution source", () => {
  it("words a link activation with the link key and quotes the link card's PRINTED effect", () => {
    const l = line(activated({ inherited_from: { card: "BT24-036" }, link: true, effect_ref: { card: "BT24-036", id: "link" } }));
    expect(l.text).toContain("play.event.effectLinked");
    expect(l.text).not.toContain("play.event.effectInherited");
    // The `[Link Effect]` box is inside the printed text, never the inherited one.
    expect(l.detail).toContain("link box");
  });

  it("still words a real digivolution-source box as inherited", () => {
    const l = line(activated({ inherited_from: { card: "BT1-010" }, effect_ref: { card: "BT1-010", id: "inherited" } }));
    expect(l.text).toContain("play.event.effectInherited");
    expect(l.text).not.toContain("play.event.effectLinked");
    expect(l.detail).toBe("inherited box");
  });

  it("keeps granted boxes on the granted wording even when the donor is also linkable", () => {
    const l = line(activated({ inherited_from: { card: "BT24-036" }, granted: true, link: true, effect_ref: { card: "BT24-036", id: "granted" } }));
    expect(l.text).toContain("play.event.effectGranted");
  });
});

it("does not guess an effect from the card and timing when its reference is missing", () => {
  expect(line(activated({ inherited_from: { card: "BT24-036" }, link: true })).detail).toBeUndefined();
  expect(line(activated({ effect_ref: { card: "BT24-036", id: "missing" } })).detail).toBeUndefined();
});
