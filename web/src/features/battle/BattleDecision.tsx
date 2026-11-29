import { useEffect, useRef, type ComponentProps } from "react";
import { useSettings } from "../../hooks/useSettings";
import type { Answer, Decision } from "../../types";
import DecisionModal from "./DecisionModal";
import { preferredMaterialOrder } from "./materialConstraints";
import { noEffectOf } from "./noEffect";

export function hasAutomaticPreference(decision: Decision): boolean {
  const { kind, prompt } = decision;
  return optionalPaymentDecline(decision) !== null ||
    (typeof kind === "object" && (
      "OrderCards" in kind ||
      ("ChooseNumber" in kind && prompt.intent === "DeDigivolve") ||
      ("ChooseMode" in kind && prompt.minimum_cost_option != null) ||
      ("ChoosePendingEffect" in kind && !!prompt.pending_skip?.ineffective_options?.length)
    ));
}

function optionalPaymentDecline({ kind, prompt }: Decision): Answer | null {
  if (prompt.unavailable_bool_answer === false || prompt.counter_window ||
      (prompt.intent !== "MayActivate" && prompt.intent !== "OptionalStep")) {
    return null;
  }
  const paidForNothing = (index: number | null) => prompt.warnings?.some(warning =>
    (warning.option ?? null) === index && noEffectOf(warning) === "PaidForNothing");
  if (kind === "YesNo" && paidForNothing(null)) return { Bool: false };
  if (typeof kind === "object" && "Optional" in kind) {
    const { selection } = kind.Optional;
    if (selection === "Confirm" && paidForNothing(null)) return { Optional: null };
    if (typeof selection !== "object") return null;
    const pick = "ChooseCards" in selection ? selection.ChooseCards :
      "ChooseDigimon" in selection ? selection.ChooseDigimon : null;
    if (pick?.min === 1 && pick.max === 1 && pick.options.length > 0 &&
        pick.options.every((_, index) => paidForNothing(index))) {
      return { Optional: null };
    }
  }
  return null;
}

export default function BattleDecision(props: ComponentProps<typeof DecisionModal> & { automatic?: boolean }) {
  const { settings } = useSettings();
  const sent = useRef(false);
  const { decision, onAnswer, disabled, resolving } = props;
  const { kind, prompt } = decision;
  const enabled = props.automatic !== false && !props.textReviewRequired && !prompt.answer_rejection;
  const hideInactive = enabled && settings.autoSkipIneffective;
  const hiddenPendingOptions = hideInactive && typeof kind === "object" && "ChoosePendingEffect" in kind
    ? new Set(prompt.pending_skip?.ineffective_options) : undefined;

  let answer: Answer | null = null;
  if (enabled) {
    if (typeof kind === "object" && "OrderCards" in kind && settings.autoCardOrder) {
      const indices = preferredMaterialOrder(kind.OrderCards.constraints, kind.OrderCards.selected);
      if (indices) answer = { Indices: indices };
    } else if (typeof kind === "object" && "ChooseNumber" in kind && prompt.intent === "DeDigivolve" &&
        settings.autoDeDigivolve) {
      answer = { Number: kind.ChooseNumber.max };
    } else if (typeof kind === "object" && "ChooseMode" in kind && prompt.intent === "DigivolveCost" &&
        settings.autoMinimumCost && prompt.minimum_cost_option != null &&
        kind.ChooseMode.labels[prompt.minimum_cost_option] && kind.ChooseMode.decline == null) {
      answer = { Number: prompt.minimum_cost_option };
    } else if (hideInactive) {
      if (typeof kind === "object" && "ChoosePendingEffect" in kind && hiddenPendingOptions?.size &&
          kind.ChoosePendingEffect.options.every((_, index) => hiddenPendingOptions.has(index))) {
        // Default order keeps rule processing and resolves each optional payment on its own board.
        answer = { Number: kind.ChoosePendingEffect.options.length };
      } else {
        answer = optionalPaymentDecline(decision);
      }
    }
  }

  useEffect(() => {
    if (!answer || disabled || resolving || sent.current) return;
    sent.current = true;
    onAnswer(answer);
  }, [answer, disabled, resolving, onAnswer]);

  return answer && (!sent.current || resolving) ? null :
    <DecisionModal {...props} hiddenPendingOptions={answer ? undefined : hiddenPendingOptions} />;
}
