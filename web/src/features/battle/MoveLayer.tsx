import { useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { createPortal } from "react-dom";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";
import { useAnchors, type AnchorRect } from "./battleAnchors";
import CardImg from "./CardImg";
import type { CardMap } from "./format";
import { planGhosts, type Ghost, type Side } from "./ghostPlan";
import { trace, TRACING } from "./presentationTrace";
import type { MotionState } from "./motionState";
import type { PresentationCue } from "./presentationPlan";

/** Shake the board stage — the cut-in "impact" idiom (remove + reflow + re-add restarts the
 * animation; the keyframes carry the fit-scale so a scaled board doesn't snap to 100%). */
function shakeStage() {
  const stage = document.querySelector(".stage");
  if (stage instanceof HTMLElement) {
    stage.classList.remove("is-shake");
    void stage.offsetWidth;
    stage.classList.add("is-shake");
  }
}

export function resolveMoveAnchor(
  live: AnchorRect | null,
  previousStep: AnchorRect | null,
  lastKnown: AnchorRect | null,
): AnchorRect | null {
  return live ?? previousStep ?? lastKnown;
}

function handSlot(index: number): AnchorRect | null {
  const slot = document.querySelector<HTMLElement>(`.player-hand .hand-slot[data-hand-index="${index}"]`);
  if (!slot) return null;
  const rect = slot.getBoundingClientRect();
  return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2, w: rect.width, h: rect.height };
}

/** Render runner-released moves and report their current visual ownership. */
export default function MoveLayer({
  job,
  stageId,
  onComplete,
  cards,
  viewer,
  nonce,
  boardSeq,
  motion,
  speed = 1,
  suppressShake,
  onHatching,
  onHandDraw,
  onOppHandDraw,
  onSourceGhosts,
  onPeeledFaces,
  playOriginRef,
  dropDecorative,
}: {
  job?: Extract<PresentationCue, { kind: "move" }> | null;
  onComplete: (id: number) => void;
  stageId?: number | null;
  /** The board has fallen behind: skip the decorative ghosts (bursts, effect rings) and keep
   *  only the ones that carry meaning. */
  dropDecorative?: boolean;
  cards: CardMap;
  viewer: number;
  nonce: number;
  /** The board-stream position the table is CURRENTLY showing. The board no longer
   *  stands still for a whole push — it steps through the boards the engine settled on — so the
   *  "where was everything a moment ago" snapshot has to rotate per board, not per push. A ghost
   *  planned after an advance would otherwise take off from positions two boards stale. */
  boardSeq?: number;
  /** #23: reports which sides currently have an airborne hatch ghost, so BattleTable can hide
   * the resting breeding card under it until it lands. Called with the full current set. */
  onHatching?: (sides: Side[]) => void;
  /** Canonical hand slots still represented by flying cards. */
  onHandDraw?: (indices: readonly number[]) => void;
  /** How many draw ghosts are airborne into the OPPONENT's hand — their count-only row shows
   *  its authoritative size minus these, so the card appears as its ghost arrives. */
  onOppHandDraw?: (count: number) => void;
  /** The airborne ghosts that speak for a live board card, so the board can stop drawing the
   *  tiles they stand in for while they fly. */
  onSourceGhosts?: (airborne: readonly Ghost[]) => void;
  /** Instances whose TOP is airborne (a peel): each reports the face the tile should show
   *  meanwhile, so the peeled card is never on screen twice. */
  onPeeledFaces?: (peels: { iid: number; face: string }[]) => void;
  /** Where the viewer's just-dropped card is being held on screen (BattleTable's drop pin). The
   * next own `Played` ghost starts THERE rather than at the hand row's centre, so the card
   * continues from where it was released instead of jumping back to the hand first. Consumed
   * once — a ref, since the drop happens between renders. */
  playOriginRef?: React.MutableRefObject<AnchorRect | null>;
  /** Verified before/after state and proven arrival identities for this cue. */
  motion?: MotionState;
  speed?: number;
  /** A drag is in flight: skip the high-level board shake (dnd-kit measures rects against
   * a still board — see the hover-lift lesson). */
  suppressShake?: boolean;
}) {
  const anchors = useAnchors();
  const reduced = usePrefersReducedMotion();
  const lease = stageId === undefined ? job?.id ?? null : stageId;
  const [ghosts, setGhosts] = useState<Ghost[]>([]);
  // Synchronous mirror of `ghosts`. The hand mask has to lift in the SAME commit that removes a
  // ghost: reporting it from an effect keyed on `ghosts` lands one commit later, and that commit
  // is a frame in which the ghost has gone and the real card is still masked — the card blinks.
  const liveGhosts = useRef<Ghost[]>([]);
  const publishGhosts = (next: Ghost[]) => {
    liveGhosts.current = next;
    setGhosts(next);
    onHandDrawRef.current?.(next.flatMap(g => !g.settled && g.handIndex != null ? [g.handIndex] : []));
    onOppHandDrawRef.current?.(next.filter((g) => !g.settled && g.oppHandDraw).length);
    onHatchingRef.current?.([
      ...new Set(next.flatMap((g) => g.kind === "hatch" && g.side ? [g.side] : [])),
    ]);
    onSourceGhostsRef.current?.(next.filter((g) => g.sourceIid != null));
    onPeeledFacesRef.current?.(next.flatMap((g) => g.peel ? [g.peel] : []));
  };
  const idRef = useRef(0);
  const jobs = useRef<Map<number, { remaining: number }>>(new Map());
  const finishedJobs = useRef(new Set<number>());
  const pendingByPredecessor = useRef<Map<number, Ghost[]>>(new Map());
  const completedGhosts = useRef<Set<number>>(new Set());
  const onCompleteRef = useRef(onComplete);
  onCompleteRef.current = onComplete;
  // On removal of a ghost, decrement its job; close the job when its last ghost is gone.
  const settleJob = (jobId: number | undefined) => {
    if (jobId == null) return;
    const j = jobs.current.get(jobId);
    if (!j) return;
    j.remaining -= 1;
    if (j.remaining <= 0) {
      jobs.current.delete(jobId);
      finishedJobs.current.add(jobId);
      onCompleteRef.current(jobId);
    }
  };
  // Positions of every anchor at the END of the previous step — so a just-deleted instance
  // (already unregistered from the live registry) can still fly out from where it last was.
  const prevSnap = useRef<Map<string, AnchorRect>>(new Map());
  const stepPrevSnap = useRef<Map<string, AnchorRect>>(new Map());
  const lastNonce = useRef<number | null>(null);
  const lastBoardSeq = useRef<number | null>(null);
  // Fallback cleanup timers (one per spawning step): a backgrounded tab can defer `animationend`,
  // and land/draw ghosts settle at opacity 1 — so without this a stuck ghost would show a
  // duplicate card. Cleared on unmount. Mirrors EventSpotlight's auto-dismiss timer.
  const timers = useRef<number[]>([]);
  const cancelPresentation = () => {
    timers.current.forEach((id) => window.clearTimeout(id));
    timers.current = [];
    jobs.current.clear();
    finishedJobs.current.clear();
    pendingByPredecessor.current.clear();
    completedGhosts.current.clear();
    publishGhosts([]);
  };
  const completeGhost = (g: Ghost) => {
    if (completedGhosts.current.has(g.id) || !liveGhosts.current.some((live) => live.id === g.id)) return;
    trace("ghost", `done  #${g.id} ${g.kind}`);
    completedGhosts.current.add(g.id);
    const retain = g.peel != null || g.kind === "hatch" || (g.sourceIid != null && (g.kind === "leave" || g.kind === "land"));
    publishGhosts(liveGhosts.current.flatMap(current => current.id !== g.id ? [current] : retain ? [{ ...current, settled: true }] : []));
    settleJob(g.jobId);
    const next = pendingByPredecessor.current.get(g.id) ?? [];
    pendingByPredecessor.current.delete(g.id);
    if (next.length === 0) return;
    spawnGhosts(next);
  };
  const spawnGhosts = (next: Ghost[]) => {
    if (next.length === 0) return;
    for (const g of next) {
      trace(
        "ghost",
        `spawn #${g.id} ${g.kind} (${Math.round(g.sx)},${Math.round(g.sy)})->(${Math.round(g.dx)},${Math.round(g.dy)})` +
          ` delay=${g.delay} dur=${g.dur}` +
          (g.sourceIid != null ? ` src=${g.sourceIid}` : "") +
          (g.number ? ` card=${g.number}` : "") +
          (g.handDraw ? " handDraw" : "") +
          (g.oppHandDraw ? " oppHandDraw" : ""),
      );
    }
    publishGhosts([...liveGhosts.current, ...next]);
    next.forEach((g) => {
      timers.current.push(
        window.setTimeout(() => completeGhost(g), g.delay + g.dur + 250),
      );
    });
  };

  useLayoutEffect(() => {
    if (!anchors) return; // can't measure yet — retry when the nonce next advances
    const board = boardSeq ?? null;
    if (lastNonce.current !== nonce || lastBoardSeq.current !== board) {
      stepPrevSnap.current = prevSnap.current;
      prevSnap.current = anchors.snapshot();
      lastNonce.current = nonce;
      lastBoardSeq.current = board;
    }
  }, [anchors, nonce, boardSeq]);

  useLayoutEffect(() => {
    cancelPresentation();
    return cancelPresentation;
  }, [lease, viewer]);

  useLayoutEffect(() => {
    if (!job || !anchors || finishedJobs.current.has(job.id)) return;
    if (reduced) {
      timers.current.forEach(id => window.clearTimeout(id));
      timers.current = [];
      const pending = [...liveGhosts.current, ...Array.from(pendingByPredecessor.current.values()).flat()];
      pendingByPredecessor.current.clear();
      jobs.current.delete(job.id);
      publishGhosts(pending.filter(g => g.peel != null || g.kind === "hatch" ||
        (g.sourceIid != null && (g.kind === "leave" || g.kind === "land"))).map(g => ({ ...g, settled: true })));
      finishedJobs.current.add(job.id);
      onCompleteRef.current(job.id);
      return;
    }
    const evs = job.events;
    // Live position first (present elements: new instances, persistent zones), else the cached
    // previous-step position (removed elements: a deleted instance).
    const rect = (key: string | null): AnchorRect | null =>
      key == null
        ? null
        : key.startsWith("arrival:") ? anchors.getRect(key) : resolveMoveAnchor(
            anchors.getRect(key),
            stepPrevSnap.current.get(key) ?? null,
            anchors.getLastRect(key),
          );
    // The drop pin, consumed ONCE: the first ghost of the viewer's own dragged card starts where
    // the card is actually sitting. Anything later in the push (or a push with no such ghost)
    // falls back to the hand row, and BattleTable drops the pin on the next state anyway.
    const takePlayOrigin = (): AnchorRect | null => {
      const r = playOriginRef?.current ?? null;
      if (playOriginRef && r) playOriginRef.current = null;
      return r;
    };
    // The whole "what does this step look like" decision lives in `ghostPlan` — a pure
    // function of the events plus the measurements taken above, so it can be asked directly.
    // Where every counted/zone anchor actually was when this batch was planned — a wrong-looking
    // take-off point is either a wrong anchor or a wrong choice of anchor, and only the rects
    // tell them apart.
    if (TRACING) {
      for (const key of ["sec:you", "sec:opp", "trash:you", "trash:opp", "deck:you", "deck:opp"]) {
        const r = rect(key);
        if (r) trace("anchor", `${key} centre=(${Math.round(r.x)},${Math.round(r.y)}) size=${Math.round(r.w)}x${Math.round(r.h)}`);
      }
    }
    const { ghosts: planned, shakeAfterLanding } = planGhosts(evs, {
      rect,
      viewer,
      cards,
      handArrivals: motion?.arrivals,
      ownerOf: iid => motion?.owners.get(iid),
      handSlot,
      takePlayOrigin,
      dropDecorative,
      suppressShake,
      nextId: () => idRef.current++,
    });
    if (planned.length > 0) {
      jobs.current.set(job.id, { remaining: planned.length });
      const factor = Math.max(0.25, speed);
      const tagged = planned.map((g) => ({ ...g, sourceSize: g.sourceSize ?? { w: g.w, h: g.h },
        delay: g.delay / factor, dur: g.dur / factor, jobId: job.id }));
      const doSpawn = () => {
        const initial = tagged.filter((g) => g.after == null || completedGhosts.current.has(g.after));
        tagged
          .filter((g) => g.after != null && !completedGhosts.current.has(g.after))
          .forEach((g) => {
            const predecessor = g.after as number;
            const waiting = pendingByPredecessor.current.get(predecessor) ?? [];
            waiting.push(g);
            pendingByPredecessor.current.set(predecessor, waiting);
          });
        spawnGhosts(initial);
        if (shakeAfterLanding != null)
          timers.current.push(
            window.setTimeout(() => {
              shakeStage();
            }, shakeAfterLanding / factor),
          );
      };
      doSpawn();
    } else {
      finishedJobs.current.add(job.id);
      onCompleteRef.current(job.id);
    }
  }, [anchors, job?.id, reduced, lease]); // eslint-disable-line react-hooks/exhaustive-deps

  const onHatchingRef = useRef(onHatching);
  onHatchingRef.current = onHatching;
  const onHandDrawRef = useRef(onHandDraw);
  onHandDrawRef.current = onHandDraw;
  const onOppHandDrawRef = useRef(onOppHandDraw);
  onOppHandDrawRef.current = onOppHandDraw;
  const onSourceGhostsRef = useRef(onSourceGhosts);
  onSourceGhostsRef.current = onSourceGhosts;
  const onPeeledFacesRef = useRef(onPeeledFaces);
  onPeeledFacesRef.current = onPeeledFaces;
  const visibleGeometry = ghosts.some(g => !g.settled || g.kind === "land" || g.kind === "hatch");
  useLayoutEffect(() => {
    if (!anchors || reduced || !visibleGeometry) return;
    let frame = 0;
    let cancelled = false;
    const measure = () => {
      if (cancelled) return;
      const previous = liveGhosts.current;
      if (!previous.some(g => !g.settled || g.kind === "land" || g.kind === "hatch")) return;
      const next = previous.map(g => {
        if (g.settled && g.kind !== "land" && g.kind !== "hatch") return g;
        const from = g.sourceAnchor ? anchors.getRect(g.sourceAnchor) : null;
        const to = g.handIndex != null ? handSlot(g.handIndex)
          : g.destinationAnchor ? anchors.getRect(g.destinationAnchor) : null;
        if (!from && !to) return g;
        const decoration = g.kind === "burst" || g.kind === "glow";
        const w = decoration ? to?.w ?? g.w : g.kind === "lunge" ? from?.w ?? g.sourceSize?.w ?? g.w
          : Math.max(40, Math.min(96, from?.w ?? g.sourceSize?.w ?? g.w, to?.w ?? g.sourceSize?.w ?? g.w));
        const h = decoration ? to?.h ?? g.h : g.kind === "lunge" ? from?.h ?? g.sourceSize?.h ?? g.h : w * 7 / 5;
        const x = from?.x ?? g.sx + g.w / 2;
        const y = from?.y ?? g.sy + g.h / 2;
        const tx = to ? g.kind === "lunge" ? x + 0.42 * (to.x - x) : to.x : g.dx + g.w / 2;
        const ty = to ? g.kind === "lunge" ? y + 0.42 * (to.y - y) : to.y : g.dy + g.h / 2;
        const sx = x - w / 2, sy = y - h / 2, dx = tx - w / 2, dy = ty - h / 2;
        return g.sx === sx && g.sy === sy && g.dx === dx && g.dy === dy && g.w === w && g.h === h
          ? g : { ...g, sx, sy, dx, dy, w, h };
      });
      if (next.some((g, i) => g !== previous[i])) publishGhosts(next);
      if (!cancelled) frame = requestAnimationFrame(measure);
    };
    frame = requestAnimationFrame(measure);
    return () => { cancelled = true; cancelAnimationFrame(frame); };
  }, [anchors, lease, reduced, visibleGeometry]);
  if (reduced || ghosts.length === 0) return null;
  return createPortal(
    <div className="move-layer" aria-hidden="true">
      {ghosts.filter(g => !g.settled || g.kind === "land" || g.kind === "hatch").map((g) => (
        <div
          key={g.id}
          className={`move-ghost move-ghost--${g.kind}`}
          style={
            {
              "--sx": `${g.sx}px`,
              "--sy": `${g.sy}px`,
              "--dx": `${g.dx}px`,
              "--dy": `${g.dy}px`,
              "--w": `${g.w}px`,
              "--h": `${g.h}px`,
              "--delay": `${g.delay}ms`,
              "--dur": `${g.dur}ms`,
            } as CSSProperties
          }
          onAnimationEnd={(e) => {
            if (e.target === e.currentTarget) completeGhost(g);
          }}
        >
          {g.kind === "burst" || g.kind === "glow" ? null : g.flip ? ( // effect rings carry no card body
            // 3D turn: back-face out at start, revealed face out at the end. The turn runs on
            // the INNER carrier so the outer translate/opacity keyframes stay untouched.
            <div className="mg-flip">
              <div className="mg-face">
                <CardImg number={g.flip} cards={cards} cover className="h-full w-full" />
              </div>
              <div className="mg-back card-back" />
            </div>
          ) : g.number ? (
            g.kind === "lunge" && g.lungeRotated ? (
              <div className="mg-lunge-card mg-lunge-card--suspended">
                <CardImg number={g.number} cards={cards} cover className="h-full w-full" />
              </div>
            ) : (
              <CardImg number={g.number} cards={cards} cover className="h-full w-full" />
            )
          ) : (
            <div className="card-back h-full w-full" />
          )}
        </div>
      ))}
    </div>,
    document.body,
  );
}
