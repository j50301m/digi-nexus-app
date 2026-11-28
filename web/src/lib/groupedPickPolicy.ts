import type { CardZone, PickGroup, PickZoneLimit } from "../types";

type Group = Pick<PickGroup, "eligible" | "min" | "max">;
export type GroupedSelection = readonly { i: number; g: number }[];
type Reason = "takenOtherRole" | "sameColor" | "zoneLimitReached";
type OptionState = { active: boolean; disabled: boolean; barred: boolean; reason?: Reason };
type Snapshot = {
  indices: number[];
  canConfirm: boolean;
  groups: { count: number; limit: number; met: boolean; options: Record<number, OptionState> }[];
  context: Record<number, OptionState>;
};
type Constraints = {
  groups: readonly Group[];
  optionCount: number;
  minTotal: number;
  allowNone?: boolean;
  zones?: readonly CardZone[];
  zoneLimits?: readonly PickZoneLimit[];
  combos?: readonly (readonly number[])[];
  colorSets?: readonly (readonly string[])[];
};
type Policy = {
  readonly optional: boolean;
  readonly initialSelection: GroupedSelection;
  readonly leftovers: readonly number[];
  transition(selection: GroupedSelection, click: { index: number; group: number }): GroupedSelection;
  evaluate(selection: GroupedSelection): Snapshot;
};

export function createGroupedPickPolicy({
  groups, optionCount, minTotal, allowNone = false, zones, zoneLimits, combos, colorSets,
}: Constraints): Policy {
  const optional = allowNone || (minTotal === 0 &&
    groups.every(g => g.min === 0 || g.eligible.length === 0) &&
    (!combos?.length || combos.some(c => c.length === 0)));
  const hasCombos = !!combos?.length;
  const comboSets = (combos ?? []).map(c => new Set(c));
  const overlapping = !hasCombos && groups.some((g, gi) =>
    groups.slice(gi + 1).some(h => g.eligible.some(i => h.eligible.includes(i))));
  const requiredFill = overlapping ? maxRequirementFill(groups) : 0;
  const totalNeed = Math.min(minTotal, new Set(groups.flatMap(g => g.eligible)).size);
  const groupOf = (i: number) => groups.findIndex(g => g.eligible.includes(i));
  const leftovers = Array.from({ length: optionCount }, (_, i) => i).filter(i => groupOf(i) < 0);
  const limits = groups.map(g => Math.min(g.max, hasCombos
    ? comboSets.reduce((max, combo) => Math.max(max, g.eligible.filter(i => combo.has(i)).length), 0)
    : g.eligible.length));
  const initialSelection: { i: number; g: number }[] = [];
  groups.forEach((g, gi) => {
    if (g.eligible.length > 0 && g.eligible.length === g.min && g.min === g.max) {
      for (const i of g.eligible) {
        if (!initialSelection.some(p => p.i === i)) initialSelection.push({ i, g: gi });
      }
    }
  });
  const countIn = (gi: number, selection: GroupedSelection) => selection.filter(p => p.g === gi).length;
  const withinZoneLimits = (indices: number[]) => (zoneLimits ?? []).every(({ zone, max }) =>
    indices.filter(i => zones?.[i] === zone).length <= max);
  const toggled = (selection: GroupedSelection, i: number, gi: number): GroupedSelection => {
    const current = selection.find(p => p.i === i);
    if (current) return current.g === gi ? selection.filter(p => p.i !== i) : selection;
    const group = groups[gi];
    if (gi < 0 || !group || !group.eligible.includes(i)) return selection;
    if (countIn(gi, selection) >= group.max) {
      return group.max === 1 ? [...selection.filter(p => p.g !== gi), { i, g: gi }] : selection;
    }
    return [...selection, { i, g: gi }];
  };
  // Only equal mono-color pairs conflict; multicolor options remain compatible.
  const canDiffer = (a: readonly string[], b: readonly string[]) =>
    a.length !== 1 || b.length !== 1 || a[0] !== b[0];

  return {
    optional,
    initialSelection,
    leftovers,
    transition(selection: GroupedSelection, click: { index: number; group: number }): GroupedSelection {
      const gi = overlapping ? click.group : groupOf(click.index);
      if (gi < 0 || Number.isNaN(gi)) return selection;
      const next = toggled(selection, click.index, gi);
      return withinZoneLimits(next.map(p => p.i)) ? next : selection;
    },
    evaluate(selection: GroupedSelection): Snapshot {
      const indices = selection.map(p => p.i);
      const counts = groups.map((_, gi) => countIn(gi, selection));
      const groupMet = groups.map((g, gi) =>
        counts[gi] >= Math.min(g.min, g.eligible.length) &&
        counts[gi] <= Math.min(g.max, g.eligible.length));
      const hasColors = !!colorSets?.length;
      const colorClash = (i: number) => hasColors && !indices.includes(i) &&
        indices.some(v => !canDiffer(colorSets?.[i] ?? [], colorSets?.[v] ?? []));
      const zoneClash = (i: number, gi: number) => !indices.includes(i) &&
        !withinZoneLimits(toggled(selection, i, gi).map(p => p.i));
      const comboDead = (i: number) => {
        if (!hasCombos || indices.includes(i)) return false;
        const next = toggled(selection, i, groupOf(i)).map(p => p.i);
        return !comboSets.some(combo => next.every(index => combo.has(index)));
      };
      const comboExact = comboSets.some(combo => combo.size === selection.length &&
        indices.every(i => combo.has(i)));
      const colorsOk = !hasColors || indices.every((v, a) =>
        indices.every((w, b) => b <= a || canDiffer(colorSets?.[v] ?? [], colorSets?.[w] ?? [])));
      const requirementFill = groups.reduce((sum, g, gi) => sum + Math.min(counts[gi], g.min), 0);
      const complete = withinZoneLimits(indices) && (overlapping
        ? groups.every((g, gi) => counts[gi] <= Math.min(g.max, g.eligible.length)) &&
          requirementFill === requiredFill && indices.length >= totalNeed && colorsOk
        : groupMet.every(Boolean) && indices.length >= totalNeed && (!hasCombos || comboExact) && colorsOk);
      const optionState = (i: number, gi: number): OptionState => {
        const owner = selection.find(p => p.i === i)?.g;
        const taken = overlapping && owner !== undefined && owner !== gi;
        const color = colorClash(i);
        const zone = zoneClash(i, overlapping ? gi : groupOf(i));
        const reason = taken ? "takenOtherRole" : color ? "sameColor" :
          zoneClash(i, gi) ? "zoneLimitReached" : undefined;
        return {
          active: overlapping ? owner === gi : indices.includes(i),
          disabled: groupOf(i) < 0 || comboDead(i) || color || zone || taken,
          barred: color || zone || taken,
          reason,
        };
      };
      return {
        indices,
        canConfirm: complete && (!optional || indices.length > 0),
        groups: groups.map((g, gi) => ({
          count: counts[gi],
          limit: limits[gi],
          met: overlapping ? complete && counts[gi] > 0 :
            groupMet[gi] && (groups.length > 1 || indices.length >= totalNeed),
          options: Object.fromEntries(g.eligible.map(i => [i, optionState(i, gi)])),
        })),
        context: Object.fromEntries(leftovers.map(i => [i, optionState(i, -1)])),
      };
    },
  };
}

// Matching sets the completion threshold; it never reassigns the player's selection.
function maxRequirementFill(groups: readonly Group[]): number {
  const caps = groups.map(g => g.min);
  const assigned: number[][] = groups.map(() => []);
  const pool: number[] = [];
  for (const g of groups) for (const i of g.eligible) if (!pool.includes(i)) pool.push(i);
  const tryPlace = (card: number, visited: boolean[]): boolean => {
    for (let gi = 0; gi < groups.length; gi++) {
      if (visited[gi] || !groups[gi].eligible.includes(card)) continue;
      visited[gi] = true;
      if (assigned[gi].length < caps[gi]) {
        assigned[gi].push(card);
        return true;
      }
      for (const other of [...assigned[gi]]) {
        if (tryPlace(other, visited)) {
          const slot = assigned[gi].indexOf(other);
          if (slot >= 0) assigned[gi][slot] = card;
          return true;
        }
      }
    }
    return false;
  };
  for (const card of pool) tryPlace(card, groups.map(() => false));
  return assigned.reduce((sum, group) => sum + group.length, 0);
}
