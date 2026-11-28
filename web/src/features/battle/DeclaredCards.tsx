import { useTranslation } from "react-i18next";
import type { PlayerView } from "../../types";
import type { InspectSubject } from "./CardInspector";
import { cardName, type CardMap } from "./format";
import { zoneSlug } from "./OptionCard";

export default function DeclaredCards({ view, cards, onInspect }: {
  view: PlayerView;
  cards: CardMap;
  onInspect: (subject: InspectSubject) => void;
}) {
  const { t } = useTranslation();
  const declarations = view.players.flatMap((side, owner) =>
    (side.declared_cards ?? []).map((held, index) => ({ ...held, owner, index })),
  );
  if (!declarations.length) return null;
  return (
    <div className="declared-cards">
      {declarations.map(held => (
        <button
          key={`${held.owner}:${held.index}`}
          type="button"
          className="min-h-10 flex-none whitespace-nowrap rounded px-2 text-left text-accent underline underline-offset-4 hover:bg-surface-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
          onClick={() => onInspect({ kind: "card", number: held.card })}
        >
          {t("play.declaredCard", {
            owner: t(held.owner === view.viewer ? "play.you" : "play.opponent"),
            zone: t(`play.zone.${zoneSlug(held.from)}`),
            card: cardName(cards, held.card),
          })}
        </button>
      ))}
    </div>
  );
}
