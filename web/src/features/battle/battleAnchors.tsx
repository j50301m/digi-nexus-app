import { createContext, useCallback, useContext, useMemo, useRef, type ReactNode } from "react";

/** An on-screen rect of a registered board element: its centre (viewport px) and size. */
export interface AnchorRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A registry of board elements by key (`inst:<iid>`, `player:self`, `deck:<side>`,
 * `trash:<side>`, `hand:<side>`, `sec:<side>`), so overlays can read their on-screen
 * positions — connector lines (the block indicator) and movement ghosts (`MoveLayer`). */
interface AnchorApi {
  register: (key: string, el: HTMLElement | null) => void;
  getCenter: (key: string) => { x: number; y: number } | null;
  /** A one-shot rect (centre + size) for one registered key, or null if absent. */
  getRect: (key: string) => AnchorRect | null;
  /** The live rect, or the last rect captured before this key unmounted. */
  getLastRect: (key: string) => AnchorRect | null;
  /** A snapshot of every currently-registered key's rect — `MoveLayer` caches this each
   * step so a deleted instance (already unregistered) can still fly out from its last spot. */
  snapshot: () => Map<string, AnchorRect>;
}

const AnchorCtx = createContext<AnchorApi | null>(null);

function rectOf(el: HTMLElement): AnchorRect {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width, h: r.height };
}

export function BoardAnchorProvider({ children }: { children: ReactNode }) {
  const map = useRef(new Map<string, HTMLElement>());
  const last = useRef(new Map<string, AnchorRect>());
  const api = useMemo<AnchorApi>(
    () => ({
      register: (key, el) => {
        if (el) {
          map.current.set(key, el);
          last.current.set(key, rectOf(el));
        } else {
          const previous = map.current.get(key);
          if (previous) last.current.set(key, rectOf(previous));
          map.current.delete(key);
        }
      },
      getCenter: (key) => {
        const el = map.current.get(key);
        if (!el) return null;
        const { x, y } = rectOf(el);
        return { x, y };
      },
      getRect: (key) => {
        const el = map.current.get(key);
        return el ? rectOf(el) : null;
      },
      getLastRect: (key) => {
        const el = map.current.get(key);
        return el ? rectOf(el) : (last.current.get(key) ?? null);
      },
      snapshot: () => {
        const out = new Map<string, AnchorRect>();
        for (const [key, el] of map.current) {
          const rect = rectOf(el);
          out.set(key, rect);
          last.current.set(key, rect);
        }
        return out;
      },
    }),
    [],
  );
  return <AnchorCtx.Provider value={api}>{children}</AnchorCtx.Provider>;
}

/** A ref callback that registers/unregisters this element under `key`. A `null` key is a
 * no-op (so consumers can pass an optional anchor key without conditionally calling the hook). */
export function useBoardAnchor(key: string | null) {
  const api = useContext(AnchorCtx);
  return useCallback(
    (el: HTMLElement | null) => {
      if (key !== null) api?.register(key, el);
    },
    [api, key],
  );
}

export function useAnchors() {
  return useContext(AnchorCtx);
}
