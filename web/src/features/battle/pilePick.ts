// A pick over the cards UNDER field instances, as the window has to draw it. The engine sends
// `piles` parallel to the options — the host each option sits under, each host's slots contiguous
// and bottom first — and everything the tiles need follows from it: which position in ITS OWN pile
// a tile is (the number the inspector prints for that same card), which host it belongs to, and
// what those cards are CALLED (§4-3-2/§4-8: only the cards under a Digimon are digivolution cards).
//
// Pure: no React, no component state — the two label helpers take `t` as an argument.
import type { TFunction } from "i18next";
import { underCardsAreDigivolution, type CardMap } from "./format";

/** Where one option of a pile pick sits. */
export interface PileSlot {
  /** The field instance whose pile holds this card. */
  host: number;
  /** Position in THAT host's pile, 1 = the bottom — what a "trash the bottom card" cost spends. */
  position: number;
  /** This host's under-cards are digivolution cards (a Digimon host). */
  digivolution: boolean;
}

/** Per-option slots, or `null` when this is not a pile pick.
 *
 * `piles` must be parallel to the options: a list of another length would number the wrong tiles,
 * and there is no reading of a partial list that is better than numbering nothing (the engine
 * validates the answer either way).
 *
 * `positions` carries each option's REAL slot (0 = the bottom) and is what a FILTERED pick sends —
 * "choose one of the two [X Antibody] cards under this Digimon" offers 2 of 3 slots, and counting
 * the options would label the second one 進化元2 while the inspector calls it 進化元3. Without it
 * the count is used, which is right only for the picks that offer a whole pile. Either way the
 * number is PER HOST, so a pick spanning two Digimon counts each pile from its own bottom. */
export function pileSlots(
  piles: number[] | undefined,
  optionCount: number,
  cards: CardMap,
  iidTop: Map<number, string>,
  positions?: number[],
): PileSlot[] | null {
  if (!piles || piles.length !== optionCount || optionCount === 0) return null;
  const real = positions && positions.length === optionCount ? positions : undefined;
  const counted = new Map<number, number>();
  return piles.map((host, i) => {
    const counted_position = (counted.get(host) ?? 0) + 1;
    counted.set(host, counted_position);
    const slot = real?.[i];
    const position = slot === undefined ? counted_position : slot + 1;
    const top = iidTop.get(host);
    // No top card (face down mid-processing, or the host has left the board) reads as the
    // Digimon case — the one every engine-side count is about.
    return { host, position, digivolution: underCardsAreDigivolution(top ? cards[top] : undefined) };
  });
}

/** One tile's position label, in the host's own term: a Digimon's pile counts digivolution cards
 * (§4-3-2), a Tamer's counts the cards under it (§4-8) — the same split the inspector's section
 * title and rows use, so the two views read as one list. */
export function pileSlotLabel(slot: PileSlot, t: TFunction): string {
  return t(slot.digivolution ? "play.inspect.source" : "play.inspect.underCard", { n: slot.position });
}

/** What to call a face-down tile the chooser may not identify (§4-7-9/10). No slot (a pick with
 * no `piles` at all) keeps the digivolution wording — the only case that reaches it. */
export function pileFaceDownKey(slot: PileSlot | undefined): string {
  return slot && !slot.digivolution ? "play.decision.facedownUnderCard" : "play.decision.facedownDigivolution";
}
