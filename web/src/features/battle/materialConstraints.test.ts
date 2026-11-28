import { expect, it } from "vitest";
import type { MaterialConstraints } from "../../types";
import { completeMaterialSelection, completeMaterialOrder, materialSelectionComplete, materialConflict, preferredMaterialOrder, materialAssignment } from "./materialConstraints";
const base = (): MaterialConstraints => ({ eligible: [[0, 1], [0], [1]], capacities: [1, 1], wildcards: [], conflicts: [], limits: [] });
it("reassigns the first pick and rejects capacity, duplicate-copy and source violations", () => {
  const c = base();
  expect(completeMaterialOrder(c, [0, 1])).toEqual([1, 0]);
  expect(completeMaterialOrder(c, [0, 0])).toBeNull();
  expect(completeMaterialOrder(c, [0, 1, 2])).toBeNull();
  expect(completeMaterialOrder(c, [0, 1], [0])).toBeNull();
  c.limits = [{ indices: [0, 1], max: 1 }];
  expect(materialConflict(c, [0], 1)).toBe("zoneLimitReached");
  c.conflicts = [[0, 2]];
  expect(materialConflict(c, [0], 2)).toBe("materialSelectionConflict");
  expect(materialConflict(c, [], 2)).toBeUndefined();
});
it("retains alternate complete orders and uses each permitted copy once", () => {
  const c = base(); c.eligible = [[0, 1], [0, 1], [], []]; c.wildcards = [2, 3];
  expect(completeMaterialOrder(c, [0, 1], [1, 0])).toEqual([1, 0]);
  expect(completeMaterialOrder(c, [0, 1], [0, 1])).toEqual([0, 1]);
  expect(completeMaterialOrder(c, [0, 2])).not.toBeNull();
  expect(completeMaterialOrder(c, [2, 3])).not.toBeNull();
  expect(completeMaterialOrder(c, [2, 2])).toBeNull();
});

it("finds a full Assembly beyond a greedy dead end and rejects incomplete branches", () => {
 const c = base(); c.eligible = [[0],[0],[1]]; c.conflicts = [[0,2]];
 expect(completeMaterialSelection(c, [], 2)).toEqual([1,2]);
 expect(completeMaterialSelection(c, [0], 2)).toBeNull();
 expect(completeMaterialSelection(c, [2], 2)).toEqual([2,1]);
});

it("does not search interchangeable copies repeatedly and still allows multiple copies", () => {
 const c: MaterialConstraints = {eligible:Array.from({length:24}, () => [0]), capacities:[7], wildcards:[], limits:[], conflicts:[]};
 let pairs: [number, number][] = [];
 for (let i=0; i<24; i++) for (let j=i+1; j<24; j++) if (Math.floor(i/4) === Math.floor(j/4)) pairs.push([i,j]);
 let reads = 0;
 Object.defineProperty(c, "conflicts", {get: () => {reads++; return pairs;}});
 expect(completeMaterialSelection(c, [], 7)).toBeNull();
 expect(reads).toBeLessThan(5000);
 pairs = [];
 expect(completeMaterialSelection(c, [23], 7)).toEqual([23,0,1,2,3,4,5]);
});


it("keeps legal click order and chooses the earliest completable prefix otherwise", () => {
 const c: MaterialConstraints = {eligible:[[0,1],[0],[1],[0]],capacities:[2,2],wildcards:[],conflicts:[],limits:[]};
 expect(preferredMaterialOrder(c,[3,1,0,2])).toEqual([3,1,0,2]);
 expect(preferredMaterialOrder(c,[2,0,1,3])).toEqual([1,3,2,0]);
 expect(preferredMaterialOrder(c,[0,0])).toBeNull();
 const free={...c,eligible:[[0],[0],[0],[0]],capacities:[4]};
 expect(preferredMaterialOrder(free,[3,1,2,0])).toEqual([3,1,2,0]);
 const flexible={...c,eligible:[[0,1],[0,1]],capacities:[1,1]};
 expect(preferredMaterialOrder(flexible,[0,1])).toEqual([0,1]);
 const blockedFirst={...c,eligible:[[1],[0,1],[0,1]],capacities:[1,2]};
 expect(preferredMaterialOrder(blockedFirst,[0,1,2])).toEqual([1,0,2]);
});

it("requires a destination even when the number of source cards is variable", () => {
 const c: MaterialConstraints = { eligible: [[0],[0],[1],[1]], capacities: [2,1], wildcards: [], conflicts: [],
   limits: [{indices: [2,3], min: 1, max: 1}] };
 expect(materialSelectionComplete(c, [0], 1)).toBe(false);
 expect(completeMaterialSelection(c, [0], 1)).toEqual([0,1,2]);
 expect(materialSelectionComplete(c, [0,2], 1)).toBe(true);
 expect(materialSelectionComplete(c, [2], 1)).toBe(true);
 expect(completeMaterialSelection(c, [2,3], 1)).toBeNull();
});

it("shares role counts with the matching that reassigns overlapping cards and wildcards", () => {
 const c = base();
 expect(materialAssignment(c, [])).toEqual({order:[],counts:[0,0]});
 expect(materialAssignment(c, [0])).toEqual({order:[0],counts:[1,0]});
 expect(materialAssignment(c, [0,1])).toEqual({order:[1,0],counts:[1,1]});
 expect(materialAssignment(c, [1])).toEqual({order:[1],counts:[1,0]});
 expect(materialAssignment(c, [0,1], [1])).toEqual({order:[1,0],counts:[1,1]});
 const wild = {...c, eligible:[[],[0]], wildcards:[0]};
 expect(materialAssignment(wild,[0,1])?.counts).toEqual([1,1]);
 expect(materialAssignment(c, [0,1,2])).toBeNull();
});
