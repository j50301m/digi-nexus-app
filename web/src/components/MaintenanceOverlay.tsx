import { useEffect, useRef, useSyncExternalStore } from "react";
import { createPortal } from "react-dom";
import { useMatch } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../hooks/useFocusTrap";
import { siteVerificationUrl } from "../lib/apiOrigin";
import { getDown, probeNow, subscribe } from "../lib/maintenance";
import { ANNOUNCEMENTS_PATH } from "../features/announcements/content";
import { SERVER_STATUS_PATH } from "../features/status/snapshot";

export default function MaintenanceOverlay() {
  const down = useSyncExternalStore(subscribe, getDown);
  const readingAnnouncements = useMatch(ANNOUNCEMENTS_PATH) !== null;
  const readingAbout = useMatch("/about") !== null;
  const active = down !== null && !readingAnnouncements && !readingAbout;
  const panel = useRef<HTMLDivElement>(null);
  const { t } = useTranslation();
  useFocusTrap(panel, active, true);

  useEffect(() => {
    if (!active) return;
    const root = document.getElementById("root");
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (root) root.inert = true;
    panel.current?.querySelector<HTMLElement>("[data-primary-action]")?.focus();
    const blockEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") event.stopImmediatePropagation();
    };
    document.addEventListener("keydown", blockEscape, true);
    const recheck = () => { void probeNow(); };
    window.addEventListener("focus", recheck);
    return () => {
      window.removeEventListener("focus", recheck);
      document.removeEventListener("keydown", blockEscape, true);
      if (root) root.inert = false;
      if (previous?.isConnected) previous.focus();
    };
  }, [active]);

  if (!active || !down) return null;
  const verification = down === "verification";
  return createPortal(
    <div className="fixed inset-0 z-[90] flex items-center justify-center bg-bg/80 p-4"
      role="alertdialog" aria-modal="true" aria-labelledby="maintenance-title" aria-describedby="maintenance-body">
      <div ref={panel} className="panel app-grid max-h-[calc(100dvh-2rem)] w-full max-w-lg overflow-y-auto p-6 text-center sm:p-8">
        <div className="mb-4 flex items-center justify-center gap-2 text-xs text-fg-muted">
          <span className="h-2 w-2 animate-pulse rounded-full bg-warning" aria-hidden="true" />
          {t("maintenance.probing")}
        </div>
        <h2 id="maintenance-title" className="text-lg font-semibold">
          {t(verification ? "maintenance.accessTitle" : down === "maintenance" ? "maintenance.title" : "maintenance.unreachableTitle")}
        </h2>
        <p id="maintenance-body" className="mt-2 text-sm text-fg-muted">
          {t(verification ? "maintenance.accessBody" : "maintenance.body")}
        </p>
        <div className="mt-6 flex flex-wrap justify-center gap-3">
          {down !== "maintenance" && (
            <a href={siteVerificationUrl()} target="_blank" rel="noopener noreferrer"
              data-primary-action={verification ? "" : undefined}
              className={`btn ${verification ? "btn-accent" : "btn-ghost"}`}>
              {t("maintenance.verify")}
            </a>
          )}
          <button type="button" data-primary-action={!verification ? "" : undefined}
            className={`btn ${verification ? "btn-ghost" : "btn-accent"}`} onClick={() => void probeNow()}>
            {t("maintenance.retry")}
          </button>
          {/* Keep the interrupted game and its draft mounted in the original tab. */}
          <a href={ANNOUNCEMENTS_PATH} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
            {t("nav.announcements")} <span aria-hidden="true">↗</span>
            <span className="sr-only"> {t("announcements.newTab")}</span>
          </a>
          <a href={SERVER_STATUS_PATH} target="_blank" rel="noopener noreferrer" className="btn btn-ghost">
            {t("siteStatus.open")} <span aria-hidden="true">↗</span>
            <span className="sr-only"> {t("announcements.newTab")}</span>
          </a>
        </div>
      </div>
    </div>, document.body,
  );
}
