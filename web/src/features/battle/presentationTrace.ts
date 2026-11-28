// A dev-only recorder for what the presentation layer actually did, in order.
//
// Animation defects are reported as "it looked wrong" and diagnosed as "which of these sequences
// is discontinuous" — but the sequences only exist in a real, foreground browser: a backgrounded
// tab never fires `animationend`, so every timing measured there is a watchdog expiring rather
// than a cue finishing. This exists so the person with the real browser can hand over the real
// order. Stripped entirely from production builds.
//
// Usage: play the repro, then in the console — copy(__battleTrace())
//
// `TRACING` folds to `false` in a production build, so the recorder and its globals are gone from
// the bundle. Call sites still EVALUATE their `detail` argument, though — cheap template literals
// are fine, anything that walks state must be wrapped in `if (TRACING)` at the call site (see
// MoveLayer's anchor sweep) or guarded by an actual-change check first (see hiddenInstances).
const MAX = 4000;

interface Entry {
  t: number;
  tag: string;
  detail: string;
}

const entries: Entry[] = [];
let t0: number | null = null;
let truncated = false;

export const TRACING = import.meta.env.DEV;

/** Record one ordered fact. `tag` groups it (cue / ghost / board / cutin); `detail` is free text. */
export function trace(tag: string, detail: string): void {
  if (!TRACING) return;
  if (t0 == null) t0 = performance.now();
  if (entries.length >= MAX) {
    truncated = true;
    return;
  }
  entries.push({ t: Math.round(performance.now() - t0), tag, detail });
}

/** Everything recorded so far, oldest first, as pasteable text. */
export function dumpTrace(): string {
  if (entries.length === 0) return "(nothing recorded — play an action first)";
  const lines = entries.map((e) => `${String(e.t).padStart(6)}ms  ${e.tag.padEnd(6)} ${e.detail}`);
  if (truncated) lines.push(`… truncated at ${MAX} entries`);
  return lines.join("\n");
}

export function resetTrace(): void {
  entries.length = 0;
  t0 = null;
  truncated = false;
}

if (TRACING && typeof window !== "undefined") {
  const w = window as unknown as Record<string, unknown>;
  w.__battleTrace = dumpTrace;
  w.__battleTraceReset = resetTrace;
}
