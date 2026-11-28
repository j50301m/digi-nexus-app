// Plan card movements from verified stage identities and measured positions.
import type { ClientEvent, Zone } from "../../types";
import type { AnchorRect } from "./battleAnchors";
import type { HandArrival } from "./motionState";
import type { CardMap } from "./format";

export type Side = "you" | "opp";
export type GhostKind = "land" | "draw" | "leave" | "lunge" | "flip" | "hatch" | "burst" | "glow";

/** One transient flying card. Positions are viewport-px **top-left** corners (the ghost is
 * `position:fixed; transform:translate(...)`); for a `lunge`, (dx,dy) is the peak, not a dest. */
export interface Ghost {
  id: number;
  sourceAnchor?: string;
  destinationAnchor?: string;
  sourceSize?: { w: number; h: number };
  /** Masks its destination hand slot while it flies (clean-reveal draw). */
  handDraw?: boolean;
  /** Finished visuals may retain their ownership until the stage board is released. */
  settled?: boolean;
  /** Canonical destination index, unaffected by local hand sorting. */
  handIndex?: number;
  /** An OPPONENT draw in flight — their hand count holds it back until it lands. */
  oppHandDraw?: boolean;
  /** The presentation-job this ghost belongs to (a per-spawn board-lane job) — when
   * the last ghost of a job is removed, that job closes, so each spawn is self-contained (no
   * shared moveJob/awaitingSpawn state that raced across interleaved steps). Set when the ghost
   * is tagged at spawn time (the `fly`/`lunge` builders leave it unset). */
  jobId?: number;
  /** The live board card temporarily represented by this ghost. Its MEANING depends on `kind`:
   * for a departure (`leave`) it is the card flying AWAY from that spot; for `land` / `lunge` it
   * is a destination being masked until the ghost arrives. The two must not be conflated. */
  sourceIid?: number;
  /** A top peel (＜De-Digivolve＞ / ＜Armor Purge＞): the instance SURVIVES with a new face, so
   * hiding the whole tile would be wrong. Instead the tile renders THIS card — the post-trash
   * top, which the engine states in the event — for as long as the peeled card is airborne.
   * Without it the peeled card is on screen twice: flying to the trash and still on the board. */
  peel?: { iid: number; face: string };
  /** An attack ghost keeps a suspended card's landscape orientation. */
  lungeRotated?: boolean;
  /** A ghost completion that must release this ghost; used instead of a duration-based delay. */
  after?: number;
  kind: GhostKind;
  /** For a `hatch` ghost: which side's breeding slot it is landing on — the resting card there
   * stays hidden (`.egg-pile.is-hatching`) until this ghost is removed (#23). */
  side?: Side;
  /** Card number for the face; `null` ⇒ a card back (unknown / hidden). */
  number: string | null;
  /** When set, the ghost 3D-turns from a card back onto THIS face mid-animation (the
   * viewer's own draw reveal / a security check). `number` is ignored for the body then. */
  flip?: string;
  sx: number;
  sy: number;
  dx: number;
  dy: number;
  w: number;
  h: number;
  /** Stagger (ms) and lifetime (ms). */
  delay: number;
  dur: number;
}

/** Board-shake threshold: playing/digivolving into a Digimon of this level or higher lands
 * with a table thump. */
export const SHAKE_LEVEL = 6;
export const STAGE_SHAKE_MS = 420; // Keep aligned with `.stage.is-shake` in cutins.css.

/** Decoration may be capped; semantic card movements are never dropped. */
export const DECOR_CAP = 6;
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/** Everything the plan reads from outside itself. All measurement is the caller's job, so the
 * planner stays callable from a test with plain numbers. */
export interface GhostPlanCtx {
  /** An anchor's rect, already resolved across the live registry / step snapshot / last-known. */
  rect: (key: string | null) => AnchorRect | null;
  viewer: number;
  cards: CardMap;
  /** Proven event-to-hand associations for this stage. */
  handArrivals?: ReadonlyMap<ClientEvent, HandArrival>;
  ownerOf?: (iid: number) => number | undefined;
  /** Viewport position of a canonical hand slot. */
  handSlot: (index: number) => AnchorRect | null;
  /** The drop pin, consumed ONCE (see MoveLayer). */
  takePlayOrigin: () => AnchorRect | null;
  /** The board has fallen behind: drop decoration first. */
  dropDecorative?: boolean;
  /** A drag is in flight: skip the board shake. */
  suppressShake?: boolean;
  /** Ghost id generator (kept outside so ids stay unique across steps). */
  nextId: () => number;
}

export interface GhostPlan {
  ghosts: Ghost[];
  /** Delay (ms) after which the stage thump runs, or `null` when this step doesn't thump. */
  shakeAfterLanding: number | null;
}

export function planGhosts(evs: ClientEvent[], ctx: GhostPlanCtx): GhostPlan {
  const { viewer, cards, takePlayOrigin } = ctx;
  type LocatedRect = AnchorRect & { anchor?: string };
  const rect = (key: string | null): LocatedRect | null => {
    const measured = ctx.rect(key);
    return measured && key ? { ...measured, anchor: key } : measured;
  };
  const destination = (iid: number) => rect(`arrival:${iid}`) ?? rect(`inst:${iid}`);
  const side = (player: number): Side => (player === viewer ? "you" : "opp");
  const zoneKey = (zone: Zone, s: Side): string | null => {
    switch (zone) {
      case "Hand":
        return `hand:${s}`;
      case "Trash":
        return `trash:${s}`;
      case "Security":
        return `sec:${s}`;
      case "EggDeck":
        return `eggdeck:${s}`;
      case "Breeding":
        return `breeding:${s}`;
      case "BattleArea":
        return null;
      default:
        return `deck:${s}`; // DeckTop / DeckBottom
    }
  };
  const owners = new Map<number, number>();
  for (const event of evs) {
    if ("Played" in event && event.Played.card.iid != null) owners.set(event.Played.card.iid, event.Played.player);
    if ("Moved" in event && event.Moved.from_iid != null) owners.set(event.Moved.from_iid, event.Moved.player);
  }
  const ownerOf = (iid: number | null | undefined) => iid == null ? undefined : ctx.ownerOf?.(iid) ?? owners.get(iid);
  const ownerZone = (iid: number | null | undefined, zone: Zone) => {
    const owner = ownerOf(iid);
    return owner == null ? null : rect(zoneKey(zone, side(owner)));
  };
  const out: Ghost[] = [];
  let shakeAfterLanding: number | null = null;
  let decor = 0; // burst/glow count — their own budget (see DECOR_CAP)
  const fly = (
    kind: GhostKind,
    number: string | null,
    s: LocatedRect | null,
    d: LocatedRect | null,
    delay: number,
    dur: number,
    sourceIid?: number,
  ) => {
    const decorative = kind === "burst" || kind === "glow";
    if (decorative) {
      // Falling behind: decoration is the first thing to go. The narration ghosts still
      // play in order, so causality survives — the player just loses the sugar.
      if (ctx.dropDecorative || decor >= DECOR_CAP || !s || !d) return;
      decor++;
    } else if (!s || !d) return;
    // Effect rings must match the live target exactly: board cards can be wider than the
    // flying-card cap, and suspended cards are landscape.
    //
    // The smaller end wins: a ghost that took the LARGER end flew to the trash at full board
    // size, which reads as the card swelling on its way out. The size never changes mid-flight
    // either way — the draw looked like it grew because its keyframes scaled it, not because
    // of what is chosen here.
    const w = decorative ? d.w : clamp(Math.min(s.w, d.w), 40, 96);
    const h = decorative ? d.h : (w * 7) / 5;
    out.push({
      id: ctx.nextId(),
      kind,
      number,
      sx: s.x - w / 2,
      sy: s.y - h / 2,
      dx: d.x - w / 2,
      dy: d.y - h / 2,
      w,
      h,
      delay,
      dur,
      sourceIid,
      sourceSize: { w: s.w, h: s.h },
      sourceAnchor: s.anchor,
      destinationAnchor: d.anchor,
    });
  };
  const intoHand = (event: ClientEvent, offset: number, player: number, face: string | null, from: AnchorRect | null,
    delay: number, dur: number, kind: GhostKind = "draw", sourceIid?: number) => {
    const mine = player === viewer;
    const arrival = ctx.handArrivals?.get(event);
    const index = arrival?.indices[offset];
    const before = out.length;
    fly(kind, face, from, (mine && index != null ? ctx.handSlot(index) : null) ?? rect(`hand:${side(player)}`), delay, dur, sourceIid);
    const ghost = out.length > before ? out.at(-1) : undefined;
    if (!ghost || index == null) return;
    if (!mine) { ghost.oppHandDraw = true; return; }
    ghost.handDraw = true;
    ghost.handIndex = index;
    if (face == null && arrival?.faces[offset]) ghost.flip = arrival.faces[offset] ?? undefined;
  };
  const securityBattleDestinations = new Set(
    evs.flatMap((event) =>
      "SecurityCardMoved" in event &&
      event.SecurityCardMoved.to === "BattleArea" &&
      event.SecurityCardMoved.to_iid != null
        ? [event.SecurityCardMoved.to_iid]
        : [],
    ),
  );
  // The board thump: the highest level among this step's played / digivolved-into cards.
  let peakLevel = 0;
  const lunge = (
    number: string | null,
    s: LocatedRect | null,
    tgt: LocatedRect | null,
    sourceIid?: number,
  ) => {
    if (!s || !tgt) return;
    // An attack ghost must be the source card's exact on-screen footprint. Clamping to a
    // portrait 5:7 card enlarged a fit-scaled attacker and turned a suspended card upright.
    const w = s.w;
    const h = s.h;
    const px = s.x + 0.42 * (tgt.x - s.x);
    const py = s.y + 0.42 * (tgt.y - s.y);
    out.push({
      id: ctx.nextId(),
      kind: "lunge",
      number,
      sx: s.x - w / 2,
      sy: s.y - h / 2,
      dx: px - w / 2,
      dy: py - h / 2,
      w,
      h,
      delay: 0,
      dur: 380,
      sourceIid,
      lungeRotated: s.w > s.h,
      sourceSize: { w: s.w, h: s.h },
      sourceAnchor: s.anchor,
      destinationAnchor: tgt.anchor,
    });
  };
  const attackTargets = new Map<number, { iid?: number | null } | null>();
  const legacyAttackTargets = new Map<number, { iid?: number | null } | null>();
  const rememberAttackTarget = (
    attackId: number | null | undefined,
    attackerIid: number | null | undefined,
    target: { iid?: number | null } | null,
  ) => {
    if (attackId != null) attackTargets.set(attackId, target);
    else if (attackerIid != null) legacyAttackTargets.set(attackerIid, target);
  };
  for (const ev of evs) {
    if ("AttackDeclared" in ev && ev.AttackDeclared.attacker.iid != null) {
      rememberAttackTarget(
        ev.AttackDeclared.attack_id,
        ev.AttackDeclared.attacker.iid,
        ev.AttackDeclared.target ?? null,
      );
    } else if ("Blocked" in ev && ev.Blocked.attacker.iid != null) {
      rememberAttackTarget(ev.Blocked.attack_id, ev.Blocked.attacker.iid, ev.Blocked.blocker);
    }
  }

  for (const ev of evs) {
    if ("Played" in ev) {
      const { player, card } = ev.Played;
      // The viewer's own drop is already on screen at its release point — continue from there.
      const pinned = player === viewer ? takePlayOrigin() : null;
      if (card.iid != null && !securityBattleDestinations.has(card.iid))
        fly("land", card.card ?? null, pinned ?? rect(`hand:${side(player)}`), destination(card.iid), 0, 380, card.iid);
      peakLevel = Math.max(peakLevel, (card.card && cards[card.card]?.level) || 0);
    } else if ("Digivolved" in ev) {
      const { card } = ev.Digivolved;
      const d = card.iid != null ? rect(`inst:${card.iid}`) : null;
      if (d && (card.iid == null || !securityBattleDestinations.has(card.iid))) {
        // The committed state already renders the evolved card at its exact stack position.
        // Do not add a second card that slides in from the hand row; keep only the evolution ring.
        if (ownerOf(card.iid) === viewer) takePlayOrigin();
        fly("glow", null, d, d, 240, 560);
      }
      peakLevel = Math.max(peakLevel, (card.card && cards[card.card]?.level) || 0);
    } else if ("Drew" in ev) {
      const source = rect(`deck:${side(ev.Drew.player)}`);
      for (let i = 0; i < ev.Drew.n; i++) intoHand(ev, i, ev.Drew.player, null, source, i * 70, 420);
    } else if ("SecurityChecked" in ev) {
      // §13: the checked card flips face-up ON the defender's security stack — an in-place
      // turn ghost (the card's later fate — hand/trash — animates via its own Moved event).
      const sc = ev.SecurityChecked;
      const at = rect(`sec:${side(sc.player)}`);
      const face = sc.revealed.card;
      if (at && face) {
        const before = out.length;
        fly("flip", null, at, at, 0, 950);
        const g = out.length > before ? out[out.length - 1] : undefined;
        if (g) {
          g.flip = face;
        }
      }
    } else if ("Deleted" in ev) {
      const { card } = ev.Deleted;
      const s = card.iid != null ? rect(`inst:${card.iid}`) : null;
      if (s) {
        // Deletion pop: a red burst at the card's spot, then the card flies to the trash.
        // The board is HELD, so the card is still standing there — the burst has to go off ON
        // it, and only the LEAVE ghost takes ownership (hiding the original as it lifts off).
        // Handing the card over any earlier detonates the burst over an empty space and reads
        // as "it vanished, and then something flew to the trash".
        fly("burst", null, s, s, 0, 300);
        const burst = out[out.length - 1];
        fly("leave", card.card ?? null, s, ownerZone(card.iid, "Trash"), 0, 440, card.iid ?? undefined);
        const leave = out[out.length - 1];
        if (burst?.kind === "burst" && leave?.kind === "leave") leave.after = burst.id;
      }
    } else if ("LeftField" in ev) {
      const { card, to } = ev.LeftField;
      const s = card.iid != null ? rect(`inst:${card.iid}`) : null;
      if (s) {
        const owner = ownerOf(card.iid);
        if (to === "Hand" && owner != null) intoHand(ev, 0, owner, card.card ?? null, s, 0, 440, "leave", card.iid ?? undefined);
        else fly("leave", card.card ?? null, s, ownerZone(card.iid, to), 0, 440, card.iid ?? undefined);
      }
    } else if ("StackTrashed" in ev) {
      const st = ev.StackTrashed;
      const from = st.card.iid != null ? rect(`inst:${st.card.iid}`) : null;
      const dst = ownerZone(st.card.iid, "Trash");
      if (from && dst) {
        for (const card of st.cards) {
          const before = out.length;
          fly("leave", card, from, dst, 0, 440);
          const ghost = out.length > before ? out.at(-1) : undefined;
          if (ghost && st.card.iid != null && st.card.card) ghost.peel = { iid: st.card.iid, face: st.card.card };
        }
      }
    } else if ("DigivolutionAdded" in ev) {
      // The event names the card and its new host, but not where the card came from — an
      // effect may take it from hand, trash, deck or security, and the engine does not say.
      // So the ghost is not a journey: it rises into the host from just below, which is where
      // the digivolution stack sits. What it buys is TIME — the material used to appear
      // between two animated events with no beat of its own.
      const { host, card } = ev.DigivolutionAdded;
      const dst = host.iid != null ? rect(`inst:${host.iid}`) : null;
      if (dst) {
        const src = { x: dst.x, y: dst.y + Math.round(dst.h * 0.5), w: dst.w, h: dst.h };
        fly("land", card.card ?? null, src, dst, 0, 360);
      }
    } else if ("SecurityCardMoved" in ev) {
      const { player, card, to, to_iid: toIid } = ev.SecurityCardMoved;
      const s = side(player);
      const src = rect(`sec:${s}`);
      const dst = to === "BattleArea" && toIid != null ? destination(toIid) : rect(zoneKey(to, s));
      if (to === "Hand") intoHand(ev, 0, player, card, src, 0, 420);
      else fly(to === "BattleArea" ? "land" : "leave", card, src, dst, 0, 420, toIid ?? undefined);
    } else if ("Moved" in ev) {
      const { player, from, to, cards: moved, from_iid: fromIid } = ev.Moved;
      const s = side(player);
      // The battle area has no zone anchor — each Digimon has its own spot — so a card leaving the
      // field takes off from the instance the engine names. Guessing a position would be
      // worse than not animating: the player would read it as a different card moving.
      // Only the intact move to breeding masks the whole source tile. Other paths peel cards
      // off a surviving Digimon and must keep that tile visible.
      const src =
        from === "BattleArea" && fromIid != null ? rect(`inst:${fromIid}`) : rect(zoneKey(from, s));
      const dst = to === "BattleArea" && from === "Breeding" && fromIid != null
        ? destination(fromIid) : rect(zoneKey(to, s));
      const k = moved.length;
      // The egg travels from its deck pile into the breeding slot while revealing — the
      // Digi-Egg it hatched is public, so both players see the turn (opponent hatch included,
      // Bug B). An unknown face (defensive) falls back to the scale-in pop. To-Hand stays a
      // draw arc; anything else fades out ("leave").
      const hatch = from === "EggDeck" && to === "Breeding";
      // A card MOVED into the viewer's own hand (a bounce / add-to-hand effect) lands on its
      // real slot too — same anti-teleport as a draw (#2).
      for (let i = 0; i < k; i++) {
        const face = moved[i] ?? null;
        if (to === "Hand") {
          intoHand(ev, i, player, face, src, i * 60, 420);
        } else if (hatch && face) {
          const before = out.length;
          // A dedicated hatch motion (NOT the security flip's sit-then-turn): the egg
          // emerges and turns over in one organic beat — see `.move-ghost--hatch`.
          fly("hatch", null, src, dst, i * 90, 900);
          const g = out.length > before ? out[out.length - 1] : undefined;
          if (g) {
            g.flip = face;
            g.side = s; // hide the resting breeding card on this side until the ghost lands
          }
          // The egg deck prints a count like every other pile, and the hatch is the one event
          // that changes it. Tagged here as well as in the branch below, or the egg visibly
          // leaves a pile whose number does not move.
        } else {
          const kind: GhostKind = to === "Breeding" || to === "BattleArea" ? "land" : "leave";
          fly(
            kind,
            face,
            src,
            dst,
            i * 60,
            420,
            (from === "BattleArea" && to === "Breeding") || (from === "Breeding" && to === "BattleArea")
              ? (fromIid ?? undefined) : undefined,
          );

        }
      }
    } else if ("AttackDeclared" in ev) {
      // A switched re-announcement (＜Raid＞ / effect switch) updates the target of an
      // attack whose wind-up already played — a second lunge read as an extra attack.
      if (ev.AttackDeclared.switched) continue;
      const { attacker, target } = ev.AttackDeclared;
      const s = attacker.iid != null ? rect(`inst:${attacker.iid}`) : null;
      if (s) {
        // Toward the target Digimon, else (player attack / unknown) toward the defender's security.
        const attackId = ev.AttackDeclared.attack_id;
        const targetMap = attackId != null ? attackTargets : legacyAttackTargets;
        const targetKey = attackId ?? attacker.iid;
        const finalTarget = targetKey != null ? targetMap.get(targetKey) : undefined;
        const targetIid =
          targetKey != null && targetMap.has(targetKey) ? finalTarget?.iid ?? null : target?.iid ?? null;
        let tgt = targetIid != null ? rect(`inst:${targetIid}`) : null;
        if (targetIid == null) {
          const owner = ev.AttackDeclared.owner ?? ownerOf(attacker.iid);
          tgt = owner == null ? null : rect(`sec:${owner === viewer ? "opp" : "you"}`);
        }
        lunge(attacker.card ?? null, s, tgt, attacker.iid ?? undefined);
      }
    }
  }

  // A high-level entrance thumps the table. Suppressed while a drag is in flight (rect
  // measurement) — the cards still land via their ghosts, only the shake is skipped.
  if (peakLevel >= SHAKE_LEVEL && !ctx.suppressShake) {
    // Run the thump after the landing ghost has handed off; fixed ghosts use viewport
    // coordinates, so starting it earlier would make the card and its overlay diverge.
    const landingMs = out.filter((g) => g.kind === "land").reduce((m, g) => Math.max(m, g.delay + g.dur), 0);
    out
      .filter((g) => g.kind === "burst" || g.kind === "glow")
      .forEach((g) => {
        g.delay = Math.max(g.delay, landingMs + STAGE_SHAKE_MS);
      });
    shakeAfterLanding = landingMs;
  }

  return { ghosts: out, shakeAfterLanding };
}
