import type { CardRef, ClientEvent } from "../../types";

export type PresentationChannel = "cutin" | "board" | "line" | "spotlight";
export type CutInStyle = "slash" | "impact" | "letter" | "glitch";
export type CutInSide = "you" | "opp" | "neutral";
export type AttackKeyword = Extract<ClientEvent, { KeywordActivated: unknown }>["KeywordActivated"];

export interface CutInFire {
  key: string;
  style: CutInStyle;
  side: CutInSide;
}

export interface AttackLine {
  attackId?: number;
  attacker: number | null;
  target: number | null;
  mine: boolean;
}

interface CueBase {
  /** Verified resolution stage, independent of the board this cue releases. */
  stage?: number;
  id: number;
  channel: PresentationChannel;
  after: number[];
  /** The board-stream seq this cue explains — the board the player may see once it
   * has finished. Absent on announcements without an explicit boundary: the view gives those the
   * stamp of the cue before them, so an announcement holds the board where it already is
   * instead of releasing the board its own successor is about to explain. */
  stamp?: number;
}

export type PresentationCue =
  | (CueBase & { kind: "cutin"; channel: "cutin"; fire: CutInFire })
  | (CueBase & { kind: "move"; channel: "board"; events: ClientEvent[] })
  | (CueBase & { kind: "attack-line"; channel: "line"; attack: AttackLine })
  | (CueBase & {
      kind: "spotlight";
      channel: "spotlight";
      events: ClientEvent[];
      keyword?: AttackKeyword;
    });
type CueInput = PresentationCue extends infer Cue
  ? Cue extends { id: number }
    ? Omit<Cue, "id">
    : never
  : never;

type AttackTarget = CardRef | null;

function attackIdOf(event: ClientEvent): number | null {
  if ("AttackDeclared" in event) return event.AttackDeclared.attack_id ?? null;
  if ("Blocked" in event) return event.Blocked.attack_id ?? null;
  if ("SecurityChecked" in event) return event.SecurityChecked.attack_id ?? null;
  if ("SecurityCardMoved" in event) return event.SecurityCardMoved.attack_id ?? null;
  if ("Deleted" in event) return event.Deleted.attack_id ?? null;
  if ("LeftField" in event) return event.LeftField.attack_id ?? null;
  if ("KeywordActivated" in event) return event.KeywordActivated.attack_id ?? null;
  return null;
}


function isMoveEvent(event: ClientEvent): boolean {
  return (
    "Played" in event ||
    "Digivolved" in event ||
    "Drew" in event ||
    "SecurityChecked" in event ||
    "SecurityCardMoved" in event ||
    "Deleted" in event ||
    "LeftField" in event ||
    "StackTrashed" in event ||
    // A card becoming digivolution material is a card MOVING. Without this it had no cue at
    // all, so the material appeared instantly between two animated events — the "the order
    // looks wrong" report: nothing was out of order, one step just took no time.
    "DigivolutionAdded" in event ||
    "Moved" in event ||
    ("AttackDeclared" in event && !event.AttackDeclared.switched)
  );
}

function isKeywordCue(event: ClientEvent): event is Extract<ClientEvent, { KeywordActivated: unknown }> {
  return (
    "KeywordActivated" in event &&
    event.KeywordActivated.attack_id != null &&
    (event.KeywordActivated.keyword === "Engage" || event.KeywordActivated.keyword === "Piercing")
  );
}

function isGenericSpotlightEvent(event: ClientEvent): boolean {
  // A reveal is a public fact (§3-1-2) that no other channel shows. The chooser sees
  // the cards in their pick dialog, but the OPPONENT never gets that dialog, and when nothing
  // among the revealed cards qualifies there is no dialog at all — the cards go straight to the
  // trash and, before this, neither player ever saw them.
  // §15-7-2 / §15-7-5: the cost line — unmet, or paid for nothing — follows its own activation
  // spotlight on the same source card. It is its own cue rather than an extra caption on the
  // activation because the two are separated by the cost's own facts (refusals, a partial trash)
  // and reordering them would rewrite what happened.
  return (
    "EffectActivated" in event ||
    "EffectUnaffected" in event ||
    "ProcessingConditionUnmet" in event ||
    "DigivolutionRequirementLost" in event ||
    "PaidForNothing" in event ||
    "Revealed" in event ||
    "SecurityCardPubliclyRevealed" in event ||
    "RevealedSecurityReturnedFaceDown" in event
  );
}

/** Slot `barrier` into an already-planned batch at the first cue matching `boundary`, so it runs
 * after everything before that point and before everything from it onward. With no match it
 * simply goes last, which is the old behaviour.
 *
 * The turn cut-in needs this. A turn change is not an event — the engine just starts reporting a
 * different turn player — so the new turn's opening draw arrives as one more entry in the same
 * batch as the previous turn's last effects. Appending the announcement after every event cue
 * therefore dealt the card first and only then said whose turn it was. */
export function insertBarrier(
  cues: PresentationCue[],
  barrier: PresentationCue,
  boundary: (cue: PresentationCue) => boolean,
): PresentationCue[] {
  const dedupe = (ids: number[]) => Array.from(new Set(ids));
  const at = cues.findIndex(boundary);
  const split = at < 0 ? cues.length : at;
  const before = cues.slice(0, split);
  const gated: PresentationCue = {
    ...barrier,
    stage: barrier.stage ?? cues[split]?.stage ?? before.at(-1)?.stage ?? barrier.stamp,
    after: dedupe([...barrier.after, ...before.map((cue) => cue.id)]),
  };
  const held = cues.slice(split).map((cue) => ({ ...cue, after: dedupe([...cue.after, gated.id]) }));
  return [...before, gated, ...held];
}

/** The cue carrying the opening draw of `turnPlayer`'s new turn, if this batch has one. */
export function isTurnDrawCue(turnPlayer: number) {
  return (cue: PresentationCue): boolean =>
    cue.kind === "move" && cue.events.some((e) => "Drew" in e && e.Drew.player === turnPlayer);
}

export function createPresentationPlanner() {
  let nextId = 1;
  let nextLegacyStage = -1;
  let heldAttackEvents: ClientEvent[] = [];
  const attackTails = new Map<number, number[]>();

  const make = (cue: CueInput): PresentationCue => ({ stage: cue.stamp, ...cue, id: nextId++ });

  const cutIn = (fire: CutInFire, after: number[] = []): PresentationCue =>
    make({ kind: "cutin", channel: "cutin", after, fire });

  const plan = ({
    events,
    gated,
    viewer,
    viewerOwnsIid,
    isolateDrawFor,
    stampOf,
  }: {
    events: ClientEvent[];
    gated: boolean;
    viewer: number;
    viewerOwnsIid: (iid: number) => boolean;
    /** The player whose turn just began: their opening draw is kept in a cue of its own so the
     *  turn announcement can be ordered in front of it. Unset on every other push. */
    isolateDrawFor?: number;
    /** Which board an event has landed on. Events held across pushes (a gated attack)
     *  keep the stamp of the push that produced them, so their cues still release the board
     *  they actually belong to. Unset ⇒ no board stream, and cues carry no stamp. */
    stampOf?: (event: ClientEvent) => number | undefined;
  }): PresentationCue[] => {
    let activeEvents: ClientEvent[] = [];
    let pending = heldAttackEvents;
    const readyIds = new Set(events.flatMap((event) =>
      "AttackReady" in event ? [event.AttackReady.attack_id] : []));
    for (const event of events) {
      if ("AttackReady" in event) {
        const ready = event.AttackReady;
        const declarations = pending.filter((held) => attackIdOf(held) === ready.attack_id);
        pending = pending.filter((held) => attackIdOf(held) !== ready.attack_id);
        if (ready.proceeds) activeEvents.push(...declarations, event);
      } else if (("AttackDeclared" in event || "Blocked" in event) &&
        (gated || readyIds.has(attackIdOf(event) as number))) {
        pending.push(event);
      } else {
        activeEvents.push(event);
      }
    }
    // Older recordings have no resolution boundary; retain their whole-push fallback.
    if (!gated) activeEvents = [...pending, ...activeEvents];
    heldAttackEvents = gated ? pending : [];

    const finalTargets = new Map<number, AttackTarget>();
    const readyEvents = new Map<number, Extract<ClientEvent, { AttackReady: unknown }>>();
    const legacyTargets = new Map<number, AttackTarget>();
    for (const event of activeEvents) {
      if ("AttackDeclared" in event) {
        const attack = event.AttackDeclared;
        if (attack.attack_id != null) finalTargets.set(attack.attack_id, attack.target ?? null);
        else if (attack.attacker.iid != null) legacyTargets.set(attack.attacker.iid, attack.target ?? null);
      } else if ("AttackReady" in event) {
        finalTargets.set(event.AttackReady.attack_id, event.AttackReady.target);
        readyEvents.set(event.AttackReady.attack_id, event);
      } else if ("Blocked" in event) {
        const blocked = event.Blocked;
        if (blocked.attack_id != null) finalTargets.set(blocked.attack_id, blocked.blocker);
        else if (blocked.attacker.iid != null) legacyTargets.set(blocked.attacker.iid, blocked.blocker);
      }
    }

    const cues: PresentationCue[] = [];
    let barrier: number[] = [];
    const activationCounts = new Map<string, number>();
    for (const event of activeEvents) {
      if ("EffectActivated" in event && event.EffectActivated.source.card) {
        const card = event.EffectActivated.source.card;
        activationCounts.set(card, (activationCounts.get(card) ?? 0) + 1);
      }
    }
    const deathsFor = (event: ClientEvent, index: number): ClientEvent[] => {
      if (!("EffectActivated" in event)) return [];
      const activation = event.EffectActivated;
      if (activation.timing === "OnDeletion") {
        const iid = activation.source.iid ?? activation.invoked_from?.iid;
        return iid == null ? [] : activeEvents.slice(0, index).filter(e => "Deleted" in e && e.Deleted.card.iid === iid);
      }
      const card = activation.source.card;
      if (!card || activationCounts.get(card) !== 1) return [];
      const next = activeEvents.findIndex((e, i) => i > index && "EffectActivated" in e);
      return activeEvents.slice(index + 1, next < 0 ? undefined : next).filter(e =>
        "Deleted" in e && e.Deleted.cause === "Effect" && e.Deleted.by === card && stampOf?.(e) === stampOf?.(event));
    };
    const unique = (ids: number[]) => Array.from(new Set(ids));
    const securityBattleIids = new Set(
      activeEvents.flatMap((event) =>
        "SecurityCardMoved" in event &&
        event.SecurityCardMoved.to === "BattleArea" &&
        event.SecurityCardMoved.to_iid != null
          ? [event.SecurityCardMoved.to_iid]
          : [],
      ),
    );
    // The highest board an event group has landed on — a cue may only release a board once
    // every event it shows has landed there.
    const stampFor = (evs: ClientEvent[]): number | undefined => {
      if (!stampOf) return undefined;
      let top: number | undefined;
      for (const e of evs) {
        const s = stampOf(e);
        if (s != null && (top == null || s > top)) top = s;
      }
      return top;
    };
    let unboundMoves: ClientEvent[] = [];
    const flushUnboundMoves = () => {
      if (unboundMoves.length === 0) return;
      cues.push(
        make({
          kind: "move",
          channel: "board",
          after: barrier,
          events: unboundMoves,
          stamp: stampFor(unboundMoves),
        }),
      );
      unboundMoves = [];
    };
    // Grouping consecutive moves into one cue is only sound while they share a board: two events
    // that settled on DIFFERENT boards must animate against different anchor positions, so the
    // group closes at every board boundary. Within one board the events really are simultaneous
    // (one settle point), and splitting further would invent an order the rules do not have.
    const pushUnboundMove = (event: ClientEvent) => {
      const stamp = stampOf?.(event);
      if (unboundMoves.length > 0 && stamp !== stampFor(unboundMoves)) flushUnboundMoves();
      unboundMoves.push(event);
    };

    for (const [eventIndex, event] of activeEvents.entries()) {
      const attackId = attackIdOf(event);
      const predecessor = unique([
        ...(attackId == null ? [] : (attackTails.get(attackId) ?? [])),
        ...barrier,
      ]);

      if (isGenericSpotlightEvent(event)) {
        // An attack-agnostic activation is a GLOBAL barrier on purpose: it genuinely fired
        // between the surrounding events, so everything after it — including a later,
        // unrelated attack in the same batch — presents after it in true event order.
        // (The "independent attacks" guarantee applies only when nothing interleaves.)
        flushUnboundMoves();
        const mine = deathsFor(event, eventIndex);
        const cue = make({
          kind: "spotlight",
          channel: "spotlight",
          after: unique([
            ...barrier,
            ...Array.from(attackTails.values()).flat(),
            ...cues.map((prior) => prior.id),
          ]),
          events: [event, ...mine],
          stage: stampOf?.(event),
          stamp: stampFor([event, ...mine]),
        });
        cues.push(cue);
        barrier = [cue.id];
        const boundAttackIds = new Set([
          ...attackTails.keys(),
          ...heldAttackEvents.flatMap((held) => {
            const id = attackIdOf(held);
            return id == null ? [] : [id];
          }),
        ]);
        for (const id of boundAttackIds) attackTails.set(id, [cue.id]);
        continue;
      }

      if (isKeywordCue(event)) {
        flushUnboundMoves();
        const cue = make({
          kind: "spotlight",
          channel: "spotlight",
          after: predecessor,
          events: [],
          keyword: event.KeywordActivated,
          stamp: stampOf?.(event),
        });
        cues.push(cue);
        attackTails.set(event.KeywordActivated.attack_id as number, [cue.id]);
        continue;
      }

      if ("AttackDeclared" in event) {
        flushUnboundMoves();
        const attack = event.AttackDeclared;
        if (attack.switched) continue;
        const boundary = readyEvents.get(attack.attack_id as number);
        const attackStamp = stampOf?.(boundary ?? event);
        const attackerRef = boundary?.AttackReady.attacker ?? attack.attacker;
        const attacker = attackerRef.iid ?? null;
        const target =
          attack.attack_id != null
            ? finalTargets.get(attack.attack_id)
            : attacker != null
              ? legacyTargets.get(attacker)
              : attack.target;
        const normalized: ClientEvent = {
          AttackDeclared: { ...attack, attacker: attackerRef, target: target ?? null },
        };
        const mine =
          attack.owner != null
            ? attack.owner === viewer
            : attacker != null && viewerOwnsIid(attacker);
        const cut = cutIn(
          { key: "attack", style: "slash", side: mine ? "you" : "opp" },
          predecessor,
        );
        cut.stage = attackStamp;
        cut.stamp = attackStamp;
        const move = make({
          kind: "move",
          channel: "board",
          after: [cut.id],
          events: [normalized],
          stamp: attackStamp,
        });
        const line = make({
          kind: "attack-line",
          channel: "line",
          after: [cut.id],
          stamp: attackStamp,
          attack: {
            attackId: attack.attack_id ?? undefined,
            attacker,
            target: target?.iid ?? null,
            mine,
          },
        });
        cues.push(cut, move, line);
        if (attack.attack_id != null) attackTails.set(attack.attack_id, [move.id, line.id]);
        else barrier = unique([...barrier, move.id, line.id]);
        continue;
      }

      if (!isMoveEvent(event)) continue;
      // A rule deletion (0 DP) has no effect activation to ride and no attack to explain it —
      // without its own spotlight the Digimon simply vanishes and nothing says why. This is the
      // whole of the "my Digimon died and the game never told me" report.
      const ruleDeletion = "Deleted" in event && event.Deleted.cause === "DpZero";
      if (attackId == null && !ruleDeletion) {
        if (
          "Played" in event &&
          event.Played.card.iid != null &&
          securityBattleIids.has(event.Played.card.iid)
        ) {
          continue;
        }
        // The turn-opening draw gets its own beat so the turn announcement can be placed in
        // front of it: a barrier goes BETWEEN cues, never inside one, so while this draw shared
        // a cue with the previous turn's effect movements the announcement had to jump ahead of
        // those too. Only this one draw is isolated — every other batch keeps its grouping.
        if (isolateDrawFor != null && "Drew" in event && event.Drew.player === isolateDrawFor) {
          flushUnboundMoves();
          unboundMoves.push(event);
          flushUnboundMoves();
          continue;
        }
        pushUnboundMove(event);
        continue;
      }
      flushUnboundMoves();
      const move = make({
        kind: "move",
        channel: "board",
        after: predecessor,
        events: [event],
        stamp: stampOf?.(event),
      });
      cues.push(move);
      if (attackId != null) attackTails.set(attackId, [move.id]);

      if ("SecurityChecked" in event || ruleDeletion) {
        const spotlight = make({
          kind: "spotlight",
          channel: "spotlight",
          after: [move.id],
          events: [event],
          stamp: stampOf?.(event),
        });
        cues.push(spotlight);
        if (attackId != null) attackTails.set(attackId, [spotlight.id]);
      }
    }
    flushUnboundMoves();
    const legacyStage = nextLegacyStage--;
    return cues.map(cue => cue.stage == null ? { ...cue, stage: legacyStage } : cue);
  };

  return {
    plan,
    cutIn,
    reset() {
      heldAttackEvents = [];
      attackTails.clear();
    },
  };
}
