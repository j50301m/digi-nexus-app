import { useEffect, useLayoutEffect, useRef, useState } from "react";

/** Shared open/close state for a header popover anchored to a wrapper element:
 * closes on outside-click or Escape. Used by UserMenu / SettingsMenu
 * so the header menus behave identically. */
export function usePopover() {
  const [open, setOpen] = useState(false);
  const wrapRef = useRef<HTMLDivElement>(null);

  // Translated header content can change the available space on any render.
  useLayoutEffect(() => {
    if (!open) return;
    const panel = wrapRef.current?.querySelector<HTMLElement>(".header-popover");
    if (!panel) return;
    const resize = () => {
      panel.style.setProperty("--popover-height",
        `${Math.max(0, window.innerHeight - panel.getBoundingClientRect().top - 8)}px`);
      const focused = document.activeElement;
      if (focused instanceof HTMLElement && panel.contains(focused)) {
        focused.scrollIntoView?.({ block: "nearest", inline: "nearest" });
      }
    };
    resize();
    window.addEventListener("resize", resize);
    return () => window.removeEventListener("resize", resize);
  });

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (!wrapRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        wrapRef.current?.querySelector<HTMLButtonElement>("button[aria-expanded]")?.focus();
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return { open, setOpen, wrapRef };
}
