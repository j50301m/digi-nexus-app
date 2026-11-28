import type { ChoiceWarning, NoEffectReason } from "../../types";

/** Reading the engine's per-choice "this does nothing" marks for the decision dialog.
 *
 * §15-15-5 keeps a target that cannot be affected CHOOSABLE, so the engine lists such an option
 * and says why instead of hiding it — 「他是合法選項只是不會發生效果，還是要讓玩家知道」. This module
 * is the display half: which mark belongs on which candidate, and which sentence says it.
 *
 * Pure: no React, no i18n. It returns i18n KEYS so the caller translates once, with `t`. */

/** Consequence warnings can affect a card other than the selected candidate. */
export function noEffectOf(w: ChoiceWarning): NoEffectReason | null {
  return typeof w.kind === "object" && "NoEffect" in w.kind ? w.kind.NoEffect : null;
}

function blockingKey(w: ChoiceWarning): string {
  return JSON.stringify([w.blocked?.action, w.blocked?.source?.card, w.blocked?.source?.turn, w.blocked?.source?.controller]);
}

/** The i18n key of the sentence for one reason.
 *
 * `UndoneImmediately` keeps its own long-standing string (/287): it only ever lands on a
 * wide reaction row or on the gate's own line, both of which have always shown that sentence, and
 * Moved only the CARRIER (a `futile` flag became a `ChoiceWarning`), not the wording. */
export function noEffectKey(reason: NoEffectReason, counterWindow: boolean): string {
  if (reason === "UndoneImmediately") return "play.decision.reactionFutile";
  if (reason === "ResolvesToNothing" && counterWindow) return "play.noEffect.ResolvesToNothingCounter";
  return `play.noEffect.${reason}`;
}

/** The state class for one candidate tile — at most one of them, never both.
 *
 *  `is-barred` and `is-inert` are two different sentences, so they get two
 * different looks. Barred means "you cannot take this" (the tile is `disabled`); inert means "you
 * can, and the engine already knows it will accomplish nothing" — §15-15-5 leaves that call to the
 * player. They shared one class at first, which made them identical at a glance: a player who had
 * learned elsewhere that grey + dashed means "can't" would never try the very option this spec
 * exists to offer them.
 *
 * Barred wins when a tile is somehow both — an option that cannot be taken has nothing to say
 * about what taking it would have accomplished. */
export function optionStateClass(barred: boolean, inert: boolean): string {
  if (barred) return "is-barred";
  return inert ? "is-inert" : "";
}

/** Preserve the answer scope when deduplicating display facts. */
function uniqueWarnings(warnings: ChoiceWarning[]): ChoiceWarning[] {
  const seen = new Set<string>();
  return warnings.filter(w => {
    const key = `${w.option}:${noEffectOf(w) ?? w.kind}:${w.card}:${w.source_zone}:${blockingKey(w)}`;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/** Only a gate's own facts belong above the choices. */
export function warningLines(warnings: ChoiceWarning[] | undefined): ChoiceWarning[] {
  return uniqueWarnings((warnings ?? []).filter(w => w.option == null));
}

/** Consequences are independent of the option's legality or effectiveness. */
export function consequencesByOption(warnings: ChoiceWarning[] | undefined): Map<number, ChoiceWarning[]> {
  const result = new Map<number, ChoiceWarning[]>();
  for (const w of uniqueWarnings(warnings ?? [])) {
    if (w.option == null || noEffectOf(w) != null) continue;
    const group = result.get(w.option) ?? [];
    group.push(w);
    result.set(w.option, group);
  }
  return result;
}

export interface ChoiceConsequence {
  text: string;
  detail?: string;
  warning: boolean;
}

/** The i18n key + interpolation for one line above the menu. */
export function warningLineKey(w: ChoiceWarning): string {
  const reason = noEffectOf(w);
  return reason != null ? noEffectKey(reason, false) : `play.warn.${w.kind}`;
}
