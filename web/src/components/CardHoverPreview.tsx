import ApiImage from "./ApiImage";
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
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useRulesMeta } from "../hooks/useRulesMeta";
import { restrictionStatus } from "../lib/restriction";
import { getCardDetail, imageUrl } from "../api/client";
import type { CardDetail, CardLocalizationDto, TextOrigin } from "../types";
import EffectText from "./EffectText";

/** Cross-feature hover preview: while the pointer rests on a card tile, a floating panel
 * shows the card's full detail (art, stats, effect texts), fetched by card number through
 * the shared TanStack cache. The deck builder counterpart of the battle table's HoverDetail
 * (which is bound to battle CardMap data and the battle setting, so it is not reused here).
 * Tiles opt in via `useCardHover()`; the provider owns the single popup. */
interface CardHoverApi {
  onEnter: (cardNumber: string, el: HTMLElement) => void;
  onLeave: () => void;
}

const NOOP = () => undefined;
const Ctx = createContext<CardHoverApi>({ onEnter: NOOP, onLeave: NOOP });

export function useCardHover(): CardHoverApi {
  return useContext(Ctx);
}

const SHOW_DELAY_MS = 120;

/** Only on a real hovering pointer — touch devices have no hover; tapping keeps its
 * normal meaning (add a copy / +-buttons) without a popup flashing in. */
function hoverCapable(): boolean {
  return typeof window !== "undefined" && window.matchMedia("(hover: hover) and (pointer: fine)").matches;
}

export function CardHoverProvider({ children }: { children: ReactNode }) {
  const [active, setActive] = useState<{ number: string; rect: DOMRect } | null>(null);
  const timer = useRef<number | null>(null);
  const capable = useRef(hoverCapable());

  const clearTimer = useCallback(() => {
    if (timer.current != null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
  }, []);

  const onEnter = useCallback(
    (cardNumber: string, el: HTMLElement) => {
      if (!capable.current) return;
      clearTimer();
      const rect = el.getBoundingClientRect();
      timer.current = window.setTimeout(() => setActive({ number: cardNumber, rect }), SHOW_DELAY_MS);
    },
    [clearTimer],
  );

  const onLeave = useCallback(() => {
    clearTimer();
    setActive(null);
  }, [clearTimer]);

  useEffect(() => clearTimer, [clearTimer]);

  // Any click or keystroke clears the popup: either can unmount the hovered tile
  // (removing the last copy; retyping the add-panel query refetches the grid), which
  // would otherwise strand the popup with no mouseleave to dismiss it.
  useEffect(() => {
    if (!active) return;
    const onDismiss = () => setActive(null);
    document.addEventListener("mousedown", onDismiss);
    document.addEventListener("keydown", onDismiss);
    return () => {
      document.removeEventListener("mousedown", onDismiss);
      document.removeEventListener("keydown", onDismiss);
    };
  }, [active]);

  const api = useMemo(() => ({ onEnter, onLeave }), [onEnter, onLeave]);

  return (
    <Ctx.Provider value={api}>
      {children}
      {active && <HoverCard cardNumber={active.number} anchor={active.rect} />}
    </Ctx.Provider>
  );
}

const GAP = 8;
const WIDTH = 288; // w-72

/** Floating detail panel. `pointer-events-none` so it never steals the hover; position
 * (a runtime value) rides on CSS vars per the no-inline-static-style rule. Placed right
 * of the tile, or left when there's no room; vertically clamped to the viewport. */
function HoverCard({ cardNumber, anchor }: { cardNumber: string; anchor: DOMRect }) {
  const ref = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null);
  const { data: cached, isError } = useQuery({
    queryKey: ["card", cardNumber],
    queryFn: () => getCardDetail(cardNumber),
    staleTime: 5 * 60 * 1000,
  });
  const data = isError ? undefined : cached;

  useLayoutEffect(() => {
    const h = ref.current?.offsetHeight ?? 0;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const right = anchor.right + GAP;
    const x = right + WIDTH <= vw ? right : Math.max(GAP, anchor.left - GAP - WIDTH);
    const y = Math.max(GAP, Math.min(anchor.top, vh - h - GAP));
    setPos({ x, y });
  }, [anchor, data]);

  const vars = { ["--hover-x"]: `${pos?.x ?? 0}px`, ["--hover-y"]: `${pos?.y ?? 0}px` } as CSSProperties;
  return (
    <div
      ref={ref}
      role="tooltip"
      style={vars}
      className={`panel hover-card pointer-events-none fixed z-[60] max-h-[88vh] w-72 overflow-hidden p-3 shadow-lg ${
        pos && data ? "is-shown" : "invisible"
      }`}
    >
      {data && <PreviewBody card={data} />}
    </div>
  );
}

/** Pick the localization for the current language (base print first), falling back to English. */
function pickLoc(card: CardDetail, lang: string): CardLocalizationDto | undefined {
  const byLang = (l: string) =>
    card.localizations.filter((x) => x.language === l).sort((a, b) => a.parallel_id - b.parallel_id)[0];
  return byLang(lang) ?? byLang("en") ?? card.localizations[0];
}

function PreviewBody({ card }: { card: CardDetail }) {
  const { t, i18n } = useTranslation();
  const loc = pickLoc(card, i18n.language);
  // The tile badge (禁/限N) is deliberately tooltip-less (pointer-events-none) —
  // this preview is where the full explanation surfaces on hover.
  const rules = useRulesMeta();
  const status = rules.data ? restrictionStatus(card.card_number, rules.data.restriction, rules.data.card_number_aliases) : null;
  return (
    <div className="flex flex-col gap-2">
      {status !== null && (
        <div className="text-xs font-semibold text-warning-text">
          {status === "banned"
            ? t("restriction.bannedTitle")
            : t("restriction.limitedTitle", { limit: status })}
        </div>
      )}
      <div className="flex gap-2">
        {loc?.image_path && (
          <ApiImage
            src={imageUrl(loc.image_path)}
            alt={loc.name}
            className="w-24 flex-none self-start rounded border border-border"
          />
        )}
        <div className="min-w-0 text-xs">
          <div className="truncate text-sm font-semibold text-fg">{loc?.name ?? card.card_number}</div>
          <div className="stat mt-0.5 text-fg-muted">{card.card_number}</div>
          <div className="mt-1 flex flex-wrap gap-x-2 gap-y-0.5 text-fg-muted">
            <span className="capitalize">{card.card_type}</span>
            {card.level != null && (
              <span>
                {t("play.inspect.lv")}
                {card.level}
              </span>
            )}
            {card.dp != null && (
              <span className="stat">
                {card.dp} {t("play.inspect.dp")}
              </span>
            )}
            {card.play_cost != null && (
              <span className="stat">
                {t("detail.cost")} {card.play_cost}
              </span>
            )}
          </div>
          {loc && loc.digi_types.length > 0 && (
            <div className="mt-1 truncate text-fg-muted">{loc.digi_types.join(" / ")}</div>
          )}
        </div>
      </div>
      {loc?.effect && <PreviewSection label={t("detail.effect")} text={loc.effect} origin={loc.text_origins?.effect} />}
      {loc?.inherited_effect && <PreviewSection label={t("detail.inherited")} text={loc.inherited_effect} origin={loc.text_origins?.inherited_effect} />}
      {loc?.security_effect && <PreviewSection label={t("detail.security")} text={loc.security_effect} origin={loc.text_origins?.security_effect} />}
    </div>
  );
}

function PreviewSection({ label, text, origin }: { label: string; text: string; origin?: TextOrigin }) {
  return (
    <div>
      <div className="text-[11px] font-extrabold uppercase tracking-widest text-fg-muted">{label}</div>
      <p className="mt-0.5 whitespace-pre-wrap text-xs leading-relaxed text-fg">
        <EffectText text={text} origin={origin} interactive={false} />
      </p>
    </div>
  );
}
