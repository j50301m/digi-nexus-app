import { useEffect, type RefObject } from "react";

const FOCUSABLE = 'summary, button, input, select, textarea, a[href], [tabindex]:not([tabindex="-1"])';

export function useFocusTrap(panelRef: RefObject<HTMLElement | null>, active: boolean, capture = false) {
  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Tab") return;
      const panel = panelRef.current;
      if (!panel || panel.closest("[inert]")) return;
      if (capture) e.stopImmediatePropagation();
      const focusables = Array.from(panel.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
        (el) => {
          if (el.hasAttribute("disabled") || el.getAttribute("tabindex") === "-1") return false;
          for (let ancestor = el.parentElement; ancestor && ancestor !== panel; ancestor = ancestor.parentElement) {
            if (ancestor instanceof HTMLDetailsElement && !ancestor.open &&
                !ancestor.querySelector(":scope > summary")?.contains(el)) return false;
          }
          return true;
        },
      );
      if (focusables.length === 0) {
        e.preventDefault();
        panel.focus();
        return;
      }
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      const current = document.activeElement;
      // Wrap at the edges; also pull focus back in if it escaped the panel.
      if (e.shiftKey && (current === first || !panel.contains(current))) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && (current === last || !panel.contains(current))) {
        e.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", onKey, capture);
    return () => document.removeEventListener("keydown", onKey, capture);
  }, [panelRef, active, capture]);
}
