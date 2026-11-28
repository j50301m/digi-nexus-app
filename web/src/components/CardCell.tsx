import { useImageRecovery } from "../hooks/useImageRecovery";
import { Link, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import type { ArtImage, SearchDoc } from "../types";
import { imageUrl } from "../api/client";
import { pickLocalized } from "../lib/locale";
import { cardColorBg } from "../lib/cardColors";

export default function CardCell({ card, art }: { card: SearchDoc; art?: ArtImage }) {
  const { i18n } = useTranslation();
  const location = useLocation();
  const loc = pickLocalized(card.langs, i18n.language);
  // When rendering a specific alt-art tile, use that print's image + link.
  const image = art ? art.image_path : loc?.image_path;
  const recovery = useImageRecovery(image);
  const showImg = image && !recovery.failed;
  const to = art
    ? `/cards/${encodeURIComponent(card.card_number)}?art=${art.parallel_id}`
    : `/cards/${encodeURIComponent(card.card_number)}`;

  return (
    <Link
      to={to}
      state={{ background: location }}
      className="flex flex-col rounded-lg border border-border bg-surface p-2 transition hover:bg-surface-raised hover:border-border-strong"
    >
      <div className="relative aspect-[5/7] w-full overflow-hidden rounded bg-surface-raised">
        {showImg ? (
          <img
            src={imageUrl(image!)}
            alt={loc?.name ?? card.card_number}
            loading="lazy"
            className="h-full w-full object-contain"
            key={recovery.attempt}
            onError={recovery.onError}
          />
        ) : (
          <div className="flex h-full w-full items-center justify-center text-xs text-fg-muted">
            —
          </div>
        )}
      </div>

      <div className="mt-2 flex items-center gap-1">
        {card.colors.map((c) => (
          <span
            key={c}
            title={c}
            className={`inline-block h-3 w-3 rounded-full ${cardColorBg(c)}`}
          />
        ))}
        <span className="ml-auto font-mono text-xs text-fg-muted">
          {card.card_number}
          {art && art.parallel_id > 0 ? ` P${art.parallel_id}` : ""}
        </span>
      </div>

      <div className="mt-1 truncate font-semibold" title={loc?.name}>
        {loc?.name ?? card.card_number}
      </div>
      <div className="mt-0.5 flex flex-wrap gap-x-2 text-xs text-fg-muted">
        <span className="capitalize">{card.card_type}</span>
        {card.level != null && <span>Lv.{card.level}</span>}
        {card.dp != null && <span>{card.dp} DP</span>}
      </div>
    </Link>
  );
}
