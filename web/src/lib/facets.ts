// Card-search facet definitions — the single source for the filter chip options shared by the
// Search page and the Deck builder's add-cards panel (previously duplicated inline in each).
// Pure data, no React: a facet's stable `id` doubles as its URL/state key and `cardColorBg` key.

/** One multi-select facet: its option list plus how to render it. */
export interface FacetDef {
  /** Stable key — used as the URL param / local-state key and the React key. */
  id: string;
  /** i18n key for the row label (e.g. "filter.color"). */
  labelKey: string;
  options: string[];
  /** Capitalize the option labels (lowercased data like colours / card types). */
  capitalize?: boolean;
  /** Prefix each option with its card-colour dot (the colour facet). */
  dot?: boolean;
}

export const FACETS: FacetDef[] = [
  { id: "color", labelKey: "filter.color", options: ["red", "blue", "yellow", "green", "black", "purple", "white"], capitalize: true, dot: true },
  { id: "type", labelKey: "filter.type", options: ["digimon", "option", "tamer", "digi-egg"], capitalize: true },
  { id: "level", labelKey: "filter.level", options: ["2", "3", "4", "5", "6", "7"] },
  { id: "cost", labelKey: "filter.cost", options: Array.from({ length: 21 }, (_, i) => String(i)) /* 0–20 */ },
  { id: "attribute", labelKey: "filter.attribute", options: ["Virus", "Vaccine", "Data", "Free", "Variable", "Unknown"] },
  { id: "rarity", labelKey: "filter.rarity", options: ["C", "U", "R", "SR", "SEC", "P", "UR"] },
];
