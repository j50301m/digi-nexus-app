import ApiImage from "../../components/ApiImage";
import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { getSearch, imageUrl } from "../../api/client";
import { useCardHover } from "../../components/CardHoverPreview";
import { RestrictionBadge } from "./RestrictionBadge";
import { CopyLimitBadge } from "./CopyLimitBadge";
import { CapReachedLine, type RefusedAdd } from "./CapReachedLine";
import { useDebounce } from "../../hooks/useDebounce";
import FilterPanel from "../../components/FilterPanel";
import type { SearchDoc } from "../../types";
import type { CardMeta } from "../../lib/deck";
import { EMPTY_FACETS, type Facets } from "./facets";

/** The add-cards sidebar: keyword + facet search (shared <FilterPanel>) over the catalogue, results
 * as art tiles. Owns its own search state; surfaces a picked card to the deck via `onAdd`. */
export function AddPanel({
  onAdd,
  refused = null,
  metas = {},
}: {
  onAdd: (c: SearchDoc) => void;
  /** The add the cap just refused, repeated here: the panel is sticky and the results scroll
   * inside it, so this is where the player is looking when a tile click does nothing. */
  refused?: RefusedAdd | null;
  /** The loaded card metas: the refusal names its card by name where one is known. */
  metas?: Record<string, CardMeta>;
}) {
  const { t, i18n } = useTranslation();
  const lang = i18n.language;
  const [qInput, setQInput] = useState("");
  const q = useDebounce(qInput, 300);
  const [facets, setFacets] = useState<Facets>(EMPTY_FACETS);
  const [showArts, setShowArts] = useState(false);
  const [filtersOpen, setFiltersOpen] = useState(false);
  const facetCount = Object.values(facets).reduce((sum, vals) => sum + vals.length, 0);
  const toggleFacet = (key: keyof Facets, value: string) =>
    setFacets((f) => {
      const cur = f[key];
      return { ...f, [key]: cur.includes(value) ? cur.filter((x) => x !== value) : [...cur, value] };
    });
  const clearFacets = () => setFacets(EMPTY_FACETS);

  const { data: results } = useQuery({
    queryKey: ["deck-search", q, facets],
    enabled: q.length > 0 || facetCount > 0,
    queryFn: () =>
      getSearch({
        q: q || undefined,
        colors: facets.color,
        cardTypes: facets.type,
        attributes: facets.attribute,
        rarities: facets.rarity,
        levels: facets.level.map(Number),
        costs: facets.cost.map(Number),
        page: 1,
        limit: 30,
      }),
  });

  return (
    <aside className="sticky top-[18px] rounded-xl border border-border-strong bg-bg/50 p-3.5">
      <p className="mb-2.5 text-[11px] font-extrabold uppercase tracking-widest text-fg-muted">{t("deck.addTitle")}</p>
      {/* The copy nearest the click is the one announced; the bar's is the same sentence. */}
      {refused && <CapReachedLine refused={refused} metas={metas} announce className="mb-2.5" />}
      <div className="mb-2 flex items-center gap-2 rounded-lg border border-border-strong bg-surface px-3 py-2.5">
        <span aria-hidden className="text-fg-subtle">
          ⌕
        </span>
        <input
          value={qInput}
          onChange={(e) => setQInput(e.target.value)}
          placeholder={t("deck.addPlaceholder")}
          aria-label={t("deck.addPlaceholder")}
          className="min-w-0 flex-1 bg-transparent text-sm text-fg outline-none placeholder:text-fg-subtle"
        />
      </div>

      {/* collapsible facet filters — shared component with the Search page */}
      <div className="mb-3">
        <FilterPanel
          open={filtersOpen}
          onToggleOpen={() => setFiltersOpen((o) => !o)}
          selected={facets}
          onToggle={(id, v) => toggleFacet(id as keyof Facets, v)}
          activeCount={facetCount}
          onClear={clearFacets}
          altArt={{ checked: showArts, onChange: setShowArts }}
        />
      </div>

      <div className="grid max-h-[70vh] grid-cols-[repeat(auto-fill,minmax(96px,1fr))] gap-3 overflow-y-auto p-0.5">
        {results?.hits.flatMap((c) => {
          const name = c.langs[lang]?.name ?? c.card_number;
          // With "show alt-art" on, expand each card into one tile per print (current language,
          // falling back to English); otherwise just the base image. Either way, adding a tile adds
          // the base print (deck add-by-number, parallel 0).
          const arts = showArts ? (c.langs[lang]?.arts ?? c.langs.en?.arts ?? []) : [];
          const prints = arts.length
            ? arts
            : [{ parallel_id: 0, image_path: c.langs[lang]?.image_path ?? c.langs.en?.image_path }];
          return prints.map((a) => (
            <AddResult
              key={`${c.id}-${a.parallel_id}`}
              name={name}
              number={c.card_number}
              image={a.image_path ?? null}
              copyLimit={c.deck_copy_limit}
              onAdd={() => onAdd(c)}
            />
          ));
        })}
      </div>
    </aside>
  );
}

/** One add-cards search result: bare art + reveal-on-hover `+` badge; click adds a copy. */
function AddResult({
  name,
  number,
  image,
  copyLimit,
  onAdd,
}: {
  name: string;
  number: string;
  image: string | null;
  /** The card's printed §2-3-4-6 cap (chip), when it prints one — shown BEFORE the pick. */
  copyLimit: number | null | undefined;
  onAdd: () => void;
}) {
  const hover = useCardHover();
  return (
    <button
      type="button"
      onClick={onAdd}
      aria-label={name}
      className="add-result"
      onMouseEnter={(e) => hover.onEnter(number, e.currentTarget)}
      onMouseLeave={hover.onLeave}
    >
      <RestrictionBadge number={number} />
      {/* Bottom-right: the hover "+" hint owns the top-right corner. */}
      <CopyLimitBadge limit={copyLimit} corner="bottom-right" />
      {image ? <ApiImage src={imageUrl(image)} alt={name} loading="lazy" /> : <div className="add-result__ph">{number}</div>}
      <span aria-hidden className="add-result__badge">
        +
      </span>
    </button>
  );
}
