// Deck-builder grouping helpers — pure transforms over deck cards + their resolved metadata.

import type { CardMeta, DeckCard } from "../../lib/deck";

export interface MainGroup {
  label: string;
  total: number;
  cards: DeckCard[];
}

/** Group main-deck cards by level (Digimon) or type (Tamer/Option), ordered. */
export function groupMain(main: DeckCard[], metas: Record<string, CardMeta>): MainGroup[] {
  const map = new Map<string, DeckCard[]>();
  for (const c of main) {
    const m = metas[c.number];
    let key: string;
    if (!m) key = "…";
    else if (m.cardType === "digimon") key = m.level != null ? `Lv.${m.level}` : "Lv.—";
    else key = m.cardType.charAt(0).toUpperCase() + m.cardType.slice(1);
    if (!map.has(key)) map.set(key, []);
    map.get(key)!.push(c);
  }
  const order = (k: string) =>
    k.startsWith("Lv.") ? parseInt(k.slice(3)) || 40 : k === "Tamer" ? 100 : k === "Option" ? 101 : 200;
  return [...map.entries()]
    .sort((a, b) => order(a[0]) - order(b[0]))
    .map(([label, cards]) => ({ label, cards, total: cards.reduce((s, c) => s + c.count, 0) }));
}

/** Color totals for a set of cards (each colour counted per copy), descending. */
export function groupColors(cards: DeckCard[], metas: Record<string, CardMeta>): [string, number][] {
  const totals: Record<string, number> = {};
  for (const c of cards) {
    for (const col of metas[c.number]?.colors ?? []) totals[col] = (totals[col] ?? 0) + c.count;
  }
  return Object.entries(totals).sort((a, b) => b[1] - a[1]);
}
