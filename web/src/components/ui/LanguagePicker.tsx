import { useTranslation } from "react-i18next";
import { LOCALES } from "../../lib/locale";

/** Four-locale radio row — exactly one locale is active, so radio semantics rather than
 * independent toggles. Shared by SettingsMenu and DisclaimerModal (the disclaimer shows
 * before we can know the visitor's language, so it needs the switcher inline). */
export default function LanguagePicker() {
  const { t, i18n } = useTranslation();
  return (
    <div role="radiogroup" aria-label={t("settings.language")} className="seg">
      {LOCALES.map((l) => {
        const active = l.code === i18n.language;
        return (
          <button
            key={l.code}
            type="button"
            role="radio"
            aria-checked={active}
            className={`seg__btn ${active ? "is-active" : ""}`}
            onClick={() => void i18n.changeLanguage(l.code)}
          >
            {l.label}
          </button>
        );
      })}
    </div>
  );
}
