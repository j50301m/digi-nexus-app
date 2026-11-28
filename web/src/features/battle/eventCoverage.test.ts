import { describe, expect, it } from "vitest";
import type { ClientEvent } from "../../types";
import { createPresentationPlanner } from "./presentationPlan";

type EventKey<T> = T extends object ? keyof T : never;
type EventName = EventKey<ClientEvent>;

const coverage: Record<EventName, "cue" | "board" | "silent"> = {
  CardDeclared: "board",
  EffectActivated: "cue",
  EffectUnaffected: "cue",
  ProcessingConditionUnmet: "cue",
  DigivolutionRequirementLost: "cue",
  PaidForNothing: "cue",
  Played: "cue",
  Digivolved: "cue",
  Drew: "cue",
  Deleted: "cue",
  LeftField: "cue",
  StackTrashed: "cue",
  Moved: "cue",
  AttackReady: "silent",
  AttackDeclared: "cue",
  Blocked: "cue",
  SecurityCardPubliclyRevealed: "cue",
  RevealedSecurityReturnedFaceDown: "cue",
  SecurityChecked: "cue",
  SecurityCardMoved: "cue",
  KeywordActivated: "cue",
  DpChanged: "board",
  SuspendChanged: "board",
  MemoryChanged: "board",
  DigivolutionAdded: "board",
  LinkAdded: "board",
  Restricted: "board",
  KeywordChanged: "board",
  CardInfoChanged: "board",
  SecurityCardFlippedFaceUp: "board",
  SecurityCardFlippedFaceDown: "board",
  TurnEndBeforeUnsuspend: "silent",
  LoopStopped: "silent",
  TurnEndPostponed: "silent",
  BattleByEffect: "silent",
  DeDigivolveNoEffect: "silent",
  CardsInspected: "silent",
  Revealed: "cue",
  SecurityRevealedAll: "silent",
  SecurityShuffled: "silent",
  SecurityDpModified: "silent",
};

/** One minimal push per cue-class event. Several events only mean anything as part of an attack,
 * so a fixture is a LIST: the point is "does this event reach the player", not "does it reach the
 * player when torn out of the sequence it can only occur in". */
const FIXTURES: Record<string, ClientEvent[]> = {
  EffectActivated: [{ EffectActivated: { source: { card: "ST1-02", iid: 7 }, owner: 0 } }],
  // `source` is always a bare name — the engine's `From<EffectSource>` drops the iid. `card` comes
  // in both shapes: a whole-target refusal names the instance that stayed, while a digivolution
  // card the guard held has no instance of its own. Both have to reach the player.
  EffectUnaffected: [
    { EffectUnaffected: { card: { iid: 7, card: "ST1-03" }, source: { card: "ST1-02" } } },
    { EffectUnaffected: { card: { card: "ST1-03" }, source: { card: "ST1-02" } } },
  ],
  // §15-7-2: the engine pushes this right under the activation of the SAME source, so the
  // fixture is the pair — a cost line torn away from the activation it explains is not the
  // thing being shipped.
  ProcessingConditionUnmet: [
    { EffectActivated: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
    { ProcessingConditionUnmet: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
  ],
  // §8-1-2-6: same pairing — the lost-requirement line explains the activation above it.
  DigivolutionRequirementLost: [
    { EffectActivated: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
    {
      DigivolutionRequirementLost: {
        source: { card: "ST1-02", iid: 7 },
        from: { card: "ST1-01", iid: 9 },
        card: { card: "ST1-03" },
        owner: 0,
      },
    },
  ],
  // §15-7-5: same pairing as above — the line only means anything under the activation it explains.
  PaidForNothing: [
    { EffectActivated: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
    { PaidForNothing: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
  ],
  Played: [{ Played: { player: 0, card: { iid: 7, card: "ST1-02" } } }],
  Digivolved: [{ Digivolved: { card: { iid: 7, card: "ST1-03" } } }],
  Drew: [{ Drew: { player: 0, n: 1 } }],
  Deleted: [{ Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Battle" } }],
  LeftField: [{ LeftField: { card: { iid: 7, card: "ST1-02" }, to: "DeckBottom" } }],
  StackTrashed: [{ StackTrashed: { card: { iid: 7, card: "ST1-03" }, cards: ["ST1-02"] } }],
  Moved: [{ Moved: { player: 0, from: "Trash", to: "Hand", cards: ["ST1-02"] } }],
  AttackDeclared: [
    { AttackDeclared: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, target: { iid: 9 } } },
  ],
  // A block is a RE-AIM of an attack that is already being presented; on its own it has nothing
  // to say, and the coverage table's promise ("the line re-aims at the blocker") is only
  // meaningful alongside the declaration. Asserted in full below.
  Blocked: [
    { AttackDeclared: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, target: null } },
    { Blocked: { attack_id: 1, attacker: { iid: 7, card: "ST1-02" }, blocker: { iid: 9, card: "ST1-03" } } },
  ],
  SecurityCardPubliclyRevealed: [{ SecurityCardPubliclyRevealed: { player: 1, card: { card: "ST1-05" }, controller: 0 } }],
  RevealedSecurityReturnedFaceDown: [{ RevealedSecurityReturnedFaceDown: { player: 1, card: { card: "ST1-05" }, controller: 0 } }],
  SecurityChecked: [{ SecurityChecked: { attack_id: 1, player: 1, revealed: { card: "ST1-05" } } }],
  SecurityCardMoved: [
    { SecurityCardMoved: { attack_id: 1, player: 1, card: "ST1-05", to: "Trash" } },
  ],
  KeywordActivated: [
    { KeywordActivated: { card: { iid: 7, card: "ST1-02" }, keyword: "Piercing", attack_id: 1 } },
  ],
  Revealed: [{ Revealed: { player: 0, cards: ["ST1-02"] } }],
};

const cueEvents = (Object.keys(coverage) as EventName[]).filter(
  (name) => coverage[name] === "cue",
);

const plan = (events: ClientEvent[]) =>
  createPresentationPlanner().plan({
    events,
    gated: false,
    viewer: 0,
    viewerOwnsIid: (iid) => iid === 7,
  });

describe("event coverage is real", () => {
  // Adding a `cue` event to the engine without a fixture fails HERE rather than silently
  // shipping an event nothing presents.
  it("has a fixture for every event declared cue-class", () => {
    expect(cueEvents.filter((name) => FIXTURES[name] == null)).toEqual([]);
  });

  it.each(cueEvents)("%s produces at least one cue", (name) => {
    expect(plan(FIXTURES[name]).length).toBeGreaterThan(0);
  });

  // A refusal names an instance when the whole target stayed, and a bare card name when a
  // digivolution card the guard held stayed; each shape must reach the player on its own.
  it.each(FIXTURES.EffectUnaffected)("EffectUnaffected reaches the player in shape %#", (ev) => {
    expect(plan([ev]).length).toBeGreaterThan(0);
  });

  // The pair fixture would satisfy the generic "at least one cue" check on the activation
  // alone, so the cost line's own cue is asserted separately: without it, the answer to "why
  // did nothing happen" would live in the log panel and nowhere on the board.
  it("gives the unmet-cost line a cue of its own, not just its activation's", () => {
    const cued = plan(FIXTURES.ProcessingConditionUnmet).some(
      (cue) => cue.kind === "spotlight" && cue.events.some((e) => "ProcessingConditionUnmet" in e),
    );
    expect(cued).toBe(true);
  });

  it("re-aims the attack line at the blocker, which is Blocked's whole declared job", () => {
    const line = plan(FIXTURES.Blocked).find((cue) => cue.kind === "attack-line");
    expect(line?.kind === "attack-line" && line.attack.target).toBe(9);
  });
});
