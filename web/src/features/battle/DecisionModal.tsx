import OptionGrid from "./OptionGrid";
import { createGroupedPickPolicy, type GroupedSelection } from "../../lib/groupedPickPolicy";
import LoopCountPick from "./LoopCountPick";
import { decisionHint, warningHint } from "./decisionHints";
import CardRevisionNote from "../../components/CardRevisionNote";
import { keywordPromptEffect, referencedEffect, triggeredEffectHeading } from "./effectReference";
import { useEffect, useId, useMemo, useRef, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { ChoiceWarning, Answer, CardRef, CardZone, Decision, DecisionPrompt, GroupLabel, InstanceView, NumberSense, PendingEffectView, PickGroup, PickLocation, PickZoneLimit, PromptText, PlayerView, ReactionOption, RevealedView, RevealRole, SumAxis } from "../../types";
import CardImg from "./CardImg";
import MaterialPicker from "./MaterialPicker";
import CardInspection from "./CardInspection";
import EffectText from "../../components/EffectText";
import { initialNumber, withSelectionOrder } from "./decisionNumbers";
import { underCardsAreDigivolution, battleLane, labelText, aliasName, cardName, handNumbers, intentKey, type CardMap } from "./format";
import type { CauseInfo } from "./cause";
import { ordinalOfOption, revealedNotes, rowNeeded, unavailableReason } from "./revealRow";
import { pileFaceDownKey, pileSlotLabel, pileSlots } from "./pilePick";
import ChoiceConsequences from "./ChoiceConsequences";
import { consequencesByOption, type ChoiceConsequence, noEffectOf, warningLines } from "./noEffect";
import CardInspector, { NO_LABEL, useInspector, type InspectSubject } from "./CardInspector";
import OptionCard, { zoneSlug, type Option, type SumUnit } from "./OptionCard";
import { useBattleHover } from "./HoverDetail";
import { useFocusTrap } from "../../hooks/useFocusTrap";

/** A group's section heading. `silent` prints none: a sole group under a card-authored prompt,
 * which already states the condition, so a heading would only repeat it. (A sole DigiXros slot
 * under the engine's "choose the materials" prompt is NOT silent — `headings_always` — the
 * heading is where its line's requirement is stated.) Otherwise `Key` is an i18n slug (only a
 * few have locale entries; an untranslated slug stays as a last resort since it still tells the
 * groups apart) and `Text` is what the engine already wrote in four languages (a card's reveal
 * group, a DigiXros material spec), read like any other `PromptText`. */
export function groupTitle(label: GroupLabel, lang: string, t: TFunction, silent: boolean): string {
  if (silent) return "";
  if ("Text" in label) return labelText(label.Text, lang);
  return t(`play.group.${label.Key}`, { defaultValue: label.Key });
}

/** A board instance's display name via its top card (falls back to `#iid` once gone). */
function iidCardName(cards: CardMap, iidTop: Map<number, string>, iid: number): string {
  const top = iidTop.get(iid);
  return top ? cardName(cards, top) : `#${iid}`;
}

/** iid → its [`InstanceView`], so a choose-Digimon option can open the full inspector for
 * that target (whole stack, inherited effects, live DP) via an auxiliary gesture. */
type FieldInstance = InstanceView & { inBreeding: boolean };

function inspectInstance(inst: FieldInstance): InspectSubject {
  return { kind: "instance", inst, inBreeding: inst.inBreeding };
}

function iidInstances(view: PlayerView): Map<number, FieldInstance> {
  const m = new Map<number, FieldInstance>();
  for (const side of view.players) {
    for (const zone of ["battle", "breeding"] as const) {
      for (const inst of side[zone]) {
        m.set(inst.iid, { ...inst, inBreeding: zone === "breeding" });
      }
    }
  }
  return m;
}

/** The on-field instance whose TOP card is `number`, when that mapping is unambiguous —
 * exactly one such instance on the board. With several same-named copies (or none) this
 * returns undefined: showing the printed card beats pointing at the wrong copy's stack. */
function uniqueFieldInstance(
  number: string | undefined,
  iidTop: Map<number, string>,
  instances: Map<number, FieldInstance>,
): FieldInstance | undefined {
  if (!number) return undefined;
  let found: FieldInstance | undefined;
  for (const [iid, top] of iidTop) {
    if (top !== number) continue;
    const inst = instances.get(iid);
    if (!inst) continue;
    if (found) return undefined;
    found = inst;
  }
  return found;
}

function isAttackTargetMode(mode: { labels: PromptText[]; target_iids?: (number | null)[]; decline?: number | null }): boolean {
  const targets = mode.target_iids;
  return targets?.length === mode.labels.length && mode.labels.some((_, i) => i !== mode.decline) &&
    mode.labels.every((label, i) => {
      const expected = i === mode.decline ? "decline" : targets[i] == null ? "player" : String(targets[i]);
      return Object.values(label).every(value => value === expected);
    });
}

/** Position within the row drawn on the table; absent for off-field sources. */
function locateInstance(
  view: PlayerView,
  cards: CardMap,
  iidTop: Map<number, string>,
  iid: number,
): { side: "you" | "opp"; zone: "battle" | "tamer" | "option" | "breeding"; pos: number } | null {
  for (let pid = 0; pid < view.players.length; pid++) {
    const side = pid === view.viewer ? "you" : "opp";
    const breedingPos = view.players[pid].breeding.findIndex(i => i.iid === iid);
    if (breedingPos >= 0) return { side, zone: "breeding", pos: breedingPos + 1 };
    const zone = battleLane(iidTop.get(iid), cards);
    const row = view.players[pid].battle.filter(i => battleLane(iidTop.get(i.iid), cards) === zone);
    const pos = row.findIndex(i => i.iid === iid);
    if (pos >= 0) return { side, zone, pos: pos + 1 };
  }
  return null;
}

/** Renders the pending decision by kind and collects the matching `Answer`.
 * Parent should `key` this by the decision so internal selection state resets. */
export type DeclineAction = { submit: () => void; disabled: boolean };

type DecisionModalProps = {
  decision: Decision;
  cards: CardMap;
  iidTop: Map<number, string>;
  view: PlayerView;
  /** The OPPONENT card whose effect raised this decision (counter windows prompt with the
   * player's own carrier as `source`, so the cause must be named separately). */
  cause?: CauseInfo | null;
  onAnswer: (a: Answer) => void;
  disabled: boolean;
  resolving: boolean;
  textReviewRequired?: boolean;
  notice?: React.ReactNode;
  onDecline?: DeclineAction;
  hiddenPendingOptions?: ReadonlySet<number>;
};

export default function DecisionModal(props: DecisionModalProps) {
  const kind = props.decision.kind;
  if (typeof kind === "object" && "Optional" in kind) {
    return <SelectionModal {...props}
      decision={{ ...props.decision, kind: kind.Optional.selection }}
      onAnswer={(answer) => props.onAnswer({ Optional: answer })}
      onDecline={{ submit: () => props.onAnswer({ Optional: null }), disabled: props.decision.prompt.unavailable_bool_answer === false }}
    />;
  }
  return <SelectionModal {...props} decision={{ ...props.decision, kind }} />;
}

function SelectionModal({ decision, cards, iidTop, view, cause, onAnswer, onDecline, disabled, resolving, textReviewRequired, notice, hiddenPendingOptions }:
  Omit<DecisionModalProps, "decision"> & { decision: Decision & { kind: import("../../types").SelectionKind } }) {
  const { t, i18n } = useTranslation();
  const k = decision.kind;
  const attackTargetMode = typeof k === "object" && "ChooseMode" in k && isAttackTargetMode(k.ChooseMode);
  const { prompt } = decision;
  const selectionOrder = typeof k === "object" && "OrderCards" in k
    ? undefined : prompt.selection_order;
  const exactEffect = referencedEffect(cards, prompt.effect_ref);
  const keywordEffect = attackTargetMode && !prompt.effect_ref && !prompt.processing_label && !textReviewRequired
    ? keywordPromptEffect(prompt.label ? labelText(prompt.label, i18n.language) : undefined, i18n.language)
    : undefined;
  const effectHeading = (!prompt.processing_label && triggeredEffectHeading(exactEffect?.heading, prompt.timing, t)) ||
    (prompt.timing ? t(`play.timing.${prompt.timing}`) : undefined);
  const sourceEffectHeading = effectHeading ?? keywordEffect?.heading;
  const exactCause = referencedEffect(cards, prompt.cause_effect_ref);
  const causeIsCurrentEffect = !!prompt.source && !!exactEffect &&
    prompt.effect_ref?.card === prompt.cause_effect_ref?.card &&
    prompt.effect_ref?.id === prompt.cause_effect_ref?.id;
  const currentGrant = causeIsCurrentEffect && cause?.granted ? cause : null;
  const optionalInspection = typeof k === "object" && "ChooseCards" in k &&
    (k.ChooseCards.min === 0 || k.ChooseCards.allow_none) &&
    k.ChooseCards.max === (k.ChooseCards.options.length ? 1 : 0);
  const inspectionAck = optionalInspection && !!prompt.inspection && k.ChooseCards.options.length === 0;
  const noEffect = new Map<number, ChoiceConsequence>();
  for (const warning of prompt.warnings ?? []) {
    if (warning.option != null && noEffectOf(warning) != null && !noEffect.has(warning.option)) {
      noEffect.set(warning.option, warningHint(warning, t, cards, view.viewer, prompt.counter_window === true));
    }
  }
  const consequence = (w: ChoiceWarning) => warningHint(w, t, cards, view.viewer, prompt.counter_window === true);
  const consequences = new Map([...consequencesByOption(prompt.warnings)].map(([i, warnings]) => [i, warnings.map(consequence)]));
  const inheritedFrom = prompt.inherited_from ?? null;
  const isLink = prompt.link === true && inheritedFrom !== null;
  const invokedFrom = prompt.invoked_from ?? null;
  const effect = exactEffect?.text ?? keywordEffect?.text;
  const causeText = exactCause?.text;
  const isMulligan = intentKey(prompt.intent) === "Mulligan";
  const hand = handNumbers(view, view.viewer);
  const instances = iidInstances(view);
  // Where on the board the firing instance is — shown as a chip in the source block so the
  // player can tell which copy is acting (the board also rings it). Off-field source ⇒ no chip.
  const firingLoc = !prompt.prevention && prompt.source_iid != null ? locateInstance(view, cards, iidTop, prompt.source_iid) : null;
  // Which copy is attacking (several same-named Digimon are indistinguishable by name) + its
  // live DP — the locator chip beside the clickable name.
  const attackerLoc = prompt.attack ? locateInstance(view, cards, iidTop, prompt.attack.attacker) : null;
  const attackerDp = prompt.attack ? (instances.get(prompt.attack.attacker)?.effective_dp ?? null) : null;
  // Auxiliary inspect of an option's full card/stack (the option itself only shows one card).
  const insp = useInspector(view);
  // An explicit host disambiguates same-number field copies.
  const fieldInspect = (number: string, iid?: number | null): InspectSubject => {
    const inst =
      (iid != null ? instances.get(iid) : undefined) ??
      uniqueFieldInstance(number, iidTop, instances);
    return inst ? inspectInstance(inst) : { kind: "card", number };
  };
  const preventionCard = (reference: CardRef, role: "payer" | "target") => {
    const number = reference.card ?? undefined;
    const location = reference.iid != null ? locateInstance(view, cards, iidTop, reference.iid) : null;
    return <span data-prevention-role={role} className="inline-flex flex-wrap items-center gap-2">
      {number ? <button type="button" className="btn btn-ghost min-h-10 underline decoration-dotted underline-offset-2"
        onClick={() => insp.open(fieldInspect(number, reference.iid))}>{cardName(cards, number)}</button>
        : <span>{cardName(cards, undefined)}</span>}
      {location && <span className={`src-locator src-locator--${location.side}`}>
        {t(`play.decision.attackerLoc_${location.side}`, { zone: t(`play.zone.${location.zone}`), pos: location.pos })}
      </span>}
    </span>;
  };
  const locationLabel = (location: PickLocation) => {
    const host = locateInstance(view, cards, iidTop, location.iid);
    if (!host) return undefined;
    const boardPosition = t(`play.decision.attackerLoc_${host.side}`, { zone: t(`play.zone.${host.zone}`), pos: host.pos });
    if (location.position == null) {
      const instance = instances.get(location.iid);
      return instance ? `${boardPosition} · ${t(`play.fieldEffects.${instance.suspended ? "suspended" : "unsuspended"}`)}` : boardPosition;
    }
    return `${iidCardName(cards, iidTop, location.iid)} · ${boardPosition} · ${t("play.inspect.underCard", { n: location.position + 1 })}`;
  };
  const sourcePosition = (location: PickLocation, zone?: CardZone) => {
    return zone !== "Link" && location.position != null && underCardsAreDigivolution(cards[iidTop.get(location.iid) ?? ""])
      ? location.position + 1 : undefined;
  };
  const sourceGroup = (location: PickLocation, zone?: CardZone): Option["source"] => {
    if (location.position == null) return undefined;
    const host = locateInstance(view, cards, iidTop, location.iid);
    const name = iidCardName(cards, iidTop, location.iid);
    return { key: `host:${location.iid}${zone === "Link" ? ":link" : ""}`, title: host ? t(`play.hints.source_${host.side}`, {
      zone: t(`play.zone.${host.zone}`), name, pos: host.pos,
    }) : `${name} #${location.iid}` };
  };
  // Hover-detail popup (shared, gated by the battleHoverDetail setting): mulligan cards float
  // their full card detail while the pointer rests on them.
  const hover = useBattleHover();
  // The ⚔ attack line is what carries the security-battle DP chips, and it renders under its own
  // condition. The ⚠ deletion line may only stand down when that block ACTUALLY renders — keying
  // the two off independent fields let both vanish at once (a granted attack box makes `cause`
  // truthy, which hides ⚔, while `security_battle_dp` being present hid ⚠), leaving a paid gate
  // that never said a battle was happening.
  const attackLineShown = !!prompt.attack && (!cause || intentKey(prompt.intent) === "Block");
  // The reveal describes itself, one entry per card turned face up. Every question the
  // row has to answer — is this one on offer, which picker tile is it, was it already taken, what
  // does it count as while revealed — is on the entry. (The card-number fallback this replaced was
  // dead code: it claimed to serve prompts "recorded before" the engine sent positions, but a
  // DecisionPrompt is regenerated on every step and never persisted anywhere.)
  const revealed = prompt.revealed ?? [];
  // See `revealRow.ts` — these are pure functions of the reveal + the decision kind, tested
  // there. They were inline here through two regressions that only a human clicking through the
  // UI ever caught. "Is this tile still selectable" is NOT one of them any more: the engine
  // answers that with `unavailable`, because only the asking side knows whether a filter ran.
  const ordinals = ordinalOfOption(revealed);
  // A pick over the cards under field instances: per-option host + position in that host's pile.
  // `null` for every other pick.
  const pileChoice = typeof k === "object"
    ? "ChooseCards" in k ? k.ChooseCards : "ChooseCardsSumCapped" in k ? k.ChooseCardsSumCapped : null
    : null;
  const slots = pileChoice ? pileSlots(pileChoice.piles, pileChoice.options.length, cards, iidTop, pileChoice.positions) : null;
  const showRow = rowNeeded(revealed, k) && !(typeof k === "object" && "ChooseCards" in k && revealed.some(r => r.option_index != null));
  const notes = revealedNotes(revealed, t, aliasName);
  // "View Area": temporarily hide this dialog so the player can read the board before deciding.
  const [viewing, setViewing] = useState(false);
  const panelRef = useRef<HTMLDivElement>(null);
  const viewButtonRef = useRef<HTMLButtonElement>(null);
  const backButtonRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!viewing) return;
    backButtonRef.current?.focus();
    return () => viewButtonRef.current?.focus();
  }, [viewing]);
  useFocusTrap(panelRef, !viewing && !insp.subject);
  disabled = disabled || insp.subject != null;

  if (prompt.inspection && decision.chooser !== view.viewer) return null;

  return (
    <>
      {viewing && (
        <div className="fixed inset-x-0 bottom-6 z-50 flex justify-center px-4">
          <button ref={backButtonRef} type="button" className="btn btn-accent" onClick={() => setViewing(false)}>
            ← {t("play.decision.backToDecision")}
          </button>
        </div>
      )}
      {/* Keep the wrapper out of the battle column's flex gap along with its fixed layers. */}
      <div className="absolute" hidden={viewing} inert={viewing}>
      {/* The dim backdrop is its OWN layer (z-50) so the block indicator line (z-[55]) can
          sit above it yet below the dialog panel layer (.dm-layer z-[60]) — the line no longer
          covers the dialog. */}
      <div className="dm-scrim" aria-hidden="true" />
      <div className="dm-layer">
      {insp.subject && (
        <CardInspector
          view={view}
          subject={insp.subject}
          cards={cards}
          actions={[]}
          describe={NO_LABEL}
          onAct={() => undefined}
          onInspect={insp.push}
          onBack={insp.canBack ? insp.back : undefined}
          onClose={insp.close}
          returnFocusRef={insp.returnFocusRef}
          disabled
        />
      )}
      {/* When the inspector overlay is open, hide this dialog from AT so the two modals don't compete. */}
      {/* The shell is the POSITIONED, non-scrolling box the resolving veil covers —
          inside the scrollable .dm an absolute veil anchors to the content top, so on a tall
          scrolled pick list it drifted with the scroll and stopped covering the lower rows. */}
      <div className="dm-shell" inert={insp.subject != null}>
      <div ref={panelRef} role="dialog" aria-modal="true" aria-hidden={insp.subject != null} aria-labelledby="decision-title" className="dm">
        {notice}
        <div className="dlg-head">
          <span id="decision-title" className="dlg-intent">
            {attackTargetMode ? t("play.decision.attackTargetTitle")
              : typeof k === "object" && "ChoosePendingEffect" in k
              ? t("play.decision.pendingTitle")
              : inspectionAck ? t("play.decision.inspectionTitle")
              : onDecline && k !== "Confirm" ? t("play.decision.optionalSelectionTitle")
              : t(`play.intent.${intentKey(prompt.intent)}`)}
          </span>
          <button ref={viewButtonRef} type="button" className="btn btn-ghost dlg-view" onClick={() => { hover.onLeave(); setViewing(true); }}>
            {t("play.decision.viewArea")}
          </button>
          {(!isMulligan || effectHeading) && <div className="dlg-context">
            {/* WHEN this decision is happening: whose turn + which phase. Hidden for the
                mulligan — the game hasn't properly started, "Your Unsuspend phase" reads odd. */}
            {!isMulligan && (
              <span className="dlg-tag">
                {t(view.turn === view.viewer ? "play.decision.phaseCtxYou" : "play.decision.phaseCtxOpp", {
                  phase: t(`play.phaseName.${view.phase}`),
                })}
              </span>
            )}
            {effectHeading && <span className="dlg-tag">{effectHeading}</span>}
          </div>}
        </div>

        {/* WHY this choice exists when the opponent caused it: counter windows (＜Guard＞,
            would-leave picks…) prompt with the player's OWN carrier as `source`, so the
            opponent's firing card must be named separately. Skipped only when the source
            block below already shows that same card. The cause remains visible during an attack —
            a mid-attack effect (Susanoomon's [When Attacking] removing a bystander) is caused
            by that effect, and hiding this line left the ⚔ line reading as the reason. */}
        {/* WHAT is being prevented. The paid prevent keywords (＜Evade＞, ＜Barrier＞,
            ＜Armor Purge＞, ＜Scapegoat＞, ＜Fragment＞) have no printed text, so this window used
            to ask for a real resource — two digivolution cards, the top of security — while
            saying nothing about the thing it would stop. Rendered above the cause note so the
            two read as one sentence: what is happening, then who is doing it. */}
        {/* Skipped when the ⚔ line below already carries it: with a Security-Digimon battle that
            line names the battle AND both DP values, so this would restate it a row higher. */}
        {prompt.cause_deletion && !(prompt.cause_deletion === "DpZero" && prompt.dp_explanations?.length) && !(attackLineShown && prompt.attack?.security_battle_dp) && (
          <div className="dm-note dm-note--attack">⚠ {t(`play.decision.prevent${prompt.cause_deletion}`)}</div>
        )}
        {/* Several effects together brought a Digimon to 0 DP, so no single box is
            "the" reason — name them all rather than promoting one. */}
        {!prompt.dp_explanations?.length && cause?.cards && cause.cards.length > 1 && (
          <div className="dm-note dm-note--attack">
            {t(
              cause.owner == null
                ? "play.decision.causedByMany"
                : cause.owner === view.viewer
                  ? "play.decision.causedByManyYou"
                  : "play.decision.causedByManyOpp",
              {
                cards: [...new Set(cause.cards.map((c) => cardName(cards, c)))]
                  .map((n) => `〈${n}〉`)
                  .join(t("play.spotlight.causeJoin")),
              },
            )}
          </div>
        )}
        {!prompt.dp_explanations?.length && cause && !currentGrant && !(cause.cards && cause.cards.length > 1) && cause.card !== prompt.source && (
          <div className="dm-note dm-note--attack">
            {/* Tap to read the causing card in full; the timing tag + box text below say
                WHICH of its effects did this without leaving the dialog. */}
            <button
              type="button"
              className="rounded underline decoration-dotted underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-bg"
              onClick={() => insp.open(fieldInspect(cause.card))}
            >
              {/* Name the cause card's SIDE — a granted curse is caused by the
                  viewer's OWN card (their MetalGreymon cursed the attacker). Sideless data
                  names NO side: the engine leaves it unstated when the blame is split or the
                  granter is gone, so the note must not invent one. */}
              {t(
                `play.decision.${cause.granted ? "pendingGrantedBy" : "causedBy"}${
                  cause.owner == null ? "" : cause.owner === view.viewer ? "You" : "Opp"
                }`,
                { card: cardName(cards, cause.card) },
              )}
              {!causeIsCurrentEffect && (triggeredEffectHeading(exactCause?.heading, cause.timing, t) || (cause.timing &&
                t("play.event.timingTag", { timing: t(`play.timing.${cause.timing}`) })))}
            </button>
            {/* §4-3-5: the quoted text is the LINK CARD's, and the timing tag alone cannot say
                so — BT24-036 prints an [On Deletion] in its own box and in its link box. */}
            {cause.link && (
              <span className="ml-1 text-xs font-normal text-fg-muted">
                {t("play.decision.linkedFrom", { card: cardName(cards, cause.card) })}
              </span>
            )}
            {cause.invokedFrom && (
              <span className="ml-1 text-xs font-normal text-fg-muted">
                {t("play.decision.invokedFrom", { card: cardName(cards, cause.invokedFrom) })}
              </span>
            )}
            {causeText && !causeIsCurrentEffect && (
              <p className="mt-1 text-sm font-normal text-fg-muted">
                <EffectText text={causeText} origin={exactCause?.origin} />
                <CardRevisionNote note={exactCause?.note} />
              </p>
            )}
          </div>
        )}

        {prompt.dp_explanations?.map((explanation, index) => (
          <div key={explanation.card.iid ?? index} className="dm-note">
            {t("play.dpCause.pending", { card: cardName(cards, explanation.card.card ?? undefined) })}
          </div>
        ))}

        {/* Who is attacking whom — a Block (or any attack-carried) decision must name the
            attacker, not just say "Block": the board line is covered by this very dialog.
            with an effect cause the ⚔ line is mere backdrop and misread as the
            reason ("X is attacking Y" when the ask is really X's [When Attacking] box) —
            the cause note above owns the why, so the line only renders causeless.
            EXCEPT on a Block decision — there the attack IS the question (a
            forced attack carries the forcing card as cause, which was hiding "who is
            attacking whom" and left the player blocking blind); the two lines coexist:
            the cause says why the attack exists, the ⚔ line says what to block. */}
        {attackLineShown && prompt.attack && (
          <p className="dm-note dm-note--attack">
            ⚔{" "}
            {(() => {
              const atk = prompt.attack;
              const attacker = atk.attacker_card
                ? cardName(cards, atk.attacker_card)
                : iidCardName(cards, iidTop, atk.attacker);
              // Tap the attacker's NAME to inspect the live instance (whole stack, modifiers);
              // an attacker already off the field falls back to its frozen card face.
              const inspectorLinkClass = "min-h-10 rounded underline decoration-dotted underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-bg";
              const atkLink = (
                <button
                  type="button"
                  className={inspectorLinkClass}
                  onClick={() => {
                    const inst = instances.get(atk.attacker);
                    if (inst) insp.open(inspectInstance(inst));
                    else if (atk.attacker_card) insp.open({ kind: "card", number: atk.attacker_card });
                  }}
                />
              );
              const securityCard = atk.security_battle;
              return securityCard ? (
                <Trans
                  i18nKey="play.decision.attackSecurityBattle"
                  values={{ attacker, card: cardName(cards, securityCard) }}
                  components={{ atk: atkLink, sec: <button type="button" className={inspectorLinkClass}
                    onClick={() => insp.open({ kind: "card", number: securityCard })} /> }}
                />
              ) : (
                <Trans
                  i18nKey="play.decision.attackContext"
                  values={{
                    attacker,
                    target:
                      atk.target === "Player"
                        ? t("play.target.player")
                        : atk.target_card
                          ? cardName(cards, atk.target_card)
                          : iidCardName(cards, iidTop, atk.target.Digimon),
                  }}
                  components={{ atk: atkLink }}
                />
              );
            })()}
            {attackerLoc && (
              <span className={`src-locator src-locator--${attackerLoc.side} ml-2 align-middle`}>
                {t(`play.decision.attackerLoc_${attackerLoc.side}`, {
                  zone: t(`play.zone.${attackerLoc.zone}`),
                  pos: attackerLoc.pos,
                })}
                {attackerDp != null && ` · ${attackerDp.toLocaleString()}`}
              </span>
            )}
            {/* The Security Digimon's DP, in the SAME chip as the attacker's — the two
                sides of the battle are one comparison, so they have to be read the same way.
                The security belongs to whoever is NOT attacking. */}
            {prompt.attack.security_battle_dp && (
              <span
                className={`src-locator src-locator--${attackerLoc?.side === "you" ? "opp" : "you"} ml-2 align-middle`}
              >
                {t(`play.decision.zoneLoc_${attackerLoc?.side === "you" ? "opp" : "you"}`, {
                  zone: t("play.zone.security"),
                })}
                {` · ${prompt.attack.security_battle_dp.security.toLocaleString()}`}
              </span>
            )}
            {/* After a redirect the current target contradicts what the defender
                saw declared — name the original so the window makes sense. */}
            {prompt.attack.original_target != null && (
              <span className="ml-2 text-xs text-fg-muted">
                {t("play.decision.attackOriginalTarget", {
                  target:
                    prompt.attack.original_target === "Player"
                      ? t("play.target.player")
                      : prompt.attack.original_target_card
                        ? cardName(cards, prompt.attack.original_target_card)
                        : iidCardName(cards, iidTop, prompt.attack.original_target.Digimon),
                })}
              </span>
            )}
          </p>
        )}

        {/* What the CURRENT pick is for — the card-authored 4-language prompt — so a card that asks
            several times in a row tells the player which step each is. */}
        {textReviewRequired && <p role="alert" className="dm-note text-danger-text">{t("play.cardTextReviewRequired")}</p>}
        {prompt.label && !inspectionAck && <p className="dm-note">{labelText(prompt.label, i18n.language)}</p>}
        {!!prompt.assembly_notes?.length && <p className="dlg-hint">{t("play.decision.assemblyAvailability")}</p>}
        {prompt.assembly_notes?.map(([card, zone, note]) => <p key={`${card}-${zone}`} className="dm-note">{cardName(cards, card)} ({t(`play.zone.${zoneSlug(zone)}`)}): {labelText(note, i18n.language)}</p>)}

        <ChoiceConsequences items={warningLines(prompt.warnings).map(consequence)} />

        {prompt.prevention && <div className="my-3 rounded-md border border-border bg-surface-raised p-3 text-sm">
          <div className="flex flex-wrap items-center gap-2">
            <span>{t("play.decision.preventionPayer")}</span>
            {preventionCard(prompt.prevention.payer, "payer")}
          </div>
          <div className="mt-2 flex flex-wrap items-center gap-2">
            <span>{t(prompt.prevention.choose_one && prompt.prevention.targets.length > 1
              ? "play.decision.preventionChooseOne"
              : !prompt.prevention.choose_one && prompt.prevention.targets.length > 1
                ? "play.decision.preventionAllTargets" : "play.decision.preventionTargets")}</span>
            {prompt.prevention.targets.map((target, index) => <span key={target.iid ?? index}>{preventionCard(target, "target")}</span>)}
          </div>
        </div>}

        {prompt.source && (
          <div className="src">
            {/* Tap the asking card to open its full details — the LIVE INSTANCE (whole stack,
                suspended state, active modifiers) when the firing copy is on the board,
                falling back to the bare card for off-field sources. Engine-built-in attack
                picks (＜Raid＞…) carry no source_iid, but their asking card IS the attacker —
                attribute through the attack context so same-named copies still resolve. */}
            <button
              type="button"
              className="src-thumb"
              onClick={() => {
                const atk = prompt.attack;
                const attackerIid =
                  atk && iidTop.get(atk.attacker) === prompt.source ? atk.attacker : null;
                if (prompt.prevention && prompt.source !== prompt.prevention.payer.card) {
                  insp.open({ kind: "card", number: prompt.source as string });
                } else {
                  insp.open(fieldInspect(prompt.source as string, prompt.source_iid ?? attackerIid));
                }
              }}
              title={cardName(cards, prompt.source)}
            >
              <CardImg number={prompt.source} cards={cards} cover className="h-full w-full" />
            </button>
            <div className="src-body">
              <div className="src-top">
                <span className="src-name">{cardName(cards, prompt.source)}</span>
                {sourceEffectHeading && <span className="src-timing">{sourceEffectHeading}</span>}
                {/* Which copy on the board is firing (the board also rings it). */}
                {firingLoc && (
                  <span className={`src-locator src-locator--${firingLoc.side}`}>
                    {t(`play.decision.firing_${firingLoc.side}`, {
                      zone: t(`play.zone.${firingLoc.zone}`),
                      pos: firingLoc.pos,
                    })}
                  </span>
                )}
              </div>
              {currentGrant && (
                <button
                  type="button"
                  className="mt-1 rounded text-xs text-fg-muted underline decoration-dotted underline-offset-2 focus-visible:ring-2 focus-visible:ring-accent"
                  onClick={() => insp.open(fieldInspect(currentGrant.card))}
                >
                  {t(`play.decision.pendingGrantedBy${
                    currentGrant.owner == null ? "" : currentGrant.owner === view.viewer ? "You" : "Opp"
                  }`, { card: cardName(cards, currentGrant.card) })}
                </button>
              )}
              {invokedFrom && (
                <div className="mt-1 text-[11px] text-fg-muted">
                  {t("play.decision.invokedFrom", { card: cardName(cards, invokedFrom) })}
                </div>
              )}
              {inheritedFrom && !invokedFrom && (
                <div className="mt-1 flex flex-wrap items-center gap-1 text-[11px] text-fg-muted">
                  {/* The link line names the relation itself ("link card: X"), so it needs no
                      tag; official card text has no link-effect box header in either zh. */}
                  {!isLink && <span className="src-timing">{t("play.inspect.inherited")}</span>}
                  {t(isLink ? "play.decision.linkedFrom" : "play.decision.inheritedFrom", {
                    card: cardName(cards, inheritedFrom),
                  })}
                </div>
              )}
              {effect && (
                <p className="src-eff">
                  <EffectText text={effect} origin={exactEffect?.origin} />
                  <CardRevisionNote note={exactEffect?.note} />
                </p>
              )}
            </div>
          </div>
        )}

        {/* The whole reveal, deck-top first. The picker below lists only the cards
            that qualify, so on its own it cannot say whether the effect turned up one card or
            five — this row does, and dims the ones that were not offered so "why is there only
            one choice?" is answered on screen instead of guessed. Deliberately NOT merged into
            the picker: its indices ARE the answer, and padding them with unselectable entries
            would put the wrong card in the reply.

            The row also stands beside a question the reveal only
            SHAPES (where the leftovers go, which Digimon to place the card under, a cap the
            reveal set). There the row explains rather than filters, so nothing is dimmed and
            nothing claims to have failed a test — the engine sends `unavailable: false` there. */}
        {showRow && (
          <div className="mb-3">
            <p className="dlg-hint">
              {t("play.decision.revealedAll", { count: revealed.length })}
            </p>
            {/* `.opts` — the same row geometry the pick below uses, so the two share a left
                edge. `.dm-hand` (centred) is for the mulligan panel, which stands alone; here
                a centred row above a left-aligned picker just reads as a layout fault. */}
            <div className="opts">
              {revealed.map((r, i) => {
                // Dimmed, and why. On a context-only row nothing was filtered, so no tile is
                // dimmed and none claims to have failed a test — the engine says so directly
                // instead of the UI inferring it from a missing `option_index`, which was the
                // Bug. A card still on offer says nothing at all: the player can click
                // it, so labelling it taken would contradict the screen.
                const passedOver = !!r.unavailable;
                const reason = unavailableReason(r, t);
                const why = reason ? ` — ${reason}` : "";
                // WHY a card is not offered must not live in `title` alone: screen readers
                // resolve the name from the art's alt and skip it, and touch never sees it —
                // leaving the dimming as the only carrier of meaning, which this project's
                // rules forbid. The ordinal goes in too — it is how the row is referred to.
                const label = `${r.ordinal ?? i + 1}. ${cardName(cards, r.card)}${why}`;
                return (
                  <button
                    key={`${r.card}-${i}`}
                    type="button"
                    className={`opt-art block w-16 ${passedOver ? "is-passed-over" : ""}`}
                    onClick={() => insp.open({ kind: "card", number: r.card })}
                    onMouseEnter={(e) => hover.onEnter({ kind: "card", number: r.card }, e.currentTarget)}
                    onMouseLeave={hover.onLeave}
                    aria-label={label}
                    title={label}
                  >
                    <CardImg number={r.card} cards={cards} cover className="h-full w-full" />
                    <span className="opt-ordinal">{r.ordinal ?? i + 1}</span>
                  </button>
                );
              })}
            </div>
            {/* Everything about a revealed card that the 64px tile cannot hold, tied
                back by the ordinal every tile carries.
                - the reveal-scoped clauses (BT17-068 prints Lv.5 and is also Lv.6 while revealed;
                  BT15-060 also answers to [Omnimon]) — without them the player sees a Lv.5 card
                  offered for a Lv.6 slot and reads it as a bug;
                - "already taken", which otherwise lives only in `title`/`aria-label` — and touch
                  has no hover, so on a phone the two kinds of dimming would be indistinguishable,
                  which is the colour-as-only-meaning this project forbids. "Doesn't qualify"
                  stays off this list: it is the ordinary case and the picker below already says
                  it by omission. Being dimmed DESPITE qualifying is the surprising one. */}
          </div>
        )}

        {/* Explaining the ordinals belongs wherever the ordinals are, not inside the row: a grouped
            reveal never draws the row, and that is precisely where the numbers most need saying —
            its tiles are split across requirement sections, so their visual order is NOT the
            reveal order the note lines count in. */}
        {/* The numbers are drawn unconditionally on every reveal-row tile, so the sentence that
            explains them has to appear wherever they do. Gating it on `ordinals` alone left the
            46 context-only rows showing bare numerals with nothing to read them by:
            they never carry an `option_index`. */}
        {(showRow || ordinals.size > 0) && (
          <p className="dlg-hint mb-1">{t(typeof k === "object" && "OrderCards" in k ? "play.decision.placementOrdinalHint" : "play.decision.ordinalHint")}</p>
        )}

        {/* The notes stand on their own: with a grouped reveal there is no row above, but a card
            printed Lv.5 sitting in a Lv.6 group still needs the sentence, and the ordinal still
            points at a tile — the picker's. */}
        {notes.length > 0 && (
          <ul className="dlg-hint mb-3 space-y-0.5">
            {notes.map(({ i, card, notes: lines }) => (
              <li key={`note-${i}`}>
                <span className="stat">{i + 1}.</span> {cardName(cards, card)} — {lines.join(t("common.clauseSeparator"))}
              </li>
            ))}
          </ul>
        )}

        {/* Mulligan: show the current opening hand so the player can judge a redraw. */}
        {isMulligan && hand.length > 0 && (
          <div className="mb-3">
            <p className="dlg-hint">{t("play.zone.hand")}</p>
            <div className="dm-hand">
              {hand.map((num, i) => (
                <button
                  key={`${num}-${i}`}
                  type="button"
                  className="opt-art block w-16"
                  onClick={() => insp.open({ kind: "card", number: num })}
                  onMouseEnter={(e) => hover.onEnter({ kind: "card", number: num }, e.currentTarget)}
                  onMouseLeave={hover.onLeave}
                  title={cardName(cards, num)}
                >
                  <CardImg number={num} cards={cards} cover className="h-full w-full" />
                </button>
              ))}
            </div>
          </div>
        )}

        {prompt.inspection && !optionalInspection && (
          <CardInspection inspection={prompt.inspection} cards={cards} onInspect={insp.open} />
        )}

        {prompt.answer_rejection === "CannotCompletePayment" && (
          <div role="alert"><ChoiceConsequences items={[decisionHint(t, "play.decision.paymentRejected")]} /></div>
        )}

        {!!selectionOrder?.length && <p className="dlg-hint">{t("play.decision.selectionPlacementOrder")}</p>}

        {k === "DeclareLoopCount" ? (
          <LoopCountPick t={t} disabled={disabled} onAnswer={onAnswer} />
        ) : k === "Confirm" ? (
          <div className="dlg-actions">
            <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
            <button type="button" className="btn btn-accent" disabled={disabled} onClick={() => onAnswer({ Bool: true })}>{t("play.decision.confirm")}</button>
          </div>
        ) : k === "YesNo" ? (
          <YesNo optional={!!onDecline || prompt.intent === "MayActivate" || prompt.intent === "OptionalStep"} t={t} disabled={disabled} unavailable={prompt.unavailable_bool_answer} onAnswer={onAnswer} />
        ) : typeof k === "object" && "ChoosePendingEffect" in k ? (
          <PendingEffectPick
            t={t}
            lang={i18n.language}
            viewer={view.viewer}
            disabled={disabled || resolving}
            cards={cards}
            options={k.ChoosePendingEffect.options}
            locationLabel={locationLabel}
            pendingSkip={prompt.pending_skip}
            hiddenOptions={hiddenPendingOptions}
            noEffect={noEffect}
            instances={instances}
            onAnswer={onAnswer}
            onInspect={insp.open}
          />
        ) : typeof k === "object" && "ChooseReaction" in k ? (
          <ReactionPick
            t={t}
            lang={i18n.language}
            viewer={view.viewer}
            disabled={disabled}
            cards={cards}
            options={k.ChooseReaction.options}
            locationLabel={locationLabel}
            noEffect={noEffect}
            instances={instances}
            onAnswer={onAnswer}
            onInspect={insp.open}
          />
        ) : "ChooseNumber" in k ? (
          <NumberPick
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            min={k.ChooseNumber.min}
            max={k.ChooseNumber.max}
            sense={k.ChooseNumber.sense}
            onAnswer={onAnswer}
          />
        ) : "ChooseMode" in k ? (
          <ModePick
            onDecline={onDecline}
            t={t}
            lang={i18n.language}
            disabled={disabled}
            labels={k.ChooseMode.labels}
            noEffect={noEffect}
            decline={k.ChooseMode.decline}
            consequences={consequences}
            targetIids={k.ChooseMode.target_iids}
            attackTargets={attackTargetMode}
            playerSecurityCount={attackTargetMode ? view.players[1 - decision.chooser]?.security_count : undefined}
            locationLabel={locationLabel}
            costMode={prompt.intent === "DigivolveCost"}
            cards={cards}
            iidTop={iidTop}
            instances={instances}
            onAnswer={onAnswer}
            onInspect={insp.open}
          />
        ) : "ChooseDigimon" in k ? (
          <MultiPick
            selectionOrder={selectionOrder}
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            cards={cards}
            min={k.ChooseDigimon.min}
            max={k.ChooseDigimon.max}
            allowNone={k.ChooseDigimon.allow_none}
            onInspect={insp.open}
            options={k.ChooseDigimon.options.map((iid, idx) => {
              const inst = instances.get(iid);
              return {
                value: iid,
                label: iidTop.get(iid) ? cardName(cards, iidTop.get(iid)) : `#${iid}`,
                number: iidTop.get(iid),
                location: locationLabel({ iid, position: null }),
                inspect: inst ? inspectInstance(inst) : undefined,
                noEffect: noEffect.get(idx),
                consequences: consequences.get(idx),
              };
            })}
            onConfirm={(vals) => onAnswer({ Iids: vals })}
          />
        ) : "ChooseDigimonMulti" in k ? (
          <RepeatPick
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            cards={cards}
            count={k.ChooseDigimonMulti.count}
            caps={k.ChooseDigimonMulti.caps}
            onInspect={insp.open}
            options={k.ChooseDigimonMulti.options.map((iid) => {
              const inst = instances.get(iid);
              return {
                value: iid,
                label: iidTop.get(iid) ? cardName(cards, iidTop.get(iid)) : `#${iid}`,
                number: iidTop.get(iid),
                location: locationLabel({ iid, position: null }),
                inspect: inst ? inspectInstance(inst) : undefined,
              };
            })}
            onConfirm={(vals) => onAnswer({ Iids: vals })}
          />
        ) : "ChooseDigimonSumCapped" in k ? (
          <SumCappedPick
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            cards={cards}
            cap={k.ChooseDigimonSumCapped.dp_cap}
            minCount={1}
            // A step serialized by an older engine has no `axis`, and one from a newer engine may
            // carry an axis this client has no unit for; both fall back to the DP unit (the
            // engine's own default). The guard sits on the lookup's RESULT so that an unknown
            // axis cannot reach the cap line as a raw i18n key.
            unit={SUM_UNIT_BY_AXIS[k.ChooseDigimonSumCapped.axis as SumAxis] ?? "Dp"}
            onInspect={insp.open}
            options={k.ChooseDigimonSumCapped.options.map((iid, idx) => {
              const inst = instances.get(iid);
              return {
                value: iid,
                label: iidTop.get(iid) ? cardName(cards, iidTop.get(iid)) : `#${iid}`,
                number: iidTop.get(iid),
                location: locationLabel({ iid, position: null }),
                // The running-total axis: this candidate's value on it (engine-provided — the
                // same read the engine validates the answer with), never a number derived here.
                sumValue: parallelValue(k.ChooseDigimonSumCapped.values, k.ChooseDigimonSumCapped.options.length, idx),
                inspect: inst ? inspectInstance(inst) : undefined,
              };
            })}
            onConfirm={(vals) => onAnswer({ Iids: vals })}
          />
        ) : "ChooseCardsSumCapped" in k ? (
          <SumCappedPick
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            cards={cards}
            cap={k.ChooseCardsSumCapped.cap}
            minTotal={k.ChooseCardsSumCapped.min_total}
            minCount={k.ChooseCardsSumCapped.min_count}
            maxCount={k.ChooseCardsSumCapped.max_count}
            selectionOrder={selectionOrder}
            unit={SUM_UNIT_BY_AXIS[k.ChooseCardsSumCapped.axis as SumAxis] ?? "PlayCost"}
            revealed={revealed} remainder={prompt.reveal_rest}
            onInspect={insp.open}
            options={k.ChooseCardsSumCapped.options.map((num, idx) => {
              const selection = k.ChooseCardsSumCapped;
              const location = selection.locations?.[idx];
              const owner = selection.owners?.[idx];
              const zone = selection.zones?.[idx];
              const source = location ? sourceGroup(location) : zone ? {
                key: `zone:${owner ?? view.viewer}:${zone}`,
                title: `${t(owner != null && owner !== view.viewer ? "play.opponent" : "play.you")} · ${t(`play.zone.${zoneSlug(zone)}`)}`,
              } : undefined;
              return ({
              value: idx,
              ordinal: location?.position != null ? location.position + 1 : slots?.[idx]?.position ?? ordinals.get(idx),
              ordinalLabel: location ? locationLabel(location) : slots?.[idx] ? pileSlotLabel(slots[idx], t) : undefined,
              source: source ?? (slots?.[idx] ? sourceGroup({ iid: slots[idx].host, position: slots[idx].position - 1 }) : undefined),
              sourcePosition: location ? sourcePosition(location) : slots?.[idx]?.digivolution ? slots[idx].position : undefined,
              label: cardName(cards, num),
              number: num,
              // The running-total axis is engine-provided, not inferred from the card.
              sumValue: parallelValue(k.ChooseCardsSumCapped.values, k.ChooseCardsSumCapped.options.length, idx),
              inspect: { kind: "card", number: num } as InspectSubject,
            }); })}
            onConfirm={(vals) => onAnswer({ Indices: vals })}
          />
        ) : "ChooseCards" in k && revealed.some(r => r.option_index != null) ? (
          <RolesPick selectionOrder={selectionOrder} onDecline={onDecline} t={t} lang={i18n.language} disabled={disabled} cards={cards} optional={k.ChooseCards.allow_none}
            options={k.ChooseCards.options} consequences={consequences} noEffect={noEffect} ordinals={ordinals} revealed={revealed} remainder={prompt.reveal_rest}
            roles={[{ label: prompt.label ?? { en: "", ja: "", zh_hant: "", zh_hans: "" }, groups: [{
              label: { Key: "revealed" }, eligible: k.ChooseCards.options.map((_, i) => i), min: k.ChooseCards.min, max: k.ChooseCards.max,
            }] }]}
            onConfirm={sets => onAnswer({ Indices: sets[0] ?? [] })} onInspect={insp.open} />
        ) : "ChooseRevealedRoles" in k ? (
          <RolesPick
            selectionOrder={selectionOrder}
            onDecline={onDecline}
            t={t}
            lang={i18n.language}
            disabled={disabled}
            cards={cards}
            options={k.ChooseRevealedRoles.options}
            roles={k.ChooseRevealedRoles.roles}
            optional={k.ChooseRevealedRoles.optional}
            revealed={revealed}
            remainder={prompt.reveal_rest}
            ordinals={ordinals}
            onConfirm={(sets) => onAnswer({ RoleIndices: sets })}
            onInspect={insp.open}
          />
        ) : "ChooseMaterials" in k || "OrderCards" in k ? (
          <MaterialPicker selectionOrder={selectionOrder} onDecline={onDecline} consequences={consequences} cards={cards} disabled={disabled} onInspect={insp.open} ordinals={ordinals}
            fieldInspect={fieldInspect} sourcePosition={sourcePosition} sourceGroup={sourceGroup} locationLabel={locationLabel}
            choice={"ChooseMaterials" in k ? k.ChooseMaterials : k.OrderCards}
            order={"OrderCards" in k ? k.OrderCards.selected : undefined}
            min={"ChooseMaterials" in k ? k.ChooseMaterials.min : undefined}
            optional={"ChooseMaterials" in k ? k.ChooseMaterials.optional : undefined}
            preview={"ChooseMaterials" in k ? k.ChooseMaterials.preview : undefined}
            requirements={"ChooseMaterials" in k ? k.ChooseMaterials.requirements.map(g => groupTitle(g, i18n.language, t, false)) : undefined}
            onConfirm={indices => onAnswer({ Indices: indices })} />
        ) : "ChooseGrouped" in k ? (
          <GroupedPick
            selectionOrder={selectionOrder}
            onDecline={onDecline}
            t={t}
            lang={i18n.language}
            disabled={disabled}
            cards={cards}
            options={k.ChooseGrouped.options}
            ordinals={ordinals}
            groups={k.ChooseGrouped.groups}
            allowNone={k.ChooseGrouped.allow_none}
            revealed={revealed}
            remainder={prompt.reveal_rest}
            zones={k.ChooseGrouped.zones}
            locations={k.ChooseGrouped.locations}
            sourceGroup={sourceGroup}
            sourcePosition={sourcePosition}
            locationLabel={locationLabel}
            zoneLimits={k.ChooseGrouped.zone_limits}
            minTotal={k.ChooseGrouped.min_total ?? 0}
            combos={k.ChooseGrouped.combos}
            colorSets={k.ChooseGrouped.color_sets}
            headingsAlways={k.ChooseGrouped.headings_always ?? false}
            fieldInspect={fieldInspect}
            onInspect={insp.open}
            onConfirm={(vals) => onAnswer({ Indices: vals })}
          />
        ) : "ChooseCards" in k && prompt.inspection && optionalInspection ? (
          <CardInspection
            key={JSON.stringify([decision.chooser, prompt.inspection, k.ChooseCards])}
            inspection={prompt.inspection}
            options={k.ChooseCards.options}
            consequences={consequences}
            cards={cards}
            disabled={disabled || resolving}
            onInspect={insp.open}
            onConfirm={(vals) => onAnswer({ Indices: vals })}
          />
        ) : (
          <MultiPick
            selectionOrder={selectionOrder}
            onDecline={onDecline}
            t={t}
            disabled={disabled}
            cards={cards}
            min={k.ChooseCards.min}
            max={k.ChooseCards.max}
            allowNone={k.ChooseCards.allow_none}
            declineLabel={prompt.intent === "MayActivate" ? t("play.mode.decline") : undefined}
            onInspect={insp.open}
            options={k.ChooseCards.options.map((num, idx) => {
              // A pile pick numbers every tile — face-down or not — by its position in ITS OWN
              // pile, in the host's own wording: the window and the inspector are the same list,
              // and a player told to trash the bottom card has to be able to line them up. A card
              // name alone cannot say which of two identical copies is which.
              const slot = slots?.[idx];
              const zone = k.ChooseCards.zones?.[idx];
              const location = k.ChooseCards.locations?.[idx] ?? (slot ? { iid: slot.host, position: slot.position - 1 } : undefined);
              const position = location ? sourcePosition(location, zone) : undefined;
              const ordinalLabel = slot ? pileSlotLabel(slot, t) : location?.position != null ? t(zone === "Link" ? "play.inspect.linkCard" : "play.inspect.underCard", { n: location.position + 1 }) : undefined;
              // §4-7-9/10: a face-down card the chooser may not identify. Its `options` entry is
              // the engine's placeholder, never a card number — so the tile carries no art and no
              // inspect target, only the pile position the player is actually choosing.
              const hidden = k.ChooseCards.hidden?.[idx] === true;
              if (hidden) {
                return {
                  value: idx,
                unavailable: prompt.untrashable_options?.includes(idx),
                note: prompt.untrashable_options?.includes(idx) ? decisionHint(t, "play.decision.cannotTrash") : undefined,
                  label: t(pileFaceDownKey(slot)),
                  faceDown: true,
                  ordinal: slot?.position ?? (location?.position != null ? location.position + 1 : undefined),
                  source: location ? sourceGroup(location, zone) : undefined,
                  sourcePosition: position,
                  ordinalLabel,
                  zone,
                };
              }
              return {
                value: idx,
                unavailable: prompt.untrashable_options?.includes(idx),
                note: prompt.untrashable_options?.includes(idx) ? decisionHint(t, "play.decision.cannotTrash") : undefined,
                label: cardName(cards, num),
                number: num,
                // A multi-zone pick partitions into zone SECTIONS (PickSections) —
                // replacing the old per-card zone tag.
                zone,
                nameKey: k.ChooseCards.name_keys?.[idx],
                source: location ? sourceGroup(location, zone) : undefined,
                sourcePosition: position,
                location: location && location.position == null ? locationLabel(location) : undefined,
                // The reveal row's number for this same card; absent when this pick has
                // no reveal row above it. In a pile pick the position takes its place.
                ordinal: slot ? slot.position : location?.position != null ? location.position + 1 : ordinals.get(idx),
                ordinalLabel,
                // A battle-area option IS an on-field stack — inspect its live instance.
                inspect:
                  k.ChooseCards.zones?.[idx] === "Battle"
                    ? fieldInspect(num, k.ChooseCards.locations?.[idx]?.iid)
                    : ({ kind: "card", number: num } as InspectSubject),
                noEffect: noEffect.get(idx),
                consequences: consequences.get(idx),
              };
            })}
            onConfirm={(vals) => onAnswer({ Indices: vals })}
          />
        )}
      </div>
      {/* The answer is in flight (a bot may think for seconds) — veil the whole visible dialog
          so the wait is unmistakable; a sibling of the scroller, so scrolling can't move it. */}
      {resolving && (
        <div className="dm-resolving-veil" role="status">
          <span
            aria-hidden="true"
            className="inline-block h-5 w-5 animate-spin rounded-full border-2 border-accent border-t-transparent"
          />
          {t("play.resolving")}
        </div>
      )}
      </div>
      </div>
      </div>
    </>
  );
}

/** The "inherited from / granted by" provenance sub-line shared by the pending-effect and
 * reaction pickers. A granted line names the DONOR's side and tints hostile
 * grants (a curse from the opponent) danger / own buffs positive — the wording carries the
 * semantics, the colour only reinforces it. Sideless (legacy) data keeps the neutral line. */
function ProvenanceLine({
  t,
  cards,
  inheritedFrom,
  link,
  granted,
  granter,
  viewer,
}: {
  t: TFunction;
  cards: CardMap;
  inheritedFrom?: string | null;
  /** §4-3-5: `inheritedFrom` is a LINK card, not a digivolution source. */
  link?: boolean;
  granted: boolean;
  granter?: number | null;
  viewer: number;
}) {
  if (!inheritedFrom) return null;
  const card = cardName(cards, inheritedFrom);
  if (!granted) {
    return (
      <span className="pending-opt__sub">
        {t(link ? "play.decision.linkedFrom" : "play.decision.inheritedFrom", { card })}
      </span>
    );
  }
  const hostile = granter != null && granter !== viewer;
  const own = granter != null && granter === viewer;
  return (
    <span
      className={`pending-opt__sub${hostile ? " text-danger-text" : own ? " text-accent-2-text" : ""}`}
    >
      {t(
        granter == null
          ? "play.decision.pendingGrantedBy"
          : hostile
            ? "play.decision.pendingGrantedByOpp"
            : "play.decision.pendingGrantedByYou",
        { card },
      )}
    </span>
  );
}

/** Ordering and batch refusal are independent; the server owns refusal scope and lifetime. */
function PendingEffectPick({
  t,
  lang,
  viewer,
  disabled,
  cards,
  options,
  pendingSkip,
  hiddenOptions,
  noEffect,
  instances,
  locationLabel,
  onAnswer,
  onInspect,
}: {
  t: TFunction;
  lang: string;
  viewer: number;
  disabled: boolean;
  cards: CardMap;
  options: PendingEffectView[];
  pendingSkip?: DecisionPrompt["pending_skip"];
  hiddenOptions?: ReadonlySet<number>;
  /** Option index → the already-localized reason resolving it accomplishes nothing.
   * Listed and selectable regardless — here the only cost of an inert pick is the ordering. */
  noEffect: Map<number, ChoiceConsequence>;
  instances: Map<number, FieldInstance>;
  locationLabel: (location: PickLocation) => string | undefined;
  onAnswer: (a: Answer) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const hintsId = useId();
  const boxText = (o: PendingEffectView): string | undefined =>
    o.processing_label ? labelText(o.processing_label, lang) : referencedEffect(cards, o.effect_ref)?.text;
  // Use the wire index even when several rows show the same card.
  const row = (o: PendingEffectView, i: number) => {
    const inst = o.iid != null ? instances.get(o.iid) : undefined;
    const location = o.iid != null ? locationLabel({ iid: o.iid, position: null }) : undefined;
    const inspect: InspectSubject = inst ? inspectInstance(inst) : { kind: "card", number: o.card };
    const text = boxText(o);
    const exact = referencedEffect(cards, o.effect_ref);
    return (
      <div key={i} className="pending-opt-row">
          <button
            type="button"
            disabled={disabled}
            className={`pending-opt w-full${noEffect.has(i) ? " is-inert" : ""}`}
            aria-describedby={noEffect.has(i) ? `${hintsId}-${i}` : undefined}
            onClick={() => onAnswer({ Number: i })}
          >
            <span className="pending-opt__art">
              <CardImg number={o.card} cards={cards} cover className="h-full w-full" />
            </span>
            <span className="pending-opt__body">
              <span className="pending-opt__top">
                <span className="pending-opt__name">{cardName(cards, o.card)}</span>
                {o.keyword && (
                  <span className="dlg-tag">{`＜${t(`play.kw.${o.keyword}`, { defaultValue: o.keyword })}＞`}</span>
                )}
                {(exact?.heading || o.timing) && <span className="dlg-tag">{(!o.processing_label && triggeredEffectHeading(exact?.heading, o.timing, t)) || t(`play.timing.${o.timing}`)}</span>}
              </span>
              {location && <span className="pending-opt__sub text-xs">{location}</span>}
              {o.processing_label && o.effect_ref ? (
                <span className="pending-opt__sub">{t("play.decision.processingFrom", { card: cardName(cards, o.effect_ref.card) })}</span>
              ) : <ProvenanceLine
                t={t}
                cards={cards}
                inheritedFrom={o.inherited_from}
                link={o.link}
                granted={o.granted ?? false}
                granter={o.granter}
                viewer={viewer}
              />}
              {o.copy_position && <span className="pending-opt__sub">{labelText(o.copy_position, lang)}</span>}
              {text && (
                <span className="pending-opt__eff">
                  {/* Inside the option <button> — a nested glossary button is invalid HTML. */}
                  <EffectText text={text} origin={o.processing_label ? undefined : exact?.origin} interactive={false} />
                  <CardRevisionNote note={exact?.note} interactive={false} />
                </span>
              )}
              {o.processing_label && exact && <span className="pending-opt__eff"><EffectText text={exact.text} origin={exact.origin} interactive={false} /><CardRevisionNote note={exact.note} interactive={false} /></span>}
              {/* Resolving this one processes nothing (§15-1-4..6 — it still counts as
                  activated). Listed and clickable: here the only thing an inert pick spends is
                  the order the rest resolve in. */}

            </span>
          </button>
          {noEffect.has(i) && <div id={`${hintsId}-${i}`}><ChoiceConsequences items={[noEffect.get(i)!]} /></div>}
          {onInspect && (
            <button type="button"
              className="pending-opt__info"
              aria-label={t("play.inspect.title")}
              onClick={(e) => {
                e.stopPropagation();
                onInspect(inspect);
              }}
            >
              ⓘ
            </button>
          )}
      </div>
    );
  };
  return (
    <>
      <div className="pending-opts">{options.map((effect, index) =>
        hiddenOptions?.has(index) ? null : row(effect, index))}</div>
      {(pendingSkip?.active || pendingSkip?.can_skip) && (
        <p id="pending-skip-scope" className="dlg-hint mt-3">{t("play.decision.pendingSkipScope")}</p>
      )}
      <div className="dlg-actions">
        {pendingSkip?.can_skip && (
          <button
            type="button"
            className="btn btn-ghost min-h-10"
            aria-describedby="pending-skip-scope"
            disabled={disabled}
            onClick={() => onAnswer({ Number: options.length + 1 })}
          >
            {t("play.decision.pendingSkipBatch")}
          </button>
        )}
        {!hiddenOptions?.size && (
          <button
            type="button"
            className="btn btn-ghost min-h-10"
            disabled={disabled}
            onClick={() => onAnswer({ Number: options.length })}
          >
            {t("play.decision.pendingDefaultOrder")}
          </button>
        )}
      </div>
    </>
  );
}

/** The leave-reaction menu (§15-8-5-4) — several reactions can respond to one
 * pending leave; clicking one activates it NOW (its own sub-picks still ask). A keyword
 * option shows its ＜keyword＞ tag; a worded box quotes its effect text. Options the §17
 * re-check would immediately void carry a warning line. The decline button lets the event
 * proceed. */
function ReactionPick({
  t,
  lang,
  viewer,
  disabled,
  cards,
  options,
  noEffect,
  instances,
  locationLabel,
  onAnswer,
  onInspect,
}: {
  t: TFunction;
  lang: string;
  viewer: number;
  disabled: boolean;
  cards: CardMap;
  options: ReactionOption[];
  /** Option index → the already-localized reason activating it accomplishes nothing.
   * This is where `futile` flag went — one mark for every "this does nothing", so a
   * player never meets two styles saying the same thing. */
  noEffect: Map<number, ChoiceConsequence>;
  instances: Map<number, FieldInstance>;
  locationLabel: (location: PickLocation) => string | undefined;
  onAnswer: (a: Answer) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const hintsId = useId();
  const boxText = (o: ReactionOption): string | undefined =>
    "Keyword" in o.label ? undefined : referencedEffect(cards, o.effect_ref)?.text;
  return (
    <>
      <div className="pending-opts">
        {options.map((o, i) => {
          const inst = o.iid != null ? instances.get(o.iid) : undefined;
          const location = o.iid != null ? locationLabel({ iid: o.iid, position: null }) : undefined;
          const inspect: InspectSubject = inst ? inspectInstance(inst) : { kind: "card", number: o.card };
          const text = boxText(o);
          const exact = referencedEffect(cards, o.effect_ref);
          const kwTag = "Keyword" in o.label ? t(`play.kw.${o.label.Keyword}`, { defaultValue: o.label.Keyword }) : null;
          const timing = "Effect" in o.label ? o.label.Effect : null;
          return (
            <div key={i} className="pending-opt-row">
                <button
                  type="button"
                  disabled={disabled}
                  className={`pending-opt${noEffect.has(i) ? " is-inert" : ""}`}
                  aria-describedby={noEffect.has(i) ? `${hintsId}-${i}` : undefined}
                  onClick={() => onAnswer({ Number: i })}
                >
                  <span className="pending-opt__art">
                    <CardImg number={o.card} cards={cards} cover className="h-full w-full" />
                  </span>
                  <span className="pending-opt__body">
                    <span className="pending-opt__top">
                      <span className="pending-opt__name">{cardName(cards, o.card)}</span>
                      {kwTag && <span className="dlg-tag">{`＜${kwTag}＞`}</span>}
                      {(exact?.heading || timing) && <span className="dlg-tag">{triggeredEffectHeading(exact?.heading, timing, t) || t(`play.timing.${timing}`)}</span>}
                    </span>
                    {location && <span className="pending-opt__sub text-xs">{location}</span>}
                    <ProvenanceLine
                      t={t}
                      cards={cards}
                      inheritedFrom={o.inherited_from}
                      link={o.link}
                      granted={o.granted ?? false}
                      granter={o.granter}
                      viewer={viewer}
                    />
                    {o.copy_position && <span className="pending-opt__sub">{labelText(o.copy_position, lang)}</span>}
                    {text && (
                      <span className="pending-opt__eff">
                        {/* Inside the option <button> — a nested glossary button is invalid HTML. */}
                        <EffectText text={text} origin={exact?.origin} interactive={false} />
                        <CardRevisionNote note={exact?.note} interactive={false} />
                      </span>
                    )}

                  </span>
                </button>
                {noEffect.has(i) && <div id={`${hintsId}-${i}`}><ChoiceConsequences items={[noEffect.get(i)!]} /></div>}
                {onInspect && (
                  <button type="button"
                    className="pending-opt__info"
                    aria-label={t("play.inspect.title")}
                    onClick={(e) => {
                      e.stopPropagation();
                      onInspect(inspect);
                    }}
                  >
                    ⓘ
                  </button>
                )}
            </div>
          );
        })}
      </div>
      <p className="dlg-hint">{t("play.decision.reactionHint")}</p>
      <div className="dlg-actions">
        <button
          type="button"
          className="btn btn-ghost"
          disabled={disabled}
          onClick={() => onAnswer({ Number: options.length })}
        >
          {t("play.decision.reactionDecline")}
        </button>
      </div>
    </>
  );
}

function YesNo({ t, disabled, unavailable, onAnswer, optional }: {
  optional: boolean;
  t: TFunction;
  disabled: boolean;
  unavailable?: boolean | null;
  onAnswer: (a: Answer) => void;
}) {
  const reasonId = useId();
  return (
    <>
      {unavailable != null && (
        <p id={reasonId} className="dlg-hint">
          {t("play.decision.unpayableAnswer", { answer: t(optional ? (unavailable ? "play.decision.confirm" : "play.decision.decline") : (unavailable ? "play.decision.yes" : "play.decision.no")) })}
        </p>
      )}
      <div className="dlg-actions">
        <button type="button" className="btn btn-ghost" disabled={disabled || unavailable === false}
          aria-describedby={unavailable === false ? reasonId : undefined} onClick={() => onAnswer({ Bool: false })}>
          {t(optional ? "play.decision.decline" : "play.decision.no")}
        </button>
        <button type="button" className="btn btn-accent" disabled={disabled || unavailable === true}
          aria-describedby={unavailable === true ? reasonId : undefined} onClick={() => onAnswer({ Bool: true })}>
          {t(optional ? "play.decision.confirm" : "play.decision.yes")}
        </button>
      </div>
    </>
  );
}

function NumberPick({
  t,
  disabled,
  onDecline,
  min,
  max,
  sense,
  onAnswer,
}: {
  t: TFunction;
  disabled: boolean;
  onDecline?: DeclineAction;
  min: number;
  max: number;
  /** Which end of the range serves the declarer — the only thing that can say where the
   * stepper should OPEN (see `initialNumber`). Absent on older wire/replay data. */
  sense?: NumberSense;
  onAnswer: (a: Answer) => void;
}) {
  const [n, setN] = useState(() => initialNumber(min, max, sense));
  const clamp = (v: number) => Math.max(min, Math.min(max, v));
  return (
    <>
      <div className="numrow">
        <div className="stepper">
          <button
            type="button"
            className="step-btn"
            aria-label={t("play.decision.decrease")}
            disabled={disabled || n <= min}
            onClick={() => setN((v) => clamp(v - 1))}
          >
            −
          </button>
          <input
            type="number"
            className="num-input"
            aria-label={t("play.decision.pick")}
            min={min}
            max={max}
            value={n}
            onChange={(e) => setN(clamp(Number(e.target.value)))}
          />
          <button
            type="button"
            className="step-btn"
            aria-label={t("play.decision.increase")}
            disabled={disabled || n >= max}
            onClick={() => setN((v) => clamp(v + 1))}
          >
            +
          </button>
        </div>
        <span className="num-range">
          {min}–{max}
        </span>
      </div>
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        <button type="button" className="btn btn-accent" disabled={disabled} onClick={() => onAnswer({ Number: n })}>
          {t("play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

function ModePick({
  t,
  lang,
  disabled,
  onDecline,
  labels,
  decline,
  targetIids,
  attackTargets,
  playerSecurityCount,
  locationLabel,
  consequences,
  noEffect,
  costMode,
  cards,
  iidTop,
  instances,
  onAnswer,
  onInspect,
}: {
  t: TFunction;
  lang: string;
  disabled: boolean;
  onDecline?: DeclineAction;
  labels: PromptText[];
  decline?: number | null;
  /** Parallel to labels when present: the field Digimon a mode targets (attack windows),
   * `null` for non-Digimon modes (decline / player). Card modes render as the actual card. */
  targetIids?: (number | null)[];
  attackTargets: boolean;
  playerSecurityCount?: number;
  locationLabel: (location: PickLocation) => string | undefined;
  consequences?: Map<number, ChoiceConsequence[]>;
  noEffect?: Map<number, ChoiceConsequence>;
  /** Add the cost caption to legacy numbers; complete requirement labels are already localized. */
  costMode?: boolean;
  cards: CardMap;
  iidTop: Map<number, string>;
  instances: Map<number, FieldInstance>;
  onAnswer: (a: Answer) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const hintId = useId();
  const [selected, setSelected] = useState<number | null>(null);
  const optional = decline != null || onDecline != null;
  const choose = (i: number) => optional ? setSelected(i) : onAnswer({ Number: i });
  const iidOf = (i: number) => targetIids?.[i] ?? null;
  const buttonModes = labels.map((_, i) => i).filter((i) => iidOf(i) == null && i !== decline);
  const cardModes = labels.map((_, i) => i).filter((i) => iidOf(i) != null);
  return (
    <div className="space-y-2.5">
      {attackTargets && <p className="dlg-hint">{optional ? t("play.decision.pickOrSkip", { count: 1 }) : <>{t("play.decision.pick")} <b>1</b></>}</p>}
      <div className={attackTargets ? "opts" : "space-y-2.5"}>
      <div className={attackTargets ? "contents" : "flex flex-wrap gap-2.5"}>
        {buttonModes.map((i) => {
          // A card-authored label is already localized (pick the active language's
          // field); an engine-system label is a uniform slug — localize it by key (hatch /
          // move / nothing / decline / player), falling back to the raw text (bare numbers,
          // card-authored display strings).
          const raw = labelText(labels[i], lang);
          if (attackTargets) return <OptionCard key={i}
            o={{ value: i, label: t("play.mode.player"),
              requirement: playerSecurityCount != null ? t("play.decision.attackPlayerSecurity", { count: playerSecurityCount }) : undefined,
              noEffect: noEffect?.get(i), consequences: consequences?.get(i) }}
            art={<span className="grid h-full w-full place-items-center text-fg-muted" aria-hidden="true">
              <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5">
                <circle cx="12" cy="8" r="4" /><path d="M4 22v-3a8 8 0 0 1 16 0v3" />
              </svg>
            </span>}
            active={selected === i} disabled={disabled} cards={cards} t={t} onSelect={() => choose(i)} />;
          return (
            <div key={i} className="flex flex-col gap-1">
              <button type="button" className={`btn ${!optional || selected === i ? "btn-accent" : "btn-ghost"}`} disabled={disabled} onClick={() => choose(i)} aria-pressed={optional ? selected === i : undefined}
                aria-describedby={consequences?.has(i) || noEffect?.has(i) ? `${hintId}-${i}` : undefined}>
                {optional && selected === i && <span aria-hidden="true">✓</span>}
                {costMode && /^\d+$/.test(raw) ? t("play.mode.cost", { n: raw }) : t(`play.mode.${raw}`, { defaultValue: raw })}
              </button>
              <div id={`${hintId}-${i}`}><ChoiceConsequences items={[...(noEffect?.has(i) ? [noEffect.get(i)!] : []), ...(consequences?.get(i) ?? [])]} /></div>
            </div>
          );
        })}
      </div>
      {cardModes.length > 0 && (
        <div className={attackTargets ? "contents" : "mode-card-options"}>
          {cardModes.map((i) => {
            const iid = iidOf(i) as number;
            const inst = instances.get(iid);
            const raw = labelText(labels[i], lang);
            const number = iidTop.get(iid);
            const display = number ? cards[number] : undefined;
            const dp = inst?.effective_dp ?? display?.dp;
            const stats = [display?.level != null ? `Lv.${display.level}` : null,
              dp != null ? t("play.decision.sumValueDp", { value: dp.toLocaleString() }) : null].filter(Boolean).join(" · ");
            return (
              <OptionCard
                key={i}
                o={{
                  value: i,
                  noEffect: noEffect?.get(i),
                  consequences: consequences?.get(i),
                  label: number ? cardName(cards, number) : attackTargets ? t("play.decision.attackUnknownTarget") : `#${iid}`,
                  number,
                  location: attackTargets ? locationLabel({ iid, position: null }) : undefined,
                  requirement: attackTargets ? stats || undefined : t(`play.mode.${raw}`, { defaultValue: raw }),
                  inspect: inst ? inspectInstance(inst) : undefined,
                }}
                active={selected === i}
                disabled={disabled}
                cards={cards}
                t={t}
                onSelect={() => choose(i)}
                onInspect={onInspect}
              />
            );
          })}
        </div>
      )}
      </div>
      {optional && <div className="dlg-actions">
        {attackTargets && <span className="dlg-meta">{selected == null ? 0 : 1} / 1</span>}
        <button type="button" className="btn btn-ghost" disabled={disabled || onDecline?.disabled} onClick={() => onDecline ? onDecline.submit() : decline != null && onAnswer({ Number: decline })}>{t(attackTargets ? "play.decision.attackDecline" : "play.decision.decline")}</button>
        <button type="button" className="btn btn-accent" disabled={disabled || selected == null} onClick={() => selected != null && onAnswer({ Number: selected })}>{t(attackTargets ? "play.decision.attackConfirm" : "play.decision.confirm")}</button>
      </div>}
    </div>
  );
}

/** The unit a field sum-capped window labels its cap line and badges with, by the engine's
 * `axis`. Display only: the numbers themselves arrive in the decision's `values`, so nothing
 * here ever turns an axis into a value. */
const SUM_UNIT_BY_AXIS: Record<SumAxis, SumUnit> = { Dp: "Dp", PrintedPlayCost: "PlayCost", Level: "Level" };

/** `values[idx]` when `values` is parallel to the options, else nothing. A step serialized by an
 * older engine carries no `values` (or a list of another length); reading "0" for every candidate
 * would badge each one as worth nothing and bar none of them — a fake reading. With no value the
 * tile shows no badge and the window gates nothing: the engine validates the answer regardless. */
function parallelValue(values: number[] | undefined, count: number, idx: number): number | undefined {
  return values?.length === count ? values[idx] : undefined;
}

/** Section display order for zone-partitioned picks (mirrors engine `CardZone`). */
const ZONE_ORDER: CardZone[] = ["Resolving", "Hand", "Trash", "Security", "Deck", "Battle", "UnderTamer", "Under", "Link"];

/** The ONE sectioned layout every mixed-source pick shares — options partitioned
 * under zone / requirement headers instead of a flat grid with tiny per-card tags. Pure layout:
 * selection state and eligibility stay with the calling pick component. */
function PickSections({
  sections,
  isActive,
  disabled,
  barred,
  cards,
  t,
  onSelect,
  onInspect,
}: {
  sections: { key: string; title: string; badge?: string; met?: boolean; options: Option[] }[];
  /** Callbacks receive the section key too: the SAME card can be a tile in two requirement
   * sections (overlapping grouped picks), and which tile was clicked is then load-bearing. */
  isActive: (v: number, sectionKey: string) => boolean;
  disabled: (o: Option, sectionKey: string) => boolean;
  barred?: (o: Option, sectionKey: string) => boolean;
  cards: CardMap;
  t: TFunction;
  onSelect: (v: number, sectionKey: string) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  return (
    <div className="pick-sections">
      {sections
        .filter((sec) => sec.options.length > 0)
        .map((sec) => (
          <section key={sec.key} className="pick-section" aria-label={sec.title}>
            <header className="pick-section__head">
              {sec.title && (sec.badge || !sec.options.every(o => o.source)) && <span className="pick-section__title">{sec.title}</span>}
              {sec.badge && (
                <span className={`opt-group-need ${sec.met ? "is-met" : ""}`}>{sec.badge}</span>
              )}
            </header>
            <OptionGrid options={sec.options}>
              {(o) => (
                <OptionCard
                  key={o.value}
                  o={o}
                  active={isActive(o.value, sec.key)}
                  disabled={disabled(o, sec.key)}
                  barred={barred?.(o, sec.key) ?? false}
                  cards={cards}
                  t={t}
                  onSelect={() => onSelect(o.value, sec.key)}
                  onInspect={onInspect}
                />
              )}
            </OptionGrid>
          </section>
        ))}
    </div>
  );
}

/** An explicit partition of a pick's options, when the SOURCE zone is not what separates them
 * (a pile pick sections by host instead). `values` are option values, in display order. */
export interface OptionSection {
  key: string;
  title: string;
  values: number[];
}

function MultiPick({
  t,
  disabled,
  onDecline,
  selectionOrder,
  cards,
  min,
  max,
  allowNone = false,
  declineLabel,
  options,
  sections,
  onConfirm,
  onInspect,
}: {
  t: TFunction;
  disabled: boolean;
  onDecline?: DeclineAction;
  selectionOrder?: number[];
  cards: CardMap;
  min: number;
  max: number;
  allowNone?: boolean;
  declineLabel?: string;
  options: Option[];
  /** Overrides the zone partition below when present; absent ⇒ zones decide, as before. */
  sections?: OptionSection[];
  onConfirm: (vals: number[]) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const [sel, setSel] = useState<number[]>([]);
  // A distinct-names pick (§7-3 Assembly) — the name keys already selected. Any
  // UNSELECTED option sharing one is disabled live, so an illegal same-name set can never
  // be submitted (the engine re-validates regardless).
  const selKeys = new Set(
    sel.map((v) => options.find((o) => o.value === v)?.nameKey).filter((k): k is string => !!k),
  );
  const dupKey = (o: Option) => !!o.unavailable || (!!o.nameKey && !sel.includes(o.value) && selKeys.has(o.nameKey));
  const toggle = (v: number) =>
    setSel((prev) => {
      if (prev.includes(v)) return prev.filter((x) => x !== v);
      if (prev.length >= max) return max === 1 ? [v] : prev; // single-select swaps; multi caps
      return [...prev, v];
    });
  const optional = allowNone || min === 0;
  const ok = sel.length > 0 && sel.length >= min && sel.length <= max;
  // Selected tiles carry their click position once this window takes more than one: the answer
  // lists them in that order and the engine resolves them in that order (＜De-Digivolve 2＞ then
  // asks a peel count per target, in the same order), so the player is choosing it here. A
  // single-pick window is left alone unless the server explicitly labels placement order.
  const opts = max > 1 || selectionOrder?.length ? withSelectionOrder(options, selectionOrder?.length ? sel.filter(i => selectionOrder.includes(i)) : sel) : options;
  return (
    <>
      <p className="dlg-hint">
        {allowNone ? t("play.decision.pickOrSkip", { count: min }) : <>{t("play.decision.pick")} <b>{min === max ? min : `${min}–${max}`}</b></>}
      </p>
      {sections ? (
        <PickSections
          sections={sections.map((sec) => ({
            key: sec.key,
            title: sec.title,
            options: sec.values.flatMap((v) => opts.filter((o) => o.value === v)),
          }))}
          isActive={(v) => sel.includes(v)}
          disabled={(o) => disabled || dupKey(o)}
          barred={dupKey}
          cards={cards}
          t={t}
          onSelect={toggle}
          onInspect={onInspect}
        />
      ) : opts.some((o) => o.zone) ? (
        // A mixed-zone pick (e.g. "from your hand or trash") partitions by source.
        <PickSections
          sections={[
            ...ZONE_ORDER.map((z) => ({
              key: z as string,
              title: t(`play.zone.${zoneSlug(z)}`, { defaultValue: z }),
              // Strip the per-card zone chip — the section header already says it.
              options: opts.filter((o) => o.zone === z).map((o) => ({ ...o, zone: undefined })),
            })),
            {
              // Defensive: an option the engine sent WITHOUT a zone (zones shorter than
              // options) must stay visible rather than silently vanish from every section.
              key: "unzoned",
              title: t("play.decision.otherCards"),
              options: opts.filter((o) => !o.zone),
            },
          ]}
          isActive={(v) => sel.includes(v)}
          disabled={(o) => disabled || dupKey(o)}
          barred={dupKey}
          cards={cards}
          t={t}
          onSelect={toggle}
          onInspect={onInspect}
        />
      ) : (
        <OptionGrid options={opts}>
          {(o) => (
            <OptionCard
              key={o.value}
              o={o}
              active={sel.includes(o.value)}
              disabled={disabled || dupKey(o)}
              barred={dupKey(o)}
              cards={cards}
              t={t}
              onSelect={() => toggle(o.value)}
              onInspect={onInspect}
            />
          )}
        </OptionGrid>
      )}
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        <span className="dlg-meta">
          {sel.length} / {max}
        </span>
        {allowNone && sel.length > 0 && sel.length < min && <span className="text-sm text-fg-muted" role="status">{t("play.decision.pickRemaining", { count: min - sel.length })}</span>}
        {optional && !onDecline && <button type="button" className="btn btn-ghost" disabled={disabled} onClick={() => onConfirm([])}>{declineLabel ?? t("play.decision.decline")}</button>}
        {onDecline && min === 0 && <button type="button" className="btn btn-ghost" disabled={disabled} onClick={() => onConfirm([])}>{t("play.decision.chooseNone")}</button>}
        <button type="button" className="btn btn-accent" disabled={disabled || !ok} onClick={() => onConfirm(sel)}>
          {t("play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

/** A repeatable multiset pick (ST24-06 under-Tamer trash): choose EXACTLY `count`, the same option
 * up to its `caps` entry. Tapping a card adds one (accumulate); the "selected" chips below remove
 * one each. One window replaces the old one-question-per-card flow. */
function RepeatPick({
  t,
  disabled,
  onDecline,
  cards,
  count,
  options,
  caps,
  onConfirm,
  onInspect,
}: {
  t: TFunction;
  disabled: boolean;
  onDecline?: DeclineAction;
  cards: CardMap;
  count: number;
  options: Option[];
  /** Parallel to `options`: the max times each may be picked (its stored-card count). */
  caps: number[];
  onConfirm: (vals: number[]) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const [sel, setSel] = useState<number[]>([]);
  const capOf = (v: number) => caps[options.findIndex((o) => o.value === v)] ?? 0;
  const countOf = (v: number) => sel.filter((x) => x === v).length;
  const add = (v: number) =>
    setSel((prev) => (prev.length >= count || prev.filter((x) => x === v).length >= capOf(v) ? prev : [...prev, v]));
  const removeAt = (i: number) => setSel((prev) => prev.filter((_, j) => j !== i));
  const ok = sel.length === count;
  return (
    <>
      <p className="dlg-hint">
        {t("play.decision.pick")} <b>{count}</b>
        <span className="text-fg-muted"> · {t("play.decision.repeatHint")}</span>
      </p>
      <div className="opts">
        {options.map((o) => {
          const n = countOf(o.value);
          const full = disabled || sel.length >= count || n >= capOf(o.value);
          return (
            <OptionCard
              key={o.value}
              o={o}
              active={n > 0}
              disabled={full}
              badge={n > 0 ? `×${n}` : undefined}
              cards={cards}
              t={t}
              onSelect={() => add(o.value)}
              onInspect={onInspect}
            />
          );
        })}
      </div>
      {sel.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-2">
          {sel.map((v, i) => (
            <button
              key={i}
              type="button"
              className="chip chip-active"
              disabled={disabled}
              onClick={() => removeAt(i)}
              aria-label={`${t("play.decision.removeOne")}: ${options.find((o) => o.value === v)?.label ?? `#${v}`}`}
              title={t("play.decision.removeOne")}
            >
              {options.find((o) => o.value === v)?.label ?? `#${v}`}
              <span aria-hidden="true"> ✕</span>
            </button>
          ))}
        </div>
      )}
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        <span className="dlg-meta">
          {sel.length} / {count}
        </span>
        <button
          type="button"
          className="btn btn-ghost"
          disabled={disabled || sel.length === 0}
          onClick={() => setSel([])}
        >
          {t("play.decision.reset")}
        </button>
        <button type="button" className="btn btn-accent" disabled={disabled || !ok} onClick={() => onConfirm(sel)}>
          {t("play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

/** Choose any number of cards whose total on ONE axis is `cap` or less (ST7-12 total DP,
 * BT24-078 total play cost). `unit` names that axis for both the running total and each badge. */
export function SumCappedPick({
  t,
  disabled,
  onDecline,
  selectionOrder,
  cards,
  cap,
  minTotal = 0,
  minCount = 0,
  maxCount,
  unit,
  options,
  revealed = [],
  remainder,
  onConfirm,
  onInspect,
}: {
  t: TFunction;
  disabled: boolean;
  onDecline?: DeclineAction;
  selectionOrder?: number[];
  cards: CardMap;
  cap: number;
  minTotal?: number;
  minCount?: number;
  maxCount?: number;
  unit: SumUnit;
  options: Option[];
  revealed?: RevealedView[];
  remainder?: DecisionPrompt["reveal_rest"];
  onConfirm: (vals: number[]) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const [sel, setSel] = useState<number[]>([]);
  const valueOf = (v: number) => options.find((o) => o.value === v)?.sumValue ?? 0;
  const sum = sel.reduce((s, v) => s + valueOf(v), 0);
  const toggle = (v: number) => setSel((prev) => (prev.includes(v) ? prev.filter((x) => x !== v) : [...prev, v]));
  // Same reason as MultiPick: this window always takes several, and they are resolved in the
  // order the answer lists them — which is the order they were clicked.
  const opts = withSelectionOrder(options, selectionOrder?.length ? sel.filter(i => selectionOrder.includes(i)) : sel);
  // Formatted like the badges ("12,000" on the DP axis) so the total reads as the same number
  // the tiles show; `.stat` keeps the figures mono + tabular as the running total changes.
  const capLine = t(`play.decision.sumCap${unit}`, { sum: sum.toLocaleString(), cap: cap.toLocaleString() });
  return (
    <>
      <p className="dlg-hint stat">{capLine}</p>
      {minTotal > 0 && <p className="dlg-hint stat">{t("play.decision.sumRequired", { range: minTotal === cap ? cap.toLocaleString() : `${minTotal.toLocaleString()}–${cap.toLocaleString()}` })}</p>}
      {(minCount > 0 || maxCount != null) && <p className="dlg-hint">{t("play.decision.pick")} <b>{minCount === maxCount ? minCount : `${minCount}–${maxCount ?? options.length}`}</b></p>}
      <OptionGrid options={opts}>
        {(o) => {
          const active = sel.includes(o.value);
          const overCount = maxCount != null && sel.length >= maxCount;
          const blocked = !active && (sum + (o.sumValue ?? 0) > cap || overCount);
          // A tile the running total has priced out gets the same treatment as MultiPick's
          // same-name bar: `barred` (the art mask is the on-screen carrier) plus the reason in
          // the accessible name — so neither the greying nor the silence says it alone.
          const tile = blocked
            ? { ...o, note: decisionHint(t, overCount ? "play.decision.selectionFull" : "play.decision.sumOverCap") }
            : o;
          return (
            <OptionCard
              key={o.value}
              o={tile}
              active={active}
              disabled={disabled || blocked}
              barred={blocked}
              cards={cards}
              sumUnit={unit}
              t={t}
              onSelect={() => toggle(o.value)}
              onInspect={onInspect}
            />
          );
        }}
      </OptionGrid>
      <RevealRemainder cards={cards} revealed={revealed} selected={sel} destination={remainder} onInspect={onInspect} />
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        <span className="dlg-meta">{capLine}</span>
        {minTotal === 0 && minCount === 0 && <button type="button" className="btn btn-ghost" disabled={disabled} onClick={() => onConfirm([])}>{t(onDecline ? "play.decision.chooseNone" : "play.decision.decline")}</button>}
        <button type="button" className="btn btn-accent" disabled={disabled || sel.length === 0 || sel.length < minCount || (maxCount != null && sel.length > maxCount) || sum < minTotal || sum > cap} onClick={() => onConfirm(sel)}>
          {t("play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

/** Pick from one presented set under per-group count constraints (ST17-11: 1 green Digimon + 1
 * green Tamer among the revealed 3). Sectioned by requirement group (PickSections),
 * per-card zone chips for mixed-source picks (DigiXros materials), and an optional TOTAL minimum
 * (`min_total` — §7-2-2-4's "at least 1 material") gating the confirm. */
function GroupedPick({
  t,
  lang,
  disabled,
  onDecline,
  selectionOrder,
  cards,
  options,
  ordinals,
  revealed,
  remainder,
  groups,
  allowNone = false,
  zones,
  locations,
  sourceGroup,
  sourcePosition,
  locationLabel,
  zoneLimits,
  minTotal,
  combos,
  colorSets,
  headingsAlways,
  fieldInspect,
  onConfirm,
  onInspect,
}: {
  t: TFunction;
  lang: string;
  disabled: boolean;
  onDecline?: DeclineAction;
  selectionOrder?: number[];
  cards: CardMap;
  options: string[];
  /** Reveal ordinals by option index; absent for non-reveal selections. */
  ordinals: Map<number, number>;
  revealed: RevealedView[];
  remainder?: DecisionPrompt["reveal_rest"];
  groups: PickGroup[];
  allowNone?: boolean;
  zones?: CardZone[];
  locations?: (PickLocation | null)[];
  sourceGroup: (location: PickLocation, zone?: CardZone) => Option["source"];
  sourcePosition: (location: PickLocation, zone?: CardZone) => number | undefined;
  locationLabel: (location: PickLocation) => string | undefined;
  zoneLimits?: PickZoneLimit[];
  minTotal: number;
  combos?: number[][];
  /** Printed colors by option index. */
  colorSets?: string[][];
  /** Keep the sole heading when it carries the material requirement. */
  headingsAlways: boolean;
  /** Opens the material's visible host. */
  fieldInspect?: (number: string, iid?: number) => InspectSubject;
  onConfirm: (vals: number[]) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  const policy = useMemo(() => createGroupedPickPolicy({
    groups, optionCount: options.length, minTotal, allowNone, zones, zoneLimits, combos, colorSets,
  }), [groups, options.length, minTotal, allowNone, zones, zoneLimits, combos, colorSets]);
  // Declining and ordered placement keep forced choices manual.
  const [sel, setSel] = useState<GroupedSelection>(() =>
    policy.optional || onDecline || selectionOrder?.length ? [] : policy.initialSelection);
  const snapshot = policy.evaluate(sel);
  const flat = snapshot.indices;
  const placement = flat.filter(i => selectionOrder?.includes(i));
  const sectionGroup = (key: string) => key.startsWith("g") ? Number(key.slice(1)) : -1;
  const optionState = (i: number, gi: number) => gi < 0
    ? snapshot.context[i] : snapshot.groups[gi].options[i];
  const toggle = (index: number, sectionKey: string) => {
    setSel(prev => policy.transition(prev, { index, group: sectionGroup(sectionKey) }));
  };
  const opt = (i: number, gi: number): Option => {
    const reason = optionState(i, gi).reason;
    return {
      value: i,
      label: cardName(cards, options[i]),
      number: options[i],
      zone: zones?.[i],
      source: locations?.[i] ? sourceGroup(locations[i], zones?.[i]) : undefined,
      sourcePosition: locations?.[i] ? sourcePosition(locations[i], zones?.[i]) : undefined,
      location: locations?.[i] && locations[i].position == null ? locationLabel(locations[i]) : undefined,
      // Group order can differ from reveal order.
      ordinal: locations?.[i]?.position != null ? locations[i].position! + 1 : ordinals.get(i),
      ordinalLabel: locations?.[i]?.position != null ? t(zones?.[i] === "Link" ? "play.inspect.linkCard" : "play.inspect.underCard", { n: locations[i].position! + 1 }) : undefined,
      selectionOrder: placement.includes(i) ? placement.indexOf(i) + 1 : undefined,
      note: reason ? decisionHint(t, "play.decision." + reason) : undefined,
      inspect:
        (locations?.[i] || zones?.[i] === "Battle") && fieldInspect
          ? fieldInspect(options[i], locations?.[i]?.iid)
          : ({ kind: "card", number: options[i] } as InspectSubject),
    };
  };
  const leftovers = policy.leftovers;
  return (
    <>
      <PickSections
        sections={[
          ...groups.map((g, gi) => ({
            key: `g${gi}`,
            title: groupTitle(g.label, lang, t, groups.length === 1 && !headingsAlways),
            badge: String(snapshot.groups[gi].count) + "/" + snapshot.groups[gi].limit,
            met: snapshot.groups[gi].met,
            options: g.eligible.filter((i) => i < options.length).map((i) => opt(i, gi)),
          })),
          {
            key: "rest",
            title: t("play.decision.otherCards"),
            options: revealed.length > 0 ? [] : leftovers.map((i) => opt(i, -1)),
          },
        ]}
        isActive={(i, key) => optionState(i, sectionGroup(key)).active}
        disabled={(o, key) => disabled || optionState(o.value, sectionGroup(key)).disabled}
        barred={(o, key) => optionState(o.value, sectionGroup(key)).barred}
        cards={cards}
        t={t}
        onSelect={toggle}
        onInspect={onInspect}
      />
      <RevealRemainder cards={cards} revealed={revealed} selected={flat} destination={remainder} onInspect={onInspect} />
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        {policy.optional && <button type="button" className="btn btn-ghost" disabled={disabled} onClick={() => onConfirm([])}>{t(onDecline ? "play.decision.chooseNone" : "play.decision.decline")}</button>}
        <button type="button" className="btn btn-accent" disabled={disabled || !snapshot.canConfirm} onClick={() => onConfirm(flat)}>
          {t("play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

/** The merged reveal window (`ChooseRevealedRoles`) — one reveal, every role of it on
 * screen at once, where the engine used to ask the roles as serial questions. One block per role
 * (its own card-authored label + count constraints, laid out with the same section machinery as
 * `GroupedPick`); a card selected for one role is instantly marked "taken" in every other role's
 * block — cross-role exclusivity is unconditional, and the first answer must never again be made
 * blind to the second question. The engine re-validates the whole answer role-by-role
 * (`valid_roles`): the greying here is a hint, never the rule. */
function RolesPick({
  t,
  lang,
  disabled,
  onDecline,
  selectionOrder,
  cards,
  options,
  roles,
  optional = false,
  noEffect,
  consequences,
  ordinals,
  revealed,
  remainder,
  onConfirm,
  onInspect,
}: {
  t: TFunction;
  lang: string;
  disabled: boolean;
  onDecline?: DeclineAction;
  selectionOrder?: number[];
  cards: CardMap;
  options: string[];
  roles: RevealRole[];
  optional?: boolean;
  noEffect?: Map<number, ChoiceConsequence>;
  consequences?: Map<number, ChoiceConsequence[]>;
  /** Option slot → the reveal ordinal (identity for this kind — its options ARE the reveal in
   * list order). The same card can be a tile in TWO role blocks; the shared ordinal is what says
   * the two tiles are one physical card. */
  ordinals: Map<number, number>;
  revealed: RevealedView[];
  remainder?: DecisionPrompt["reveal_rest"];
  onConfirm: (sets: number[][]) => void;
  onInspect?: (s: InspectSubject) => void;
}) {
  // One index set per role, parallel to `roles` — exactly the shape of `Answer::RoleIndices`.
  const [sel, setSel] = useState<number[][]>(() => roles.map(() => []));
  // Cross-role exclusivity, live: an index selected for ANY other role is off limits here.
  const takenElsewhere = (r: number, i: number) => sel.some((s, j) => j !== r && s.includes(i));
  // The engine validates in ROLE ORDER: a later role's eligible pool drops what earlier roles
  // took, and its `min` caps at the drained pool (the serial do-what-you-can rule). Mirror that
  // exactly, or the confirm gate would demand picks the engine does not.
  const takenBefore = (r: number) => new Set(sel.slice(0, r).flat());
  const groupState = (r: number, g: PickGroup) => {
    const before = takenBefore(r);
    const remaining = g.eligible.filter((i) => !before.has(i)).length;
    const lo = Math.min(g.min, remaining);
    const hi = Math.min(g.max, remaining);
    const n = sel[r].filter((i) => g.eligible.includes(i)).length;
    return { lo, hi, n, met: n >= lo && n <= hi };
  };
  // Within one role the toggle is GroupedPick's: group-capped, max-1 groups swap.
  const toggled = (cur: number[], role: RevealRole, i: number): number[] => {
    if (cur.includes(i)) return cur.filter((x) => x !== i);
    const g = role.groups.find((g) => g.eligible.includes(i));
    if (!g) return cur;
    if (cur.filter((x) => g.eligible.includes(x)).length >= g.max) {
      return g.max === 1 ? [...cur.filter((x) => !g.eligible.includes(x)), i] : cur;
    }
    return [...cur, i];
  };
  const toggle = (r: number, i: number) => {
    if (takenElsewhere(r, i)) return;
    setSel((prev) => prev.map((s, j) => (j === r ? toggled(s, roles[j], i) : s)));
  };
  const inspectionOnly = !optional && roles.every(role => role.groups.every(g => g.eligible.length === 0));
  const ok = (inspectionOnly || sel.some(s => s.length > 0)) && roles.every((role, r) => role.groups.every((g) => groupState(r, g).met));
  const placement = sel.map(indices => indices.filter(i => selectionOrder?.includes(i)));
  const opt = (r: number, i: number): Option => ({
    value: i,
    label: cardName(cards, options[i]),
    number: options[i],
    ordinal: ordinals.get(i),
    selectionOrder: placement[r].includes(i) ? placement[r].indexOf(i) + 1 : undefined,
    noEffect: noEffect?.get(i),
    consequences: consequences?.get(i),
    note: takenElsewhere(r, i) ? decisionHint(t, "play.decision.takenOtherRole") : undefined,
    inspect: { kind: "card", number: options[i] } as InspectSubject,
  });
  return (
    <>
      {roles.map((role, r) => {
        const empty = role.groups.every((g) => g.eligible.length === 0);
        return (
          <section key={r} className="role-block">
            {/* The role's own question — the card-authored 4-language prompt, read directly. */}
            <p className="role-block__label">{labelText(role.label, lang)}</p>
            {empty ? (
              <p className="dlg-hint mb-0">{t("play.decision.roleEmpty")}</p>
            ) : (
              <PickSections
                sections={role.groups.map((g, gi) => {
                  const { lo, hi, n } = groupState(r, g);
                  return {
                    key: `r${r}g${gi}`,
                    title: groupTitle(g.label, lang, t, role.groups.length === 1),
                    // The role's live bounds: picked / min–max (collapsed when they agree),
                    // capped at what earlier roles left — the player sees what this role
                    // still requires, not the printed number a drained pool can't meet.
                    badge: `${n} / ${lo === hi ? hi : `${lo}–${hi}`}`,
                    met: groupState(r, g).met,
                    options: g.eligible.filter((i) => i < options.length).map((i) => opt(r, i)),
                  };
                })}
                isActive={(v) => sel[r].includes(v)}
                disabled={(o) => disabled || takenElsewhere(r, o.value)}
                barred={(o) => takenElsewhere(r, o.value)}
                cards={cards}
                t={t}
                onSelect={(v) => toggle(r, v)}
                onInspect={onInspect}
              />
            )}
          </section>
        );
      })}
      <RevealRemainder cards={cards} revealed={revealed} selected={sel.flat()} destination={remainder} onInspect={onInspect} />
      <div className="dlg-actions">
        <SelectionDecline t={t} disabled={disabled} onDecline={onDecline} />
        {!inspectionOnly && (optional || roles.every(role => role.groups.every(g => g.min === 0 || g.eligible.length === 0))) && (
          <button type="button" className="btn btn-ghost" disabled={disabled} onClick={() => onConfirm(roles.map(() => []))}>{t(onDecline ? "play.decision.chooseNone" : "play.decision.decline")}</button>
        )}
        <button type="button" className="btn btn-accent" disabled={disabled || !ok} onClick={() => onConfirm(sel)}>
          {t(inspectionOnly ? "play.decision.inspectionDone" : "play.decision.confirm")}
        </button>
      </div>
    </>
  );
}

function RevealRemainder({ cards, revealed, selected, destination, onInspect }: {
  cards: CardMap; revealed: RevealedView[]; selected: number[];
  destination?: DecisionPrompt["reveal_rest"]; onInspect?: (s: InspectSubject) => void;
}) {
  const { t } = useTranslation();
  if (revealed.length === 0) return null;
  const remaining = revealed.flatMap((card, i) => !card.taken && (card.option_index == null || !selected.includes(card.option_index))
    ? [{ value: i, number: card.card, label: cardName(cards, card.card), ordinal: card.ordinal ?? i + 1,
        inspect: { kind: "card", number: card.card } as InspectSubject }] : []);
  return <section aria-live="polite" className="role-block">
    <p className="role-block__label">{t(`play.decision.remainder${destination ?? "Pending"}`, { count: remaining.length })}</p>
    <PickSections sections={[{ key: "rest", title: "", options: remaining }]} isActive={() => false}
      disabled={() => true} cards={cards} t={t} onSelect={() => undefined} onInspect={onInspect} />
  </section>;
}

function SelectionDecline({ t, disabled, onDecline }: { t: TFunction; disabled: boolean; onDecline?: DeclineAction }) {
  return onDecline ? <button type="button" className="btn btn-ghost" disabled={disabled || onDecline.disabled} onClick={onDecline.submit}>{t("play.decision.decline")}</button> : null;
}
