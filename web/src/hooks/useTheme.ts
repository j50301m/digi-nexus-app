import { useCallback, useEffect, useState } from "react";

export type Theme = "dark" | "light";

const STORAGE_KEY = "theme";

function systemTheme(): Theme {
  return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function storedTheme(): Theme | null {
  const v = localStorage.getItem(STORAGE_KEY);
  return v === "dark" || v === "light" ? v : null;
}

/** Apply `theme` to <html data-theme> so the CSS token layer re-themes the app. */
function applyTheme(theme: Theme) {
  document.documentElement.dataset.theme = theme;
}

/**
 * Global light/dark theme. Defaults to the OS preference until the user picks one
 * (then it sticks in localStorage). Only flips <html data-theme> — every colour
 * flows from the CSS token layer, so components never branch on the theme.
 *
 * Single-consumer: mount this once (currently in `SettingsMenu`). The pre-paint
 * apply lives in `index.html` to avoid a flash; this keeps React state in sync.
 */
export function useTheme() {
  const [theme, setTheme] = useState<Theme>(() => storedTheme() ?? systemTheme());

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);

  // Follow OS changes only while the user hasn't chosen explicitly.
  useEffect(() => {
    if (storedTheme()) return;
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const onChange = () => setTheme(systemTheme());
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, []);

  const toggle = useCallback(() => {
    setTheme((prev) => {
      const next: Theme = prev === "dark" ? "light" : "dark";
      localStorage.setItem(STORAGE_KEY, next);
      return next;
    });
  }, []);

  return { theme, toggle };
}
