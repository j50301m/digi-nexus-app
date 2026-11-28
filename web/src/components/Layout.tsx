import { Suspense, useState } from "react";
import { Link, NavLink, Outlet, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import SettingsMenu from "./ui/SettingsMenu";
import UserMenu from "../features/auth/UserMenu";
import DisclaimerModal from "./DisclaimerModal";
import { ANNOUNCEMENTS_PATH } from "../features/announcements/content";
import { SettingsActionsContext } from "./SettingsActions";

export default function Layout() {
  const { t } = useTranslation();
  const [settingsActions, setSettingsActions] = useState<HTMLDivElement | null>(null);
  const navClass = ({ isActive }: { isActive: boolean }) =>
    `focus-ring-visible text-sm whitespace-nowrap transition-colors ${isActive ? "font-semibold text-accent-text" : "text-fg-muted hover:text-fg"}`;
  // Keep battle navigation active across match, lobby and replay routes.
  const location = useLocation();
  const inBattleSection = ["/play", "/lobby", "/online", "/replays", "/replay"].some(
    (p) => location.pathname === p || location.pathname.startsWith(`${p}/`),
  );
  const playClass = ({ isActive }: { isActive: boolean }) =>
    navClass({ isActive: isActive || inBattleSection });
  return (
    <SettingsActionsContext.Provider value={settingsActions}>
    <div className="app-grid flex h-dvh flex-col bg-bg text-fg">
      <header className="app-header flex-none">
        <div className="app-header__inner">
          <Link to="/" className="app-header__brand focus-ring-visible">
            <img src="/brand/diginexus-lockup-dark.svg" alt="DigiNexus" className="logo-dark h-10 w-auto max-w-full object-contain object-left lg:h-12" />
            <img src="/brand/diginexus-lockup-light.svg" alt="DigiNexus" className="logo-light h-10 w-auto max-w-full object-contain object-left lg:h-12" />
          </Link>
          <nav className="app-header__nav">
            <NavLink to="/" end className={navClass}>
              {t("nav.search")}
            </NavLink>
            <NavLink to="/decks" className={navClass}>
              {t("nav.decks")}
            </NavLink>
            <NavLink to="/play" className={playClass}>
              {t("nav.play")}
            </NavLink>
            <NavLink to={ANNOUNCEMENTS_PATH} className={navClass}>
              {t("nav.announcements")}
            </NavLink>
            <NavLink to="/about" className={navClass}>
              {t("nav.about")}
            </NavLink>
          </nav>
          <div className="app-header__actions">
            <SettingsMenu actionsRef={setSettingsActions} />
            <UserMenu />
          </div>
        </div>
      </header>
      {/* Scroll lives on main, not the window, so the header stays put and a page can choose to
          fill the viewport exactly (the battle table) instead of forcing a page scroll. */}
      <main className="min-h-0 flex-1 overflow-y-auto">
        {/* Suspense for the lazily-loaded route chunks lives HERE (around the outlet), not around the
            whole router, so the header/nav stays mounted while a route's chunk loads. */}
        <Suspense fallback={<RouteFallback />}>
          <Outlet />
        </Suspense>
      </main>
      {/* Once-per-day disclaimer — mounted at the shell so it covers every entry route,
          deep links included. */}
      <DisclaimerModal />
    </div>
    </SettingsActionsContext.Provider>
  );
}

/** Brief placeholder shown in the content area while a route's code chunk loads — a HUD skeleton
 * panel, not a bare spinner (honours prefers-reduced-motion via the global base-layer rule). */
function RouteFallback() {
  const { t } = useTranslation();
  return (
    <div className="mx-auto max-w-[1240px] px-4 py-6" role="status" aria-label={t("search.loading")}>
      <div className="h-[50vh] animate-pulse rounded-lg border border-border bg-surface-raised" />
    </div>
  );
}
