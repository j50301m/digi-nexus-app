import OptionGrid from "./OptionGrid";
import type { Option } from "./OptionCard";
import { decisionHint } from "./decisionHints";
import ChoiceConsequences from "./ChoiceConsequences";
import type { DeclineAction } from "./DecisionModal";
import type { ChoiceConsequence } from "./noEffect";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { CardZone, MaterialChoice, MaterialPreview, PickLocation } from "../../types";
import OptionCard from "./OptionCard";
import type { InspectSubject } from "./CardInspector";
import { cardName, type CardMap } from "./format";
import { completeMaterialOrder, completeMaterialSelection, materialSelectionComplete, materialConflict, preferredMaterialOrder, materialAssignment } from "./materialConstraints";

export default function MaterialPicker({ consequences, choice, order, ordinals, min = 0, requirements = [], optional = false, preview, cards, disabled, onDecline, selectionOrder, onConfirm, onInspect, fieldInspect, locationLabel, sourceGroup, sourcePosition }: {
  choice: MaterialChoice;
  order?: number[];
  ordinals?: Map<number, number>;
  min?: number;
  requirements?: string[];
  optional?: boolean;
  preview?: MaterialPreview;
  consequences?: Map<number, ChoiceConsequence[]>;
  cards: CardMap;
  disabled: boolean;
  onDecline?: DeclineAction;
  selectionOrder?: number[];
  onConfirm: (indices: number[]) => void;
  onInspect: (subject: InspectSubject) => void;
  fieldInspect: (number: string, iid?: number | null) => InspectSubject;
  sourcePosition: (location: PickLocation, zone?: CardZone) => number | undefined;
  locationLabel: (location: PickLocation) => string | undefined;
  sourceGroup: (location: PickLocation, zone?: CardZone) => Option["source"];
}) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<number[]>([]);
  const positions = choice.locations.map((location, i) => location ? sourcePosition(location, choice.zones[i]) : undefined);
  const indices = order ?? choice.options.map((_, i) => i);
  const valid = order
    ? selected.length === order.length && completeMaterialOrder(choice.constraints, order, selected) != null
    : materialSelectionComplete(choice.constraints, selected, min);
  const reason = (i: number) => selected.includes(i) ? undefined : order
    ? completeMaterialOrder(choice.constraints, order, [...selected, i]) == null ? "materialOrderBlocked" : undefined
    : materialConflict(choice.constraints, selected, i) ?? (completeMaterialSelection(choice.constraints, [...selected, i], min) == null ? "materialCannotComplete" : undefined);
  const cost = preview?.costs[selected.length];
  const automatic = !order && preview && !selectionOrder?.length ? preferredMaterialOrder(choice.constraints, selected) : null;
  const placement = order ? selected : automatic ?? selected.filter(i => selectionOrder?.includes(i));
  const adjusted = automatic?.some((i, at) => i !== selected[at]);
  const counts = materialAssignment(choice.constraints, selected)?.counts;
  const capacities = choice.constraints.capacities.map((cap, role) => Math.min(cap,
    choice.constraints.eligible.filter((roles, i) => roles.includes(role) || choice.constraints.wildcards.includes(i)).length));
  const requiredTotal = choice.constraints.capacities.reduce((a, b) => a + b, 0);
  const minimumLimits = choice.constraints.limits.filter(limit => (limit.min ?? 0) > 0);
  const separateMinimums = minimumLimits.every((limit, i) => minimumLimits.slice(i + 1)
    .every(other => !limit.indices.some(index => other.indices.includes(index))));
  const explainedMinimum = separateMinimums ? minimumLimits.reduce((sum, limit) => sum + (limit.min ?? 0), 0) : 0;
  const summary = [
    !order && min > 0 && (requirements.length === 0 || (min !== requiredTotal && min > explainedMinimum)) ? t("play.decision.materialRequired", { n: min }) : null,
    preview ? cost == null ? t("play.decision.materialFree") : t("play.decision.materialCost", { n: cost }) : null,
    preview?.destination === "Breeding" ? t("play.decision.materialDestination", { zone: t("play.zone.breeding") }) : null,
  ].filter(Boolean).join(" · ");
  return <>
    <div className="flex flex-col gap-4 text-sm text-fg">
      {(summary || requirements.length > 0 || order) && <div className="flex flex-col gap-2">
        {summary && <p aria-live="polite">{summary}</p>}
        {requirements.length > 0 && <div className="flex flex-wrap gap-2" aria-live="polite">
          {requirements.map((label, role) => <span key={role} className={`opt-group-need ${(counts?.[role] ?? 0) > 0 && counts?.[role] === capacities[role] ? "is-met" : ""}`}>
            {label} <span className="stat">{counts?.[role] ?? 0}/{capacities[role]}</span>
          </span>)}
        </div>}
        {order && <p>{t("play.decision.materialOrderHint")}</p>}
      </div>}
      {positions.some(position => position != null) && <p className="dlg-hint">{t("play.decision.sourcePositionHint")}</p>}
      <OptionGrid options={indices.map((i): Option => {
          const blocked = reason(i);
          const location = choice.locations[i];
          const roles = choice.constraints.eligible[i] ?? [];
          const ambiguous = requirements.length > 1 && choice.options.some((card, j) => j !== i && card === choice.options[i] &&
            choice.zones[j] === choice.zones[i] && choice.locations[j]?.iid === location?.iid &&
            choice.locations[j]?.position === location?.position && choice.constraints.eligible[j]?.join(",") !== roles.join(","));
          return { consequences: consequences?.get(i), value: i, number: choice.options[i] || undefined, faceDown: !choice.options[i], label: choice.options[i] ? cardName(cards, choice.options[i]) : t("play.inspect.facedown"),
              zone: choice.zones[i], sourcePosition: positions[i], ordinal: location?.position != null ? location.position + 1 : choice.zones[i] === "Hand" ? undefined : ordinals?.get(i),
              ordinalLabel: location?.position != null ? t(choice.zones[i] === "Link" ? "play.inspect.linkCard" : "play.inspect.underCard", { n: location.position + 1 }) : undefined,
              source: location ? sourceGroup(location, choice.zones[i]) : undefined,
              location: location && location.position == null ? locationLabel(location) : undefined,
              requirement: ambiguous ? roles.map(role => requirements[role]).filter(Boolean).join(" / ") : undefined,
              note: blocked ? decisionHint(t, `play.decision.${blocked}`) : undefined,
              inspect: !choice.options[i] ? undefined : location || choice.zones[i] === "Battle" ? fieldInspect(choice.options[i], location?.iid) : { kind: "card", number: choice.options[i] } };
        })}>{o => {
          const i = o.value;
          const blocked = reason(i);
          return <OptionCard key={i} cards={cards} t={t} o={o}
            active={selected.includes(i)} disabled={disabled || !!blocked} barred={!!blocked}
            selectionOrder={placement.includes(i) ? placement.indexOf(i) + 1 : undefined}
            onInspect={onInspect} onSelect={() => setSelected(prev => {
              const at = prev.indexOf(i);
              return at >= 0 ? order ? prev.slice(0, at) : prev.filter(j => j !== i) : [...prev, i];
            })} />;
        }}</OptionGrid>
      {valid && automatic && automatic.length > 1 && <div className="flex flex-col gap-2" aria-live="polite">
        <p>{t("play.decision.automaticOrder")}</p>
        <p>{automatic.map((i, at) => `${at + 1} ${choice.options[i] ? cardName(cards, choice.options[i]) : t("play.inspect.facedown")}`).join(" → ")}</p>
        {adjusted && <ChoiceConsequences items={[decisionHint(t, "play.decision.orderAdjusted")]} />}
      </div>}
    </div>
    <div className="dlg-actions">
      {onDecline && <button type="button" className="btn btn-ghost" disabled={disabled || onDecline.disabled} onClick={onDecline.submit}>{t("play.decision.decline")}</button>}
      {!order && ((!onDecline && optional) || min === 0) && <button type="button" className="btn btn-ghost" disabled={disabled}
        onClick={() => onConfirm([])}>{t(onDecline ? "play.decision.chooseNone" : preview && min > 0 ? "play.decision.declineAssembly" : "play.decision.decline")}</button>}
      <button type="button" className="btn btn-accent" disabled={disabled || !valid || !order && selected.length === 0}
        onClick={() => onConfirm(selected)}>{t("play.decision.confirm")}</button>
    </div>
  </>;
}
