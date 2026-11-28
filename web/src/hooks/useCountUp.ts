import { useEffect, useRef, useState } from "react";
import { usePrefersReducedMotion } from "./usePrefersReducedMotion";

/** Animate a numeric display toward `value` (ease-out, ~300ms) whenever it changes — the
 * HUD "rolling counter" for DP and similar stats. First render and reduced-motion show the
 * value directly; `null` (no value) always passes through untouched. */
export function useCountUp(value: number | null): number | null {
  const reduced = usePrefersReducedMotion();
  const [shown, setShown] = useState<number | null>(value);
  const shownRef = useRef<number | null>(value);
  shownRef.current = shown;
  const raf = useRef<number | null>(null);

  useEffect(() => {
    const from = shownRef.current;
    if (raf.current != null) cancelAnimationFrame(raf.current);
    if (value == null || from == null || reduced || from === value) {
      setShown(value);
      return;
    }
    const t0 = performance.now();
    const dur = 300;
    const tick = (t: number) => {
      const p = Math.max(0, Math.min(1, (t - t0) / dur));
      const eased = 1 - (1 - p) * (1 - p);
      setShown(Math.round(from + (value - from) * eased));
      if (p < 1) raf.current = requestAnimationFrame(tick);
    };
    raf.current = requestAnimationFrame(tick);
    return () => {
      if (raf.current != null) cancelAnimationFrame(raf.current);
    };
  }, [value, reduced]);

  return shown;
}
