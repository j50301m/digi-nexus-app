import { useState } from "react";
import { useTranslation } from "react-i18next";
import { usePopover } from "../../hooks/usePopover";
import AccountSettings from "./AccountSettings";
import { useAuth } from "./AuthProvider";

export default function UserMenu() {
  const { t } = useTranslation();
  const auth = useAuth();
  const { open, setOpen, wrapRef } = usePopover();
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [deleted, setDeleted] = useState(false);

  if (!auth.user) {
    return (
      <div className="app-header__account-entry">
      {deleted && <p role="status" className="text-sm text-fg">{t("auth.delete.success")}</p>}
      <button
        type="button"
        className="btn btn-ghost flex-none whitespace-nowrap px-2"
        onClick={() => { setDeleted(false); auth.openLogin(); }}
        disabled={auth.restoring}
      >
        <PersonIcon />
        <span className="text-sm">{t("auth.loginRegister")}</span>
      </button>
      </div>
    );
  }

  return (
    <div ref={wrapRef} className="header-popover-anchor">
      <button
        type="button"
        className="btn btn-ghost px-2"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("auth.accountMenu")}
        onClick={() => setOpen((v) => !v)}
      >
        <PersonIcon />
        <span className="app-header__name truncate text-sm font-medium text-fg" title={auth.user.display_name}>{auth.user.display_name}</span>
        {!auth.user.email_verified && (
          <span className="text-warning-text" title={t("auth.unverifiedShort")} aria-label={t("auth.unverifiedShort")}>
            ⚠
          </span>
        )}
        <span aria-hidden="true" className="text-xs text-fg-subtle">
          ▾
        </span>
      </button>

      {open && (
        <div role="menu" className="panel header-popover z-50 w-56 p-1 shadow-lg">
          <div className="truncate px-3 py-2 text-xs text-fg-muted">{auth.user.email}</div>
          <button
            type="button"
            role="menuitem"
            className="btn btn-ghost w-full justify-start"
            onClick={() => {
              setOpen(false);
              setSettingsOpen(true);
            }}
          >
            {t("auth.accountSettings")}
          </button>
          <button
            type="button"
            role="menuitem"
            className="btn btn-ghost w-full justify-start text-danger-text"
            onClick={() => {
              setOpen(false);
              auth.logout();
            }}
          >
            {t("auth.logout")}
          </button>
        </div>
      )}

      {settingsOpen && <AccountSettings onClose={() => setSettingsOpen(false)} onDeleted={() => { setSettingsOpen(false); setDeleted(true); }} />}
    </div>
  );
}

function PersonIcon() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" />
      <circle cx="12" cy="7" r="4" />
    </svg>
  );
}
