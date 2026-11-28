// The FOURTH provenance channel: `prompt.cause_*`, the "why am I being asked this" side. The
// other three (the log line, the source block, the two pickers) describe the box the chooser's
// own side is resolving; this one describes someone else's, and it carries its own relation
// flags. §4-3-5 ("A Digimon gains the link effects on its link card", Comprehensive Rules) is
// not §4-3-3 ("the inherited effects of the digivolution cards placed under it"), so a
// `[Link Effect]` cause routed through the inherited branch fetches an `inherited_effect` that
// link cards do not have — and through the default branch it gets cropped by timing, which on
// BT24-036/057/071 (an `[On Deletion]` in the printed box AND in the link box) quotes the wrong one.
import { describe, expect, it } from "vitest";
import type { MatchState } from "../../types";
import { causeOf } from "./cause";

const state = (prompt: Record<string, unknown>, events: unknown[] = []): MatchState =>
  ({ decision: { chooser: 0, kind: "YesNo", prompt }, events }) as unknown as MatchState;

const base = { source: "BT24-071", intent: "Target", cause: "BT24-036", cause_owner: 1 };

describe("causeOf reads the causing box's relation", () => {
  it("routes a [Link Effect] cause to the link branch, not the inherited one", () => {
    const c = causeOf(state({ ...base, cause_timing: "OnDeletion", cause_link: true }));
    expect(c).toEqual({ card: "BT24-036", owner: 1, timing: "OnDeletion", link: true });
    expect(c?.inheritedFrom).toBeUndefined();
  });

  it("still routes an inherited cause to the inherited branch", () => {
    const c = causeOf(state({ ...base, cause_timing: "OnDeletion", cause_inherited: true }));
    expect(c).toEqual({ card: "BT24-036", owner: 1, timing: "OnDeletion", inheritedFrom: "BT24-036" });
    expect(c?.link).toBeUndefined();
  });

  it("still routes a granted cause to the granted branch", () => {
    const c = causeOf(state({ ...base, cause_timing: "OnDeletion", cause_granted: true }));
    expect(c).toEqual({ card: "BT24-036", owner: 1, timing: "OnDeletion", granted: true });
    expect(c?.link).toBeUndefined();
  });

  it("leaves a plain printed cause on the timing-cropping default", () => {
    const c = causeOf(state({ ...base, cause_timing: "OnDeletion" }));
    expect(c).toEqual({ card: "BT24-036", owner: 1, timing: "OnDeletion" });
  });

  const activated = (over: Record<string, unknown>) => ({
    EffectActivated: {
      source: { iid: 7, card: "BT24-071" },
      owner: 1,
      timing: "OnDeletion",
      inherited_from: { card: "BT24-036" },
      ...over,
    },
  });

  it("does not reuse a previous inherited effect of the same card", () => {
    const c = causeOf(state(base, [activated({})]));
    expect(c).toEqual({ card: "BT24-036", owner: 1 });
  });

  it("does not reuse a previous granted effect of the same card", () => {
    const c = causeOf(state(base, [activated({ granted: true })]));
    expect(c).toEqual({ card: "BT24-036", owner: 1 });
  });

  // §17-1-3-1: the engine blames ONE card for the 0-DP death but leaves the box unclaimed,
  // because two boxes of that card took the DP (`sole_reducer_box` → `None`). That is an
  // answer, not a gap — the events must not overturn it with the guess this channel replaced.
  it("does not re-guess the box of a rule deletion the engine left unclaimed", () => {
    const c = causeOf(
      state(
        { ...base, cause_cards: ["BT24-036"], cause_deletion: "DpZero" },
        [activated({ link: true })],
      ),
    );
    expect(c).toEqual({ card: "BT24-036", owner: 1 });
  });
});
