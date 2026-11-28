import type { TFunction } from "i18next";
import type { EffectRef, EffectTextDisplay, EffectTiming } from "../../types";
import type { CardMap } from "./format";
import { classifyToken, glossaryDesc, glossaryLookup, TOKEN_SPLIT } from "../../lib/keywordGlossary";

export function referencedEffect(cards: CardMap, reference?: EffectRef | null): EffectTextDisplay | undefined {
  return reference ? cards[reference.card]?.effect_texts?.[reference.id] : undefined;
}

/** Annotate only a keyword explicitly leading the instruction, using the shared glossary. */
export function keywordPromptEffect(instruction: string | undefined, language: string): EffectTextDisplay | undefined {
  const [prefix, token] = instruction?.trimStart().split(TOKEN_SPLIT) ?? [];
  if (prefix !== "" || !token || classifyToken(token) !== "kw") return undefined;
  const entry = glossaryLookup(token);
  const description = entry?.kind === "keyword" ? glossaryDesc(entry, language) : null;
  return description ? { heading: token, text: description.text } : undefined;
}

/** Keep printed scope/frequency headers and identify the actual branch of a multi-header box. */
export function triggeredEffectHeading(heading: string | undefined, timing: EffectTiming | null | undefined, t: TFunction): string | undefined {
  const headers = ["OnPlay", "OnDigivolve", "WhenAttacking", "EndOfAttack", "EndOfOpponentTurn"] as const;
  if (heading && timing && headers.some(key => key === timing) &&
      headers.filter(key => heading.includes(t(`play.timing.${key}`))).length > 1) {
    return `${heading} ${t("play.decision.actualTrigger", { timing: t(`play.timing.${timing}`) })}`;
  }
  return heading;
}
