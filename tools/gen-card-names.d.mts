/** Four official translations, keyed by the printed Japanese name. */
export interface CardNameTranslations {
  en: string;
  ja: string;
  "zh-Hant": string;
  "zh-Hans": string;
}

/** Export the names carried by compiled rename declarations. */
export function emittedNames(root: string): string[];

/** Resolve compiled names against the official corpus; reject missing or ambiguous rows. */
export function buildTable(root: string, names?: string[]): Record<string, CardNameTranslations>;
