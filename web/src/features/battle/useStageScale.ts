// Uniform fit-scale for the battle stage: the stage lays out at its natural (width-driven)
// size and this hook scales it down so the whole table fits `.board-fit`'s height — the
// short-viewport answer that CSS alone can't express (a scale factor needs the content's
// natural size). Imperative on purpose: the factor is written straight to the element's
// `--stage-scale` var (and mirrored in a ref for the dnd modifier), so window resizes and
// board reflows never re-render the board tree.
import { useCallback, useLayoutEffect, useRef } from "react";

/** The uniform scale that fits `natural` into `avail`, or `null` when either has not been laid
 * out yet.
 *
 * A zero measurement used to produce a scale of 0 — a board scaled out of existence — and
 * nothing re-derived it: the observer fire that would correct it can land inside the drag/cut-in
 * freeze, which defers to a `reapply` only a drag-end calls, so the 0 became permanent. Measured
 * at 375px: `--stage-scale: 0` with the correct value 687/865 = 0.79. There is no legitimate
 * scale of 0, so refuse to derive one and leave the last good value (1 by default) in place. */
export function fitScale(avail: number, natural: number): number | null {
  if (avail <= 0 || natural <= 0) return null;
  return Math.min(1, avail / natural);
}

export function useStageScale() {
  const stageRef = useRef<HTMLDivElement | null>(null);
  const scaleRef = useRef(1);
  const pendingFitResizeRef = useRef(false);
  // While a drag is in flight the fit-scale is FROZEN — a mid-drag board change
  // (a bot push landing, the cost-preview readout growing) would otherwise rescale the
  // whole table under the pointer: the dragged card's base position shifts and dnd-kit's
  // accumulated delta is re-divided by the new scale, so the card drifts off the cursor.
  const frozenRef = useRef(false);
  const applyRef = useRef<() => void>(() => undefined);

  useLayoutEffect(() => {
    const stage = stageRef.current;
    const fit = stage?.parentElement; // `.board-fit` — the definite-height flex slot
    if (!stage || !fit) return;
    const apply = () => {
      if (frozenRef.current) return; // deferred to the drag-end reapply
      // offsetHeight is the LAYOUT height — unaffected by the transform this writes, so
      // there is no measure→scale feedback loop.
      const s = fitScale(fit.clientHeight, stage.offsetHeight);
      if (s == null) return;
      // Deadband: a sub-0.4% change is an imperceptible zoom but a very visible JITTER
      // when something oscillates the stage height by a few px (subpixel reflows, hover
      // side effects). Hold the applied scale until the raw value moves meaningfully —
      // worst case the stage runs ~0.4% (≈3px) past the box, far below the wobble this
      // suppresses. Real changes (row wraps, cards played) exceed it and apply as before.
      if (Math.abs(s - scaleRef.current) < 0.004) return;
      scaleRef.current = s;
      stage.style.setProperty("--stage-scale", String(s));
    };
    applyRef.current = apply;
    apply();
    // Content changes are gameplay, not a viewport change. Watching the stage made every
    // attack / phase transition capable of rescaling the entire table after its cut-in.
    // Only the available board box may change the fit scale.
    const ro = new ResizeObserver(() => {
      if (frozenRef.current) {
        pendingFitResizeRef.current = true;
        return;
      }
      apply();
    });
    ro.observe(fit);
    return () => ro.disconnect();
  }, []);

  // During a drag/cut-in, settle only a real board-box resize deferred by the freeze. Gameplay
  // layout changes intentionally never rescale the board mid-match.
  const reapply = useCallback(() => {
    if (!pendingFitResizeRef.current) return;
    pendingFitResizeRef.current = false;
    applyRef.current();
  }, []);

  return { stageRef, scaleRef, frozenRef, reapply };
}
