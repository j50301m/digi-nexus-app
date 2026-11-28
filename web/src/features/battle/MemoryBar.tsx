import { useEffect, useRef, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import type { ActionCost } from "../../types";
import { costLabel } from "./format";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";

const RANGE = 10; // §4-1 the memory gauge runs 10 (opp) … 0 … 10 (you).

const clamp = (n: number) => Math.max(-RANGE, Math.min(RANGE, n));
const signed = (n: number) => (n > 0 ? `+${n}` : `${n}`);
const sideOf = (n: number) => (n > 0 ? "is-you" : n < 0 ? "is-opp" : "is-zero");

/** Horizontal memory gauge, oriented for the viewer (+ = your side). The marker slides to the
 * current value; crossing zero (a turn handoff), gaining/losing memory, and each swept cell are
 * animated — all gated on reduced-motion. Read-only: the engine owns memory, this only shows it.
 *
 * `preview`: the engine cost of the action being dragged/hovered — the projected
 * landing span gets dashed frames tinted by each cell's own side (opp landing = red), with
 * the cost floating above the worst case, so the player sees where the marker WILL go before
 * committing. One signal only: no separate ghost frame stacked on the span cells. Preview
 * costs only exist for the viewer's own legal actions, so `v − cost` is always the viewer
 * paying. */
export default function MemoryBar({
  memory,
  viewer,
  preview,
}: {
  memory: number;
  viewer: number;
  preview?: ActionCost | null;
}) {
  const { t } = useTranslation();
  const reduced = usePrefersReducedMotion();
  // Backend tracks memory from player 0's view; flip for the viewer.
  const v = viewer === 0 ? memory : -memory;
  const active = clamp(v);
  const idx = active + RANGE;
  const sign = v > 0 ? "you" : v < 0 ? "opp" : "even";
  const pv = preview ?? null;
  // Ghost landing span (viewer-signed): paying the min cost lands highest, the max lowest.
  const toHi = pv ? clamp(v - pv.min) : null;
  const toLo = pv ? clamp(v - pv.max) : null;
  // A zero-move preview (a 0-cost action, or a landing clamped onto the edge cell the
  // marker already sits on) renders NO preview marks — a dashed frame stacked on the active
  // cell read as two overlapping markers. The readout still says "0 / cost".
  const showGhost = toLo != null && !(toLo === active && toHi === active);
  // The float above the ghost names the COST being paid ("−7") — the landing itself is
  // already told by WHERE the ghost sits; labelling it with the landing value read as a
  // second, contradictory number ("cost −7 shows −5").
  const ghostLabel = pv ? costLabel(pv) : null;

  const cells: number[] = [];
  for (let i = -RANGE; i <= RANGE; i++) cells.push(i);

  const trackRef = useRef<HTMLDivElement>(null);
  const deltaRef = useRef<HTMLSpanElement>(null);
  const handoffRef = useRef<HTMLDivElement>(null);
  const handoffTextRef = useRef<HTMLDivElement>(null);
  const prevRef = useRef<number>(active);
  const timers = useRef<number[]>([]);

  useEffect(() => {
    const from = prevRef.current;
    const to = active;
    prevRef.current = to;
    if (from === to) return;
    // Reduced motion: the marker still repositions instantly (CSS, neutralized globally) — skip
    // the pulse / delta / handoff timeline entirely.
    if (reduced) return;

    timers.current.forEach((id) => window.clearTimeout(id));
    timers.current = [];
    const push = (fn: () => void, ms: number) => timers.current.push(window.setTimeout(fn, ms));

    const track = trackRef.current;
    const cellEls = track ? (Array.from(track.querySelectorAll(".memory-cell")) as HTMLElement[]) : [];
    const dir = to > from ? 1 : -1;

    // Sweep-pulse each cell the marker passes into.
    let step = 0;
    for (let n = from; n !== to; n += dir) {
      const cell = cellEls[n + dir + RANGE];
      if (cell) {
        const at = step * 34;
        push(() => {
          cell.classList.remove("is-pulse");
          void cell.offsetWidth;
          cell.classList.add("is-pulse");
        }, at);
        push(() => cell.classList.remove("is-pulse"), at + 460);
      }
      step++;
    }

    // Floating signed delta (the readout no longer shows the current value — the gauge
    // itself does — so the delta float is the change feedback).
    const delta = deltaRef.current;
    if (delta) {
      const d = to - from;
      delta.textContent = (d > 0 ? "+" : "−") + Math.abs(d);
      delta.classList.remove("is-gain", "is-loss");
      delta.classList.add(d > 0 ? "is-gain" : "is-loss");
      delta.classList.remove("is-show");
      void delta.offsetWidth;
      delta.classList.add("is-show");
    }

    // Turn handoff on crossing zero.
    const toOpp = from > 0 && to <= 0;
    const toYou = from <= 0 && to > 0;
    if (toOpp || toYou) {
      push(() => {
        const cls = toOpp ? "is-toOpp" : "is-toYou";
        const text = toOpp ? t("play.memTurnOpp") : t("play.memTurnYou");
        const hf = handoffRef.current;
        const ht = handoffTextRef.current;
        if (hf) {
          hf.classList.remove("is-toYou", "is-toOpp", "is-fire");
          hf.classList.add(cls);
          void hf.offsetWidth;
          hf.classList.add("is-fire");
        }
        if (ht) {
          ht.textContent = text;
          ht.classList.remove("is-toYou", "is-toOpp", "is-fire");
          ht.classList.add(cls);
          void ht.offsetWidth;
          ht.classList.add("is-fire");
        }
      }, 150);
    }

    return () => {
      timers.current.forEach((id) => window.clearTimeout(id));
      timers.current = [];
    };
  }, [active, reduced, t]);

  // A preview cell: inside the projected landing span. The active cell is excluded — a
  // ranged cost whose best case is "stay put" (min 0) would otherwise dash-border the
  // marker's own cell, the exact two-signals-stacked confusion the zero-move suppression
  // exists to avoid.
  const inSpan = (n: number) =>
    showGhost && toLo != null && toHi != null && n >= toLo && n <= toHi && n !== active;

  return (
    <div className="memory">
      <div
        className={`memory-track is-${sign}`}
        ref={trackRef}
        role="img"
        aria-label={`${t("play.memory")}: ${v}${
          ghostLabel != null && toLo != null ? ` · ${t("play.memCost")} ${ghostLabel} → ${signed(toLo)}` : ""
        }`}
      >
        <span className="memory-marker" style={{ ["--idx"]: idx } as CSSProperties} />
        {showGhost && toLo != null && (
          <span
            className={`memory-ghost-val ${sideOf(toLo)}`}
            style={{ ["--idx"]: toLo + RANGE } as CSSProperties}
            aria-hidden="true"
          >
            {ghostLabel}
          </span>
        )}
        <div className="memory-handoff" ref={handoffRef} aria-hidden="true" />
        <div className="memory-handoff-text" ref={handoffTextRef} aria-hidden="true" />
        {cells.map((n) => (
          <span
            key={n}
            className={`memory-cell ${sideOf(n)} ${n === active ? "is-active" : ""} ${inSpan(n) ? "is-preview" : ""}`}
          >
            {Math.abs(n)}
          </span>
        ))}
      </div>
      {/* The readout shows the COST about to be paid while previewing (the current value is
          redundant — the gauge already shows it); idle it keeps its footprint so the centre
          bar never shifts, and still anchors the floating delta on real changes. */}
      <div className="memory-readout">
        {pv != null && toLo != null && (
          <>
            <span className={`memory-value ${sideOf(toLo)}`}>{costLabel(pv)}</span>
            <span className="memory-side">{t("play.memCost")}</span>
          </>
        )}
        <span className="memory-delta" ref={deltaRef} aria-hidden="true" />
      </div>
    </div>
  );
}
