import type { MaterialConstraints } from "../../types";

/** Mirrors the engine's finite matching contract; no card rules are inferred in the client. */
export function completeMaterialOrder(c: MaterialConstraints, selected: number[], prefix: number[] = []): number[] | null {
  return materialAssignment(c, selected, prefix)?.order ?? null;
}

/** Counts and ordering share the same assignment, so a dual-role card counts only once. */
export function materialAssignment(c: MaterialConstraints, selected: number[], prefix: number[] = []): { order: number[]; counts: number[] } | null {
  if (new Set(selected).size !== selected.length || new Set(prefix).size !== prefix.length ||
    selected.some(i => i < 0 || i >= c.eligible.length) || prefix.some(i => !selected.includes(i)) ||
    c.conflicts.some(([a, b]) => selected.includes(a) && selected.includes(b)) ||
    c.limits.some(l => selected.filter(i => l.indices.includes(i)).length > l.max)) return null;
  const remaining = c.capacities.map(n => Math.min(n, selected.length));
  const fits = (i: number, g: number) => c.wildcards.includes(i) || c.eligible[i]?.includes(g);
  const counts = c.capacities.map(() => 0);
  let floor = 0;
  for (const i of prefix) {
    const g = remaining.findIndex((n, g) => g >= floor && n > 0 && fits(i, g));
    if (g < 0) return null;
    remaining[g]--;
    counts[g]++;
    floor = g;
  }
  const slots = remaining.flatMap((n, g) => g < floor ? [] : Array<number>(n).fill(g));
  const owners: (number | null)[] = slots.map(() => null);
  const augment = (i: number, visited: Set<number>): boolean => {
    for (let s = 0; s < slots.length; s++) {
      if (visited.has(s) || !fits(i, slots[s])) continue;
      visited.add(s);
      const other = owners[s];
      if (other == null || augment(other, visited)) { owners[s] = i; return true; }
    }
    return false;
  };
  const rest = selected.filter(i => !prefix.includes(i));
  if (rest.every(i => augment(i, new Set()))) {
    for (const i of rest) counts[slots[owners.indexOf(i)]]++;
    return { order: [...prefix, ...rest.sort((a, b) => slots[owners.indexOf(a)] - slots[owners.indexOf(b)])], counts };
  }
  return null;
}

export function materialConflict(c: MaterialConstraints, selected: number[], i: number): string | undefined {
  if (selected.includes(i)) return undefined;
  const next = [...selected, i];
  if (c.limits.some(l => next.filter(i => l.indices.includes(i)).length > l.max)) return "zoneLimitReached";
  if (c.conflicts.some(([a, b]) => next.includes(a) && next.includes(b))) return "materialSelectionConflict";
  return completeMaterialOrder(c, next) == null ? "materialNoCapacity" : undefined;
}

export function materialSelectionComplete(c: MaterialConstraints, selected: number[], min: number): boolean {
  return selected.length >= min && completeMaterialOrder(c, selected) != null &&
    c.limits.every(l => selected.filter(i => l.indices.includes(i)).length >= (l.min ?? 0));
}

/** Extend a selection using the engine's finite constraints; no card rules are inferred here. */
export function completeMaterialSelection(c: MaterialConstraints, selected: number[], min: number): number[] | null {
  if (completeMaterialOrder(c, selected) == null) return null;
  if (materialSelectionComplete(c, selected, min)) return [...selected];
  if (min > c.eligible.length || min > c.capacities.reduce((n, cap) => n + cap, 0)) return null;
  const clashes = (a: number, b: number) => c.conflicts.some(pair => pair.includes(a) && pair.includes(b));
  // Swapping twins preserves all constraints; skip equivalent siblings, never later copies.
  const classes = c.eligible.map((slots, i) => {
    const twin = c.eligible.findIndex((other, j) => j < i && slots.length === other.length && slots.every((g, n) => g === other[n]) &&
      c.wildcards.includes(i) === c.wildcards.includes(j) && c.limits.every(l => l.indices.includes(i) === l.indices.includes(j)) &&
      c.eligible.every((_, k) => k === i || k === j || clashes(i, k) === clashes(j, k)));
    return twin < 0 ? i : twin;
  });
  const picked = [...selected];
  const extend = (start: number): boolean => {
    if (materialSelectionComplete(c, picked, min)) return true;
    if (picked.length + c.eligible.length - start < min) return false;
    const tried = new Set<number>();
    for (let i = start; i < c.eligible.length; i++) {
      if (picked.includes(i) || tried.has(classes[i])) continue;
      tried.add(classes[i]);
      picked.push(i);
      if (completeMaterialOrder(c, picked) != null && extend(i + 1)) return true;
      picked.pop();
    }
    return false;
  };
  return extend(0) ? picked : null;
}

/** Preserve click priority while keeping a legal completion after every choice. */
export function preferredMaterialOrder(c: MaterialConstraints, selected: number[]): number[] | null {
  if (completeMaterialOrder(c, selected, selected)) return [...selected];
  if (!completeMaterialOrder(c, selected)) return null;
  const ordered: number[] = [];
  while (ordered.length < selected.length) {
    const next = selected.find(i => !ordered.includes(i) && completeMaterialOrder(c, selected, [...ordered, i]) != null);
    if (next == null) return null;
    ordered.push(next);
  }
  return ordered;
}
