import { expect, it } from "vitest";
import type { ClientEvent } from "../../types";
import { createPresentationPlanner, type PresentationCue } from "./presentationPlan";
import { createPresentationRunner } from "./presentation";

function harness() {
  let active: PresentationCue[] = [];
  const planner = createPresentationPlanner();
  const runner = createPresentationRunner(next => { active = next.active; });
  const plan = (events: ClientEvent[], stampOf: (event: ClientEvent) => number) =>
    planner.plan({ events, gated: false, viewer: 0, viewerOwnsIid: () => true, stampOf });
  return { runner, plan, get active() { return active; } };
}

const draw: ClientEvent = { Drew: { player: 0, n: 1 } };
const engage: ClientEvent = { KeywordActivated: { attack_id: 7, card: { iid: 7, card: "EX12-060" }, keyword: "Engage" } };

it.each([false, true])("only permits concurrent channels within one verified stage (same=%s)", same => {
  const h = harness();
  h.runner.enqueue(h.plan([draw, engage], e => same || e === draw ? 2 : 3));
  expect(h.active.some(cue => cue.kind === "move")).toBe(true);
  expect(h.active.some(cue => cue.kind === "spotlight")).toBe(same);
  if (!same) {
    h.runner.complete(h.active[0].id);
    expect(h.active.map(cue => cue.kind)).toEqual(["spotlight"]);
  }
});

it("keeps a later stage behind a move from an earlier delivery", () => {
  const h = harness();
  h.runner.enqueue(h.plan([draw], () => 2));
  const first = h.active[0].id;
  h.runner.enqueue(h.plan([engage], () => 3));
  expect(h.active.map(cue => cue.stamp)).toEqual([2]);
  h.runner.complete(first);
  expect(h.active.map(cue => cue.stamp)).toEqual([3]);
});

it("pauses only after the entire current stage and resumes the next stage once", () => {
  const h = harness();
  h.runner.enqueue(h.plan([draw, engage], () => 2));
  h.runner.enqueue(h.plan([draw], () => 3));
  expect(h.active).toHaveLength(2);
  h.runner.setPaused(true);
  const ids = h.active.map(cue => cue.id);
  h.runner.complete(ids[0]);
  expect(h.active.map(cue => cue.id)).toEqual([ids[1]]);
  h.runner.complete(ids[1]);
  expect(h.active).toHaveLength(0);
  expect(h.runner.pendingIdsNow()).toHaveLength(1);
  h.runner.setPaused(false);
  expect(h.active.map(cue => cue.stage)).toEqual([3]);
  const nextId = h.active[0].id;
  h.runner.complete(ids[0]);
  expect(h.active[0].id).toBe(nextId);
});

it("keeps separate legacy deliveries ordered without inventing intermediate boards", () => {
  const planner = createPresentationPlanner();
  let active: PresentationCue[] = [];
  const runner = createPresentationRunner(next => { active = next.active; });
  const plan = (events: ClientEvent[]) => planner.plan({ events, gated: false, viewer: 0, viewerOwnsIid: () => true });
  runner.enqueue(plan([draw]));
  const first = active[0].id;
  runner.enqueue(plan([engage]));
  expect(active.map(cue => cue.kind)).toEqual(["move"]);
  runner.complete(first);
  expect(active.map(cue => cue.kind)).toEqual(["spotlight"]);
});
