import { Link, useParams, useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import CardDetailView from "../components/CardDetailView";

/** Standalone full page for /cards/:number (direct link / refresh / new tab). */
export default function DetailPage() {
  const { t } = useTranslation();
  const { cardNumber = "" } = useParams();
  const [sp] = useSearchParams();
  const initialParallel = Number(sp.get("art") ?? "0");

  return (
    <div className="mx-auto max-w-4xl px-4 py-6">
      <Link to="/" className="text-sm text-accent-text hover:text-accent-strong hover:underline">
        {t("detail.back")}
      </Link>
      <div className="mt-4">
        <CardDetailView key={cardNumber} cardNumber={cardNumber} initialParallel={initialParallel} />
      </div>
    </div>
  );
}
