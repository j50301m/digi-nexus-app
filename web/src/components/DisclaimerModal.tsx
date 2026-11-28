// Every dismissal path counts as "shown today" once the initial notice check settles.
import { useCallback, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../hooks/useFocusTrap";
import LanguagePicker from "./ui/LanguagePicker";
import { displayPlannedTime, localizeNotices, noticeLink } from "../features/announcements/content";
import { useAnnouncements } from "../features/announcements/useAnnouncements";

const KEY = "dtcg:disclaimerShownOn";

/** Local calendar day — "once per day" should follow the player's clock, not UTC. */
function todayStamp(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

function alreadyShownToday(): boolean {
  try {
    return localStorage.getItem(KEY) === todayStamp();
  } catch {
    // Storage unavailable — fail open: showing the notice is the whole point.
    return false;
  }
}

export default function DisclaimerModal() {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(() => !alreadyShownToday());
  const panelRef = useRef<HTMLDivElement>(null);
  const language = i18n.resolvedLanguage ?? i18n.language;
  const query = useAnnouncements(open);
  const checkingNotice = query.isPending;
  const important = query.isSuccess && query.data.importantId
    ? localizeNotices(query.data, language).find((notice) => notice.id === query.data.importantId)
    : undefined;

  const close = useCallback(() => {
    if (checkingNotice) return;
    try {
      localStorage.setItem(KEY, todayStamp());
    } catch {
      /* storage unavailable — it shows again next load, acceptable */
    }
    setOpen(false);
  }, [checkingNotice]);

  useFocusTrap(panelRef, open);
  useEffect(() => {
    if (open) panelRef.current?.focus();
  }, [open]);
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [open, close]);

  if (!open) return null;
  return (
    // z-[60]: deterministically above LoginModal (z-50), below MaintenanceOverlay (z-[90]).
    <div className="modal-scrim fixed inset-0 z-[60] flex items-center justify-center p-4" onClick={close}>
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("disclaimer.title")}
        tabIndex={-1}
        className="console max-h-[calc(100dvh-2rem)] w-full max-w-md overflow-y-auto outline-none"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Language row FIRST — the modal appears before we can know the visitor's
            language, so switching must not require reading the body text. */}
        <div className="border-b border-border px-5 py-3">
          <LanguagePicker />
        </div>

        <div className="px-5 py-4">
          <h2 className="section-title mb-3 text-base">{t("disclaimer.title")}</h2>
          <p className="mb-2 text-sm leading-relaxed text-fg-muted">{t("disclaimer.line1")}</p>
          <p className="text-sm leading-relaxed text-fg-muted">{t("disclaimer.line2")}</p>
          {checkingNotice && <p role="status" className="mt-3 text-sm text-fg-muted">{t("announcements.loading")}</p>}
        </div>

        {important && (
          <div className="border-t border-border px-5 py-3">
            <h3 className="text-sm font-semibold text-accent-text">{t("announcements.important")}</h3>
            <p className="mt-1 break-words text-sm text-fg" lang={important.language}>{important.title}</p>
            {important.plannedTime && (
              <p className="mt-1 text-sm text-fg-muted">
                {t("announcements.plannedTime")}{" "}
                <time dateTime={important.plannedTime}>{displayPlannedTime(important.plannedTime, language)}</time>
              </p>
            )}
            <Link to={noticeLink(important.id)} className="btn btn-ghost mt-1 px-0" onClick={close}>
              {t("announcements.readFull")}
            </Link>
          </div>
        )}

        <div className="flex items-center justify-between gap-3 border-t border-border px-5 py-3">
          <Link
            to="/about#disclaimer"
            className="focus-ring-visible text-sm text-accent-text hover:underline"
            aria-disabled={checkingNotice}
            onClick={(event) => {
              if (checkingNotice) event.preventDefault();
              else close();
            }}
          >
            {t("disclaimer.full")}
          </Link>
          <button type="button" className="btn btn-accent" onClick={close} disabled={checkingNotice}>
            {t("disclaimer.ok")}
          </button>
        </div>
      </div>
    </div>
  );
}
