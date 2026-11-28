// WHY the player is being asked this: the card whose resolving effect raised the pending
// decision, and WHICH of its text boxes that effect is — the fourth provenance channel beside
// the log line (`format.ts`), the source block + pickers (`DecisionModal`) and the spotlight.
// Lives outside both components because it is a pure derivation over `MatchState` that the modal
// only consumes; keeping it here also makes provenance testable on its own.
import type { EffectTiming, MatchState } from "../../types";

/** The effect that raised a decision: its card, the activated box's timing, and — when the box
 * is printed on ANOTHER card — which relation puts it there. The relations are mutually
 * exclusive and each sends the dialog to a different text: a granted box to the donor's printed
 * effect, an inherited one (§4-3-3) to the digivolution card's `inherited_effect`, a
 * `[Link Effect]` (§4-3-5) to the link card's PRINTED effect, and an invoked top box to the borrowed card's
 * printed effect while retaining the actor in `card`. */
export interface CauseInfo {
  card: string;
  /** Which player (engine pid) the cause card belongs to — compared against
   * `view.viewer` to word the note "your 〈X〉" vs "the opponent's 〈X〉". `null` = the engine
   * claimed no side (split blame, a granter already gone, old wire data): name none. */
  owner?: number | null;
  timing?: EffectTiming | null;
  inheritedFrom?: string | null;
  /** A printed top box invoked as the causing actor's own effect. */
  invokedFrom?: string | null;
  /** The causing effect is a box the cause card GRANTED (its text lives in the cause
   * card's printed effect, not in anyone's inherited box). */
  granted?: boolean;
  /** §4-3-5: the causing box is a `[Link Effect]` and `card` is the LINK CARD holding it. Not a
   * flavour of `inheritedFrom`: a link card is plugged in sideways, never placed under the
   * Digimon, so its box is never in `inherited_effect` — that branch shows a blank, or the two
   * zh-Hant rows where the corpus files the LINK text under the inherited heading. */
  link?: boolean;
  /** When a 0-DP rule deletion raised this decision, every card that reduced the DP.
   * Two debuffs adding up to zero have two causes, and picking one to show would be a guess.
   * One entry means `card` is it and its box is quoted as usual. */
  cards?: string[];
}

/** Read the current decision’s provenance; earlier activations may be a different box. */
export function causeOf(state: MatchState): CauseInfo | null {
  const p = state.decision?.prompt;
  const cause = p?.cause;
  // A decision raised by the 0-DP rule check has no single causing effect — the
  // engine leaves `cause` empty when several reductions share the blame and lists them here.
  const many = p?.cause_cards ?? [];
  if (!p || (!cause && many.length === 0)) return null;
  if (!cause) return { card: many[0], owner: p.cause_owner ?? null, cards: many };
  // Which SIDE the cause card is on rides every branch — absent on old data,
  // where the note falls back to its legacy "opponent's" wording.
  const owner = p.cause_owner ?? null;
  if (p.cause_invoked_from) return { card: cause, owner, timing: p.cause_timing ?? null, invokedFrom: p.cause_invoked_from };
  if (p.cause_granted) return { card: cause, owner, timing: p.cause_timing ?? null, granted: true };
  // §4-3-5 before the inherited branch: the two flags are never both set, and asking the link
  // question first keeps the fall-through honest if a future box is somehow both.
  if (p.cause_link) return { card: cause, owner, timing: p.cause_timing ?? null, link: true };
  if (p.cause_inherited) return { card: cause, owner, timing: p.cause_timing ?? null, inheritedFrom: cause };
  if (p.cause_timing) return { card: cause, owner, timing: p.cause_timing };
  return { card: cause, owner };
}
