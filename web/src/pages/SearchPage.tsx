import { useEffect, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { getSearch } from "../api/client";
import { useDebounce } from "../hooks/useDebounce";
import CardCell from "../components/CardCell";
import FilterPanel from "../components/FilterPanel";
import { FACETS } from "../lib/facets";
import type { ArtImage, SearchDoc } from "../types";

const LIMIT = 24;
// The URL stores each facet under its FACET id — derive the key list so adding a facet to
// lib/facets propagates to clear-all + active-count without editing this file.
const FACET_KEYS = FACETS.map((f) => f.id);

export default function SearchPage() {
  const { t, i18n } = useTranslation();
  const [sp, setSp] = useSearchParams();

  // URL is the source of truth for search state (comma-separated facets).
  const csv = (k: string) => {
    const v = sp.get(k);
    return v ? v.split(",").filter(Boolean) : [];
  };
  const urlQ = sp.get("q") ?? "";
  const colors = csv("color");
  const cardTypes = csv("type");
  const attributes = csv("attribute");
  const rarities = csv("rarity");
  const levels = csv("level");
  const costs = csv("cost");
  const showArts = sp.get("arts") === "1";
  const page = Math.max(1, Number(sp.get("page") ?? "1"));

  // Keyword input is local + debounced, then written back to the URL.
  const [qInput, setQInput] = useState(urlQ);
  const q = useDebounce(qInput, 300);
  useEffect(() => {
    setQInput((cur) => (cur === urlQ ? cur : urlQ));
  }, [urlQ]);
  useEffect(() => {
    if ((sp.get("q") ?? "") === q) return;
    const next = new URLSearchParams(sp);
    if (q) next.set("q", q);
    else next.delete("q");
    next.set("page", "1");
    setSp(next, { replace: true });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [q]);

  /** Update params; resetPage=true for filter/toggle changes. */
  const patch = (mut: (p: URLSearchParams) => void, resetPage = true) => {
    const next = new URLSearchParams(sp);
    mut(next);
    if (resetPage) next.set("page", "1");
    setSp(next, { replace: true });
  };

  /** Toggle one value within a comma-separated facet param. */
  const toggle = (key: string, value: string) =>
    patch((p) => {
      const cur = (p.get(key) ?? "").split(",").filter(Boolean);
      const next = cur.includes(value) ? cur.filter((x) => x !== value) : [...cur, value];
      if (next.length) p.set(key, next.join(","));
      else p.delete(key);
    });

  const activeCount = FACET_KEYS.reduce((n, k) => n + csv(k).length, 0);
  const clearAll = () => patch((p) => FACET_KEYS.forEach((k) => p.delete(k)));

  // Filter panel is collapsed by default; auto-open when filters are active
  // (e.g. arriving via a shared link), so applied filters stay visible.
  const [open, setOpen] = useState(activeCount > 0);

  const { data, isLoading, isError, isPlaceholderData } = useQuery({
    queryKey: ["search", q, colors, cardTypes, attributes, rarities, levels, costs, page],
    queryFn: () =>
      getSearch({
        q: q || undefined,
        colors,
        cardTypes,
        attributes,
        rarities,
        levels: levels.map(Number),
        costs: costs.map(Number),
        page,
        limit: LIMIT,
      }),
    placeholderData: keepPreviousData,
  });

  const totalPages = data ? Math.max(1, Math.ceil(data.total / LIMIT)) : 1;

  // When "show alt-art" is on, expand each card into one tile per print of the
  // current display language (falling back to English, then the base card).
  type Tile = { card: SearchDoc; art: ArtImage | null };
  const tiles: Tile[] = data
    ? showArts
      ? data.hits.flatMap((c): Tile[] => {
          const arts = c.langs[i18n.language]?.arts ?? c.langs.en?.arts ?? [];
          return arts.length
            ? arts.map((a) => ({ card: c, art: a }))
            : [{ card: c, art: null }];
        })
      : data.hits.map((c): Tile => ({ card: c, art: null }))
    : [];

  return (
    <div className="mx-auto max-w-7xl px-4 py-6">
      <div className="mb-3 flex items-center gap-2">
        <div className="flex min-w-0 flex-1 items-center gap-2 rounded-lg border border-border-strong bg-surface px-3 py-2.5 transition-colors focus-within:border-accent">
          <span aria-hidden className="text-fg-subtle">
            ⌕
          </span>
          <input
            value={qInput}
            onChange={(e) => setQInput(e.target.value)}
            placeholder={t("search.placeholder")}
            aria-label={t("search.placeholder")}
            className="min-w-0 flex-1 bg-transparent text-sm text-fg outline-none placeholder:text-fg-subtle"
          />
        </div>
        <Link
          to="/docs/search"
          aria-label={t("nav.help")}
          title={t("nav.help")}
          className="focus-ring-visible flex h-10 w-10 flex-none items-center justify-center rounded-full border border-border text-fg-muted transition-colors hover:border-accent hover:text-fg"
        >
          ?
        </Link>
      </div>

      <div className="mb-4">
        <FilterPanel
          open={open}
          onToggleOpen={() => setOpen((o) => !o)}
          selected={{ color: colors, type: cardTypes, level: levels, cost: costs, attribute: attributes, rarity: rarities }}
          onToggle={toggle}
          activeCount={activeCount}
          onClear={clearAll}
          altArt={{
            checked: showArts,
            onChange: (checked) =>
              patch((p) => (checked ? p.set("arts", "1") : p.delete("arts")), false),
          }}
        />
      </div>

      {isError ? (
        <div className="rounded-lg border border-danger/40 bg-danger/10 p-4 text-sm text-danger-text">
          {t("search.error")}
        </div>
      ) : isLoading ? (
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6">
          {Array.from({ length: LIMIT }).map((_, i) => (
            <div
              key={i}
              className="aspect-[5/7] animate-pulse rounded-lg border border-border bg-surface-raised"
            />
          ))}
        </div>
      ) : !data || data.hits.length === 0 ? (
        <div className="panel app-grid flex flex-col items-center gap-2 py-16 text-center">
          <span aria-hidden className="text-3xl text-fg-subtle">
            ⌕
          </span>
          <span className="text-sm text-fg-muted">{t("search.noResults")}</span>
        </div>
      ) : (
        <>
          <div className="mb-2 text-sm text-fg-muted">{t("search.total", { n: data.total })}</div>
          <div
            className={`grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 ${
              isPlaceholderData ? "opacity-60" : ""
            }`}
          >
            {tiles.map(({ card, art }) => (
              <CardCell
                key={art ? `${card.id}-${art.parallel_id}` : card.id}
                card={card}
                art={art ?? undefined}
              />
            ))}
          </div>

          <div className="mt-6 flex items-center justify-center gap-3">
            <button
              disabled={page <= 1}
              onClick={() => patch((p) => p.set("page", String(page - 1)), false)}
              className="btn btn-ghost border border-border"
            >
              {t("pagination.prev")}
            </button>
            <span className="stat text-sm text-fg-muted">
              {page} / {totalPages}
            </span>
            <button
              disabled={page >= totalPages}
              onClick={() => patch((p) => p.set("page", String(page + 1)), false)}
              className="btn btn-ghost border border-border"
            >
              {t("pagination.next")}
            </button>
          </div>
        </>
      )}
    </div>
  );
}
