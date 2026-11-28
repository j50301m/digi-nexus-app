import { useEffect, useState } from "react";

const QUERY = "(prefers-reduced-motion: reduce)";

/** Tracks the user's reduced-motion preference, updating live if it changes.
 *
 * The global base-layer CSS guard (index.css) already neutralizes pure CSS `animation`/`transition`,
 * but JS-driven sequences (the memory-bar motion timeline, cut-in transitions, spotlight timers) run
 * `setTimeout` chains the CSS guard can't reach — those must gate on this hook and snap to the end
 * state instead. */
export function usePrefersReducedMotion(): boolean {
  const [reduced, setReduced] = useState(
    () => typeof window !== "undefined" && window.matchMedia(QUERY).matches,
  );

  useEffect(() => {
    const mq = window.matchMedia(QUERY);
    const onChange = () => setReduced(mq.matches);
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, []);

  return reduced;
}
