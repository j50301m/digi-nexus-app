import type { TFunction } from "i18next";
import type { ChoiceWarning } from "../../types";
import { cardName, type CardMap } from "./format";
import { noEffectOf, noEffectKey, warningLineKey, type ChoiceConsequence } from "./noEffect";

/** Full explanations remain localized independently of their compact visible labels. */
export function decisionHint(t: TFunction, key: string, values: Record<string, string | number> = {}, warning = true): ChoiceConsequence {
  const detail = t(key, values);
  const text = t(`play.hints.short.${key.split(".").at(-1)}`, { ...values, defaultValue: detail });
  const labelOnly = ["ResolvesToNothingCounter", "PaidForNothing", "takenOtherRole", "zoneLimitReached", "orderAdjusted", "Immune", "BelowFloor", "NothingToPeel", "ResolvesToNothing", "ProcessingDoesNothing", "EnteredDies", "cannotTrash", "sameColor", "sumOverCap", "paymentRejected", "SourceLeaves", "SourceLeavesFrom"].includes(key.split(".").at(-1) ?? "");
  return { text, detail: labelOnly || detail === text ? undefined : detail, warning };
}

export function warningHint(w: ChoiceWarning, t: TFunction, cards: CardMap, viewer: number, counter: boolean): ChoiceConsequence {
  const reason = noEffectOf(w);
  const zone = w.source_zone === "Breeding" ? "breeding" : w.source_zone === "BattleArea" ? "battleArea" : null;
  if (w.blocked) {
    const { action, source } = w.blocked;
    const result = t(`play.noEffect.blocked.${action}`);
    const key = source?.controller == null ? "play.noEffect.blocked.bySource"
      : source.controller === viewer ? "play.hints.byYou" : "play.hints.byOpponent";
    const cause = source ? t(key, { card: cardName(cards, source.card), timing: t(`play.noEffect.blocked.turn.${source.turn}`), result })
      : t("play.noEffect.blocked.withoutSource", { result });
    const text = t(`play.hints.short.${action}`);
    return {
      text: reason === "PaidForNothing" ? t("play.hints.paid", { result: text }) : text,
      detail: reason === "PaidForNothing" ? t("play.noEffect.blocked.paid", { result: cause }) : cause,
      warning: true,
    };
  }
  return decisionHint(t, reason ? noEffectKey(reason, counter) : w.kind === "SourceLeaves" && zone ? "play.warn.SourceLeavesFrom" : warningLineKey(w), {
    card: w.card ? cardName(cards, w.card) : "?", zone: zone ? t(`play.zone.${zone}`) : "",
  }, w.kind !== "SourceLeaves");
}
