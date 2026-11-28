import { useTranslation } from "react-i18next";
import { useBoardAnchor } from "./battleAnchors";
import TapIcon from "../../components/ui/TapIcon";

/** A count-only zone stack (deck / egg deck / trash) shown as a labelled card back. When
 * `onClick` is given (the public trash), it becomes a button that opens the card list.
 * `anchorKey` (optional) registers the root as a movement-animation anchor (`MoveLayer`). */
export default function ZoneStack({
  labelKey,
  count,
  variant,
  onClick,
  anchorKey,
  hint,
}: {
  labelKey: string;
  count: number;
  variant: "deck" | "egg" | "trash";
  onClick?: () => void;
  anchorKey?: string;
  /** Something in this pile can be acted on right now — a `{Trash}[Main]` activation. A face-down
   * pile showing only a count gives the player no reason to open it, so the one card that CAN do
   * something stays invisible behind a number. Text, not just colour, per the frontend rules.
   *
   * Word it as a FACT, not an imperative. `.stack-tap` shares its look with the egg deck's
   * `.egg-tap`, where the pulsing word is "Hatch" and tapping hatches — one tap, one thing. This
   * tap only opens the card list, so "Activate" here would promise something that doesn't happen. */
  hint?: string;
}) {
  const { t } = useTranslation();
  const anchor = useBoardAnchor(anchorKey ?? null);
  const inner = (
    <>
      <div className={`zone-stack zone-stack--${variant} ${variant === "deck" ? "card-back" : ""}`}>
        <span className="zone-stack-count">{count}</span>
        {hint && (
          <span className="stack-tap">
            <TapIcon />
            <span className="sr-only">{hint}</span>
          </span>
        )}
      </div>
      <span className="text-[10px] uppercase tracking-wide text-fg-muted">{t(labelKey)}</span>
    </>
  );
  if (onClick) {
    return (
      <button
        ref={anchor}
        type="button"
        className="flex flex-col items-center gap-1 rounded disabled:opacity-50"
        onClick={onClick}
        disabled={count === 0}
        title={hint ? `${t(labelKey)}: ${count} · ${hint}` : `${t(labelKey)}: ${count}`}
      >
        {inner}
      </button>
    );
  }
  return (
    <div ref={anchor} className="flex flex-col items-center gap-1" title={`${t(labelKey)}: ${count}`}>
      {inner}
    </div>
  );
}
