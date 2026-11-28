import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { useTranslation } from "react-i18next";
import {
  glossaryDesc,
  glossaryLookup,
  glossaryName,
  type GlossaryEntry,
} from "../lib/keywordGlossary";

/** Cross-feature keyword glossary: EffectText renders a tag as a button when `lookup`
 * finds an entry, and `open` floats the official description next to it. Click-to-open
 * (touch works — unlike the hover previews), one popover owned by the provider. The
 * default context is inert, so an EffectText outside the provider renders plain spans. */
interface KeywordGlossaryApi {
  lookup: (token: string) => GlossaryEntry | null;
  open: (entry: GlossaryEntry, anchor: HTMLElement) => void;
}

const INERT: KeywordGlossaryApi = { lookup: () => null, open: () => undefined };
const Ctx = createContext<KeywordGlossaryApi>(INERT);

export function useKeywordGlossary(): KeywordGlossaryApi {
  return useContext(Ctx);
}

interface Active {
  entry: GlossaryEntry;
  anchor: HTMLElement;
  rect: DOMRect;
}

export function KeywordGlossaryProvider({ children }: { children: ReactNode }) {
  const [active, setActive] = useState<Active | null>(null);

  const open = useCallback((entry: GlossaryEntry, anchor: HTMLElement) => {
    setActive((prev) =>
      // Clicking the open trigger again toggles the popover closed.
      prev && prev.anchor === anchor ? null : { entry, anchor, rect: anchor.getBoundingClientRect() },
    );
  }, []);

  // Escape closes and hands focus back to the trigger; any outside press or scroll just
  // closes (the popover is position:fixed, so scrolling would detach it from its anchor).
  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setActive(null);
        active.anchor.focus();
      }
    };
    const onPress = (e: MouseEvent) => {
      const el = e.target as Node;
      if (active.anchor.contains(el)) return; // the trigger's own click handles the toggle
      if (document.getElementById("kw-glossary-popover")?.contains(el)) return;
      setActive(null);
    };
    const onScroll = () => setActive(null);
    document.addEventListener("keydown", onKey);
    document.addEventListener("mousedown", onPress);
    document.addEventListener("scroll", onScroll, { capture: true, passive: true });
    return () => {
      document.removeEventListener("keydown", onKey);
      document.removeEventListener("mousedown", onPress);
      document.removeEventListener("scroll", onScroll, { capture: true });
    };
  }, [active]);

  const api = useMemo(() => ({ lookup: glossaryLookup, open }), [open]);

  return (
    <Ctx.Provider value={api}>
      {children}
      {active && <GlossaryPopover entry={active.entry} anchor={active.rect} />}
    </Ctx.Provider>
  );
}

const GAP = 8;
const WIDTH = 320; // w-80

/** The floating description card. Rendered at the provider (root) level so no modal's
 * stacking context can trap it — z-[70] sits above every battle overlay (50 dm-scrim,
 * 55 attack line, 56 inspector, 60 dialog/hover layers; documented in CardInspector).
 * Positioned below the clicked tag (above when out of room), horizontally clamped. */
function GlossaryPopover({ entry, anchor }: { entry: GlossaryEntry; anchor: DOMRect }) {
  const { t, i18n } = useTranslation();
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null);

  useLayoutEffect(() => {
    const h = ref.current?.offsetHeight ?? 0;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const x = Math.max(GAP, Math.min(anchor.left, vw - WIDTH - GAP));
    const below = anchor.bottom + GAP;
    const y = below + h <= vh - GAP ? below : Math.max(GAP, anchor.top - GAP - h);
    setPos({ x, y });
    // ARIA dialog pattern: focus moves INTO the dialog on open (screen readers then read
    // the description); Escape hands it back to the trigger (provider handles that).
    ref.current?.focus();
  }, [anchor, entry]);

  const name = glossaryName(entry, i18n.language);
  const desc = glossaryDesc(entry, i18n.language);
  const vars = { ["--hover-x"]: `${pos?.x ?? 0}px`, ["--hover-y"]: `${pos?.y ?? 0}px` } as CSSProperties;

  return (
    <div
      id="kw-glossary-popover"
      ref={ref}
      role="dialog"
      aria-labelledby="kw-glossary-title"
      tabIndex={-1}
      style={vars}
      className={`panel hover-card fixed z-[70] w-80 p-3 shadow-lg ${pos ? "is-shown" : "invisible"}`}
    >
      <div className="flex items-baseline gap-2">
        <span id="kw-glossary-title" className="text-sm font-semibold text-fg">
          {name}
        </span>
        {name !== entry.names.en && <span className="stat text-xs text-fg-muted">{entry.names.en}</span>}
      </div>
      {desc && (
        <>
          <p className="mt-1 whitespace-pre-line text-xs leading-relaxed text-fg-muted">{desc.text}</p>
          <p className="mt-1.5 text-[10px] uppercase tracking-wide text-fg-muted">
            {t(`glossary.source.${desc.source}`)}
          </p>
        </>
      )}
    </div>
  );
}
