import { useImageRecovery } from "../../hooks/useImageRecovery";
import { imageUrl } from "../../api/client";
import { cardImagePath, cardName, type CardMap } from "./format";

/** A card thumbnail by number — uses the enriched image, falls back to its name.
 * `cover` fills the frame (board / hand faces); the default `contain` keeps the whole card visible. */
export default function CardImg({
  number,
  cards,
  className = "",
  cover = false,
}: {
  number: string;
  cards: CardMap;
  className?: string;
  cover?: boolean;
}) {
  const path = cardImagePath(cards, number);
  const image = useImageRecovery(path);
  if (path && !image.failed) {
    return (
      <img
        src={imageUrl(path)}
        alt={cardName(cards, number)}
        draggable={false}
        loading="lazy"
        key={image.attempt}
        onError={image.onError}
        className={`${cover ? "object-cover" : "object-contain"} ${className}`}
      />
    );
  }
  return (
    <div className={`flex items-center justify-center bg-surface-raised p-1 text-center ${className}`}>
      <span className="stat text-[10px] leading-tight text-fg-muted">{cardName(cards, number)}</span>
    </div>
  );
}
