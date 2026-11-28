import { useLayoutEffect, useRef } from "react";

/** Fan/overlap the cards in a `.group-row` so they always fit the row's available width.
 *
 * Measures the row's parent; when the cards' natural width overflows, switches the row to a
 * single non-wrapping line and sets a negative `--lap` inter-card margin so later cards overlap
 * earlier ones from the RIGHT — keeping each earlier card's top-left corner visible. When cards fit,
 * the row stays in its default wrapping flow (no overlap). Returns a ref for the `.group-row`.
 *
 * Widths are summed per child (not `n × first-card`): a suspended board card lies sideways and is
 * wider than an upright one, and a mixed row measured off the first card could miss the overflow —
 * the row would silently wrap, grow the stage height, and re-fire the whole-table fit-scale (the
 * Zoom class).
 *
 * `key` re-measures on any change the caller knows moves widths (card count, suspension flips);
 * a ResizeObserver handles container-size changes. Ported from web-design/ver2 BattleBoard.tsx. */
export function useFitRow(key: unknown) {
  const ref = useRef<HTMLDivElement | null>(null);
  useLayoutEffect(() => {
    const row = ref.current;
    if (!row) return;
    const apply = () => {
      row.classList.remove("is-overlap");
      row.style.removeProperty("--lap");
      const cards = Array.from(row.children) as HTMLElement[];
      const container = row.parentElement;
      if (cards.length < 2 || !container) return;
      const widths = cards.map((c) => c.offsetWidth || 1);
      const sumW = widths.reduce((a, b) => a + b, 0);
      const minW = Math.min(...widths);
      // Read the row's own gap live (group-row = fixed 0.75rem; player-hand = clamp(8px,1vw,16px))
      // instead of assuming one value, so the overflow threshold is right for every consumer.
      // is-overlap was just cleared above, so this is the natural (non-overlap) gap.
      const gap = parseFloat(getComputedStyle(row).columnGap) || 0;
      const cs = getComputedStyle(container);
      const avail =
        container.clientWidth - parseFloat(cs.paddingLeft || "0") - parseFloat(cs.paddingRight || "0");
      const natural = sumW + (cards.length - 1) * gap;
      if (natural <= avail + 0.5) return; // fits → leave the default wrapping flow, no overlap
      let lap = (avail - sumW) / (cards.length - 1); // negative inter-card margin that fits `avail`
      const minVisible = Math.max(20, minW * 0.26); // never fully hide a card behind the next
      if (minW + lap < minVisible) lap = minVisible - minW;
      row.style.setProperty("--lap", `${Math.round(lap)}px`);
      row.classList.add("is-overlap");
    };
    apply();
    const ro = new ResizeObserver(apply);
    ro.observe(row.parentElement || row);
    const id = window.setTimeout(apply, 60); // re-measure once fonts / card art have settled
    return () => {
      ro.disconnect();
      window.clearTimeout(id);
    };
  }, [key]);
  return ref;
}
