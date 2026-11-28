import { useEffect, useRef, type ComponentProps } from "react";
import { useSettings } from "../../hooks/useSettings";
import DecisionModal from "./DecisionModal";
import { preferredMaterialOrder } from "./materialConstraints";

/** Automatic ordering still submits an ordinary, recorded answer through the controller. */
export default function CardOrderDecision(props: ComponentProps<typeof DecisionModal> & { automatic?: boolean }) {
  const { settings } = useSettings();
  const sent = useRef(false);
  const kind = props.decision.kind;
  const question = typeof kind === "object" && "OrderCards" in kind ? kind.OrderCards : null;
  const count = typeof kind === "object" && "ChooseNumber" in kind && props.decision.prompt.intent === "DeDigivolve"
    ? kind.ChooseNumber : null;
  const auto = props.automatic !== false && !props.textReviewRequired && !props.decision.prompt.answer_rejection &&
    ((!!question && settings.autoCardOrder) || (!!count && settings.autoDeDigivolve));
  useEffect(() => {
    if (!auto || props.disabled || props.resolving || sent.current) return;
    if (count) {
      sent.current = true;
      props.onAnswer({ Number: count.max });
      return;
    }
    if (!question) return;
    const indices = preferredMaterialOrder(question.constraints, question.selected);
    if (indices) {
      sent.current = true;
      props.onAnswer({ Indices: indices });
    }
  }, [auto, question, count, props.disabled, props.resolving, props.onAnswer]);
  return auto && (!sent.current || props.resolving) ? null : <DecisionModal {...props} />;
}
