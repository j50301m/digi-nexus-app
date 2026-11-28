import { useLayoutEffect, useRef } from "react";

/** Keep the centre HUD bar on ONE row at any board width by scaling it, not by reflowing it.
 *
 * The bar's three blocks need between 864px (zh-Hant, one button) and 1157px (English, two —
 * `onSkipBreeding` coexists with advance/pass) depending on locale, hand size and which buttons
 * are legal, so no breakpoint can be right for all of them; a stacked fallback either fires when
 * there was room or fails to fire when there wasn't. Measuring the content instead answers the
 * only question that matters — does it fit — in every locale, for free.
 *
 * This is the same trick `useStageScale` plays for a short viewport, scoped to the one element
 * that needs it: scaling the WHOLE stage by width would drag the cards and the touch targets
 * down with it (a 40px button is 24px at the scale a 700px board implies), which is why the
 * board keeps its fluid width sizing and only this bar is zoomed.
 *
 * `transform` alone would leave the bar's unscaled height behind as dead space — the opposite of
 * the point — so the outer box's height is set from the scaled inner height.
 *
 * There is deliberately NO lower bound on the scale — one row at every width is the
 * point, chosen over legibility at the bottom end. The cost is real and worth knowing: measured
 * at a 404px board the factor is 0.45, which renders the bar's 13px text at 5.8px and its buttons
 * 16px tall — under `docs/frontend.md`'s 14px body and 40px hit-target minimums, and not
 * usable on a phone. If that ever needs fixing, the fix is NOT a px breakpoint: this hook already
 * knows the natural width, so it can stack (or scroll) below a scale floor and get a threshold
 * that is right in every locale for free.
 */
export function useBarFitScale(key: unknown) {
  const barRef = useRef<HTMLDivElement | null>(null);
  const fitRef = useRef<HTMLDivElement | null>(null);

  useLayoutEffect(() => {
    const bar = barRef.current;
    const fit = fitRef.current;
    if (!bar || !fit) return;

    const apply = () => {
      const cs = getComputedStyle(bar);
      const avail =
        bar.clientWidth - parseFloat(cs.paddingLeft || "0") - parseFloat(cs.paddingRight || "0");
      if (avail <= 0) return; // not laid out yet — a 0 here would scale the bar out of existence

      // Natural size, measured with every track at its own content width. Equal side tracks are
      // what centre the gauge on the board, so the width the bar is then pinned to is derived
      // from the WIDER side, not from the sum: at `1fr auto 1fr` the leftover splits evenly.
      const prevCols = fit.style.gridTemplateColumns;
      fit.style.gridTemplateColumns = "max-content max-content max-content";
      fit.style.width = "max-content";
      const kids = Array.from(fit.children) as HTMLElement[];
      const [status, gauge, controls] = kids.map((k) => k.offsetWidth);
      const gap = parseFloat(getComputedStyle(fit).columnGap) || 0;
      fit.style.gridTemplateColumns = prevCols;
      if (kids.length < 3 || !gauge) {
        fit.style.width = "";
        return;
      }

      // A px of slack per track. `offsetWidth` is an integer, so a block whose real content width
      // is 212.4 reports 212 — pin the track to that and it is a pixel short, which is enough for
      // `.hud-status` (the one wrapping flex block in here) to break onto a second line. Measured:
      // a two-digit hand count needs 213 and reports 212, and the bar grew a row for exactly 1px.
      const slack = 1;
      const side = Math.max(status, controls) + slack;
      const natural = side * 2 + gauge + slack + gap * 2;
      // Every path below writes the FINAL width. An early return here would leave the
      // `max-content` the measurement above needed, which is not a state the bar should ever
      // render in — it strands the row mid-bar with the sides no longer at the edges.
      //
      // It fits: get out of the way entirely. Pinning the row to its natural width would leave
      // status off the left edge and controls off the right with dead space at both ends, when
      // stretching the `1fr` side tracks across the whole bar is what the layout wants and has
      // always done.
      if (natural <= avail) {
        fit.style.width = "";
        fit.style.removeProperty("--bar-scale");
        if (bar.style.height) bar.style.height = "";
        return;
      }

      const scale = avail / natural;
      fit.style.width = `${natural}px`;
      fit.style.setProperty("--bar-scale", String(scale));
      // offsetHeight is the LAYOUT height, unaffected by the transform this writes — no
      // measure→scale feedback loop (the same reason `useStageScale` reads it). Writing the box's
      // height does re-fire the ResizeObserver watching it, but only once: the next pass computes
      // the same height, and an unchanged size fires nothing.
      const h = `${Math.round(fit.offsetHeight * scale)}px`;
      if (bar.style.height !== h) bar.style.height = h;
    };

    apply();
    const ro = new ResizeObserver(apply);
    ro.observe(bar);
    // Button labels change with the phase and the hand counts tick — both move the natural width.
    const mo = new MutationObserver(apply);
    mo.observe(fit, { childList: true, subtree: true, characterData: true });
    const id = window.setTimeout(apply, 60); // re-measure once webfonts have settled
    return () => {
      ro.disconnect();
      mo.disconnect();
      window.clearTimeout(id);
    };
  }, [key]);

  return { barRef, fitRef };
}
