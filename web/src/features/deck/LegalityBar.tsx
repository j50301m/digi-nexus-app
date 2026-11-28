import { useTranslation } from "react-i18next";
import type { CardMeta, Legality } from "../../lib/deck";
import type { RestrictionViolation } from "../../types";
import { ColorBar } from "./ColorBar";
import { CapReachedLine, type RefusedAdd } from "./CapReachedLine";
import { cardLabel } from "./cardLabel";

/** The deck legality bar: Main / Egg counts, copy + placement warnings, colour spread, legal pill. */
export function LegalityBar({
  legality,
  deckColors,
  metas = {},
  restriction = [],
  refused = null,
}: {
  legality: Legality;
  deckColors: [string, number][];
  /** Loaded card metas: a card the bar names is labelled by name where one is known. */
  metas?: Record<string, CardMeta>;
  /** Informational official-list violations — shown, never blocking. */
  restriction?: RestrictionViolation[];
  /** An add the copy cap just refused — a refusal the player cannot see reads as a dead button. */
  refused?: RefusedAdd | null;
}) {
  const { t, i18n } = useTranslation();
  const label = (number: string) => cardLabel(t, number, metas, i18n.language);
  return (
    <div className="mb-5 flex flex-wrap items-center gap-4 rounded-lg border border-border-strong bg-bg/50 px-4 py-3">
      <LegalStat label={t("deck.main")} value={legality.mainCount} max={50} ok={legality.mainOk} />
      <LegalStat label={t("deck.egg")} value={legality.eggCount} max={5} ok={legality.eggOk} />
      {legality.overCopies.length > 0 && (
        <span className="text-xs text-danger-text">
          {t("deck.over")}:{" "}
          {legality.overCopies.map((o) => `${o.numbers?.join("／") ?? label(o.number)} ${o.count}/${o.limit}`).join(t("common.listSeparator"))}
        </span>
      )}
      {refused && <CapReachedLine refused={refused} metas={metas} />}
      {restriction.length > 0 && (
        <span className="text-xs text-warning-text">
          {t("restriction.deckSummary")}:{" "}
          {restriction
            .map((v) =>
              v.kind === "banned"
                ? `${label(v.number)} (${t("restriction.bannedBadge")})`
                : v.kind === "over_limit"
                  ? `${label(v.number)} (${t("restriction.limitedBadge", { limit: v.limit })}×${v.count})`
                  : t("restriction.pairShort", { a: v.a.map(label).join("/"), b: v.b.map(label).join("/") }),
            )
            .join(t("common.listSeparator"))}
        </span>
      )}
      {legality.misplaced.length > 0 && (
        <span className="text-xs text-danger-text">
          {t("deck.misplaced")}: {legality.misplaced.map(label).join(t("common.listSeparator"))}
        </span>
      )}
      {deckColors.length > 0 && (
        <div className="flex items-center gap-2">
          <span className="text-[10px] font-extrabold uppercase tracking-widest text-fg-muted">{t("deck.colors")}</span>
          <ColorBar colors={deckColors} />
        </div>
      )}
      <span className={`legal-pill ${legality.legal ? "legal-pill--ok" : "legal-pill--build"}`}>
        {legality.legal ? t("deck.legal") : t("deck.illegal")}
      </span>
    </div>
  );
}

/** One Main/Egg counter in the legality bar: KEY value / max, value lights ok/warning. */
function LegalStat({ label, value, max, ok }: { label: string; value: number; max: number; ok: boolean }) {
  return (
    <div className="flex items-baseline gap-1.5 whitespace-nowrap">
      <span className="text-[10px] font-extrabold uppercase tracking-widest text-fg-muted">{label}</span>
      <span className={`stat text-base font-extrabold ${ok ? "text-accent-2-text" : "text-warning-text"}`}>{value}</span>
      <span className="text-[10px] font-extrabold uppercase tracking-widest text-fg-muted">/ {max}</span>
    </div>
  );
}
