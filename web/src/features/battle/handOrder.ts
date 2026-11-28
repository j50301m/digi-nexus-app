import { useCallback, useRef, useState } from "react";
import { arrayMove } from "@dnd-kit/sortable";

export interface HandEntry {
  key: string;
  number: string;
  /** The current engine hand index. Display order must never change this action identity. */
  sourceIndex: number;
}

interface StoredEntry {
  key: string;
  number: string;
}

export function reconcileHandOrder(
  entries: HandEntry[],
  hand: string[],
  nextKey: () => string,
): HandEntry[] {
  const wanted = new Map<string, number>();
  hand.forEach((number) => wanted.set(number, (wanted.get(number) ?? 0) + 1));
  const kept: StoredEntry[] = [];
  entries.forEach(({ key, number }) => {
    const left = wanted.get(number) ?? 0;
    if (left === 0) return;
    wanted.set(number, left - 1);
    kept.push({ key, number });
  });
  hand.forEach((number) => {
    const stillMissing = wanted.get(number) ?? 0;
    if (stillMissing === 0) return;
    wanted.set(number, stillMissing - 1);
    kept.push({ key: nextKey(), number });
  });

  const sourceIndices = new Map<string, number[]>();
  hand.forEach((number, sourceIndex) => {
    const indices = sourceIndices.get(number) ?? [];
    indices.push(sourceIndex);
    sourceIndices.set(number, indices);
  });
  return kept.map((entry) => ({ ...entry, sourceIndex: sourceIndices.get(entry.number)?.shift() ?? -1 }));
}

/** Local display order for a hand. The engine owns card order and action indices; this hook only
 * remembers the player's visual arrangement and maps it back to the latest canonical index. */
export function useHandOrder(hand: string[], ownerKey: number) {
  const next = useRef(0);
  const nextKey = useCallback(() => `hand-entry:${next.current++}`, []);
  const handKey = hand.join("\u0000");
  const [state, setState] = useState(() => ({
    ownerKey,
    handKey,
    entries: reconcileHandOrder([], hand, nextKey),
  }));
  if (state.ownerKey !== ownerKey || state.handKey !== handKey) {
    setState({
      ownerKey,
      handKey,
      entries: reconcileHandOrder(state.ownerKey === ownerKey ? state.entries : [], hand, nextKey),
    });
  }

  const move = useCallback((fromSourceIndex: number, toSourceIndex: number) => {
    if (fromSourceIndex === toSourceIndex) return;
    setState((previous) => {
      const from = previous.entries.findIndex((entry) => entry.sourceIndex === fromSourceIndex);
      const to = previous.entries.findIndex((entry) => entry.sourceIndex === toSourceIndex);
      if (from < 0 || to < 0) return previous;
      return { ...previous, entries: arrayMove(previous.entries, from, to) };
    });
  }, []);

  return { entries: state.entries, move };
}
