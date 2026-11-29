import type { Ref } from "react";
import { useTranslation } from "react-i18next";
import { usePopover } from "../../hooks/usePopover";
import { useSettings } from "../../hooks/useSettings";
import { useTheme } from "../../hooks/useTheme";
import LanguagePicker from "./LanguagePicker";
import Toggle from "./Toggle";

/** Header settings and route actions; closes on outside click or Escape. */
export default function SettingsMenu({ actionsRef }: { actionsRef: Ref<HTMLDivElement> }) {
  const { t } = useTranslation();
  const { settings, update } = useSettings();
  const { theme, toggle } = useTheme();
  const { open, setOpen, wrapRef } = usePopover();
  const isDark = theme === "dark";

  return (
    <div ref={wrapRef} className="header-popover-anchor">
      <button
        type="button"
        className="btn btn-ghost min-w-10 px-2"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={t("settings.title")}
        title={t("settings.title")}
        onClick={() => setOpen((v) => !v)}
      >
        <GearIcon />
      </button>

      <div
        hidden={!open}
        role="dialog"
        aria-label={t("settings.title")}
        className="console header-popover z-50 w-72"
      >
        <div className="p-3">
          <h2 className="section-title mb-2.5 text-sm">{t("settings.title")}</h2>

          <div className="py-1.5">
            <div className="mb-1.5 text-sm text-fg">{t("settings.language")}</div>
            <LanguagePicker />
          </div>

          <div className="flex items-center justify-between gap-3 py-1.5">
            <div className="text-sm text-fg">{t("settings.theme")}</div>
            {/* Accessible name states the ACTION (target theme), not the current state —
                the visible text alone reads ambiguously to screen readers. */}
            <button
              type="button"
              className="btn btn-ghost min-h-10 px-2"
              aria-label={isDark ? t("settings.themeToLight") : t("settings.themeToDark")}
              title={isDark ? t("settings.themeToLight") : t("settings.themeToDark")}
              onClick={toggle}
            >
              {isDark ? <MoonIcon /> : <SunIcon />}
              <span className="text-xs">
                {isDark ? t("settings.themeDark") : t("settings.themeLight")}
              </span>
            </button>
          </div>

          <SettingRow label={t("settings.autoDeDigivolve")} hint={t("settings.autoDeDigivolveHint")}
            checked={settings.autoDeDigivolve} onChange={v => update({ autoDeDigivolve: v })} />
          <SettingRow label={t("settings.autoMinimumCost")} hint={t("settings.autoMinimumCostHint")}
            checked={settings.autoMinimumCost} onChange={v => update({ autoMinimumCost: v })} />
          <SettingRow label={t("settings.autoSkipIneffective")} hint={t("settings.autoSkipIneffectiveHint")}
            checked={settings.autoSkipIneffective} onChange={v => update({ autoSkipIneffective: v })} />
          <SettingRow label={t("settings.autoCardOrder")} hint={t("settings.autoCardOrderHint")}
            checked={settings.autoCardOrder} onChange={v => update({ autoCardOrder: v })} />
          <SettingRow
            label={t("settings.battleHoverDetail")}
            hint={t("settings.battleHoverDetailHint")}
            checked={settings.battleHoverDetail}
            onChange={(v) => update({ battleHoverDetail: v })}
          />
          <div ref={actionsRef} className="mt-3 flex flex-col items-stretch border-t border-border pt-3 empty:hidden" />
        </div>
      </div>
    </div>
  );
}

function SettingRow({
  label,
  hint,
  checked,
  onChange,
}: {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <div className="flex items-start justify-between gap-3 py-1.5">
      <div className="min-w-0">
        <div className="text-sm text-fg">{label}</div>
        {hint && <div className="mt-0.5 text-xs text-fg-muted">{hint}</div>}
      </div>
      <Toggle checked={checked} onChange={onChange} label={label} />
    </div>
  );
}

function GearIcon() {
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
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </svg>
  );
}

function SunIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32l1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41m11.32-11.32l1.41-1.41" />
    </svg>
  );
}

function MoonIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
    </svg>
  );
}
