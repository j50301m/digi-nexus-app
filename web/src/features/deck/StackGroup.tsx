import ApiImage from "../../components/ApiImage";
import { useTranslation } from "react-i18next";
import { imageUrl } from "../../api/client";
import { useCardHover } from "../../components/CardHoverPreview";
import { cardColorBg } from "../../lib/cardColors";
import type { CardMeta, DeckCard } from "../../lib/deck";
import { ColorBar } from "./ColorBar";
import { RestrictionBadge } from "./RestrictionBadge";
import { CopyLimitBadge } from "./CopyLimitBadge";
import { groupColors } from "./grouping";

/** One deck section (Egg, or a Main level/type group): a header with count + colour bar, then the
 * cards as stacked art tiles. */
export function StackGroup({
  title,
  count,
  cards,
  metas,
  metaName,
  metaImage,
  metaColor,
  onChange,
}: {
  title: string;
  count: number;
  cards: DeckCard[];
  metas: Record<string, CardMeta>;
  metaName: (n: string) => string;
  metaImage: (n: string) => string | null;
  metaColor: (n: string) => string;
  onChange: (number: string, parallel: number, delta: number) => void;
}) {
  const { t } = useTranslation();
  return (
    <section>
      <div className="mb-2.5 flex flex-wrap items-center gap-3">
        <span className="whitespace-nowrap text-sm font-extrabold text-fg">{title}</span>
        <span className="stat whitespace-nowrap text-[11px] text-fg-muted">
          {count} {t("deck.cards")}
        </span>
        <ColorBar colors={groupColors(cards, metas)} />
      </div>
      {cards.length === 0 ? (
        <div className="rounded-lg border border-dashed border-border-strong py-4 text-center text-xs text-fg-muted">
          {t("deck.empty")}
        </div>
      ) : (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(96px,1fr))] gap-x-3.5 gap-y-4">
          {cards.map((c) => (
            <CardTile
              key={`${c.number}-${c.parallelId ?? 0}`}
              number={c.number}
              name={metaName(c.number)}
              image={metaImage(c.number)}
              color={metaColor(c.number)}
              copyLimit={metas[c.number]?.deckCopyLimit}
              count={c.count}
              onInc={() => onChange(c.number, c.parallelId ?? 0, +1)}
              onDec={() => onChange(c.number, c.parallelId ?? 0, -1)}
            />
          ))}
        </div>
      )}
    </section>
  );
}

const STACK_OFFSET = 6; // px each copy peeks above the front card
const MAX_PEEK = 3; // up to 3 copies poke up behind the front — a playset of 4 shows 4 cards

/** One card as a pile: up to MAX_PEEK copies stacked behind, offset upward; +/- reveal on hover. */
function CardTile({
  number,
  name,
  image,
  color,
  copyLimit,
  count,
  onInc,
  onDec,
}: {
  number: string;
  name: string;
  image: string | null;
  color: string;
  /** The card's printed §2-3-4-6 cap (chip), when known. */
  copyLimit: number | null | undefined;
  count: number;
  onInc: () => void;
  onDec: () => void;
}) {
  const hover = useCardHover();
  const peeks = Math.min(Math.max(0, count - 1), MAX_PEEK);
  const art = image ? (
    <ApiImage src={imageUrl(image)} alt={name} />
  ) : (
    <div className="deck-tile__ph">{name}</div>
  );
  return (
    <div
      className="deck-tile group"
      onMouseEnter={(e) => hover.onEnter(number, e.currentTarget)}
      onMouseLeave={hover.onLeave}
    >
      <div className="deck-tile__pile" style={{ ["--peek" as string]: `${peeks * STACK_OFFSET}px` }}>
        {/* copies stacked behind, each peeking a sliver above */}
        {Array.from({ length: peeks }).map((_, i) => (
          <div key={i} className="deck-tile__peek" style={{ ["--peek-top" as string]: `${i * STACK_OFFSET}px` }}>
            {image ? <ApiImage src={imageUrl(image)} alt="" className="deck-tile__peek-art" /> : null}
          </div>
        ))}
        {/* front card */}
        <div className="deck-tile__front">
          <RestrictionBadge number={number} />
          {/* Top-right: the +/- scrim below spans both bottom corners of a 96px tile. */}
          <CopyLimitBadge limit={copyLimit} corner="top-right" />
          {art}
          <div className="deck-tile__scrim">
            <div className="inline-flex gap-1.5">
              <button onClick={onDec} aria-label={`${name} −1`} className="deck-tile__btn">
                −
              </button>
              <button onClick={onInc} aria-label={`${name} +1`} className="deck-tile__btn">
                +
              </button>
            </div>
          </div>
        </div>
      </div>
      <div className="deck-tile__meta">
        {color ? <span className={`deck-tile__dot ${cardColorBg(color)}`} /> : null}
        <span className="deck-tile__count">×{count}</span>
      </div>
    </div>
  );
}
