import type { CSSProperties, KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent } from "react";
import { useTranslation } from "react-i18next";
import type { SecurityFaceUp } from "../../types";
import { useBoardAnchor } from "./battleAnchors";
import type { CardMap } from "./format";
import { cardName } from "./format";
import type { InspectSubject } from "./CardInspector";
import CardImg from "./CardImg";
import { useBattleHover } from "./HoverDetail";

/** The security stack — stacked card backs with the count. Face-DOWN contents are hidden
 * from both players (§13: count only); FACE-UP cards (`faceup`, public to both seats) show
 * their card face at their real position: visual offset 0 = the TOP of the stack, and paint
 * order follows the pile (the top card covers the ones under it, so a card placed face up at
 * the BOTTOM sits under every back). Tapping or hovering the stack opens the public order
 * (kind "security" — backs for face-down slots). `side` tints the faction edge. `anchorKey`
 * (optional) registers the root as a movement-animation anchor (`MoveLayer`). */
export default function SecurityStack({
  count,
  side,
  anchorKey,
  faceup = [],
  cards,
  onInspect,
}: {
  count: number;
  side: "you" | "opp";
  anchorKey?: string;
  faceup?: SecurityFaceUp[];
  cards?: CardMap;
  /** Opens the security-order popup (face-up cards drill into their detail from there). */
  onInspect?: (s: InspectSubject) => void;
}) {
  const { t } = useTranslation();
  const anchor = useBoardAnchor(anchorKey ?? null);
  const hover = useBattleHover();
  // Cap the visible backs at 5; the count label always shows the true number. Visual index 0 =
  // the top of the stack (`from_top` 0). BUT always extend far enough to include the DEEPEST
  // face-up card — a revealed card placed below the cap (e.g. ST22-10 puts itself face-up at the
  // BOTTOM) must never be hidden. The container grows via `--sec-slots`.
  const deepestFaceup = faceup.reduce((m, f) => Math.max(m, f.from_top), -1);
  // A face-up security card is public information (§3-7) and must never stop being drawn
  // because the count says the stack is shorter than its index — the rendered range is extended
  // to reach it whatever `count` says.
  const slots = Math.max(Math.min(count, Math.max(5, deepestFaceup + 1)), deepestFaceup + 1);
  const upByPos = new Map(faceup.map((f) => [f.from_top, f.card]));
  const faceupNames =
    cards && faceup.length > 0 ? faceup.map((f) => cardName(cards, f.card)).join(t("common.listSeparator")) : "";
  const title =
    `${t("play.zone.security")}: ${count}` +
    (faceupNames ? ` · ${t("play.zone.securityFaceUp")}: ${faceupNames}` : "");
  const subject: InspectSubject = { kind: "security", count, faceup };
  const interactive = !!onInspect;
  return (
    <div className="flex flex-col items-center gap-1">
      {/* --sec-slots grows the stack height when a face-up card sits below the 5-back cap; never
          shrinks below the normal 5-card height (so an under-5 stack looks unchanged). */}
      <div
        className={`security security--${side}`}
        style={{ ["--sec-slots"]: Math.max(5, slots) } as CSSProperties}
        title={title}
        {...(interactive
          ? {
              role: "button",
              tabIndex: 0,
              "aria-label": title,
              onClick: () => onInspect(subject),
              onKeyDown: (e: ReactKeyboardEvent) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  onInspect(subject);
                }
              },
              onMouseEnter: (e: ReactMouseEvent<HTMLElement>) =>
                hover.onEnter(subject, e.currentTarget),
              onMouseLeave: hover.onLeave,
            }
          : {})}
      >
        {/* Deepest slot first so the DOM paint order matches the pile: the stack's TOP card
            (visual index 0) is rendered last and covers the cards under it. */}
        {Array.from({ length: slots }, (_, k) => slots - 1 - k).map((i) => {
          const up = upByPos.get(i);
          // The anchor rides the TOP card, not the wrapper around the pile. A security card
          // checked, trashed or promoted is always this one — anchoring the zone box instead put
          // its take-off point a quarter of a card below it, inside the stack, and dragged the
          // count label's height into the centre on top of that.
          const ref = i === 0 ? anchor : undefined;
          return up && cards ? (
            <div
              key={i}
              ref={ref}
              className="security-card security-card--faceup"
              style={{ ["--i"]: i } as CSSProperties}
              title={cardName(cards, up)}
            >
              <CardImg number={up} cards={cards} cover className="h-full w-full" />
            </div>
          ) : (
            <div key={i} ref={ref} className="security-card card-back" style={{ ["--i"]: i } as CSSProperties} />
          );
        })}
        <span className="security-count">{count}</span>
      </div>
      <span className="text-[10px] uppercase tracking-wide text-fg-muted">{t("play.zone.security")}</span>
    </div>
  );
}
