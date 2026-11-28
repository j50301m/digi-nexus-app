import { describe, expect, it } from "vitest";
import { createGroupedPickPolicy, type GroupedSelection } from "./groupedPickPolicy";

type Constraints = Parameters<typeof createGroupedPickPolicy>[0];
const base = (groups: Constraints["groups"], optionCount = 3): Constraints =>
  ({ groups, optionCount, minTotal: 0 });

describe("grouped choice policy", () => {
  it("prepares forced choices once and never moves an already assigned card", () => {
    const constraints = base([
      { eligible: [0, 1], min: 1, max: 1 },
      { eligible: [0], min: 1, max: 1 },
    ], 2);
    constraints.groups.forEach(group => Object.freeze(group.eligible));
    Object.freeze(constraints.groups);
    Object.freeze(constraints);
    const before = structuredClone(constraints);
    const policy = createGroupedPickPolicy(constraints);
    expect(policy.initialSelection).toEqual([{ i: 0, g: 1 }]);
    const selected = Object.freeze(policy.initialSelection.map(item => Object.freeze({ ...item })));
    expect(policy.transition(selected, { index: 0, group: 0 })).toBe(selected);
    expect(policy.evaluate(selected).canConfirm).toBe(false);
    const next = policy.transition(selected, { index: 1, group: 0 });
    const snapshot = policy.evaluate(next);
    expect(snapshot.indices).toEqual([0, 1]);
    expect(snapshot.canConfirm).toBe(true);
    expect(snapshot.groups.map(group => [group.count, group.limit, group.met])).toEqual([
      [1, 1, true], [1, 1, true],
    ]);
    expect(snapshot.groups[0].options[0]).toEqual({
      active: false, disabled: true, barred: true, reason: "takenOtherRole",
    });
    expect(constraints).toEqual(before);
    expect(policy.initialSelection).toEqual([{ i: 0, g: 1 }]);
    expect(policy.evaluate(next)).toEqual(snapshot);
  });

  it("uses replacement source counts and retains click order", () => {
    const policy = createGroupedPickPolicy({
      ...base([{ eligible: [0, 1], min: 0, max: 1 }, { eligible: [2], min: 0, max: 1 }]),
      minTotal: 1, zones: ["Trash", "Hand", "Trash"], zoneLimits: [{ zone: "Trash", max: 1 }],
    });
    let selected: GroupedSelection = [];
    selected = policy.transition(selected, { index: 0, group: 0 });
    expect(policy.evaluate(selected).groups[1].options[2].disabled).toBe(true);
    expect(policy.transition(selected, { index: 2, group: 1 })).toBe(selected);
    selected = policy.transition(selected, { index: 1, group: 0 });
    expect(policy.evaluate(selected).groups[1].options[2].disabled).toBe(false);
    selected = policy.transition(selected, { index: 2, group: 1 });
    expect(policy.evaluate(selected).indices).toEqual([1, 2]);
    expect(policy.evaluate(selected).canConfirm).toBe(true);
  });

  it("keeps a full multi-choice group's extra click as a no-op", () => {
    const policy = createGroupedPickPolicy(base([{ eligible: [0, 1, 2], min: 1, max: 2 }]));
    let selected: GroupedSelection = [];
    selected = policy.transition(selected, { index: 0, group: 0 });
    selected = policy.transition(selected, { index: 1, group: 0 });
    expect(policy.evaluate(selected).groups[0].options[2].disabled).toBe(false);
    expect(policy.transition(selected, { index: 2, group: 0 })).toBe(selected);
  });

  it("reports combo blocking separately from barred reasons", () => {
    const policy = createGroupedPickPolicy({
      ...base([{ eligible: [0, 1, 2], min: 0, max: 3 }]), combos: [[0, 2], [1]],
    });
    const selected = policy.transition([], { index: 0, group: 0 });
    expect(policy.evaluate(selected).groups[0].options[1]).toEqual({
      active: false, disabled: true, barred: false, reason: undefined,
    });
    const completed = policy.transition(selected, { index: 2, group: 0 });
    expect(policy.evaluate(completed).canConfirm).toBe(true);
    const empty = createGroupedPickPolicy({
      ...base([{ eligible: [0], min: 0, max: 1 }], 1), combos: [[]],
    });
    expect(empty.optional).toBe(true);
    expect(empty.evaluate([]).canConfirm).toBe(false);
    expect(empty.evaluate([]).groups[0].limit).toBe(0);
    expect(empty.evaluate([]).groups[0].options[0].disabled).toBe(true);
  });

  it("retains mono-color semantics and reason precedence", () => {
    const policy = createGroupedPickPolicy({
      ...base([{ eligible: [0, 1, 2], min: 0, max: 2 }]),
      colorSets: [["red"], ["red"], ["red", "blue"]],
      zones: ["Trash", "Trash", "Hand"], zoneLimits: [{ zone: "Trash", max: 1 }],
    });
    const selected = policy.transition([], { index: 0, group: 0 });
    const snapshot = policy.evaluate(selected);
    expect(snapshot.groups[0].options[1].reason).toBe("sameColor");
    expect(snapshot.groups[0].options[2].disabled).toBe(false);
    const completed = policy.transition(selected, { index: 2, group: 0 });
    expect(policy.evaluate(completed).canConfirm).toBe(true);
  });

  it("caps required counts at the eligible pool and leaves context indices untouched", () => {
    const policy = createGroupedPickPolicy({
      ...base([{ eligible: [0, 1], min: 0, max: 3 }]), minTotal: 9,
    });
    expect(policy.leftovers).toEqual([2]);
    expect(policy.evaluate([]).context[2].disabled).toBe(true);
    expect(policy.transition([], { index: 2, group: -1 })).toEqual([]);
    const first = policy.transition([], { index: 1, group: 0 });
    expect(policy.evaluate(first).canConfirm).toBe(false);
    const second = policy.transition(first, { index: 0, group: 0 });
    expect(policy.evaluate(second).indices).toEqual([1, 0]);
    expect(policy.evaluate(second).canConfirm).toBe(true);
  });

  it("agrees with exhaustive maximum assignments for every shared three-card pool", () => {
    for (let a = 1; a < 8; a++) for (let b = 1; b < 8; b++) {
      if (!(a & b)) continue;
      const groups = [a, b].map(mask => ({
        eligible: [0, 1, 2].filter(i => mask & (1 << i)), min: 1, max: 1,
      }));
      const assignments: GroupedSelection[] = [];
      const enumerate = (i: number, picked: GroupedSelection) => {
        if (i === 3) { assignments.push(picked); return; }
        enumerate(i + 1, picked);
        groups.forEach((group, g) => {
          if (group.eligible.includes(i) && !picked.some(item => item.g === g)) {
            enumerate(i + 1, [...picked, { i, g }]);
          }
        });
      };
      enumerate(0, []);
      const maximum = Math.max(...assignments.map(selection => selection.length));
      const policy = createGroupedPickPolicy(base(groups));
      for (const assignment of assignments) {
        expect(policy.evaluate(assignment).canConfirm, JSON.stringify({ a, b, assignment }))
          .toBe(assignment.length === maximum);
      }
    }
  });
});
