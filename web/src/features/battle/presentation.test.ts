import { describe, expect, it, vi } from "vitest";
import { createPresentationRunner } from "./presentation";
import type { PresentationCue } from "./presentationPlan";

const move = (id: number, after: number[] = []): PresentationCue => ({
  id,
  kind: "move",
  channel: "board",
  after,
  events: [],
});
const cut = (id: number): PresentationCue => ({
  id,
  kind: "cutin",
  channel: "cutin",
  after: [],
  fire: { key: "attack", style: "slash", side: "you" },
});

describe("presentation runner", () => {
  it("releases a successor only after completion and serializes one channel", () => {
    let active: PresentationCue[] = [];
    const runner = createPresentationRunner((next) => {
      active = next.active;
    });
    runner.enqueue([move(1), move(2, [1]), move(3)]);
    expect(active.map((cue) => cue.id)).toEqual([1]);
    runner.complete(1);
    expect(active.map((cue) => cue.id)).toEqual([2]);
    runner.complete(2);
    expect(active.map((cue) => cue.id)).toEqual([3]);
  });

  it("cancels pending work and resolves idle waiters", async () => {
    vi.stubGlobal("requestAnimationFrame", (_cb: FrameRequestCallback) => {
      return 1;
    });
    const runner = createPresentationRunner();
    runner.enqueue([move(1)]);
    const idle = runner.waitIdle();
    runner.cancel();
    await expect(idle).resolves.toBeUndefined();
    vi.unstubAllGlobals();
  });

  it("does not publish another empty snapshot when cancellation is already complete", () => {
    const publish = vi.fn();
    const runner = createPresentationRunner(publish);
    runner.cancel();
    expect(publish).not.toHaveBeenCalled();
    runner.enqueue([move(1), move(2, [1])]);
    runner.cancel();
    expect(publish.mock.lastCall?.[0]).toEqual({ active: [], pending: [], stageId: null, stage: undefined });
    publish.mockClear();
    runner.complete(1);
    runner.cancel();
    expect(publish).not.toHaveBeenCalled();
  });

  it("does not let a later cue overtake a blocked cue on the same channel", () => {
    let active: PresentationCue[] = [];
    const runner = createPresentationRunner((next) => {
      active = next.active;
    });
    runner.enqueue([cut(9), move(1, [9]), move(2)]);
    expect(active.map((cue) => cue.id)).toEqual([9]);
    runner.complete(9);
    expect(active.map((cue) => cue.id)).toEqual([1]);
  });
});
