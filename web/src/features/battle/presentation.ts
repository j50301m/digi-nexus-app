import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { PresentationCue, PresentationChannel } from "./presentationPlan";
import { trace } from "./presentationTrace";

/** One cue in a trace line: enough to tell WHICH cue this is without dumping its events. */
function label(cue: PresentationCue): string {
  if (cue.kind === "cutin") return `#${cue.id} cutin:${cue.fire.key}/${cue.fire.side}`;
  if (cue.kind === "attack-line") return `#${cue.id} line`;
  if (cue.kind === "spotlight")
    return `#${cue.id} spotlight[${cue.keyword ? "kw" : cue.events.map((e) => Object.keys(e)[0]).join(",")}]`;
  return `#${cue.id} move[${cue.events.map((e) => Object.keys(e)[0]).join(",")}]`;
}

interface PresentationSnapshot {
  active: PresentationCue[];
  pending: PresentationCue[];
  stageId: number | null;
  stage: number | undefined;
}

interface StoredCue {
  cue: PresentationCue;
  active: boolean;
}

/** Framework-free runner kept separate from the hook so ordering is directly testable. */
export function createPresentationRunner(
  onChange: (snapshot: PresentationSnapshot) => void = () => {},
) {
  const cues = new Map<number, StoredCue>();
  let waiters: (() => void)[] = [];
  let paused = false;
  let stage: { value: number | undefined; id: number } | null = null;
  let nextStage = 1;

  const publish = () => {
    const pending = Array.from(cues.values());
    onChange({
      active: pending.filter((entry) => entry.active).map((entry) => entry.cue),
      pending: pending.map((entry) => entry.cue),
      stageId: stage?.id ?? null,
      stage: stage?.value,
    });
  };

  const flushIdle = () => {
    if (cues.size > 0) return;
    const pending = waiters;
    waiters = [];
    pending.forEach((resolve) => resolve());
  };

  const pump = () => {
    if (stage && !Array.from(cues.values()).some(entry => entry.cue.stage === stage?.value)) stage = null;
    if (!stage && !paused && cues.size > 0) stage = { value: cues.values().next().value?.cue.stage, id: nextStage++ };
    const reserved = new Set<PresentationChannel>();
    cues.forEach((entry) => {
      if (entry.active) reserved.add(entry.cue.channel);
    });
    for (const entry of cues.values()) {
      if (!stage || entry.cue.stage !== stage.value || entry.active || reserved.has(entry.cue.channel)) continue;
      // The oldest pending cue reserves its channel even while a predecessor is running.
      // Otherwise a later ready cue can overtake it and reverse the event order.
      reserved.add(entry.cue.channel);
      if (entry.cue.after.some((id) => cues.has(id))) continue;
      entry.active = true;
      trace("cue", `start ${label(entry.cue)}`);
    }
    publish();
    flushIdle();
  };

  const enqueue = (next: PresentationCue[]) => {
    if (next.length > 0) {
      trace(
        "cue",
        `enqueue ${next.map((c) => `${label(c)}${c.after.length ? `<-${c.after.join("/")}` : ""}`).join("  ")}`,
      );
    }
    for (const cue of next) {
      if (!cues.has(cue.id)) cues.set(cue.id, { cue, active: false });
    }
    pump();
  };

  const complete = (id: number) => {
    if (!cues.delete(id)) return;
    trace("cue", `done  #${id}  (${cues.size} left)`);
    pump();
  };

  const cancel = () => {
    if (cues.size === 0) return;
    trace("cue", `CANCEL ${cues.size} cue(s) dropped`);
    cues.clear();
    stage = null;
    publish();
    flushIdle();
  };

  const waitIdle = () =>
    new Promise<void>((resolve) => {
      if (cues.size === 0) resolve();
      else waiters.push(resolve);
    });

  // WHICH cues are outstanding, synchronously — deliberately not the React snapshot: cues
  // enqueued in a layout effect are live here immediately, while `snapshot` still shows the
  // pre-enqueue state until the re-render lands. The board advances to the newest board no
  // outstanding cue still has to explain, and reading that off the snapshot would release a
  // board in the very commit its own cue was enqueued.
  const pendingIdsNow = () => Array.from(cues.keys());

  const setPaused = (next: boolean) => {
    if (paused === next) return;
    paused = next;
    pump();
  };

  return { enqueue, complete, cancel, waitIdle, pendingIdsNow, setPaused };
}

/** One match-scoped runner. It is the only owner of cross-renderer ordering: cues become
 * active after every predecessor has completed and their visual channel is free.
 *
 * Deliberately NOT a `PresentationGate`: that interface also carries the plan-ack, which only
 * the VIEW can answer (the runner cannot know whether a push has been turned into cues yet).
 * MatchView owns the ack and hands both out together. */
export function usePresentation(paused = false): {
  active: PresentationCue[];
  pending: PresentationCue[];
  enqueue: (cues: PresentationCue[]) => void;
  complete: (id: number) => void;
  cancel: () => void;
  waitIdle: () => Promise<void>;
  pendingIdsNow: () => number[];
  stageId: number | null;
  stage: number | undefined;
} {
  const [snapshot, setSnapshot] = useState<PresentationSnapshot>({
    active: [],
    pending: [],
    stageId: null,
    stage: undefined,
  });
  const runner = useRef<ReturnType<typeof createPresentationRunner> | null>(null);
  if (runner.current == null) runner.current = createPresentationRunner(setSnapshot);

  useLayoutEffect(() => { runner.current?.setPaused(paused); }, [paused]);
  useEffect(() => () => runner.current?.cancel(), []);

  return { ...snapshot, ...runner.current };
}
