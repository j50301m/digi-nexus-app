// Pure restriction checks — the frontend mirror of the backend's
// `restriction::check_counts`, driven by the server-fetched snapshot so the list itself
// has a single source. Used by the deck-builder badges/summary and the hot-seat precheck
// (online play is enforced server-side; this never gates anything by itself).

import { cardNumbers, type CardNumberAliases } from "./cardNumbers";
import type { RestrictionList, RestrictionViolation } from "../types";

/** Per-number restriction status for a badge: "banned", a copy limit, or null (free). */
export function restrictionStatus(number: string, list: RestrictionList, aliases: CardNumberAliases = {}): "banned" | number | null {
  const numbers = cardNumbers(number, aliases);
  if (numbers.some((n) => list.banned.includes(n))) return "banned";
  const limits = numbers.flatMap((n) => list.limited[n] === undefined ? [] : [list.limited[n]]);
  return limits.length ? Math.min(...limits) : null;
}

/** Check per-number copy counts (main + egg combined) against the snapshot.
 * Order-stable: banned → over-limit → pairs, mirroring the backend. */
export function checkRestrictions(
  counts: ReadonlyMap<string, number>,
  list: RestrictionList,
): RestrictionViolation[] {
  const out: RestrictionViolation[] = [];
  for (const number of list.banned) {
    const count = counts.get(number) ?? 0;
    if (count > 0) out.push({ kind: "banned", number, count });
  }
  for (const [number, limit] of Object.entries(list.limited)) {
    const count = counts.get(number) ?? 0;
    if (count > limit) out.push({ kind: "over_limit", number, limit, count });
  }
  for (const pair of list.banned_pairs) {
    const present = (side: string[]) => side.filter((n) => (counts.get(n) ?? 0) > 0);
    const a = present(pair.a);
    const b = present(pair.b);
    if (a.length > 0 && b.length > 0) out.push({ kind: "banned_pair", a, b });
  }
  return out;
}

export { countCopies } from "./cardNumbers";

/** Every card number a violation list mentions (for name resolution), deduped. */
export function violationNumbers(violations: RestrictionViolation[]): string[] {
  const out = new Set<string>();
  for (const v of violations) {
    if (v.kind === "banned_pair") {
      for (const n of [...v.a, ...v.b]) out.add(n);
    } else {
      out.add(v.number);
    }
  }
  return [...out];
}
