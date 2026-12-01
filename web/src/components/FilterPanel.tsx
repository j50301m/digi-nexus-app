import { useTranslation } from "react-i18next";
import FilterChips from "./FilterChips";
import { FACETS } from "../lib/facets";
import { cardColorBg } from "../lib/cardColors";

/** Collapsible facet container shared by Search and the Deck add-cards panel: a header
 *  (title + active-count badge + Clear) over the per-facet chip rows. The owner holds the
 *  selected values + toggle/clear handlers; this component owns only the presentation. */
export default function FilterPanel({
  open,
  onToggleOpen,
  selected,
  onToggle,
  activeCount,
  onClear,
  altArt,
}: {
  open: boolean;
  onToggleOpen: () => void;
  /** facet id → selected values. */
  selected: Record<string, string[]>;
  onToggle: (facetId: string, value: string) => void;
  activeCount: number;
  onClear: () => void;
  /** Optional "show alt-art prints" toggle rendered in the panel footer. */
  altArt?: { checked: boolean; onChange: (checked: boolean) => void };
}) {
  const { t } = useTranslation();
  return (
    <div className="panel overflow-hidden">
      <div className="flex">
        <button
          type="button"
          onClick={onToggleOpen}
          aria-expanded={open}
          className="focus-ring-visible flex min-h-10 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left text-xs font-extrabold text-fg focus-visible:ring-inset focus-visible:ring-offset-0"
        >
          <span aria-hidden className="text-fg-muted">
            {open ? "▾" : "▸"}
          </span>
          {t("filter.title")}
          {activeCount > 0 && (
            <span className="rounded-full bg-accent-fill px-1.5 font-mono text-[10px] font-extrabold tabular-nums text-bg">
              {activeCount}
            </span>
          )}
        </button>
        {activeCount > 0 && (
          <button
            type="button"
            onClick={onClear}
            className="focus-ring-visible min-h-10 shrink-0 cursor-pointer px-2.5 text-[11px] text-fg-muted hover:text-fg hover:underline focus-visible:ring-inset focus-visible:ring-offset-0"
          >
            {t("filter.clear")}
          </button>
        )}
      </div>

      {open && (
        <div className="filter-panel__body">
          {FACETS.map((f) => (
            <FilterChips
              key={f.id}
              label={t(f.labelKey)}
              options={f.options}
              selected={selected[f.id] ?? []}
              onToggle={(v) => onToggle(f.id, v)}
              capitalize={f.capitalize}
              renderDot={
                f.dot
                  ? (v) => <span className={`h-2.5 w-2.5 flex-none rounded-full ${cardColorBg(v)}`} />
                  : undefined
              }
            />
          ))}
          {altArt && (
            <label className="flex cursor-pointer items-center gap-2 pt-0.5 text-xs text-fg-muted">
              <input
                type="checkbox"
                checked={altArt.checked}
                onChange={(e) => altArt.onChange(e.target.checked)}
                className="accent-accent"
              />
              {t("search.showParallels")}
            </label>
          )}
        </div>
      )}
    </div>
  );
}
