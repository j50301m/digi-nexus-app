// About: the single consolidation page for site meta — what the site is, where to report
// issues, how to support it, and the full disclaimer. Grows by adding sections here, never
// by spawning sibling pages.
import { useEffect, type ReactNode } from "react";
import { useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import SiteStatus from "../features/status/SiteStatus";

const REPO_URL = "https://github.com/j50301m/digi-nexus-app";
// The build-time Ko-fi URL enables the About page support button.
const DONATE_URL: string = import.meta.env.VITE_DONATE_URL ?? "";

export default function AboutPage() {
  const { t } = useTranslation();
  const { hash } = useLocation();
  // react-router doesn't scroll to #anchors, and scroll lives on <main>, not the window.
  useEffect(() => {
    if (!hash) return;
    document.getElementById(hash.slice(1))?.scrollIntoView();
  }, [hash]);

  return (
    <div className="mx-auto max-w-5xl p-4 sm:p-6">
      <h1 className="page-title mb-2">{t("about.title")}</h1>
      <p className="mb-6 text-fg-muted">{t("about.intro")}</p>

      <section id="server-status" className="mb-6 scroll-mt-4" aria-labelledby="server-status-title">
        <h2 id="server-status-title" className="section-title mb-3 text-base">{t("siteStatus.open")}</h2>
        <SiteStatus />
      </section>

      <section className="mb-6">
        <SectionHeading>{t("about.githubTitle")}</SectionHeading>
        <div className="panel p-4">
          <p className="mb-3 text-sm text-fg-muted">{t("about.githubBody")}</p>
          <a href={REPO_URL} target="_blank" rel="noreferrer" className="btn btn-accent">
            <GitHubIcon />
            {t("about.githubButton")}
          </a>
        </div>
      </section>

      <section className="mb-6">
        <SectionHeading>{t("about.supportTitle")}</SectionHeading>
        <div className="panel p-4">
          <p className="mb-3 text-sm text-fg-muted">{t("about.supportBody")}</p>
          {DONATE_URL ? (
            <a href={DONATE_URL} target="_blank" rel="noreferrer" className="btn btn-accent">
              <KofiIcon />
              {t("about.supportButton")}
            </a>
          ) : (
            <button type="button" className="btn btn-accent" disabled>
              <KofiIcon />
              {t("about.supportButton")} · {t("about.supportSoon")}
            </button>
          )}
        </div>
      </section>

      <section id="disclaimer" className="scroll-mt-4">
        <SectionHeading>{t("about.disclaimerTitle")}</SectionHeading>
        <ol className="panel flex list-decimal flex-col gap-2 p-4 pl-9 text-sm text-fg-muted">
          <li>{t("about.d1")}</li>
          <li>{t("about.d2")}</li>
          <li>{t("about.d3")}</li>
          <li>{t("about.d4")}</li>
          <li>{t("about.d5")}</li>
        </ol>
      </section>
    </div>
  );
}

function SectionHeading({ children }: { children: ReactNode }) {
  return <h2 className="mb-2 text-sm font-semibold text-fg-muted">{children}</h2>;
}

/* Brand marks from Simple Icons (CC0), inlined so no dependency or network fetch. */

function GitHubIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" />
    </svg>
  );
}

function KofiIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M11.351 2.715c-2.7 0-4.986.025-6.83.26C2.078 3.285 0 5.154 0 8.61c0 3.506.182 6.13 1.585 8.493 1.584 2.701 4.233 4.182 7.662 4.182h.83c4.209 0 6.494-2.234 7.637-4a9.5 9.5 0 0 0 1.091-2.338C21.792 14.688 24 12.22 24 9.208v-.415c0-3.247-2.13-5.507-5.792-5.87-1.558-.156-2.65-.208-6.857-.208m0 1.947c4.208 0 5.09.052 6.571.182 2.624.311 4.13 1.584 4.13 4v.39c0 2.156-1.792 3.844-3.87 3.844h-.935l-.156.649c-.208 1.013-.597 1.818-1.039 2.546-.909 1.428-2.545 3.064-5.922 3.064h-.805c-2.571 0-4.831-.883-6.078-3.195-1.09-2-1.298-4.155-1.298-7.506 0-2.181.857-3.402 3.012-3.714 1.533-.233 3.559-.26 6.39-.26m6.547 2.287c-.416 0-.65.234-.65.546v2.935c0 .311.234.545.65.545 1.324 0 2.051-.754 2.051-2s-.727-2.026-2.052-2.026m-10.39.182c-1.818 0-3.013 1.48-3.013 3.142 0 1.533.858 2.857 1.949 3.897.727.701 1.87 1.429 2.649 1.896a1.47 1.47 0 0 0 1.507 0c.78-.467 1.922-1.195 2.623-1.896 1.117-1.039 1.974-2.364 1.974-3.897 0-1.662-1.247-3.142-3.039-3.142-1.065 0-1.792.545-2.338 1.298-.493-.753-1.246-1.298-2.312-1.298" />
    </svg>
  );
}
