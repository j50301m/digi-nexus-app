// What the decision dialog draws ABOVE the picker for a reveal: whether the row is needed at
// all, which ordinal each tile carries, and the sentences that don't fit on a 64px tile.
//
// These lived inline in `DecisionModal`. They have regressed twice — ("the gate goes
// blind again once every revealed card qualifies") and ("doesn't qualify" stuck on cards
// no filter ever looked at") — and both times a human clicking through Chrome was the only thing
// that caught it. They are pure functions of `prompt.revealed` + the decision kind, so nothing
// but inertia kept them untestable.
import type { DecisionKind, RevealedView } from "../../types";

/** Just enough of i18next's `t` to build the note sentences. Tests pass an identity stub. */
export type Translate = (key: string, params?: Record<string, unknown>) => string;

/** picker option slot → the ordinal its reveal-row tile shows (1-based). The SAME number on both
 * rows is what lets two copies of one card be told apart in the row the player actually clicks. */
export function ordinalOfOption(revealed: RevealedView[]): Map<number, number> {
  const m = new Map<number, number>();
  revealed.forEach((r, i) => {
    if (r.option_index != null) m.set(r.option_index, r.ordinal ?? i + 1);
  });
  return m;
}

/** How many CARD tiles the picker below is drawing (0 when it picks something else entirely —
 * board instances, a yes/no, a mode). */
export function cardOptionCount(k: DecisionKind): number {
  if (typeof k === "object" && "ChooseCards" in k) return k.ChooseCards.options.length;
  if (typeof k === "object" && "ChooseMaterials" in k) return k.ChooseMaterials.options.length;
  if (typeof k === "object" && "OrderCards" in k) return k.OrderCards.options.length;
  if (typeof k === "object" && "ChooseGrouped" in k) return k.ChooseGrouped.options.length;
  // A merged reveal window offers the WHOLE reveal as tiles (its options ARE the
  // reveal in list order), so the row above would draw the very same cards twice.
  if (typeof k === "object" && "ChooseRevealedRoles" in k) return k.ChooseRevealedRoles.options.length;
  return 0;
}

/** The picker below is drawing the very same cards this row would. */
export function pickerShowsTheWholeReveal(revealed: RevealedView[], k: DecisionKind): boolean {
  return (
    revealed.length > 0 &&
    revealed.every((r) => r.option_index != null) &&
    cardOptionCount(k) === revealed.length
  );
}

/** Whether to draw the reveal row.
 *
 * The row is redundant only when the picker below is drawing the very SAME cards — true of a
 * grouped reveal, whose options ARE the reveal, and of a card pick that ends up offering all of
 * them. It is NOT enough to ask "was everything offered": a yes/no gate has no picker at all,
 * and a pick over the board never shows card identities. Getting that wrong put the gate back to
 * asking whether to spend the effect with nothing on screen — and it only appeared once every
 * revealed card qualified. */
export function rowNeeded(revealed: RevealedView[], k: DecisionKind): boolean {
  return revealed.length > 0 && !pickerShowsTheWholeReveal(revealed, k);
}

/** Why a tile is dimmed, or "" when it isn't. `unavailable` is the engine's own answer to "did
 * this question filter the reveal, and did this card fail" — the UI must not re-derive it from
 * the absence of an `option_index`, which is true of every context-only row and false
 * of every grouped tile. A card still on offer is never labelled taken, however: a sum-capped
 * pick that re-asks after an over-cap answer leaves the discarded choice recorded (BT11-056). */
export function unavailableReason(r: RevealedView, t: Translate): string {
  if (!r.unavailable) return "";
  return t(r.taken ? "play.decision.alreadyTaken" : "play.decision.notEligible");
}

/** One line per revealed card that needs words the tile has no room for. A card can carry more
 * than one clause at once, so these accumulate rather than choosing between themselves — an
 * `if/else` here would silently drop the second half of a future card that is both. */
export function revealedNotes(
  revealed: RevealedView[],
  t: Translate,
  aliasName: (name: string) => string,
): { i: number; card: string; notes: string[] }[] {
  return revealed
    .map((r, i) => {
      const notes: string[] = [];
      if (r.also_level != null) notes.push(t("play.decision.alsoLevel", { level: r.also_level }));
      if (r.also_named?.length)
        notes.push(t("play.decision.alsoNamed", { name: r.also_named.map(aliasName).join(" / ") }));
      // "Already taken" explains a card being UNAVAILABLE. On a card the pick is still offering it
      // contradicts the screen. This is the note the grouped path could never reach: every grouped
      // tile has an `option_index`, so the old `option_index == null` gate was permanently false
      // there — 72 reveal functions asked a second question about cards the first one had removed
      // and said nothing about why they were greyed out.
      if (r.taken && r.unavailable) notes.push(t("play.decision.alreadyTaken"));
      return { i: (r.ordinal ?? i + 1) - 1, card: r.card, notes };
    })
    .filter((n) => n.notes.length > 0);
}
