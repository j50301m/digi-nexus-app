// Reverse-maps the server's `legal_actions` into a drag gesture index: which drag
// SOURCE dropped onto which TARGET fires which `Action`. The UI never decides rules —
// a gesture only looks up an Action the server already listed, then echoes it back.
import type { Action, ActionCost } from "../../types";

/** What a resolved drag would do — kept so the ambiguity menu can label each choice. */
export type DragActionKind =
  | "play"
  | "useOption"
  | "digivolve"
  | "link"
  | "attack"
  | "dna"
  | "assembly"
  | "xros"
  | "burst"
  | "appFusion";
export interface DragOption {
  action: Action;
  kind: DragActionKind;
  /** The engine's cost preview for this action (`null`/absent = pays no memory). */
  cost?: ActionCost | null;
}

/** The combined cost span across several drag options (an ambiguous drop previews the
 * whole span; the ChoiceMenu then shows each option's own cost). `null` when none pays. */
export function costUnion(opts: DragOption[]): ActionCost | null {
  let out: ActionCost | null = null;
  for (const o of opts) {
    if (!o.cost) continue;
    out = out
      ? { min: Math.min(out.min, o.cost.min), max: Math.max(out.max, o.cost.max) }
      : o.cost;
  }
  return out;
}

/** Reference-keyed cost lookup for filtered/relisted action arrays (the fallback list):
 * `legal_actions` entries keep object identity through `filter`/`map`, so a by-reference
 * Map recovers each action's index-aligned cost without re-deriving anything. */
export function buildCostLookup(
  actions: Action[],
  costs?: (ActionCost | null)[],
): (a: Action) => ActionCost | null {
  const m = new Map<Action, ActionCost | null>();
  actions.forEach((a, i) => m.set(a, costs?.[i] ?? null));
  return (a) => m.get(a) ?? null;
}

// dnd-kit element ids. Sources and instance targets share the `inst:` space (a battle
// Digimon is both a possible attacker and a possible digivolve/attack target).
export const handDragId = (idx: number) => `hand:${idx}`;
export const handDragIndex = (id: string) => {
  if (!id.startsWith("hand:")) return null;
  const idx = Number(id.slice("hand:".length));
  return Number.isInteger(idx) && idx >= 0 ? idx : null;
};
export const HAND_SORT_ZONE_ID = "zone:hand-sort";
export const instDropId = (iid: number) => `inst:${iid}`;
export const BATTLE_ZONE_ID = "zone:battle";
export const OPP_PLAYER_ID = "player:opp";

// Dragging a breeding Digimon to the battle area is a ChooseMode "move" ANSWER, not a legal
// action — so it rides a distinct drag id the BATTLE_ZONE drop handles outside the action index.
export const breedingMoveId = (iid: number) => `breedmove:${iid}`;
export const isBreedingMoveId = (id: string) => id.startsWith("breedmove:");

export interface DragIndex {
  /** Source ids that have at least one legal drop. */
  sources: Set<string>;
  /** Valid target ids for a given source (for drag-start highlighting). */
  targetsFor: (sourceId: string) => Set<string>;
  /** The action(s) a (source → target) drop resolves to — >1 means ambiguous. */
  resolve: (sourceId: string, targetId: string) => DragOption[];
}

/** Build the gesture index from the legal actions of the seat to act. `[Main]` activation and
 * phase/pass are intentionally NOT drag-mapped — activation has no drag target at all (the
 * effect's own targets are collected by decisions afterwards), so it runs from the card's
 * detail panel, the same door the board's `ActivateMain` has always used.
 * Assembly and DigiXros ARE drag-mapped (hand → battle, same gesture as the plain play):
 *  their materials are collected via decisions, so the gesture itself is
 * single-source — leaving DigiXros click-only made the drag silently eat the full play
 * cost with no special-play choice.
 * DNA selects the same material set from either source; the engine resolves stacking order. */
export function buildDragIndex(actions: Action[], costs?: (ActionCost | null)[]): DragIndex {
  const m = new Map<string, Map<string, DragOption[]>>();
  const add = (src: string, tgt: string, opt: DragOption) => {
    let byTarget = m.get(src);
    if (!byTarget) {
      byTarget = new Map();
      m.set(src, byTarget);
    }
    const arr = byTarget.get(tgt) ?? [];
    arr.push(opt);
    byTarget.set(tgt, arr);
  };

  actions.forEach((a, i) => {
    if (typeof a === "string") return;
    const cost = costs?.[i] ?? null;
    if ("PlayFromHand" in a) add(handDragId(a.PlayFromHand.idx), BATTLE_ZONE_ID, { action: a, kind: "play", cost });
    // §7-3 Assembly shares the hand→battle gesture with the plain play — when both are
    // legal for the same hand card the drop resolves to 2 options and the ChoiceMenu
    // lets the player pick the discounted play instead of eating the full cost.
    else if ("Assembly" in a)
      add(handDragId(a.Assembly.hand_idx), BATTLE_ZONE_ID, { action: a, kind: "assembly", cost });
    else if ("DigiXros" in a)
      add(handDragId(a.DigiXros.hand_idx), BATTLE_ZONE_ID, { action: a, kind: "xros", cost });
    else if ("UseOption" in a)
      add(handDragId(a.UseOption.hand_idx), BATTLE_ZONE_ID, { action: a, kind: "useOption", cost });
    else if ("Digivolve" in a)
      add(handDragId(a.Digivolve.hand_idx), instDropId(a.Digivolve.target), { action: a, kind: "digivolve", cost });
    else if ("Link" in a) {
      // A bare-number source = hand index; a map = a battle-area instance
      // (instances drag with their `inst:` id, like attackers).
      const src =
        typeof a.Link.source === "number" ? handDragId(a.Link.source) : instDropId(a.Link.source.battle);
      add(src, instDropId(a.Link.target), { action: a, kind: "link", cost });
    }
    else if ("DnaDigivolve" in a) {
      for (const iid of a.DnaDigivolve.sources)
        add(handDragId(a.DnaDigivolve.hand_idx), instDropId(iid), { action: a, kind: "dna", cost });
    }
    // Burst / App Fusion are hand card → target Digimon, the same shape as a plain digivolve, so
    // they ride the same gesture. Each also carries a second field (the Tamer returned, the
    // Digimon whose link card is spent) that the drop cannot express — several actions therefore
    // land on one (source, target) pair and resolve through the ChoiceMenu, which labels them
    // apart by that field (see `describeAction`).
    else if ("BurstDigivolve" in a)
      add(handDragId(a.BurstDigivolve.hand_idx), instDropId(a.BurstDigivolve.target), { action: a, kind: "burst", cost });
    else if ("AppFusion" in a)
      add(handDragId(a.AppFusion.hand_idx), instDropId(a.AppFusion.target), { action: a, kind: "appFusion", cost });
    else if ("Attack" in a) {
      const tgt = a.Attack.target === "Player" ? OPP_PLAYER_ID : instDropId(a.Attack.target.Digimon);
      add(instDropId(a.Attack.attacker), tgt, { action: a, kind: "attack", cost });
    }
  });

  return {
    sources: new Set(m.keys()),
    targetsFor: (s) => new Set(m.get(s)?.keys() ?? []),
    resolve: (s, t) => m.get(s)?.get(t) ?? [],
  };
}

/** Direct (click-to-activate) actions on a board instance — `[Main]` activation today. */
export function instanceActions(actions: Action[], iid: number): Action[] {
  return actions.filter((a) => typeof a !== "string" && "ActivateMain" in a && a.ActivateMain.iid === iid);
}

/** Where a card the inspector is showing came from. `index` is the ENGINE index in that zone —
 * the hand can be re-sorted locally and display order must never become action identity
 * (`handOrder.ts`). `owner` is not decoration: see [`subjectActions`]. */
export interface CardOrigin {
  zone: "hand" | "trash";
  index: number;
  owner: "you" | "opp";
}

/** [`instanceActions`] for a card in hand or trash: what this ORIGIN can activate directly.
 *
 * The opponent guard lives here rather than at each call site. The trash is public (§3-1-2) and
 * the board draws a trash pile for both seats, so the same list component opens over cards that
 * are not ours — and `legal_actions` only ever describes the seat to act. Matching an opponent's
 * card at index 3 against our own `ActivateTrashMain { trash_idx: 3 }` would not merely mislabel
 * a button, it would activate a completely different card. One guard, inside, so a future caller
 * cannot forget it. */
export function subjectActions(actions: Action[], origin: CardOrigin): Action[] {
  if (origin.owner === "opp") return [];
  return actions.filter((a) => {
    if (typeof a === "string") return false;
    if (origin.zone === "hand") return "ActivateHandMain" in a && a.ActivateHandMain.hand_idx === origin.index;
    return "ActivateTrashMain" in a && a.ActivateTrashMain.trash_idx === origin.index;
  });
}
