import EffectSourceDetails, { effectExpiryText } from "./EffectSourceDetails";
import { useTranslation } from "react-i18next";
import type { FieldEffectView, FieldEffectCondition } from "../../types";
import EffectText from "../../components/EffectText";
import { ModifierChips } from "./CardInspector";
import { labelText, type CardMap } from "./format";
import { referencedEffect } from "./effectReference";

export default function FieldEffects({ effects, cards, viewer }: {
  effects: FieldEffectView[]; cards: CardMap; viewer: number;
}) {
  const { t, i18n } = useTranslation();
  const side = (pid: number) => t(pid === viewer ? "play.dpCause.you" : "play.dpCause.opponent");
  const conditionText = (condition: FieldEffectCondition): string => {
    if (condition === "DigiBurst") return t("play.fieldEffects.digiburst");
    if ("Any" in condition) return condition.Any.map(conditionText).join(t("play.fieldEffects.or"));
    if ("Color" in condition) return t(`color.${condition.Color.toLowerCase()}`);
    if ("Trait" in condition) return t("play.fieldEffects.trait", { value: labelText(condition.Trait, i18n.language) });
    if ("Keyword" in condition) return t("play.fieldEffects.keyword", { value: t(`play.kw.${condition.Keyword.name}`, { value: condition.Keyword.value ?? 0 }) });
    if ("Suspended" in condition) return t(`play.fieldEffects.${condition.Suspended ? "suspended" : "unsuspended"}`);
    if ("DpAtMost" in condition) return t("play.lasting.ifDpAtMost", { value: condition.DpAtMost });
    const [key, value] = Object.entries(condition)[0];
    return t(`play.fieldEffects.${key}`, { value });
  };
  if (!effects.length) return <p className="text-sm text-fg-muted">{t("play.fieldEffects.empty")}</p>;
  return <ul className="flex flex-col gap-3 text-sm">
    {effects.map((effect, index) => {
      const source = effect.origin;
      const granted = referencedEffect(cards, effect.granted_effect);
      const expiry = effectExpiryText(effect.expiry, viewer, t);
      return <li key={index} className="flex flex-col gap-1 border-b border-border pb-3 last:border-0">
        <p className="font-semibold">{t("play.fieldEffects.affected", { side: effect.affected.map(side).join(t("common.listSeparator")), subject: t(`play.fieldEffects.subject.${effect.subject}`) })}</p>
        {effect.conditions.length > 0 && <p>{effect.conditions.map(conditionText).join(t("common.clauseSeparator"))}</p>}
        <ModifierChips modifiers={effect.modifiers} t={t} />
        {effect.kind !== "aura" && <p>{t(`play.fieldEffects.kind.${effect.kind}`, { value: effect.value })}</p>}
        {effect.granted_effect && (granted ? <p><EffectText text={granted.text} origin={granted.origin} /></p> : <p>{t("play.fieldEffects.granted")}</p>)}
        <p className="text-fg-muted">{expiry}</p>
        <EffectSourceDetails source={source} cards={cards} viewer={viewer} />
      </li>;
    })}
  </ul>;
}
