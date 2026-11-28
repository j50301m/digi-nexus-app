import { useEffect } from "react";
import { useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { displayPlannedTime, localizeNotices, noticeAnchor } from "../features/announcements/content";
import { useAnnouncements } from "../features/announcements/useAnnouncements";

export default function AnnouncementsPage() {
  const { t, i18n } = useTranslation();
  const { hash } = useLocation();
  const query = useAnnouncements();
  const language = i18n.resolvedLanguage ?? i18n.language;
  const notices = query.data ? localizeNotices(query.data, language) : [];

  useEffect(() => {
    if (!query.isSuccess || !hash.startsWith("#notice-")) return;
    const notice = document.getElementById(hash.slice(1));
    notice?.focus({ preventScroll: true });
    notice?.scrollIntoView({ block: "start" });
  }, [hash, query.isSuccess]);

  return (
    <div className="mx-auto max-w-3xl px-4 pb-8 pt-6 sm:px-6">
      <h1 className="section-title mb-6 text-xl">{t("nav.announcements")}</h1>
      {query.isPending && <p role="status" className="text-sm text-fg-muted">{t("announcements.loading")}</p>}
      {query.isError && (
        <div className="panel p-4">
          <p role="status" className="text-sm text-fg-muted">{t("announcements.unavailable")}</p>
          <button type="button" className="btn btn-ghost mt-2" disabled={query.isFetching}
            onClick={() => void query.refetch()}>
            {t("maintenance.retry")}
          </button>
        </div>
      )}
      {query.isSuccess && (notices.length === 0
        ? <p className="text-sm text-fg-muted">{t("announcements.empty")}</p>
        : (
          <div className="space-y-4">
            {notices.map((notice) => (
              <article key={notice.id} id={noticeAnchor(notice.id)} tabIndex={-1}
                className="panel focus-ring-visible scroll-mt-4 p-4 sm:p-6" lang={notice.language}>
                {notice.id === query.data.importantId && (
                  <p className="mb-2 text-sm font-semibold text-accent-text" lang={language}>
                    {t("announcements.important")}
                  </p>
                )}
                <h2 className="break-words text-lg font-semibold">{notice.title}</h2>
                {notice.plannedTime && (
                  <p className="mt-2 text-sm text-fg-muted" lang={language}>
                    {t("announcements.plannedTime")}{" "}
                    <time dateTime={notice.plannedTime}>{displayPlannedTime(notice.plannedTime, language)}</time>
                  </p>
                )}
                <div className="announcement-copy mt-4 text-sm leading-relaxed">{notice.body}</div>
              </article>
            ))}
          </div>
        ))}
    </div>
  );
}
