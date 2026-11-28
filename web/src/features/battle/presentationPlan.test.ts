import { describe, expect, it } from "vitest";
import { cueBoards } from "./boardStream";
import { unlockedBoard } from "./presentedView";
import type { ClientEvent } from "../../types";
import { createPresentationPlanner, insertBarrier, isTurnDrawCue } from "./presentationPlan";

const attack = (id: number, target: number | null = null): ClientEvent => ({
  AttackDeclared: {
    attack_id: id,
    owner: 0,
    attacker: { iid: id, card: `A${id}` },
    target: target == null ? null : { iid: target, card: `T${target}` },
  },
});

const ready = (id: number, target: number | null = null, proceeds = true): ClientEvent => ({
  AttackReady: { attack_id: id, attacker: { iid: id, card: `A${id}` }, target: target == null ? null : { iid: target }, proceeds },
});

describe("presentation planner", () => {
  it("gives a card becoming digivolution material a cue of its own", () => {
    // The smoke-test frame: a de-digivolve animates, then two cards are placed as material,
    // then a deletion animates. The placements had no cue, so they landed instantly between
    // two animations — read by the player as the order being wrong, when in fact one step
    // simply took no time.
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        {
          StackTrashed: {
            card: { iid: 4, card: "EX12-012" },
            cards: ["EX12-057"],
            de_digivolve: true,
          },
        } as unknown as ClientEvent,
        {
          DigivolutionAdded: { host: { iid: 15, card: "EX12-060" }, card: { card: "EX12-038" } },
        } as unknown as ClientEvent,
        {
          Deleted: { card: { iid: 13, card: "EX12-Paishu" }, cause: "Effect", by: "EX12-060" },
        } as unknown as ClientEvent,
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    // Moves batch into one board cue by design (MoveLayer animates a batch); what matters is
    // that the placement is IN it, so the board waits for it instead of showing it instantly.
    const moves = cues.filter((cue) => cue.kind === "move");
    expect(moves).toHaveLength(1);
    const carried = (moves[0] as { events: ClientEvent[] }).events;
    expect(carried.some((e) => "DigivolutionAdded" in e)).toBe(true);
    expect(carried).toHaveLength(3);
  });

  it("keeps two attack transactions independent", () => {
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [attack(10), attack(20)],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const cuts = cues.filter((cue) => cue.kind === "cutin");
    const moves = cues.filter((cue) => cue.kind === "move");
    expect(cuts).toHaveLength(2);
    expect(moves).toHaveLength(2);
    expect(moves[0].after).toEqual([cuts[0].id]);
    expect(moves[1].after).toEqual([cuts[1].id]);
    expect(moves[1].after).not.toContain(moves[0].id);
  });

  it("serializes attacks through an interleaved attack-agnostic spotlight (a barrier)", () => {
    // An EffectActivated with no attack_id fired BETWEEN two declarations really happened
    // between them — the spotlight is a deliberate global barrier, so the second attack
    // presents after it (true event order), NOT in parallel with the first.
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        attack(10),
        { EffectActivated: { source: { iid: 5, card: "E5" }, timing: null } } as unknown as ClientEvent,
        attack(20),
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const spotlight = cues.find((cue) => cue.kind === "spotlight");
    const cuts = cues.filter((cue) => cue.kind === "cutin");
    expect(spotlight).toBeDefined();
    expect(cuts).toHaveLength(2);
    // The first attack's cut-in precedes the spotlight; the second depends on it.
    expect(spotlight?.after).toContain(cuts[0].id);
    expect(cuts[1].after).toContain(spotlight?.id);
  });

  it("holds one attack through a decision and releases its final blocked target once", () => {
    const planner = createPresentationPlanner();
    expect(
      planner.plan({
        events: [attack(7, 70)],
        gated: true,
        viewer: 0,
        viewerOwnsIid: () => true,
      }),
    ).toEqual([]);
    const cues = planner.plan({
      events: [
        {
          Blocked: {
            attack_id: 7,
            attacker: { iid: 7, card: "A7" },
            blocker: { iid: 71, card: "B71" },
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const line = cues.find((cue) => cue.kind === "attack-line");
    const move = cues.find((cue) => cue.kind === "move");
    expect(line?.kind === "attack-line" ? line.attack.target : null).toBe(71);
    expect(
      move?.kind === "move" && "AttackDeclared" in move.events[0]
        ? move.events[0].AttackDeclared.target?.iid
        : null,
    ).toBe(71);
    expect(cues.filter((cue) => cue.kind === "cutin")).toHaveLength(1);
  });

  it("shows the keyword at the gate but holds the attack until its final target is known", () => {
    const planner = createPresentationPlanner();
    const keyword = planner.plan({
      events: [
        {
          KeywordActivated: {
            card: { iid: 3, card: "EX12-019" },
            keyword: "Engage",
            attack_id: 9,
          },
        },
        attack(9),
      ],
      gated: true,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const spot = keyword.find((cue) => cue.kind === "spotlight");
    expect(keyword.map((cue) => cue.kind)).toEqual(["spotlight"]);

    const released = planner.plan({
      events: [],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const cut = released.find((cue) => cue.kind === "cutin");
    expect(cut?.after).toEqual([spot?.id]);

    const flip = planner.plan({
      events: [
        {
          SecurityChecked: {
            attack_id: 9,
            player: 1,
            revealed: { card: "SEC" },
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const flipMove = flip.find((cue) => cue.kind === "move");
    const reveal = flip.find((cue) => cue.kind === "spotlight");
    expect(reveal?.after).toEqual([flipMove?.id]);

    const fate = planner.plan({
      events: [
        {
          SecurityCardMoved: {
            attack_id: 9,
            player: 1,
            card: "SEC",
            to: "Trash",
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    expect(fate[0].after).toEqual([reveal?.id]);
  });

  it("waits for both the lunge and attack line before resolving the attack", () => {
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        attack(9),
        {
          SecurityChecked: {
            attack_id: 9,
            player: 1,
            revealed: { card: "SEC" },
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const lunge = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "AttackDeclared" in event),
    );
    const line = cues.find((cue) => cue.kind === "attack-line");
    const security = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "SecurityChecked" in event),
    );
    expect(security?.after).toEqual([lunge?.id, line?.id]);
  });

  it("does not credit an unrelated effect with a battle death", () => {
    // Measured from a real match: an attacker with a [When Attacking] box produces exactly this
    // batch, and every deletion in it used to be appended to that box's spotlight — so the
    // defender dying IN BATTLE was announced as the attacker's effect having deleted it.
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        attack(1),
        {
          EffectActivated: {
            source: { iid: 1, card: "ATTACKER" },
            owner: 0,
            timing: "WhenAttacking",
          },
        } as ClientEvent,
        {
          Deleted: { card: { iid: 2, card: "DEFENDER" }, cause: "Battle", attack_id: 1 },
        } as ClientEvent,
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const spotlights = cues.filter((cue) => cue.kind === "spotlight");
    expect(
      spotlights.some(
        (cue) => cue.kind === "spotlight" && cue.events.some((e) => "Deleted" in e),
      ),
    ).toBe(false);
  });

  it("gives a zero-DP deletion a spotlight of its own", () => {
    // The rule check deletes without any effect announcing itself, and it arrives in its own
    // batch (the engine pauses at the leave-prevent poll in between), so there is nothing for it
    // to ride: without this the Digimon just vanishes and the game never says why.
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        {
          Deleted: { card: { iid: 1, card: "VICTIM" }, cause: "DpZero", by_cards: ["EX12-076"] },
        } as ClientEvent,
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const spotlight = cues.find(
      (cue) => cue.kind === "spotlight" && cue.events.some((e) => "Deleted" in e),
    );
    expect(spotlight, "the deletion narrates itself").toBeDefined();
    const move = cues.find((cue) => cue.kind === "move");
    expect(spotlight?.after).toEqual([move?.id]);
  });

  it("keeps effect spotlights at their event position inside an attack", () => {
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        attack(9),
        {
          Deleted: {
            card: { iid: 90, card: "TARGET" },
            cause: "Battle",
            attack_id: 9,
          },
        },
        {
          EffectActivated: {
            source: { iid: 90, card: "TARGET" },
            owner: 1,
            timing: "OnDeletion",
          },
        },
        {
          KeywordActivated: {
            card: { iid: 9, card: "ATTACKER" },
            keyword: "Piercing",
            attack_id: 9,
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const deletion = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "Deleted" in event),
    );
    const effect = cues.find(
      (cue) =>
        cue.kind === "spotlight" &&
        cue.events.some((event) => "EffectActivated" in event),
    );
    const piercing = cues.find(
      (cue) => cue.kind === "spotlight" && cue.keyword?.keyword === "Piercing",
    );
    expect(effect?.after).toContain(deletion?.id);
    expect(piercing?.after).toEqual([effect?.id]);
    expect(
      effect?.kind === "spotlight" &&
        effect.events.some((event) => "Deleted" in event),
    ).toBe(true);
  });

  it("carries a generic spotlight barrier onto an attack held across pushes", () => {
    const planner = createPresentationPlanner();
    const shown = planner.plan({
      events: [
        attack(9),
        {
          EffectActivated: {
            source: { iid: 9, card: "ATTACKER" },
            owner: 0,
            timing: "WhenAttacking",
          },
        },
      ],
      gated: true,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const effect = shown.find((cue) => cue.kind === "spotlight");
    const released = planner.plan({
      events: [],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const cut = released.find((cue) => cue.kind === "cutin");
    expect(cut?.after).toEqual([effect?.id]);
  });

  it.each(["battle deletion", "security reveal"])("releases a resolved attack before a gated %s effect", (boundary) => {
    const planner = createPresentationPlanner();
    const resolved: ClientEvent = boundary === "battle deletion"
      ? { Deleted: { attack_id: 9, card: { iid: 90, card: "BT2-072" }, cause: "Battle" } }
      : { SecurityChecked: { attack_id: 9, player: 1, revealed: { card: "ST1-03" } } };
    const cues = planner.plan({
      events: [attack(9, 90), ready(9, 90), resolved,
        { EffectActivated: { source: { iid: 90, card: "BT2-072" }, owner: 1, timing: "OnDeletion" } },
        { Drew: { player: 1, n: 2 } }],
      gated: true, viewer: 0, viewerOwnsIid: () => true,
    });
    expect(cues[0]?.kind).toBe("cutin");
    const battle = cues.find((c) => c.kind === "move" && c.events.includes(resolved));
    const effect = cues.find((c) => c.kind === "spotlight" && c.events.some((e) => "EffectActivated" in e));
    expect(battle).toBeDefined();
    expect(effect?.after).toContain(battle?.id);
    expect(planner.plan({ events: [], gated: false, viewer: 0, viewerOwnsIid: () => true })).toEqual([]);
  });

  it.each([false, true])("releases retaliation before its deletion choice across a pause=%s", (split) => {
    const planner = createPresentationPlanner();
    const battle: ClientEvent[] = [attack(9, 90), ready(9, 90),
      { Deleted: { attack_id: 9, card: { iid: 90, card: "BT2-074" }, cause: "Battle" } }];
    const retaliation: ClientEvent = { Deleted: { attack_id: 9,
      card: { iid: 9, card: "BT2-076" }, cause: "Effect", by: "BT2-074" } };
    const plan = (events: ClientEvent[], gated = true) => planner.plan({
      events, gated, viewer: 0, viewerOwnsIid: () => true,
    });
    if (split) plan(battle);
    const cues = plan([...(split ? [] : battle), retaliation,
      { EffectActivated: { source: { card: "BT2-076" }, owner: 0, timing: "OnDeletion" } },
      { Drew: { player: 0, n: 2 } }]);
    const departure = cues.find((c) => c.kind === "move" && c.events.includes(retaliation));
    const effect = cues.find((c) => c.kind === "spotlight" && c.events.some((e) => "EffectActivated" in e));
    expect(departure).toBeDefined();
    expect(effect?.after).toContain(departure?.id);
    expect(plan([], false)).toEqual([]);
    expect(plan([attack(9, 90)])).toEqual([]);
    plan(battle);
    planner.reset();
    expect(plan([attack(9, 90)])).toEqual([]);
  });

  it.each(["Effect", "DpZero", "Battle", "LeftField"] as const)("presents pre-battle %s without releasing the outer attack", (cause) => {
    const planner = createPresentationPlanner();
    const plan = (events: ClientEvent[]) => planner.plan({ events, gated: true, viewer: 0, viewerOwnsIid: () => true });
    expect(plan([attack(9)])).toEqual([]);
    const departure: ClientEvent = cause === "LeftField"
      ? { LeftField: { attack_id: 9, card: { iid: 70 }, to: "Hand" } }
      : { Deleted: { attack_id: 9, card: { iid: 70 }, cause } };
    const before = plan([departure, { Drew: { player: 1, n: 2 } }]);
    expect(before.some((c) => c.kind === "move" && c.events.includes(departure))).toBe(true);
    expect(before.some((c) => c.kind === "attack-line")).toBe(false);
    const after = plan([{ Blocked: { attack_id: 9, attacker: { iid: 9 }, blocker: { iid: 71 } } }, ready(9, 71)]);
    const line = after.find((c) => c.kind === "attack-line");
    expect(line?.attack.target).toBe(71);
  });

  it.each([true, false])("honors the resolution boundary within a gated=%s push", (gated) => {
    const planner = createPresentationPlanner();
    const effect: ClientEvent = { EffectActivated: { source: { iid: 9, card: "ST7-09" }, owner: 0, timing: "WhenAttacking" } };
    const cues = planner.plan({ events: [attack(9), effect, ready(9)], gated, viewer: 0, viewerOwnsIid: () => true });
    expect(cues[0]?.kind).toBe("spotlight");
    expect(cues.find((c) => c.kind === "cutin")?.after).toContain(cues[0]?.id);
  });

  it.each([true, false])("does not lunge after cancellation across a pause=%s", (split) => {
    const planner = createPresentationPlanner();
    const plan = (events: ClientEvent[], gated: boolean) => planner.plan({ events, gated, viewer: 0, viewerOwnsIid: () => true });
    if (split) plan([attack(9)], true);
    const cues = plan([...(split ? [] : [attack(9)]),
      { Deleted: { attack_id: 9, card: { iid: 9 }, cause: "Effect" } }, ready(9, null, false)], false);
    expect(cues.some((c) => c.kind === "move" && c.events.some((e) => "Deleted" in e))).toBe(true);
    expect(cues.some((c) => c.kind === "attack-line" || c.kind === "cutin")).toBe(false);
    expect(plan([], false)).toEqual([]);
  });

  it("presents battle, Piercing and security before a security-effect choice", () => {
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        attack(9),
        ready(9, 90),
        {
          Deleted: {
            card: { iid: 90, card: "TARGET" },
            cause: "Battle",
            attack_id: 9,
          },
        },
        {
          KeywordActivated: {
            card: { iid: 9, card: "ATTACKER" },
            keyword: "Piercing",
            attack_id: 9,
          },
        },
        {
          SecurityChecked: {
            attack_id: 9,
            player: 1,
            revealed: { card: "SEC" },
          },
        },
      ],
      gated: true,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const deletion = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "Deleted" in event),
    );
    const piercing = cues.find(
      (cue) => cue.kind === "spotlight" && cue.keyword?.keyword === "Piercing",
    );
    expect(piercing?.after).toEqual([deletion?.id]);
    expect(
      cues.some(
        (cue) =>
          cue.kind === "move" &&
          cue.events.some((event) => "SecurityChecked" in event),
      ),
    ).toBe(true);
  });

  it("joins legacy same-batch attack visuals before its outcome", () => {
    const planner = createPresentationPlanner();
    const legacyAttack: ClientEvent = {
      AttackDeclared: {
        owner: 0,
        attacker: { iid: 9, card: "ATTACKER" },
        target: null,
      },
    };
    const cues = planner.plan({
      events: [
        legacyAttack,
        {
          SecurityChecked: {
            player: 1,
            revealed: { card: "SEC" },
          },
        },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const lunge = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "AttackDeclared" in event),
    );
    const line = cues.find((cue) => cue.kind === "attack-line");
    const security = cues.find(
      (cue) => cue.kind === "move" && cue.events.some((event) => "SecurityChecked" in event),
    );
    expect(security?.after).toEqual([lunge?.id, line?.id]);
  });

  it("keeps one non-attack board batch and suppresses a duplicate security play landing", () => {
    const planner = createPresentationPlanner();
    const cues = planner.plan({
      events: [
        { Drew: { player: 0, n: 1 } },
        { Moved: { player: 0, from: "Trash", to: "Hand", cards: ["A"] } },
        {
          SecurityCardMoved: {
            attack_id: 4,
            player: 1,
            card: "S",
            to: "BattleArea",
            to_iid: 44,
          },
        },
        { Played: { player: 1, card: { iid: 44, card: "S" } } },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const moves = cues.filter((cue) => cue.kind === "move");
    expect(moves).toHaveLength(2);
    expect(moves[0].events).toHaveLength(2);
    expect(moves.flatMap((cue) => cue.events).some((event) => "Played" in event)).toBe(false);
  });
});

describe("insertBarrier", () => {
  const planner = () => createPresentationPlanner();

  // The reported bug: the opponent's turn began, the card was dealt, and only THEN did the
  // board announce whose turn it was.
  it("puts a turn announcement before the new turn's opening draw", () => {
    const p = planner();
    const cues = p.plan({
      events: [
        { EffectActivated: { source: { card: "ST1-02", iid: 7 }, owner: 0 } },
        { LeftField: { card: { iid: 9, card: "ST1-03" }, to: "DeckBottom" } },
        { Drew: { player: 1, n: 1 } },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => false,
    });
    const announce = p.cutIn({ key: "breeding", style: "slash", side: "opp" }, []);
    const batch = insertBarrier(cues, announce, isTurnDrawCue(1));

    const cut = batch.find((c) => c.kind === "cutin");
    const draw = batch.find(isTurnDrawCue(1));
    expect(cut).toBeDefined();
    expect(draw).toBeDefined();
    // The draw waits for the announcement…
    expect(draw?.after).toContain(cut?.id);
    // …and the announcement does not wait for the draw.
    expect(cut?.after).not.toContain(draw?.id);
    // It still comes after everything that belonged to the previous turn.
    const spotlight = batch.find((c) => c.kind === "spotlight");
    expect(cut?.after).toContain(spotlight?.id);
  });

  it("falls back to last place when the batch has no such draw", () => {
    const p = planner();
    const cues = p.plan({
      events: [{ Deleted: { card: { iid: 7, card: "ST1-02" }, cause: "Battle" } }],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
    });
    const announce = p.cutIn({ key: "main", style: "slash", side: "you" }, []);
    const batch = insertBarrier(cues, announce, isTurnDrawCue(1));
    expect(batch[batch.length - 1]?.kind).toBe("cutin");
    expect(batch[batch.length - 1]?.after).toEqual(cues.map((c) => c.id));
  });
});

describe("a draw gets its own beat", () => {
  it("does not share a cue with the effect movements that preceded it", () => {
    const cues = createPresentationPlanner().plan({
      events: [
        { Moved: { player: 1, from: "Security", to: "Trash", cards: ["ST1-05"] } },
        { LeftField: { card: { iid: 1, card: "ST1-03" }, to: "DeckBottom" } },
        { Drew: { player: 1, n: 1 } },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => false,
      isolateDrawFor: 1,
    });
    const moves = cues.filter((c) => c.kind === "move");
    expect(moves).toHaveLength(2);
    expect(moves[0]?.kind === "move" && moves[0].events.map((e) => Object.keys(e)[0])).toEqual([
      "Moved",
      "LeftField",
    ]);
    expect(moves[1]?.kind === "move" && moves[1].events.map((e) => Object.keys(e)[0])).toEqual(["Drew"]);
  });

  // The whole point: with the draw on its own, the turn announcement fits BETWEEN the previous
  // turn's board movements and the new turn's opening draw.
  it("lets the turn announcement sit between the old turn's moves and the new turn's draw", () => {
    const p = createPresentationPlanner();
    const cues = p.plan({
      events: [
        { LeftField: { card: { iid: 1, card: "ST1-03" }, to: "DeckBottom" } },
        { Drew: { player: 1, n: 1 } },
      ],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => false,
      isolateDrawFor: 1,
    });
    const batch = insertBarrier(cues, p.cutIn({ key: "breeding", style: "slash", side: "opp" }, []), isTurnDrawCue(1));
    const kinds = batch.map((c) =>
      c.kind === "cutin" ? "cutin" : c.kind === "move" ? c.events.map((e) => Object.keys(e)[0]).join("+") : c.kind,
    );
    expect(kinds).toEqual(["LeftField", "cutin", "Drew"]);
  });
});

describe("board-boundary grouping", () => {
  // Consecutive moves batch into one cue by design — but only while they share a board. Two
  // events that settled on DIFFERENT boards must animate against different anchor positions, so
  // grouping them would plan the second one's ghosts from where things were a board ago.
  const moved = (iid: number): ClientEvent =>
    ({ Moved: { card: { iid, card: `C${iid}` }, player: 0, to: "Trash" } }) as unknown as ClientEvent;

  const planMoves = (events: ClientEvent[], stamps?: Map<ClientEvent, number>) =>
    createPresentationPlanner()
      .plan({
        events,
        gated: false,
        viewer: 0,
        viewerOwnsIid: () => true,
        stampOf: stamps ? (e) => stamps.get(e) : undefined,
      })
      .filter((cue) => cue.kind === "move");

  it("splits a run of moves where the board changed under them", () => {
    const a = moved(1);
    const b = moved(2);
    const cues = planMoves([a, b], new Map([[a, 5], [b, 6]]));
    expect(cues).toHaveLength(2);
    expect(cues.map((c) => c.stamp)).toEqual([5, 6]);
    expect((cues[0] as { events: ClientEvent[] }).events).toEqual([a]);
    expect((cues[1] as { events: ClientEvent[] }).events).toEqual([b]);
  });

  it("keeps moves that settled on the SAME board in one cue", () => {
    // The control for the split above: one settle point really is one moment, and cutting it up
    // would invent an order the rules do not have.
    const a = moved(1);
    const b = moved(2);
    const cues = planMoves([a, b], new Map([[a, 5], [b, 5]]));
    expect(cues).toHaveLength(1);
    expect(cues[0]?.stamp).toBe(5);
    expect((cues[0] as { events: ClientEvent[] }).events).toEqual([a, b]);
  });

  it("an event the stream cannot place closes the group instead of joining it", () => {
    // Every event a push DELIVERS gets a stamp, so this is the held-across-pushes case: an event
    // whose own push carried no boards. Folding it into a neighbouring group would make that
    // group claim a board this event never settled on, and the board would be released early.
    const a = moved(1);
    const unplaced = moved(2);
    const c = moved(3);
    const cues = planMoves([a, unplaced, c], new Map([[a, 7], [c, 8]]));
    expect(cues).toHaveLength(3);
    expect(cues.map((cue) => cue.stamp)).toEqual([7, undefined, 8]);
  });

  it("carries no stamp at all when the push has no board stream", () => {
    // Replay frames, mock boards and legacy servers: one cue, no stamp, whole-push rule.
    const cues = planMoves([moved(1), moved(2)]);
    expect(cues).toHaveLength(1);
    expect(cues[0]?.stamp).toBeUndefined();
  });

  it.each([false, true])("releases a pre-attack departure before the attack cues (cross-push=%s)", (crossPush) => {
    const planner = createPresentationPlanner();
    const declared = attack(10);
    const departed: ClientEvent = { Deleted: { card: { iid: 2 }, cause: "Effect", attack_id: 10 } };
    const boundary = ready(10);
    const stamps = new Map([[declared, 12], [departed, 14], [boundary, 15]]);
    const options = { viewer: 0, viewerOwnsIid: () => true, stampOf: (e: ClientEvent) => stamps.get(e) };
    if (crossPush) planner.plan({ ...options, events: [declared], gated: true });
    const cues = planner.plan({ ...options, events: [...(crossPush ? [] : [declared]), departed, boundary], gated: false });
    expect(cues[0]?.kind).toBe("move");
    const attackCues = cues.slice(1);
    expect(attackCues.map((cue) => cue.kind)).toEqual(["cutin", "move", "attack-line"]);
    const boards = cueBoards(cues, 12);
    expect(unlockedBoard(attackCues.map((cue) => boards.get(cue.id)!))).toBe(14);
  });

  it("stamps an attack's move and line with the board the declaration settled on", () => {
    const declared = attack(10, 2);
    const cues = createPresentationPlanner().plan({
      events: [declared],
      gated: false,
      viewer: 0,
      viewerOwnsIid: () => true,
      stampOf: (e) => (e === declared ? 12 : undefined),
    });
    expect(cues.find((c) => c.kind === "move")?.stamp).toBe(12);
    expect(cues.find((c) => c.kind === "attack-line")?.stamp).toBe(12);
    // The announcement holds the outcome without blocking the preceding stage.
    expect(cues.find((c) => c.kind === "cutin")?.stamp).toBe(12);
  });
});
