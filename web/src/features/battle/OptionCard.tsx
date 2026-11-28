import type { ReactNode } from "react";
import type { TFunction } from "i18next";
import type { CardZone } from "../../types";
import CardImg from "./CardImg";
import type { InspectSubject } from "./CardInspector";
import type { CardMap } from "./format";
import ChoiceConsequences from "./ChoiceConsequences";
import { type ChoiceConsequence, optionStateClass } from "./noEffect";
import { useInspectGesture } from "./useInspectGesture";
import { useBattleHover } from "./HoverDetail";

export type SumUnit = "Dp" | "PlayCost" | "Level";
export const zoneSlug = (z: CardZone) => (z === "UnderTamer" ? "underTamer" : z === "EggDeck" ? "eggDeck" : z.toLowerCase());

export interface Option {
  value: number;
  label: string;
  number?: string;
  /** This option's value on the running-total axis of a sum-capped pick, shown as a badge.
   * The UNIT is the window's (`SumUnit`), not always DP: `ChooseCardsSumCapped` sums play costs. */
  sumValue?: number;
  /** The option's SOURCE zone (engine `CardZone`). A pick whose options carry zones
   * renders SECTIONED by zone (`PickSections`); grouped picks show it as a per-card tag. */
  zone?: CardZone;
  /** Localized field host and pile position. */
  location?: string;
  source?: { key: string; title: string };
  /** Distinguishes alternate uses of the same card, such as deck top or bottom. */
  requirement?: string;
  /** What an auxiliary inspect gesture (ⓘ / right-click / long-press) opens. */
  inspect?: InspectSubject;
  /** The option's NAME KEY when the pick requires pairwise-distinct names (§7-3
   * Assembly) — other unselected options sharing a selected key render disabled. */
  nameKey?: string;
  /** The number this tile carries — the reveal row's number for this same card (two
   * copies of one card are identical art in both rows; the shared ordinal says which tile is
   * which), or a face-down candidate's position in its pile. Absent when the tile has no number
   * to refer to. */
  ordinal?: number;
  /** Absolute digivolution-card position, counted from the bottom of the full pile. */
  sourcePosition?: number;
  /** Click order, independent of the original card position. */
  selectionOrder?: number;
  /** Already-localized WORDING for `ordinal`, when a bare digit would not say what the number
   * counts — a pile pick numbers positions the way the inspector does ("Source 3"), so the two
   * views can be lined up. Absent ⇒ the digit stands on its own (a reveal row's number). */
  ordinalLabel?: string;
  /** A short state sentence rendered ON the tile (and composed into its accessible
   * name) — the textual carrier for a state the greying alone must not be trusted to say
   * ("taken by another role"). Absent for ordinary tiles. */
  note?: ChoiceConsequence;
  unavailable?: boolean;
  /** A candidate the chooser may not identify (§4-7-9/10 — a face-down card in someone else's
   * pile): the art slot draws a card back and `label` names the position instead of a card.
   * Still selectable — the player is choosing a position, not a card. */
  faceDown?: boolean;
  /** Already-localized "picking this accomplishes nothing, and here is why". The tile
   * greys out and dashes like a barred one but STAYS selectable — §15-15-5 leaves the choice with
   * the player. Drawn in the tag slot the zone chip leaves empty on these windows. */
  noEffect?: ChoiceConsequence;
  consequences?: ChoiceConsequence[];
}

/** One pickable option: a single card + name. Tap selects; hovering floats the full detail (whole
 * stack + inherited effects) via the shared hover popup, and right-click / long-press opens it as
 * the full modal — so the option itself never crams the stack inline. */
export default function OptionCard({
  o,
  art,
  active,
  disabled,
  barred = false,
  badge,
  selectionOrder = o.selectionOrder,
  cards,
  sumUnit,
  t,
  onSelect,
  onInspect,
}: {
  o: Option;
  art?: ReactNode;
  active: boolean;
  disabled: boolean;
  /** Disabled BECAUSE another copy of this name is already selected — gets a
   * visible greyed treatment (plain in-flight disabling is veiled dialog-wide instead). */
  barred?: boolean;
  /** A repeatable multi-pick shows the times-picked count (e.g. "×2") in place of the plain
   * ✓ tick — the same instance can be chosen more than once (ST24-06). */
  badge?: string;
  /** Placement order overrides the ordinary click order for material pickers. */
  selectionOrder?: number;
  cards: CardMap;
  /** Set by a sum-capped window; picks the unit its `o.sumValue` badge is labelled with. */
  sumUnit?: SumUnit;
  t: TFunction;
  onSelect: () => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const inspectable = !!(o.inspect && onInspect);
  const open = () => {
    if (o.inspect && onInspect) onInspect(o.inspect);
  };
  const gesture = useInspectGesture(open);
  const hover = useBattleHover();
  // An inert candidate is never disabled — "you can pick this, it just won't do
  // anything" is a different sentence from "you cannot pick this", and §15-15-5 leaves the first
  // one to the player. It gets its own look for the same reason (see `optionStateClass`).
  const state = optionStateClass(barred, !!o.noEffect);
  // The source-zone chip (grouped picks section by REQUIREMENT, so the zone rides on
  // the card itself; zone-sectioned MultiPicks pass no per-card zone chip — the header says it).
  // Shown truncated with the full text on hover.
  const zoneLabel = o.zone ? t(`play.zone.${zoneSlug(o.zone)}`, { defaultValue: o.zone }) : null;
  const ordinal = o.sourcePosition ?? o.ordinal;
  const ordinalLabel = o.sourcePosition != null ? t("play.inspect.source", { n: o.sourcePosition }) : o.ordinalLabel;
  const orderLabel = active && selectionOrder != null ? t("play.decision.materialOrderPosition", { n: selectionOrder }) : undefined;
  const hints = [o.note, o.noEffect, ...(o.consequences ?? [])].filter((item): item is ChoiceConsequence => !!item);
  return (
    <div className={`opt-frame ${active ? "is-sel" : ""} ${state}`}>
    <button
      type="button"
      disabled={disabled && !o.unavailable}
      aria-disabled={disabled || undefined}
      onClick={() => {
        if (disabled || gesture.longPressed()) return; // a long-press already opened the inspector
        onSelect();
      }}
      {...(inspectable ? gesture.handlers : {})}
      onMouseEnter={(e) => {
        if (o.inspect) hover.onEnter(o.inspect, e.currentTarget);
      }}
      onMouseLeave={hover.onLeave}
      title={inspectable ? t("play.inspect.hint") : undefined}
      // aria-pressed exposes the selected state to AT (the ✓ tick is decorative / aria-hidden).
      aria-pressed={active}
      // Copy identity and selection restrictions must also reach assistive technology.
      aria-label={
        ordinal != null || zoneLabel || o.source || o.location || o.requirement || o.note || o.noEffect || o.consequences?.length || orderLabel
          ? `${ordinalLabel ? `${ordinalLabel} · ` : ordinal != null ? `${ordinal}. ` : ""}${o.label}${o.source ? ` · ${o.source.title}` : ""}${zoneLabel ? ` · ${zoneLabel}` : ""}${o.location ? ` · ${o.location}` : ""}${o.requirement ? ` · ${o.requirement}` : ""}${o.note ? ` — ${o.note.detail ?? o.note.text}` : ""}${o.noEffect ? ` — ${o.noEffect.detail ?? o.noEffect.text}` : ""}${orderLabel ? ` — ${orderLabel}` : ""}${o.consequences?.length ? ` — ${o.consequences.map(c => c.text).join(" · ")}` : ""}`
          : undefined
      }
      className={`opt opt-pick ${active ? "is-sel" : ""} ${state}`}
    >
      <div className="opt-art">
        {o.faceDown ? (
          <span className="opt-art__back card-back" aria-hidden="true" />
        ) : art ?? (
          o.number && <CardImg number={o.number} cards={cards} cover className="h-full w-full" />
        )}
        <span className={`opt-check ${selectionOrder != null ? "opt-check--ordered" : ""}`} aria-hidden="true">
          {selectionOrder != null ? `✓ ${selectionOrder}` : badge ?? "✓"}
        </span>
        {/* The reveal row's number for this same card, or a pile position under its own wording.
            Decorative: a bare "2" read out between the art's alt text and the name is noise, so
            the ordinal reaches AT through the button's composed `aria-label` instead (same shape
            the reveal row uses). */}
        {ordinal != null && (
          <span className={`opt-ordinal ${o.sourcePosition == null && o.ordinalLabel ? "opt-ordinal--label" : ""}`} aria-hidden="true">
            {o.sourcePosition ?? o.ordinalLabel ?? o.ordinal}
          </span>
        )}
        {/* The shape half of the inert mark — an empty set, on a tile that still hovers,
            focuses and clicks. The reason tag below is the sentence, this is what a player can
            read at arm's length without mistaking it for the barred tiles they cannot take.
            Decorative: the reason already reaches AT through the button's `aria-label`. */}
        {state === "is-inert" && (
          <span className="opt-inert-mark" aria-hidden="true">
            ∅
          </span>
        )}
      </div>
      <span className="opt-name">{o.label}</span>
      {o.location && (
        <span className="opt-group-tag opt-tag--location" aria-hidden="true">
          {o.location}
        </span>
      )}
      {zoneLabel && !o.location && o.sourcePosition == null && (
        <span className="opt-group-tag" title={zoneLabel}>
          {zoneLabel}
        </span>
      )}
      {o.requirement && <span className="opt-group-tag opt-tag--location" aria-hidden="true">{o.requirement}</span>}
      {o.sumValue != null && (
        <span className="opt-dp">
          {t(`play.decision.sumValue${sumUnit ?? "Dp"}`, { value: o.sumValue.toLocaleString() })}
        </span>
      )}
    </button>
    <ChoiceConsequences items={hints} />
    </div>
  );
}
