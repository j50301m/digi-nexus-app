// §8-1-2-6: the player picked a digivolution line, the §15-8-5 Would window then took it away,
// and the card went back where it came from. That is a REQUIREMENT that stopped holding — not
// §15-7-2's 「藉由…」 cost going unexecuted — and it used to be said with the cost sentence, on the
// digivolution's TARGET instead of the effect that tried. Both halves are pinned here: the card
// named is the effect's actor, and the sentence is about the digivolution requirement.
import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { ClientEvent } from "../../types";
import { describeEvent, type CardMap } from "./format";
import { createPresentationPlanner, type PresentationCue } from "./presentationPlan";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";

type Bundle = typeof en;

function translate(bundle: Bundle, key: string, opts?: Record<string, unknown>): string {
  const raw = key.split(".").reduce<unknown>((node, part) => (node as Record<string, unknown>)?.[part], bundle);
  const text = typeof raw === "string" ? raw : key;
  return text.replace(/{{(\w+)}}/g, (_m, name: string) => String(opts?.[name] ?? ""));
}

const tFor = (bundle: Bundle) =>
  ((key: string, opts?: Record<string, unknown>) => translate(bundle, key, opts)) as TFunction;

const cards = {
  "BT14-093": { number: "BT14-093", name: "Shining Greymon", effect: "" },
  "BT2-111": { number: "BT2-111", name: "WarGreymon", effect: "" },
} as unknown as CardMap;

const EVENT: ClientEvent = {
  DigivolutionRequirementLost: {
    source: { iid: 7, card: "BT14-093" },
    from: { iid: 9, card: "BT2-111" },
    card: { card: "BT2-111" },
    owner: 0,
  },
};

const line = (bundle: Bundle) =>
  describeEvent(EVENT, { cards, iidTop: new Map(), viewer: 0, t: tFor(bundle), lang: "en" });

describe("a lost digivolution requirement reads as its own fact", () => {
  it("names the effect that tried, and the card that did not arrive", () => {
    const shown = line(en);
    expect(shown.text).toContain("Shining Greymon");
    expect(shown.text).toContain("WarGreymon");
    // The thumbnail is the effect's actor — the old line showed the digivolution's target.
    expect(shown.card).toBe("BT14-093");
  });

  it("says 'digivolution requirements' in each language's official words", () => {
    // The official term, as the four card faces print it (`docs/official-terms.md`).
    expect(line(en).text).toContain("digivolution requirements");
    expect(line(ja).text).toContain("進化条件");
    expect(line(zhHant).text).toContain("進化條件");
    expect(line(zhHans).text).toContain("进化条件");
  });

  it("does not call it a cost", () => {
    // §15-7-2's sentence is a different fact; borrowing its words here is what the player
    // misread. 消耗值 / 费用 is the printed cost field, which nothing here failed to pay.
    expect(line(en).text).not.toContain("cost");
    expect(line(ja).text).not.toContain("処理条件");
    expect(line(zhHant).text).not.toContain("消耗值");
    expect(line(zhHans).text).not.toContain("费用");
  });

  it("gets a spotlight, so the board explains why the card went back", () => {
    const cues = createPresentationPlanner().plan({
      events: [EVENT],
      gated: false,
      viewer: 0,
      viewerOwnsIid: (iid) => iid === 7,
    });
    const spots = cues.filter((c): c is Extract<PresentationCue, { kind: "spotlight" }> => c.kind === "spotlight");
    expect(spots).toHaveLength(1);
    expect(spots[0].events.some((e) => "DigivolutionRequirementLost" in e)).toBe(true);
  });
});
