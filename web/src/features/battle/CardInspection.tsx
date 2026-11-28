import type { ChoiceConsequence } from "./noEffect";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { DecisionPrompt } from "../../types";
import CardImg from "./CardImg";
import OptionCard from "./OptionCard";
import type { InspectSubject } from "./CardInspector";
import { cardName, type CardMap } from "./format";

/** Omit onConfirm for a read-only gallery alongside the decision's own answer controls. */
export default function CardInspection({ consequences, inspection, options = [], cards, disabled = false, onInspect, onConfirm }: {
  inspection: NonNullable<DecisionPrompt["inspection"]>;
  options?: string[];
  consequences?: Map<number, ChoiceConsequence[]>;
  cards: CardMap;
  disabled?: boolean;
  onInspect: (subject: InspectSubject, trigger?: HTMLElement) => void;
  onConfirm?: (indices: number[]) => void;
}) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<number | null>(null);
  return (
    <section aria-label={t("play.decision.inspectionTitle")}>
      <ul className="opts">
        {inspection.cards.map((card, position) => {
          const index = card.option_index;
          const eligible = index != null && Number.isInteger(index) && index >= 0 && index < options.length;
          const active = eligible && selected === index;
          const label = { position: position + 1, card: cardName(cards, card.card) };
          return (
            <li key={position} className="flex w-[92px] flex-col items-center gap-2">
              {onConfirm && eligible ? (
                <>
                  <OptionCard
                    o={{ consequences: consequences?.get(index), value: index, number: card.card, label: cardName(cards, card.card), ordinal: position + 1, inspect: { kind: "card", number: card.card } }}
                    active={active}
                    disabled={disabled}
                    cards={cards}
                    t={t}
                    onSelect={() => setSelected(active ? null : index)}
                    onInspect={onInspect}
                  />
                  <button
                    type="button"
                    className="btn btn-ghost min-h-10 min-w-10 justify-center"
                    aria-label={t("play.decision.inspectionInspect", label)}
                    onClick={(e) => onInspect({ kind: "card", number: card.card }, e.currentTarget)}
                  >
                    ⓘ
                  </button>
                </>
              ) : (
                <>
                  <button
                    type="button"
                    className="opt"
                    aria-label={t("play.decision.inspectionInspect", label)}
                    onClick={(e) => onInspect({ kind: "card", number: card.card }, e.currentTarget)}
                  >
                    <div className="opt-art">
                      <CardImg number={card.card} cards={cards} cover className="h-full w-full" />
                      <span className="opt-ordinal" aria-hidden="true">{position + 1}</span>
                    </div>
                    <span className="opt-name">{cardName(cards, card.card)}</span>
                  </button>
                  {onConfirm && card.unavailable && <span className="text-sm text-fg-muted">{t("play.decision.inspectionIneligible")}</span>}
                </>
              )}
            </li>
          );
        })}
      </ul>
      {onConfirm && (
        <>
          {options.length === 0 && inspection.cards.some((card) => card.unavailable) && <p className="dlg-hint mt-3">{t("play.decision.inspectionNoCandidates")}</p>}
          <div className="dlg-actions">
            {options.length > 0 && (
              <button type="button" className="btn btn-accent min-h-10" disabled={disabled || selected === null} onClick={() => selected !== null && onConfirm([selected])}>
                {t("play.decision.inspectionConfirm")}
              </button>
            )}
            <button type="button" className="btn btn-ghost min-h-10" disabled={disabled} onClick={() => onConfirm([])}>
              {t(options.length ? "play.decision.inspectionDecline" : "play.decision.inspectionDone")}
            </button>
          </div>
        </>
      )}
    </section>
  );
}
