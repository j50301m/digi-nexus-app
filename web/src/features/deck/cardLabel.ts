import { cardName, type CardMeta } from "../../lib/deck";

type T = (key: string, opts?: Record<string, unknown>) => string;

/** The card as the player will look for it in the list: its name in the UI language with the
 * number, or the bare number while the name is not known. The one label every deck surface
 * (legality bar, deck-code verdict) prints for a card number. */
export function cardLabel(t: T, number: string, metas: Record<string, CardMeta>, lang: string): string {
  const name = cardName(number, metas, lang);
  return name ? t("deckInput.cardLabel", { name, number }) : number;
}
