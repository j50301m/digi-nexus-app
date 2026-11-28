import { NavLink, Outlet } from "react-router-dom";
import { useTranslation } from "react-i18next";

/** Docs section shell — sidebar (top nav on mobile) + nested doc pages.
 *  Extensible: add entries here and a matching nested <Route> in App.tsx. */
const DOCS = [{ to: "search", labelKey: "docs.nav.search" }];

export default function DocsLayout() {
  const { t } = useTranslation();
  return (
    <div className="mx-auto max-w-5xl px-4 py-6">
      <h1 className="page-title mb-4">{t("docs.title")}</h1>
      <div className="grid gap-6 md:grid-cols-[180px_1fr]">
        <nav className="flex gap-2 overflow-x-auto md:flex-col md:gap-1">
          {DOCS.map((d) => (
            <NavLink
              key={d.to}
              to={d.to}
              className={({ isActive }) =>
                `whitespace-nowrap rounded-md px-3 py-1.5 text-sm transition-colors ${
                  isActive
                    ? "bg-accent font-medium text-bg"
                    : "text-fg-muted hover:bg-surface-raised hover:text-fg"
                }`
              }
            >
              {t(d.labelKey)}
            </NavLink>
          ))}
        </nav>
        <div className="min-w-0">
          <Outlet />
        </div>
      </div>
    </div>
  );
}
