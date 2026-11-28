import type { Locale, Localized } from "../types";

export const LOCALES: { code: Locale; label: string }[] = [
  { code: "en", label: "EN" },
  { code: "ja", label: "日本語" },
  { code: "zh-Hant", label: "繁中" },
  { code: "zh-Hans", label: "简中" },
];

/** Pick a card's data for `locale`, falling back to English then anything. */
export function pickLocalized(
  langs: Record<string, Localized>,
  locale: string,
): Localized | undefined {
  return langs[locale] ?? langs.en ?? Object.values(langs)[0];
}
