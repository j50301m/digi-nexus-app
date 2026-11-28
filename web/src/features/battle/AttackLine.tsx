import { useLayoutEffect, useRef, useState } from "react";
import type { AttackContext } from "../../types";
import { useAnchors } from "./battleAnchors";
import BoardOverlay, { type BoardLine } from "./BoardOverlay";
import type { PresentationCue } from "./presentationPlan";

export default function AttackLine({ pending, mine, job, onComplete, label, speed = 1, reduced }: {
  pending: AttackContext | null;
  mine: boolean;
  job?: Extract<PresentationCue, { kind: "attack-line" }>;
  onComplete: (id: number) => void;
  label: string;
  speed?: number;
  reduced: boolean;
}) {
  const anchors = useAnchors();
  const [flash, setFlash] = useState<number | null>(null);
  const [line, setLine] = useState<BoardLine | null>(null);
  const completed = useRef<number | null>(null);
  const currentJob = useRef(job?.id);
  currentJob.current = job?.id;
  const complete = useRef(onComplete);
  complete.current = onComplete;
  const finish = (id: number) => {
    if (currentJob.current !== id || completed.current === id) return;
    completed.current = id;
    setFlash(null);
    complete.current(id);
  };

  useLayoutEffect(() => {
    setFlash(null);
    if (!job || completed.current === job.id) return;
    if (reduced || !anchors || pending) { finish(job.id); return; }
    setFlash(job.id);
    const timer = window.setTimeout(() => finish(job.id), 1600 / Math.max(speed, 0.25));
    return () => window.clearTimeout(timer);
  }, [job?.id, reduced, anchors, !!pending]); // Speed changes apply to the next cue.

  const attacker = pending?.attacker ?? (flash === job?.id ? job?.attack.attacker : null);
  const target = pending ? pending.target === "Player" ? null : pending.target.Digimon : job?.attack.target;
  const attackMine = pending ? mine : job?.attack.mine;
  const pendingLabel = pending ? label : undefined;
  useLayoutEffect(() => {
    if (!anchors || attacker == null) { setLine(null); return; }
    let frame = 0;
    const measure = () => {
      const from = anchors.getCenter(`inst:${attacker}`);
      const to = anchors.getCenter(target != null ? `inst:${target}` : attackMine ? "sec:opp" : "sec:you");
      const next: BoardLine | null = from && to
        ? { x1: from.x, y1: from.y, x2: to.x, y2: to.y, tone: "danger", label: pendingLabel } : null;
      setLine(previous => previous?.x1 === next?.x1 && previous?.y1 === next?.y1 &&
        previous?.x2 === next?.x2 && previous?.y2 === next?.y2 && previous?.label === next?.label ? previous : next);
      frame = requestAnimationFrame(measure);
    };
    measure();
    return () => cancelAnimationFrame(frame);
  }, [anchors, attacker, target, attackMine, pendingLabel]);

  return <BoardOverlay lines={line ? [line] : []} markerId="attack-line" z={pending ? "z-[55]" : "z-40"} />;
}
