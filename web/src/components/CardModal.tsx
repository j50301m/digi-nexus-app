import { useEffect } from "react";
import { useNavigate, useParams, useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import CardDetailView from "./CardDetailView";

/** Detail shown as a popup over the search page (background-location route). */
export default function CardModal() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { cardNumber = "" } = useParams();
  const [sp] = useSearchParams();
  const initialParallel = Number(sp.get("art") ?? "0");

  // Go back to the background (search) location, preserving its state.
  const close = () => navigate(-1);

  // Esc to close + lock background scroll while open.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") navigate(-1);
    };
    document.addEventListener("keydown", onKey);
    const prevOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKey);
      document.body.style.overflow = prevOverflow;
    };
  }, [navigate]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-end justify-center bg-bg/70 sm:items-center sm:p-4"
      onClick={close}
    >
      <div
        role="dialog"
        aria-modal="true"
        onClick={(e) => e.stopPropagation()}
        className="relative max-h-[92vh] w-full overflow-auto rounded-t-2xl border border-border bg-surface p-4 text-fg shadow-xl sm:max-w-3xl sm:rounded-2xl sm:p-6"
      >
        <button
          onClick={close}
          aria-label={t("detail.close")}
          className="absolute right-3 top-3 flex h-8 w-8 items-center justify-center rounded-full bg-surface-raised text-fg-muted hover:bg-border-strong hover:text-fg"
        >
          ✕
        </button>
        {/* key by card number so internal state (chosen language tab / art) resets when
            navigating directly from one card to another without closing the modal. */}
        <CardDetailView key={cardNumber} cardNumber={cardNumber} initialParallel={initialParallel} />
      </div>
    </div>
  );
}
