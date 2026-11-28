import { useTranslation } from "react-i18next";

export default function SavedDeckStatus({ loading, error, retry }: { loading: boolean; error: boolean; retry: () => void }) {
  const { t } = useTranslation();
  if (!loading && !error) return null;
  return <div className="flex items-center gap-3 text-sm text-fg-muted" role="status">
    <span>{t(error ? "deck.loadError" : "deck.loading")}</span>
    {error && <button type="button" className="btn btn-ghost" onClick={retry}>{t("deck.retry")}</button>}
  </div>;
}
