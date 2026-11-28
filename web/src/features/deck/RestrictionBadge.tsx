import { useTranslation } from "react-i18next";
import { useRulesMeta } from "../../hooks/useRulesMeta";
import { restrictionStatus } from "../../lib/restriction";

/** Informational restriction chip for a card tile: 「禁」 for banned, 「限N」 for
 * copy-limited. Never blocks anything in the builder — the warning lives at match entry.
 * Renders nothing while the snapshot loads or for unrestricted cards (the common case). */
export function RestrictionBadge({ number }: { number: string }) {
  const { t } = useTranslation();
  const { data } = useRulesMeta();
  if (!data) return null;
  const status = restrictionStatus(number, data.restriction, data.card_number_aliases);
  if (status === null) return null;
  const banned = status === "banned";
  // No `title` here: pointer-events-none means this span is never the hover target, so a
  // native tooltip would never fire — the full explanation lives in the card hover preview.
  return (
    <span
      className={`pointer-events-none absolute left-1 top-1 z-10 rounded px-1 py-0.5 text-[10px] font-bold leading-none ${
        banned ? "bg-danger-fill text-bg" : "bg-warning-fill text-bg"
      }`}
    >
      {banned ? t("restriction.bannedBadge") : t("restriction.limitedBadge", { limit: status })}
    </span>
  );
}
