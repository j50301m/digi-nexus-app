import { useTranslation } from "react-i18next";
import { DEFAULT_COPY_LIMIT, type CardMeta, type Pile } from "../../lib/deck";
import { cardLabel } from "./cardLabel";

/** What was known of the card's own copy cap when the add was refused. `known`: printed or none,
 * the cap is a fact. `unavailable`: the card's data has not arrived, so the default applied for
 * want of a fact and may yet be corrected. `notFound`: the API has no such card, so the default
 * applies for good — the line must not promise data that will never come. */
export type RefusedMeta = "known" | "unavailable" | "notFound";

/** The last add the copy cap refused: which card into which pile, which cap, whether that cap is
 * the card's own printed rule, and what was known of the card to read it from. The card is kept
 * as its number: the line names it from the metas at hand, so a name that lands later shows. */
export interface RefusedAdd {
  number: string;
  numbers?: string[];
  pile: Pile;
  limit: number;
  printed: boolean;
  meta: RefusedMeta;
}

/** The refusal as one sentence, rendered wherever the player is looking when it happens. Only
 * one copy on a page should `announce`: to a screen reader each is the same sentence again. */
export function CapReachedLine({
  refused,
  metas,
  announce = false,
  className = "",
}: {
  refused: RefusedAdd;
  metas: Record<string, CardMeta>;
  announce?: boolean;
  className?: string;
}) {
  const { t, i18n } = useTranslation();
  const card = refused.numbers?.length ? refused.numbers.join("／") : cardLabel(t, refused.number, metas, i18n.language);
  const { limit } = refused;
  const text =
    refused.meta === "notFound"
      ? t("deck.capReachedNotFound", { card, limit })
      : refused.meta === "unavailable"
        ? t("deck.capReachedUnresolved", { card, limit })
        : refused.printed
          ? t("deck.capReachedPrinted", { card, limit, defaultLimit: DEFAULT_COPY_LIMIT })
          : refused.numbers?.length
            ? t("deck.capReachedCombined", { numbers: refused.numbers.join("／"), limit })
            : t("deck.capReached", { card, limit });
  return (
    <p className={`text-xs text-warning-text ${className}`} role={announce ? "status" : undefined}>
      {text}
    </p>
  );
}
