import { expect, it } from "vitest";
import type { ClientEvent } from "../../types";
import { createPresentationPlanner } from "./presentationPlan";

it.each([false, true])("keeps later same-card=%s effect outcomes off the first activation", (sameCard) => {
  const secondCard = sameCard ? "BT1-023" : "ST1-16";
  const events: ClientEvent[] = [
    { EffectActivated: { source: { iid: 1, card: "BT1-023" }, owner: 0, timing: "OnPlay" } },
    { Deleted: { card: { iid: 3, card: "ST1-03" }, cause: "Effect", by: "BT1-023" } },
    { EffectActivated: { source: { iid: 2, card: secondCard }, owner: 0, timing: "OnPlay" } },
    { Deleted: { card: { iid: 4, card: "ST1-04" }, cause: "Effect", by: secondCard } },
  ];
  const cues = createPresentationPlanner().plan({ events, gated: false, viewer: 0, viewerOwnsIid: () => true });
  const activations = cues.filter(c => c.kind === "spotlight" && c.events.some(e => "EffectActivated" in e));
  expect(activations).toHaveLength(2);
  const first = activations[0];
  if (first.kind !== "spotlight") throw Error("no spotlight");
  expect(first.events.filter(e => "Deleted" in e)).not.toContain(events[3]);
});

it("names only the matching host as an OnDeletion trigger", () => {
  const events: ClientEvent[] = [
    { Deleted: { card: { iid: 10, card: "ST6-03" }, cause: "Battle" } },
    { Deleted: { card: { iid: 11, card: "ST1-03" }, cause: "Battle" } },
    { EffectActivated: { source: { iid: 10, card: "ST6-01" }, owner: 0, timing: "OnDeletion" } },
  ];
  const cues = createPresentationPlanner().plan({ events, gated: false, viewer: 0, viewerOwnsIid: () => true });
  const spot = cues.find(c => c.kind === "spotlight");
  expect(spot?.kind === "spotlight" ? spot.events.filter(e => "Deleted" in e) : []).toEqual([events[0]]);
});
it("retains an unambiguous effect outcome within its own verified stage", () => {
  const events: ClientEvent[] = [
    { EffectActivated: { source: { iid: 1, card: "BT1-023" }, owner: 0, timing: "OnPlay" } },
    { Deleted: { card: { iid: 3, card: "ST1-03" }, cause: "Effect", by: "BT1-023" } },
  ];
  const cues = createPresentationPlanner().plan({ events, gated: false, viewer: 0, viewerOwnsIid: () => true, stampOf: () => 2 });
  const spot = cues.find(c => c.kind === "spotlight");
  expect(spot?.kind === "spotlight" ? spot.events : []).toEqual(events);
});
