import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { DpExplanation, DpReduction } from "../../types";
import EffectText from "../../components/EffectText";
import { cardName, type CardMap } from "./format";
import { referencedEffect } from "./effectReference";

export function reductionLabel(r: DpReduction, cards: CardMap, t: TFunction, viewer: number): string {
  const name = cardName(cards, r.source);
  const relation = r.granted ? "granted" : r.link ? "link" : r.inherited ? "inherited" : "effect";
  return t(`play.dpCause.${relation}`, { card: name, side: t(r.source_owner === viewer ? "play.dpCause.you" : "play.dpCause.opponent") });
}

export function reductionSummary(r: DpReduction, cards: CardMap, t: TFunction, viewer: number): string {
  return `${reductionLabel(r, cards, t, viewer)}　${r.delta} DP${r.count > 1 ? t("play.dpCause.count", { count: r.count }) : ""}`;
}

export default function DpExplanationPanel({ explanation, cards, viewer }: {
  explanation: DpExplanation; cards: CardMap; viewer: number;
}) {
  const { t } = useTranslation();
  return <div className="dp-explanation">
    <div className="stat">{explanation.before} → {explanation.after} DP</div>
    <ul className="flex flex-col gap-1">
      {explanation.reductions.map((r, index) => {
        const exact = referencedEffect(cards, r.effect_ref);
        const text = exact?.text ?? (r.persistent_index != null
          ? r.inherited ? cards[r.source]?.inherited_effect : cards[r.source]?.effect
          : null);
        return <li key={index}>
          <div>{reductionLabel(r, cards, t, viewer)} <span className="stat">{r.delta} DP</span>{r.count > 1 && t("play.dpCause.count", { count: r.count })}</div>
          {text && <details><summary className="cursor-pointer underline decoration-dotted">{t("play.log.effectText")}</summary>
            {r.invoked_from && <div>{t("play.decision.invokedFrom", { card: cardName(cards, r.invoked_from) })}</div>}
            <div className="text-sm"><EffectText text={text} origin={exact?.origin ?? cards[r.source]?.text_origins?.[r.inherited ? "inherited_effect" : "effect"]} /></div>
          </details>}
        </li>;
      })}
    </ul>
  </div>;
}
