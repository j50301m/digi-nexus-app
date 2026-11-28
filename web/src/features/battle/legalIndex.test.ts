import { describe, expect, it } from "vitest";
import { createInstance } from "i18next";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";
import { describeAction } from "./format";
import type { Action } from "../../types";
import { buildDragIndex, handDragId, instDropId, subjectActions } from "./legalIndex";

const burst = (hand_idx: number, target: number, tamer: number): Action => ({
  BurstDigivolve: { player: 0, hand_idx, target, tamer },
});
const appFusion = (hand_idx: number, target: number, link_from: number): Action => ({
  AppFusion: { player: 0, hand_idx, target, link_from },
});

describe("buildDragIndex", () => {
  it.each(["en", "ja", "zh-Hant", "zh-Hans"])("distinguishes same-card DNA piles in %s", async (lng) => {
    const i18n = createInstance();
    await i18n.init({ lng, resources: {
      en: { translation: en }, ja: { translation: ja },
      "zh-Hant": { translation: zhHant }, "zh-Hans": { translation: zhHans },
    } });
    const actions: Action[] = [
      { DnaDigivolve: { player: 0, hand_idx: 0, sources: [11, 33] } },
      { DnaDigivolve: { player: 0, hand_idx: 0, sources: [22, 33] } },
    ];
    const ctx = { cards: {}, iidTop: new Map([[11, "ST9-04"], [22, "ST9-04"], [33, "ST9-10"]]), hand: ["ST9-05"], trash: [], t: i18n.t };
    const choices = buildDragIndex(actions).resolve(handDragId(0), instDropId(33));
    const labels = choices.map(choice => describeAction(choice.action, ctx));
    expect(labels[0]).toContain("ST9-04 #11");
    expect(labels[1]).toContain("ST9-04 #22");
    expect(labels.every(label => label.includes("ST9-10 #33"))).toBe(true);
    expect(new Set(labels).size).toBe(2);
  });

  it("offers the same DNA material set when dropped on either source", () => {
    const dna: Action = { DnaDigivolve: { player: 0, hand_idx: 0, sources: [1, 2] } };
    const normal: Action = { Digivolve: { player: 0, hand_idx: 0, target: 2 } };
    const index = buildDragIndex([dna, normal]);
    expect(index.resolve(handDragId(0), instDropId(1)).map(o => o.action)).toEqual([dna]);
    expect(index.resolve(handDragId(0), instDropId(2)).map(o => o.action)).toEqual([dna, normal]);
  });
  it("maps Burst and App Fusion onto the hand → target gesture", () => {
    // They were reachable only from the collapsed fallback list, which asks the player to already
    // know the action exists. Both are "hand card onto a Digimon", exactly like a digivolve.
    const index = buildDragIndex([burst(0, 1, 2), appFusion(1, 3, 3)]);
    expect(index.sources.has(handDragId(0))).toBe(true);
    expect(index.sources.has(handDragId(1))).toBe(true);
    expect(index.resolve(handDragId(0), instDropId(1)).map((o) => o.kind)).toEqual(["burst"]);
    expect(index.resolve(handDragId(1), instDropId(3)).map((o) => o.kind)).toEqual(["appFusion"]);
  });

  it("collapses candidates that differ only in the second field onto one drop", () => {
    // The drop expresses hand + target; which Tamer goes back is a third dimension it cannot
    // carry, so several actions land on one (source, target) pair and the ChoiceMenu picks. The
    // menu is only usable because `describeAction` names that field — see `format.ts`.
    const index = buildDragIndex([burst(0, 1, 2), burst(0, 1, 3)]);
    expect(index.resolve(handDragId(0), instDropId(1))).toHaveLength(2);
  });

  it("leaves the existing digivolve mapping alone alongside them", () => {
    const digivolve: Action = { Digivolve: { player: 0, hand_idx: 0, target: 1 } };
    const index = buildDragIndex([digivolve, burst(0, 1, 2)]);
    expect(index.resolve(handDragId(0), instDropId(1)).map((o) => o.kind)).toEqual(["digivolve", "burst"]);
  });
});

describe("subjectActions", () => {
  const actions: Action[] = [
    { ActivateHandMain: { player: 0, hand_idx: 1 } },
    { ActivateTrashMain: { player: 0, trash_idx: 0 } },
  ];

  it("finds the activation for the card at that engine index", () => {
    expect(subjectActions(actions, { zone: "hand", index: 1, owner: "you" })).toHaveLength(1);
    expect(subjectActions(actions, { zone: "trash", index: 0, owner: "you" })).toHaveLength(1);
  });

  it("offers nothing for a different index in the same zone", () => {
    expect(subjectActions(actions, { zone: "hand", index: 0, owner: "you" })).toEqual([]);
    expect(subjectActions(actions, { zone: "trash", index: 1, owner: "you" })).toEqual([]);
  });

  it("never offers anything on an OPPONENT card", () => {
    // The trash is public and the board draws a pile for both seats, so this list opens over cards
    // that are not ours. `legal_actions` only ever describes the seat to act — matching an
    // opponent's card at index 0 would activate OUR trash card 0, a different card entirely.
    expect(subjectActions(actions, { zone: "trash", index: 0, owner: "opp" })).toEqual([]);
    expect(subjectActions(actions, { zone: "hand", index: 1, owner: "opp" })).toEqual([]);
  });

  it("ignores the zone-less actions", () => {
    expect(subjectActions(["Pass", "AdvancePhase"], { zone: "hand", index: 0, owner: "you" })).toEqual([]);
  });
});
