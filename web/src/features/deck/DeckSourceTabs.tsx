import { useTranslation } from "react-i18next";

export type DeckSource = "account" | "draft";

export function DeckSourceTabs({ source, disabled, onChange }: {
  source: DeckSource;
  disabled?: boolean;
  onChange: (source: DeckSource) => void;
}) {
  const { t } = useTranslation();

  return (
    <div role="group" aria-label={t("deck.deckSource")} className="grid grid-cols-2 gap-1">
      <button type="button" className="deck-source" aria-pressed={source === "account"} disabled={disabled}
        onClick={() => onChange("account")}>{t("deck.accountDecks")}</button>
      <button type="button" className="deck-source" aria-pressed={source === "draft"} disabled={disabled}
        onClick={() => onChange("draft")}>{t("deck.localDrafts")}</button>
    </div>
  );
}
