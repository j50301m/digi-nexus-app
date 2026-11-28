import { useTranslation } from "react-i18next";
import { DEFAULT_COPY_LIMIT } from "../../lib/deck";

/** Where the chip sits on its tile. Top-left belongs to the restriction badge; the tile picks
 * between the other two by what its own hover affordance occupies. */
export type BadgeCorner = "top-right" | "bottom-right";

const CORNER: Record<BadgeCorner, string> = {
  "top-right": "right-1 top-1",
  "bottom-right": "bottom-1 right-1",
};

/** §2-3-4-6 chip for a card tile: the copy cap this card prints for its own card number, shown
 * only when it differs from the §1-4-1-2 default — the ordinary cap carries no information.
 * Informational: the cap itself is enforced in `lib/deck`. Renders nothing while the cap is
 * unknown (`undefined`) or resolved to none (`null`). */
export function CopyLimitBadge({ limit, corner }: { limit: number | null | undefined; corner: BadgeCorner }) {
  const { t } = useTranslation();
  if (limit == null || limit === DEFAULT_COPY_LIMIT) return null;
  // No `title`: pointer-events-none keeps the tile itself as the hover target (the card hover
  // preview shows the printed rule in full).
  return (
    <span
      className={`pointer-events-none absolute ${CORNER[corner]} z-10 rounded bg-accent-2-fill px-1 py-0.5 text-[10px] font-bold leading-none text-bg`}
    >
      {t("deck.copyLimitBadge", { limit })}
    </span>
  );
}
