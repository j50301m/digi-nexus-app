import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { FieldEffectExpiry, FieldEffectOrigin } from "../../types";
import EffectText from "../../components/EffectText";
import { cardName, type CardMap } from "./format";
import { referencedEffect } from "./effectReference";

export function effectSide(pid: number, viewer: number | undefined, t: TFunction): string {
  return viewer == null ? t("play.lasting.player", { n: pid + 1 }) : t(pid === viewer ? "play.dpCause.you" : "play.dpCause.opponent");
}

export function effectExpiryText(until: FieldEffectExpiry | null, viewer: number | undefined, t: TFunction, turnCount?: number, scheduled = false): string {
  if (!until) return t(scheduled ? "play.lasting.unknownTiming" : "play.lasting.unknownExpiry");
  if (typeof until === "string") return t(`play.fieldEffects.${until}`);
  if ("NextUnsuspend" in until) return t(scheduled ? "play.lasting.nextUnsuspendAt" : "play.fieldEffects.nextUnsuspend", { side: effectSide(until.NextUnsuspend.player, viewer, t) });
  const side = effectSide(until.TurnEnd.player, viewer, t);
  const count = until.TurnEnd.turn_count;
  if (turnCount != null && count === turnCount) return t(scheduled ? "play.lasting.thisTurnEndAt" : "play.lasting.thisTurnEnd", { side });
  if (turnCount != null && count === turnCount + 1) return t(scheduled ? "play.lasting.nextTurnEndAt" : "play.lasting.nextTurnEnd", { side });
  return t(scheduled ? "play.lasting.turnEndAt" : "play.fieldEffects.turnEnd", { n: count + 1, side });
}

export default function EffectSourceDetails({ source, cards, viewer, interactive = true }: {
  source: FieldEffectOrigin | null; cards: CardMap; viewer?: number; interactive?: boolean;
}) {
  const { t } = useTranslation();
  const exact = referencedEffect(cards, source?.effect_ref);
  const fullText = exact?.text ?? (source ? cards[source.card]?.effect : null);
  const owner = source?.granter ?? source?.controller;
  const relation = source?.granted ? "granted" : source?.link ? "link" : source?.inherited ? "inherited" : source?.acquired ? "acquired" : null;
  const grants = source?.granted_by ?? [];
  const instance = source?.source_instance == null ? "" : ` #${source.source_instance}`;
  return <>
    <p className="text-fg-muted">{source?.granted
      ? t("play.lasting.printedSource", { value: `${cardName(cards, source.card)}${instance}` })
      : t("play.fieldEffects.source", { value: source ? `${owner == null ? "" : effectSide(owner, viewer, t) + " "}${cardName(cards, source.card)}${instance}` : t("play.fieldEffects.unknownSource") })}</p>
    {relation && <p className="text-fg-muted">{t(`play.lasting.${relation}`)}</p>}
    {source?.actor != null && (relation || source.actor !== source.source_instance) && <p className="text-fg-muted">{t("play.lasting.actor", { side: source.controller == null ? t("play.lasting.unknownSide") : effectSide(source.controller, viewer, t), n: source.actor })}</p>}
    {source?.granted && source.actor == null && <p className="text-fg-muted">{t("play.lasting.controller", { side: source.controller == null ? t("play.lasting.unknownSide") : effectSide(source.controller, viewer, t) })}</p>}
    {source?.invoked_from && <p className="text-fg-muted">{t("play.lasting.invoked", { value: cardName(cards, source.invoked_from) })}</p>}
    {interactive && fullText && <details>
      <summary className="min-h-10 cursor-pointer py-2 underline decoration-dotted outline-none focus-visible:ring-2 focus-visible:ring-accent">{t(exact ? "play.log.effectText" : "play.lasting.sourceCardText")}</summary>
      <EffectText text={fullText} origin={exact?.origin ?? (source ? cards[source.card]?.text_origins?.effect : undefined)} />
    </details>}
    {grants.length > 0 && (interactive ? <details>
      <summary className="min-h-10 cursor-pointer py-2 underline decoration-dotted outline-none focus-visible:ring-2 focus-visible:ring-accent">{t("play.lasting.grantSources", { n: grants.length })}</summary>
      <ul className="flex flex-col gap-3">{grants.map((origin, index) => <li key={index}><EffectSourceDetails source={origin} cards={cards} viewer={viewer} /></li>)}</ul>
    </details> : <div>{grants.map((origin, index) => <EffectSourceDetails key={index} source={origin} cards={cards} viewer={viewer} interactive={false} />)}</div>)}
  </>;
}
