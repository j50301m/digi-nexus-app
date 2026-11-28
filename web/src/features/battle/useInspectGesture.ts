import { useEffect, useRef } from "react";
import type { MouseEvent as ReactMouseEvent, PointerEvent as ReactPointerEvent } from "react";

/** Auxiliary "inspect" gestures for an element whose primary click does something else
 * (e.g. a decision option whose tap SELECTS it): right-click and long-press both open the
 * inspector. `longPressed()` tells the click handler to skip its primary action when a
 * long-press already fired. */
export function useInspectGesture(onInspect: () => void, ms = 450) {
  const fired = useRef(false);
  const timer = useRef<number | null>(null);
  const pressedTarget = useRef<Element | null>(null);
  const clear = () => {
    if (timer.current != null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
    pressedTarget.current = null;
  };
  // Cancel a pending long-press timer if the element unmounts mid-press.
  useEffect(() => clear, []);
  // Retained options can become hidden mid-press, even if they return before the timer fires.
  useEffect(() => {
    if (pressedTarget.current?.closest("[hidden], [inert]")) clear();
  });
  return {
    handlers: {
      onContextMenu: (e: ReactMouseEvent) => {
        e.preventDefault();
        onInspect();
      },
      onPointerDown: (e: ReactPointerEvent) => {
        if (e.button !== 0) return; // right-click is handled by onContextMenu, not long-press
        fired.current = false;
        const target = e.currentTarget;
        pressedTarget.current = target;
        timer.current = window.setTimeout(() => {
          if (!target.isConnected || target.closest("[hidden], [inert]")) return;
          fired.current = true;
          onInspect();
        }, ms);
      },
      onPointerUp: clear,
      onPointerLeave: clear,
      onPointerMove: clear,
    },
    /** Whether a long-press just fired (and resets it) — the click handler skips select. */
    longPressed: () => {
      const f = fired.current;
      fired.current = false;
      return f;
    },
  };
}
