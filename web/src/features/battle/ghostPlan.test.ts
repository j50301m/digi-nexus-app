// The audited event → ghost table, as assertions. Each row was checked against the
// rules by hand BEFORE it was written down here — none of it is a snapshot of what the code
// happened to do.
import { describe, expect, it } from "vitest";
import type { ClientEvent } from "../../types";
import type { AnchorRect } from "./battleAnchors";
import { planGhosts, type GhostPlanCtx } from "./ghostPlan";
import { nextHidden, NO_HIDDEN } from "./hiddenInstances";

const ANCHORS: Record<string, AnchorRect> = {
  "hand:you": { x: 600, y: 900, w: 80, h: 112 },
  "hand:opp": { x: 600, y: 100, w: 80, h: 112 },
  "deck:you": { x: 1000, y: 800, w: 80, h: 112 },
  "deck:opp": { x: 1000, y: 200, w: 80, h: 112 },
  "trash:you": { x: 100, y: 800, w: 80, h: 112 },
  "trash:opp": { x: 100, y: 200, w: 80, h: 112 },
  "sec:you": { x: 1000, y: 700, w: 80, h: 112 },
  "sec:opp": { x: 1000, y: 300, w: 80, h: 112 },
  "eggdeck:you": { x: 50, y: 800, w: 80, h: 112 },
  "breeding:you": { x: 200, y: 800, w: 80, h: 112 },
  "inst:7": { x: 500, y: 700, w: 80, h: 112 }, // the viewer's own Digimon (bottom half)
  "inst:9": { x: 500, y: 300, w: 80, h: 112 }, // the opponent's Digimon (top half)
};

const ctx = (over: Partial<GhostPlanCtx> = {}): GhostPlanCtx => {
  let id = 1;
  return {
    rect: (key) => (key == null ? null : (ANCHORS[key] ?? null)),
    viewer: 0,
    ownerOf: iid => iid === 7 ? 0 : iid === 9 ? 1 : undefined,
    cards: {} as never,
    handSlot: () => null,
    takePlayOrigin: () => null,
    nextId: () => id++,
    ...over,
  };
};

/** `kind: from → to [hidden iid]` — the shape the audit table was read in. */
const describeGhosts = (events: ClientEvent[], c = ctx()) =>
  planGhosts(events, c).ghosts.map((g) => {
    const at = (x: number, y: number) =>
      Object.entries(ANCHORS).find(([, a]) => Math.abs(a.x - x) < 1 && Math.abs(a.y - y) < 1)?.[0] ??
      `(${Math.round(x)},${Math.round(y)})`;
    const from = at(g.sx + g.w / 2, g.sy + g.h / 2);
    const to = at(g.dx + g.w / 2, g.dy + g.h / 2);
    return `${g.kind}: ${from} → ${to}${g.sourceIid != null ? ` [${g.sourceIid}]` : ""}`;
  });

describe("ghost plan", () => {
  it.each([
    ["a played card flies from the hand to its slot", [{ Played: { player: 0, card: { iid: 7, card: "ST1-02" } } }], ["land: hand:you → inst:7 [7]"]],
    ["a digivolution is a ring in place, not a second card", [{ Digivolved: { card: { iid: 7, card: "ST1-03" } } }], ["glow: inst:7 → inst:7"]],
    ["a draw arcs from the deck to the hand", [{ Drew: { player: 0, n: 1 } }], ["draw: deck:you → hand:you"]],
    ["a security check turns the card in place on the stack", [{ SecurityChecked: { player: 1, revealed: { card: "ST1-05" } } }], ["flip: sec:opp → sec:opp"]],
    ["a hatch carries the egg into breeding", [{ Moved: { player: 0, from: "EggDeck", to: "Breeding", cards: ["ST1-01"] } }], ["hatch: eggdeck:you → breeding:you"]],
  ] as [string, ClientEvent[], string[]][])("%s", (_name, events, expected) => {
    expect(describeGhosts(events)).toEqual(expected);
  });

  // Departures — the family that must also stay hidden afterwards (see hiddenInstances).
  it.each([
    ["deletion bursts on the card, then carries it to its owner's trash", [{ Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Battle" } }], ["burst: inst:7 → inst:7", "leave: inst:7 → trash:you [7]"]],
    ["a return to the deck flies to that side's deck", [{ LeftField: { card: { iid: 7, card: "ST1-02" }, to: "DeckBottom" } }], ["leave: inst:7 → deck:you [7]"]],
    ["a bounce flies to that side's hand", [{ LeftField: { card: { iid: 7, card: "ST1-02" }, to: "Hand" } }], ["leave: inst:7 → hand:you [7]"]],
    ["the opponent's card leaves toward the OPPONENT's zones", [{ LeftField: { card: { iid: 9, card: "ST1-03" }, to: "DeckBottom" } }], ["leave: inst:9 → deck:opp [9]"]],
    [
      "a mass deletion sends each card to its own side's trash",
      [
        { Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Effect" } },
        { Deleted: { card: { iid: 9, card: "ST1-03" }, cause: "Effect" } },
      ],
      ["burst: inst:7 → inst:7", "leave: inst:7 → trash:you [7]", "burst: inst:9 → inst:9", "leave: inst:9 → trash:opp [9]"],
    ],
  ] as [string, ClientEvent[], string[]][])("%s", (_name, events, expected) => {
    expect(describeGhosts(events)).toEqual(expected);
  });

  // A peel is NOT a departure: the Digimon survives, lowered. Hiding its tile would erase a card
  // that is still on the board, so the ghost names no source and reports the surviving face.
  it("a stack trash peels the top without hiding the instance", () => {
    const { ghosts } = planGhosts(
      [{ StackTrashed: { card: { iid: 7, card: "ST1-03" }, cards: ["ST1-02"] } }],
      ctx(),
    );
    expect(describeGhosts([{ StackTrashed: { card: { iid: 7, card: "ST1-03" }, cards: ["ST1-02"] } }])).toEqual([
      "leave: inst:7 → trash:you",
    ]);
    expect(ghosts[0]?.peel).toEqual({ iid: 7, face: "ST1-03" });
  });

  // `sourceIid` here masks a DESTINATION until the ghost arrives — the opposite of a departure.
  it("a security card promoted to the battle area masks its destination", () => {
    expect(
      describeGhosts([{ SecurityCardMoved: { player: 0, card: "ST1-05", to: "BattleArea", to_iid: 7 } }]),
    ).toEqual(["land: sec:you → inst:7 [7]"]);
  });

  it("an attack lunges 42% of the way toward its target and masks the attacker", () => {
    expect(
      describeGhosts([
        { AttackDeclared: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, target: { iid: 9 } } },
      ]),
    ).toEqual(["lunge: inst:7 → (500,532) [7]"]);
  });

  it("an attack on the player aims at the defender's security stack", () => {
    expect(
      describeGhosts([
        { AttackDeclared: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, target: null } },
      ]),
    ).toEqual(["lunge: inst:7 → (710,532) [7]"]);
  });

  it("a re-announced attack does not lunge twice", () => {
    expect(
      describeGhosts([
        { AttackDeclared: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, target: null, switched: true } },
      ]),
    ).toEqual([]);
  });

  it("moves an intact battle Digimon back to breeding", () => {
    const events: ClientEvent[] = [{ Moved: { player: 0, from: "BattleArea", to: "Breeding", cards: ["P-143"], from_iid: 7 } }];
    expect(describeGhosts(events)).toEqual(["land: inst:7 → breeding:you [7]"]);
    const { ghosts } = planGhosts(events, ctx());
    expect(nextHidden(NO_HIDDEN, ghosts).has(7)).toBe(true);
  });

  // `Moved { from: BattleArea }` — the battle area has no zone anchor (each instance has its own
  // spot), so the take-off point can only come from the instance the engine names in `from_iid`
  // These three are the paths a player watches a card leave a Digimon by.
  it.each([
    [
      "a top card placed face down on security flies from the Digimon it was peeled off",
      [{ Moved: { player: 0, from: "BattleArea", to: "Security", cards: [null], from_iid: 7 } }],
      ["leave: inst:7 → sec:you"],
    ],
    [
      "a top card returned to hand arcs from the Digimon to the hand",
      [{ Moved: { player: 0, from: "BattleArea", to: "Hand", cards: [null], from_iid: 7 } }],
      ["draw: inst:7 → hand:you"],
    ],
    [
      "cards stored under a leaving Digimon fly from it to the trash",
      [{ Moved: { player: 0, from: "BattleArea", to: "Trash", cards: ["ST1-02"], from_iid: 7 } }],
      ["leave: inst:7 → trash:you"],
    ],
    [
      "the opponent's Digimon sheds toward the OPPONENT's zones",
      [{ Moved: { player: 1, from: "BattleArea", to: "Security", cards: [null], from_iid: 9 } }],
      ["leave: inst:9 → sec:opp"],
    ],
  ] as [string, ClientEvent[], string[]][])("%s", (_name, events, expected) => {
    expect(describeGhosts(events)).toEqual(expected);
  });

  // A peel is not a departure and the Digimon SURVIVES all but the third path above — naming it as
  // the ghost's source would hide a tile that is still on the board (see hiddenInstances).
  it("a card shed from the battle area never hides the Digimon it left", () => {
    const { ghosts } = planGhosts(
      [{ Moved: { player: 0, from: "BattleArea", to: "Security", cards: [null], from_iid: 7 } }],
      ctx(),
    );
    expect(ghosts[0]?.sourceIid).toBeUndefined();
    expect(ghosts[0]?.peel).toBeUndefined();
  });

  // Frozen replays recorded have no `from_iid`. There is still no take-off point,
  // so they present nothing — the legacy behaviour, deliberately unchanged.
  it("a battle-area move with no named instance still presents nothing", () => {
    expect(describeGhosts([{ Moved: { player: 0, from: "BattleArea", to: "Security", cards: [null] } }])).toEqual([]);
  });

  // An id the board no longer draws (the instance left in an earlier push) resolves to no rect —
  // the same nothing, never a ghost taking off from the origin.
  it("a battle-area move naming an unknown instance presents nothing", () => {
    expect(
      describeGhosts([{ Moved: { player: 0, from: "BattleArea", to: "Security", cards: [null], from_iid: 404 } }]),
    ).toEqual([]);
  });
});

it.each([0, 1])("uses ownership rather than the nearest trash from viewer %s", viewer => {
  const input = ctx({ viewer, ownerOf: () => 0, rect: key => key === "inst:7"
    ? { x: 100, y: 100, w: 80, h: 112 } : key === "trash:you"
    ? { x: 900, y: 800, w: 80, h: 112 } : key === "trash:opp"
    ? { x: 100, y: 100, w: 80, h: 112 } : null });
  for (const event of [
    { Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Effect" } },
    { StackTrashed: { card: { iid: 7, card: "ST1-03" }, cards: ["ST1-02"] } },
  ] satisfies ClientEvent[]) {
    const leave = planGhosts([event], input).ghosts.find(g => g.kind === "leave");
    expect(leave?.dx).toBe((viewer === 0 ? 900 : 100) - 40);
  }
});
it("does not guess a departed card's owner when no verified identity remains", () => {
  const ghosts = planGhosts([{ Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Effect" } }], ctx({ ownerOf: () => undefined })).ghosts;
  expect(ghosts.some(g => g.kind === "leave")).toBe(false);
});
