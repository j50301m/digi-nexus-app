import { expect, it } from "vitest";
import { createInstance } from "i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import hant from "../../locales/zh-Hant.json";
import hans from "../../locales/zh-Hans.json";
import type { ClientEvent } from "../../types";
import { FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import { describeEvent, describeLogAction } from "./format";
import { createPresentationPlanner } from "./presentationPlan";

const declared: ClientEvent = { CardDeclared: { player: 1, card: "TARGET", from: "Hand" } };
const cards = {
  TARGET: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Declared target" },
  CURRENT: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Current replacement" },
  CHILD: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Child responder" },
  HOST: { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Original host" },
};

for (const [lang, bundle] of [["en", en], ["ja", ja], ["zh-Hant", hant], ["zh-Hans", hans]] as const) {
  it(`retains an inspectable cancelled declaration in ${lang} without adding animation`, async () => {
    const locale = createInstance();
    await locale.init({ lng: lang, resources: { [lang]: { translation: bundle } }, interpolation: { escapeValue: false } });
    const context = { cards, iidTop: new Map([[4, "CURRENT"]]), viewer: 0, t: locale.t, lang };
    const line = describeEvent(declared, context);
    expect(line.card).toBe("TARGET");
    expect(line.text).toContain("Declared target");
    expect(line.text).toContain(locale.t("play.zone.hand"));
    expect(line.text).not.toContain("play.event.");
    const action = { Digivolve: { player: 1, hand_idx: 0, target: 4 } };
    const cancelled = describeLogAction(action, 1, { ...context, events: [declared] });
    expect(cancelled.card).toBe("TARGET");
    expect(cancelled.text).not.toContain("Current replacement");
    const resolved = describeLogAction(action, 1, { ...context,
      events: [declared, { Digivolved: { card: { card: "TARGET", iid: 4 }, from: "CURRENT" } }] });
    expect(resolved.text).toContain("Declared target");
    expect(resolved.text).toContain("Current replacement");
    for (const child of [
      { Played: { player: 0, card: { card: "CHILD", iid: 7 } } },
      { Digivolved: { card: { card: "CHILD", iid: 7 } } },
      { LinkAdded: { host: { card: "CURRENT", iid: 4 }, card: { card: "CHILD" } } },
    ]) {
      const nested = describeLogAction(action, 1, { ...context, events: [declared, child] });
      expect(nested.card).toBe("TARGET");
      expect(nested.text).toContain("Declared target");
      expect(nested.text).not.toContain("Current replacement");
      expect(nested.text).not.toContain("Child responder");
      expect(nested.foldEvent).toBeUndefined();
    }
    const responder: ClientEvent = { EffectActivated: { owner: 0, source: { card: "CHILD", iid: 7 }, timing: "Main" } };
    const ownMain: ClientEvent = { EffectActivated: { owner: 1, source: { card: "TARGET" }, timing: "Main" } };
    for (const suffix of [[responder], [responder, ownMain]]) {
      const option = describeLogAction({ UseOption: { player: 1, hand_idx: 0 } }, 1,
        { ...context, events: [declared, ...suffix] });
      expect(option.card).toBe("TARGET");
      expect(option.text).toContain("Declared target");
      expect(option.text).not.toContain("Child responder");
      expect(option.foldEvent).toBeUndefined();
    }
    const sameNameChild = describeLogAction(action, 1, { ...context, events: [declared,
      { CardDeclared: { player: 0, card: "TARGET", from: "Trash" } },
      { Digivolved: { card: { card: "TARGET", iid: 7 } } }] });
    expect(sameNameChild.foldEvent).toBeUndefined();
    const link = describeLogAction({ Link: { player: 1, source: 0, target: 4 } }, 1,
      { ...context, events: [declared, { LinkAdded: { host: { card: "HOST", iid: 4 }, card: { card: "TARGET" } } }] });
    expect(link.card).toBe("HOST");
    expect(link.text).toContain("Original host");
    expect(link.text).not.toContain("Current replacement");
    const plan = createPresentationPlanner().plan({ events: [declared], gated: false, viewer: 0, viewerOwnsIid: () => false });
    expect(plan).toEqual([]);
  });
}
