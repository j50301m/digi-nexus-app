// Local multi-select facet state for the deck builder's add-cards panel.

/** Keys mirror the lib/facets FACET ids so the shared <FilterPanel> can read/toggle them directly.
 *  A `type` alias (not an interface) so it carries an implicit index signature → assignable to the
 *  panel's `Record<string, string[]>` selected prop. */
export type Facets = {
  color: string[];
  type: string[];
  level: string[];
  cost: string[];
  attribute: string[];
  rarity: string[];
};

export const EMPTY_FACETS: Facets = { color: [], type: [], level: [], cost: [], attribute: [], rarity: [] };
