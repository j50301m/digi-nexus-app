import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import LanguageDetector from "i18next-browser-languagedetector";

import en from "../locales/en.json";
import ja from "../locales/ja.json";
import zhHant from "../locales/zh-Hant.json";
import zhHans from "../locales/zh-Hans.json";

void i18n
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    resources: {
      en: { translation: en },
      ja: { translation: ja },
      "zh-Hant": { translation: zhHant },
      "zh-Hans": { translation: zhHans },
    },
    fallbackLng: "zh-Hant",
    supportedLngs: ["en", "ja", "zh-Hant", "zh-Hans"],
    // Treat `zh`, `zh-TW`, etc. by exact supported tags only.
    load: "currentOnly",
    detection: { order: ["localStorage", "navigator"], caches: ["localStorage"] },
    interpolation: { escapeValue: false },
  });

export default i18n;
