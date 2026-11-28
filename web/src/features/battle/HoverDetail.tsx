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
import { InspectorBody, NO_LABEL, resolveInspectSubject, type InspectSubject } from "./CardInspector";
import type { PlayerView } from "../../types";
import type { CardMap } from "./format";
import { useSettings } from "../../hooks/useSettings";

/** Battle hover-detail: while the pointer rests on a face-up card, a floating popup shows
 * the SAME full detail as the click inspector (gated by the `battleHoverDetail` setting and a
 * hover-capable pointer). Cards opt in via `useBattleHover()`; the provider owns the popup. */
interface HoverApi {
  onEnter: (subject: InspectSubject, el: HTMLElement) => void;
  onLeave: () => void;
}

const NOOP = () => undefined;
const Ctx = createContext<HoverApi>({ onEnter: NOOP, onLeave: NOOP });

export function useBattleHover(): HoverApi {
  return useContext(Ctx);
}

// Long enough that rapid hand-arranging (sort, grab the next card) never sees the popup at
// all — after a sort drop the cursor rests on the landed card and Chrome's hover re-sync
// fires enter with zero movement, so at 120ms the half-board panel flashed in between every
// two sorts. A deliberate "what does this card do" dwell still comfortably clears 400ms.
const SHOW_DELAY_MS = 400;

/** Only on a real hovering pointer — touch devices have no hover, and a tap there opens the
 * full inspector instead. */
function hoverCapable(): boolean {
  return typeof window !== "undefined" && window.matchMedia("(hover: hover) and (pointer: fine)").matches;
}

export function BattleHoverProvider({
  cards,
  view,
  children,
  suppressed = false,
}: {
  cards: CardMap;
  view: PlayerView;
  children: ReactNode;
  /** When true (a decision modal opened) any open popup CLOSES — it clears a stale BOARD popup
   * left floating over the new modal. It does NOT block hover: the board sits under the modal's
   * full-screen scrim and can't be hovered anyway, while the modal's OWN cards (mulligan hand /
   * pick options, same provider) must still float their detail. */
  suppressed?: boolean;
}) {
  const { settings } = useSettings();
  const enabled = settings.battleHoverDetail;
  const [active, setActive] = useState<{ subject: InspectSubject; rect: DOMRect } | null>(null);
  const timer = useRef<number | null>(null);
  const capable = useRef(hoverCapable());
  // Follow-up: while the pointer is HELD DOWN (a card grabbed, a drag in flight)
  // no popup may show — closing only at dnd activation left a window where grabbing (or
  // dragging across other cards, which still fires their mouseenter) popped a detail panel
  // over the drag path. Window-level capture listeners so this beats every React handler.
  const held = useRef(false);

  const clearTimer = useCallback(() => {
    if (timer.current != null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  }, []);

  useEffect(() => {
    const down = () => {
      held.current = true;
      clearTimer();
      setActive(null);
    };
    const up = () => {
      held.current = false;
    };
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("pointerup", up, true);
    window.addEventListener("pointercancel", up, true);
    return () => {
      window.removeEventListener("pointerdown", down, true);
      window.removeEventListener("pointerup", up, true);
      window.removeEventListener("pointercancel", up, true);
    };
  }, [clearTimer]);

  const onEnter = useCallback(
    (subject: InspectSubject, el: HTMLElement) => {
      // NOT gated by `suppressed`: while a modal is open only its OWN cards can fire this (the
      // board is behind the scrim), and those must still show their detail. The clear effect
      // below drops a stale board popup when the modal opens.
      if (!enabled || !capable.current || held.current) return;
      clearTimer();
      const rect = el.getBoundingClientRect();
      timer.current = window.setTimeout(() => setActive({ subject, rect }), SHOW_DELAY_MS);
    },
    [enabled, clearTimer],
  );

  const onLeave = useCallback(() => {
    clearTimer();
    setActive(null);
  }, [clearTimer]);

  // A modal opening OR closing (suppressed flips), or toggling the setting, drops the current
  // popup + pending timer. Both transition directions matter: a board popup must not linger over
  // an opening modal, nor a modal option's popup over the board a closing modal reveals (the
  // option unmounts without firing onMouseLeave). A steady board hover (deps unchanged) is kept.
  useEffect(() => {
    clearTimer();
    setActive(null);
  }, [enabled, suppressed, clearTimer]);
  useEffect(() => clearTimer, [clearTimer]);

  const api = useMemo(() => ({ onEnter, onLeave }), [onEnter, onLeave]);
  if (active && !resolveInspectSubject(active.subject, view)) setActive(null);

  return (
    <Ctx.Provider value={api}>
      {children}
      <HoverPopupHost active={active} cards={cards} view={view} />
    </Ctx.Provider>
  );
}

/** Keeps the last popup mounted through its fade-out: unmounting on `active = null` would cut
 * the panel in one frame, the exact slam the fade exists to remove. Content swaps on a new
 * show; the DOM node leaves only after the opacity transition finishes. */
function HoverPopupHost({ active, cards, view }: { active: { subject: InspectSubject; rect: DOMRect } | null; cards: CardMap; view: PlayerView }) {
  const [current, setCurrent] = useState(active);
  if (active != null && active !== current) setCurrent(active);
  const subject = current && resolveInspectSubject(current.subject, view);
  if (current != null && subject == null) setCurrent(null);
  if (current == null || subject == null) return null;
  return (
    <HoverPopup
      view={view}
      subject={subject}
      anchor={current.rect}
      cards={cards}
      shown={active != null}
      onHidden={() => setCurrent(null)}
    />
  );
}

const GAP = 8;
const WIDTH = 288; // w-72

/** A read-only `InspectorBody` floated next to the hovered card. `pointer-events-none` so it
 * never steals the hover; position (a runtime value) rides on CSS vars per the no-inline rule.
 * Placed right of the card, or left when there's no room; vertically clamped to the viewport. */
function HoverPopup({
  view,
  subject,
  anchor,
  cards,
  shown,
  onHidden,
}: {
  subject: InspectSubject;
  view: Pick<PlayerView, "viewer" | "turn_count">;
  anchor: DOMRect;
  cards: CardMap;
  /** Drives the fade: mounted + !shown = fading out; `onHidden` fires when that fade ends. */
  shown: boolean;
  onHidden: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null);

  useLayoutEffect(() => {
    const h = ref.current?.offsetHeight ?? 0;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const right = anchor.right + GAP;
    const x = right + WIDTH <= vw ? right : Math.max(GAP, anchor.left - GAP - WIDTH);
    const y = Math.max(GAP, Math.min(anchor.top, vh - h - GAP));
    setPos({ x, y });
  }, [anchor]);

  const vars = { ["--hover-x"]: `${pos?.x ?? 0}px`, ["--hover-y"]: `${pos?.y ?? 0}px` } as CSSProperties;
  return (
    <div
      ref={ref}
      role="tooltip"
      style={vars}
      onTransitionEnd={() => {
        if (!shown) onHidden();
      }}
      className={`panel hover-card pointer-events-none fixed z-[60] w-72 max-h-[88vh] overflow-hidden p-3 shadow-lg ${
        pos && shown ? "is-shown" : ""
      } ${pos ? "" : "invisible"}`}
    >
      {/* `interactive={false}`: this popup is pointer-events-none — that blocks clicks but
          NOT keyboard focus/Enter, so the body renders the face-down piles as COVERED tiles
          (no peek buttons in the tab order; backs-by-default + click-to-flip is the ruled
          model on every INSPECTOR surface — the badge tooltip is the user's carve-out,
          拷問定案 預設 2 — and this one cannot click) and drops its invites. */}
      <InspectorBody
        view={view}
        subject={subject}
        cards={cards}
        actions={[]}
        describe={NO_LABEL}
        disabled
        interactive={false}
        onAct={NOOP}
        onInspect={NOOP}
      />
    </div>
  );
}
