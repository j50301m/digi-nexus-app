import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";
import type { RestrictionViolation } from "../../types";

/** Violations for one deck slot in the pre-match check. */
export interface DeckViolations {
  label: string;
  violations: RestrictionViolation[];
}

/** Pre-match restriction warning (hot-seat / vs bot): lists every banned / over-limit /
 * banned-pair issue per deck, with card names when resolved. The match may still start —
 * this simulator warns locally and only ENFORCES the list online (server-side). */
export function RestrictionPrecheckModal({
  decks,
  names,
  effective,
  onConfirm,
  onCancel,
}: {
  decks: DeckViolations[];
  /** number → localized card name (resolved best-effort; falls back to the number). */
  names: Record<string, string>;
  /** The official list's effective date (shown so the player knows WHICH list). */
  effective: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const { t } = useTranslation();
  const panelRef = useRef<HTMLDivElement>(null);
  useFocusTrap(panelRef, true);
  useEffect(() => {
    panelRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return (
    <div className="fixed inset-0 z-[60] flex items-center justify-center bg-bg/70 p-4" onClick={onCancel}>
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("restriction.precheckTitle")}
        tabIndex={-1}
        className="panel w-full max-w-lg overflow-hidden shadow-lg outline-none"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-5 py-4">
          <h2 className="mb-1 text-base font-semibold text-warning-text">{t("restriction.precheckTitle")}</h2>
          <p className="mb-3 text-sm leading-relaxed text-fg-muted">
            {t("restriction.precheckBody", { effective })}
          </p>
          {decks
            .filter((d) => d.violations.length > 0)
            .map((d) => (
              <div key={d.label} className="mb-3">
                <h3 className="mb-1 text-sm font-semibold text-fg">{d.label}</h3>
                <ViolationLines violations={d.violations} names={names} />
              </div>
            ))}
        </div>
        <div className="flex justify-end gap-2 border-t border-border bg-surface-raised px-5 py-3">
          <button type="button" className="btn btn-ghost" onClick={onCancel}>
            {t("restriction.precheckCancel")}
          </button>
          <button type="button" className="btn btn-accent" onClick={onConfirm}>
            {t("restriction.precheckConfirm")}
          </button>
        </div>
      </div>
    </div>
  );
}

/** The per-violation lines, shared by the pre-match modal and the online room error box.
 * `names` resolves numbers to localized card names when available (falls back to numbers). */
export function ViolationLines({
  violations,
  names = {},
}: {
  violations: RestrictionViolation[];
  names?: Record<string, string>;
}) {
  const { t } = useTranslation();
  // The label every deck surface prints for a card — name (number), the bare number while no name
  // is known — with the brackets and the list separator of the UI language, not one language's.
  const card = (n: string) => (names[n] ? t("deckInput.cardLabel", { name: names[n], number: n }) : n);
  const list = (ns: string[]) => ns.map(card).join(t("common.listSeparator"));
  const line = (v: RestrictionViolation): string => {
    switch (v.kind) {
      case "banned":
        return t("restriction.lineBanned", { card: card(v.number) });
      case "over_limit":
        return t("restriction.lineOverLimit", { card: card(v.number), limit: v.limit, count: v.count });
      case "banned_pair":
        return t("restriction.linePair", { a: list(v.a), b: list(v.b) });
    }
  };
  return (
    <ul className="list-disc space-y-1 pl-5 text-sm text-fg-muted">
      {violations.map((v, i) => (
        <li key={i}>{line(v)}</li>
      ))}
    </ul>
  );
}
