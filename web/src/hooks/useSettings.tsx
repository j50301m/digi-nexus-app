import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

/** User preferences that persist across sessions. Unlike `useTheme` (a single consumer),
 * settings are read in several places (the header menu writes, the battle table reads), so
 * they live in a context provider rather than a per-call hook. */
export interface Settings {
  /** Battle: on a hover-capable device, show a card's full details in a floating popup while
   * the pointer rests on it (click still opens the full inspector). */
  battleHoverDetail: boolean;
  autoCardOrder: boolean;
  autoDeDigivolve: boolean;
  autoMinimumCost: boolean;
  autoSkipIneffective: boolean;
}

const DEFAULTS: Settings = {
  battleHoverDetail: true,
  autoCardOrder: true,
  autoDeDigivolve: true,
  autoMinimumCost: true,
  autoSkipIneffective: true,
};

const STORAGE_KEY = "settings";

function load(): Settings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const saved = raw ? JSON.parse(raw) as Partial<Settings> | null : null;
    return {
      battleHoverDetail: typeof saved?.battleHoverDetail === "boolean" ? saved.battleHoverDetail : DEFAULTS.battleHoverDetail,
      autoCardOrder: typeof saved?.autoCardOrder === "boolean" ? saved.autoCardOrder : DEFAULTS.autoCardOrder,
      autoDeDigivolve: typeof saved?.autoDeDigivolve === "boolean" ? saved.autoDeDigivolve : DEFAULTS.autoDeDigivolve,
      autoMinimumCost: typeof saved?.autoMinimumCost === "boolean" ? saved.autoMinimumCost : DEFAULTS.autoMinimumCost,
      autoSkipIneffective: typeof saved?.autoSkipIneffective === "boolean" ? saved.autoSkipIneffective : DEFAULTS.autoSkipIneffective,
    };
  } catch {
    return DEFAULTS;
  }
}

interface SettingsContext {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
}

const Ctx = createContext<SettingsContext | null>(null);

export function SettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<Settings>(load);
  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);
  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((prev) => ({ ...prev, ...patch }));
  }, []);
  const value = useMemo(() => ({ settings, update }), [settings, update]);
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useSettings(): SettingsContext {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useSettings must be used within a SettingsProvider");
  return ctx;
}
