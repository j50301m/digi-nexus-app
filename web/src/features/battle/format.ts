import { referencedEffect, triggeredEffectHeading } from "./effectReference";
// UI-only helpers for the play table. These NEVER decide rules — they only label
// the actions/targets the server already listed in `legal_actions`.
import type { TFunction } from "i18next";
import i18n from "i18next";
import type { TextOrigin, EffectRef, PromptText, Action, ActionCost, AttackTarget, CardDisplay, CardRef, CardZone, ClientEvent, EffectTiming, InstanceView, Kw, MatchState, PickIntent, PlayerView, Restriction, StackSlotView, Zone } from "../../types";
import { glossaryById, glossaryDesc } from "../../lib/keywordGlossary";
import tokenNames from "../../lib/token-names.json";
import tokenImageData from "../../lib/token-images.json";
import { renamedTo } from "../../lib/card-name-override";

export type CardMap = Record<string, CardDisplay>;

const tokenImages: Readonly<Record<string, string>> = tokenImageData;

export function cardImagePath(cards: CardMap, number: string): string | undefined {
  return cards[number]?.image_path
    ?? (Object.hasOwn(tokenImages, number) ? tokenImages[number] : undefined);
}

/** The displayed battle-area row, shared by the table and decision position labels. */
export function battleLane(number: string | undefined, cards: CardMap): "battle" | "tamer" | "option" {
  const type = number ? (cards[number]?.card_type ?? "").toLowerCase() : "";
  if (type.includes("tamer")) return "tamer";
  if (type.includes("option")) return "option";
  return "battle";
}


/** The breeding-phase "hatch / move / nothing" prompt, when it is the viewer's. Rendered
 * inline on the board (not as a blocking modal) so breeding feels like a phase you operate
 * in. Returns the [`ChooseMode`] labels (answer = their index), or `null` otherwise. */
export function breedingChoiceLabels(state: MatchState): string[] | null {
  const d = state.decision;
  if (
    d != null &&
    typeof d.kind === "object" &&
    d.kind !== null &&
    "ChooseMode" in d.kind &&
    state.view.phase === "Breeding" &&
    d.prompt.source == null &&
    d.chooser === state.view.viewer
  ) {
    // Labels are PromptTexts now; the breeding ones are engine-system SLUGS
    // repeated in every language field — read `en` as the stable key (the board UI renders
    // its own localized controls for hatch / move / nothing, never these strings).
    return d.kind.ChooseMode.labels.map((l) => l.en);
  }
  return null;
}

/** The instance's whole pile, bottom → top. The one place the `StackView` wrapper is unwrapped. */
export function stackSlots(inst: InstanceView): StackSlotView[] {
  return inst.stack.Visible.stack;
}

/** The slot below the active top, TOP FIRST — the digivolution cards (§4-3-2), face-down ones
 * included, each still carrying its real pile position (1 = the bottom). */
export function underSlots(inst: InstanceView): { slot: StackSlotView; position: number }[] {
  const slots = stackSlots(inst);
  const under = slots.slice(0, Math.max(0, slots.length - 1));
  return under.map((slot, i) => ({ slot, position: i + 1 })).reverse();
}

/** Whether a host's under-cards are DIGIVOLUTION cards: they are, unless the top card is a Tamer
 * or an Option (§4-3-2/§4-8 — a digivolution card sits under a Digimon; the cards under a Tamer
 * are "cards under this card"). A face-down or unknown top reads as the Digimon case, the only
 * one the engine's own count ever names. */
export function underCardsAreDigivolution(topD: CardDisplay | undefined): boolean {
  const ct = (topD?.card_type ?? "").toLowerCase();
  return !ct.includes("tamer") && !ct.includes("option");
}

/** The card number the top slot SHOWS. `undefined` when the pile is empty, or when the top slot
 * is face down — a state effect processing can leave behind (§17-1-2-2), which the next rule
 * check clears (§17-1-3-2-4). The board then draws a card back, not a name. */
export function topFace(inst: InstanceView): string | undefined {
  const top = stackSlots(inst).at(-1);
  return top && !top.face_down ? top.card : undefined;
}

/** iid → its top (face-up) card number, for labelling actions and targets. */
export function buildIidTop(view: PlayerView): Map<number, string> {
  const m = new Map<number, string>();
  for (const side of view.players) {
    for (const inst of [...side.battle, ...side.breeding]) {
      const top = topFace(inst);
      if (top) m.set(inst.iid, top);
    }
  }
  return m;
}

/** The seat's own (face-up) hand card numbers, or `[]` if hidden. */
export function handNumbers(view: PlayerView, seat: number): string[] {
  const hand = view.players[seat]?.hand;
  return hand && "Owned" in hand ? hand.Owned : [];
}

export function cardName(cards: CardMap, number: string | undefined): string {
  if (!number) return "?";
  const hit = cards[number]?.name;
  if (hit) return hit;
  // Tokens are engine-only cards (§4-21, not deck-legal) — they have no DB entry,
  // so the server's card map can't name them. Their four-language names (printed in the
  // creator card's parenthetical) live in a local table; raw ids like "EX12-Kotenken" are
  // never shown to the player.
  const tok = (tokenNames as Record<string, Record<string, string>>)[number];
  if (tok) return tok[i18n.language] ?? tok.en ?? number;
  return number;
}

/** A reveal-scoped name alias as the PLAYER's card prints it.
 *
 * The engine's `revealed_also_named` holds the printed Japanese name the RULES compare against
 * (「オメガモン」). Showing that verbatim tells a zh-Hant player their card is also treated as a
 * word that appears nowhere on any card they own — theirs says 奧米加獸. Aliases are card names, so
 * they live in the same four-language table tokens use. An alias with no entry falls back to the
 * identifier rather than vanishing: wrong-but-present beats a blank sentence. */
export function aliasName(name: string): string {
  // Shares the one resolver with the rename chip and the game log — an alias IS a card
  // name, and three surfaces reading three tables is how the third one ends up in English.
  return renamedTo(name, i18n.language);
}

export interface LabelCtx {
  cards: CardMap;
  iidTop: Map<number, string>;
  hand: string[];
  /** The seat's own trash, in engine order — `trash[i]` is `ActivateTrashMain { trash_idx: i }`.
   * Needed because that button now lives on the card's own detail panel, where a bare "Activate"
   * would be the only text on screen naming nothing. */
  trash: string[];
  t: TFunction;
}

function iidName(ctx: LabelCtx, iid: number): string {
  const top = ctx.iidTop.get(iid);
  return top ? cardName(ctx.cards, top) : `#${iid}`;
}

/** Use the same instance identity that the card inspector displays. */
function iidNameWithId(ctx: LabelCtx, iid: number): string {
  const top = ctx.iidTop.get(iid);
  return top ? `${cardName(ctx.cards, top)} #${iid}` : `#${iid}`;
}

function handName(ctx: LabelCtx, idx: number): string {
  return cardName(ctx.cards, ctx.hand[idx]);
}

function trashName(ctx: LabelCtx, idx: number): string {
  return cardName(ctx.cards, ctx.trash[idx]);
}

function targetName(ctx: LabelCtx, tgt: AttackTarget): string {
  return tgt === "Player" ? ctx.t("play.target.player") : iidNameWithId(ctx, tgt.Digimon);
}

/** A human-readable, localized label for one legal action. */
export function describeAction(a: Action, ctx: LabelCtx): string {
  const { t } = ctx;
  if (a === "AdvancePhase") return t("play.act.advancePhase");
  if (a === "Pass") return t("play.act.pass");
  // The system turn-opening step is never offered to players; the arm only
  // narrows the union for the object checks below.
  if (a === "OpenTurn") return t("play.act.unknown");
  if ("PlayFromHand" in a) return `${t("play.act.play")}: ${handName(ctx, a.PlayFromHand.idx)}`;
  if ("UseOption" in a) return `${t("play.act.useOption")}: ${handName(ctx, a.UseOption.hand_idx)}`;
  if ("ActivateMain" in a) return `${t("play.act.activate")}: ${iidNameWithId(ctx, a.ActivateMain.iid)}`;
  // M7: a hand Digimon's [Hand][Main] activation — labelled like a hand play.
  if ("ActivateHandMain" in a)
    return `${t("play.act.activate")}: ${handName(ctx, a.ActivateHandMain.hand_idx)}`;
  // M13: a {Trash}[Main] activation. The trash is public (§3-1-2) and its order is
  // the engine's own, so `trash_idx` names the card directly.
  if ("ActivateTrashMain" in a)
    return `${t("play.act.activate")}: ${trashName(ctx, a.ActivateTrashMain.trash_idx)}`;
  // Digivolve family reads source → result, i.e. {digivolution source on the field} →
  // {the card from hand it becomes} (e.g. "Agumon → Greymon"), matching how evolution flows.
  if ("Digivolve" in a)
    return `${t("play.act.digivolve")}: ${iidNameWithId(ctx, a.Digivolve.target)} → ${handName(ctx, a.Digivolve.hand_idx)}`;
  if ("Link" in a) {
    const src =
      typeof a.Link.source === "number" ? handName(ctx, a.Link.source) : iidNameWithId(ctx, a.Link.source.battle);
    return `${t("play.act.link")}: ${src} → ${iidNameWithId(ctx, a.Link.target)}`;
  }
  if ("Attack" in a)
    return `${t("play.act.attack")}: ${iidNameWithId(ctx, a.Attack.attacker)} → ${targetName(ctx, a.Attack.target)}`;
  if ("DnaDigivolve" in a)
    return `${t("play.act.dna")}: ${a.DnaDigivolve.sources
      .map((i) => iidNameWithId(ctx, i))
      .join(" + ")} → ${handName(ctx, a.DnaDigivolve.hand_idx)}`;
  if ("BurstDigivolve" in a)
    return `${t("play.act.burst")}: ${iidNameWithId(ctx, a.BurstDigivolve.target)} → ${handName(ctx, a.BurstDigivolve.hand_idx)} (${t("play.act.burstReturning", { name: iidNameWithId(ctx, a.BurstDigivolve.tamer) })})`;
  if ("AppFusion" in a)
    return `${t("play.act.appFusion")}: ${iidName(ctx, a.AppFusion.target)} → ${handName(ctx, a.AppFusion.hand_idx)} (${t("play.act.appFusionVia", { name: iidNameWithId(ctx, a.AppFusion.link_from) })})`;
  if ("DigiXros" in a) return `${t("play.act.digixros")}: ${handName(ctx, a.DigiXros.hand_idx)}`;
  // §7-3 Assembly: the discounted cost rides the existing costLabel suffix chip (the
  // action itself carries no discount field), so the label only names the play.
  if ("Assembly" in a) return `${t("play.act.assembly")}: ${handName(ctx, a.Assembly.hand_idx)}`;
  return t("play.act.unknown");
}

/** A compact signed cost label — "−3" exact, "−2~−4" when the cost depends on
 * later choices (best case first), "0" for a fully-discounted free play. Uses the same
 * U+2212 minus the memory delta float shows, so the two read as one system. `null` = the
 * action pays no memory (the caller omits the label). */
export function costLabel(c: ActionCost | null | undefined): string | null {
  if (!c) return null;
  const one = (n: number) => (n > 0 ? `−${n}` : "0");
  return c.min === c.max ? one(c.min) : `${one(c.min)}~${one(c.max)}`;
}

/** The i18n key suffix under `play.intent.*` for a pick intent (the `Search` variant
 * carries a zone, but shares one label). */
export function intentKey(intent: PickIntent): string {
  return typeof intent === "string" ? intent : "Search";
}

/** One rendered line of the resolution feed: a localized phrase + an optional card
 * number to thumbnail beside it, plus an optional `detail` (the printed effect text of an
 * `EffectActivated` line, so the player can read what the effect does). */
export interface EventLine {
  text: string;
  card?: string;
  detail?: string;
  detailOrigin?: TextOrigin | null;
  /** The exact fact already described by an action headline. */
  foldEvent?: ClientEvent;
}

/** The exact effect selected by the engine, including borrowed and granted effects. */
function effectText(
  e: {
    effect_ref?: EffectRef | null;
    source: CardRef;
    timing?: EffectTiming | null;
    inherited_from?: CardRef | null;
    invoked_from?: CardRef | null;
    granted?: boolean;
    link?: boolean;
  },
  cards: CardMap,
): string | undefined {
  return referencedEffect(cards, e.effect_ref)?.text;
}

/** A bracketed, localized timing tag (" (On Play)" / "【攻擊時】") to append to an effect
 * line, or "" when the effect carries no timing. */
function timingLabel(timing: EffectTiming | null | undefined, t: TFunction): string {
  return timing ? t("play.event.timingTag", { timing: t(`play.timing.${timing}`) }) : "";
}

/** A short localized label for a non-field zone (deck top/bottom both read "Deck"). */
function zoneLabel(zone: Zone | CardZone, t: TFunction): string {
  if (zone === "Under" || zone === "Link" || zone === "Resolving" || zone === "Battle")
    return t(`play.zone.${zone.toLowerCase()}`);
  if (zone === "UnderTamer") return t("play.zone.underTamer");
  const key =
    zone === "Hand"
      ? "hand"
      : zone === "Trash"
        ? "trash"
        : zone === "Security"
          ? "security"
          : zone === "EggDeck"
            ? "eggDeck"
            : zone === "Breeding"
              ? "breeding"
              : zone === "BattleArea"
                ? "battleArea"
                : "deck";
  return t(`play.zone.${key}`);
}

/** The localized name + glossary reminder for a §16 prevent KEYWORD activation
 * (`EffectActivated.prevent_kw`). The name uses the shared `play.kw.*` label (same as the
 * board chips); the reminder is the keyword's official glossary text — these keywords have no
 * printed box, so this is the only "what does it do" the log/spotlight can show. */
export function preventKwInfo(
  tag: string,
  t: TFunction,
  lang: string,
): { name: string; reminder: string | undefined } {
  const entry = glossaryById(tag);
  return {
    name: t(`play.kw.${tag}`, { defaultValue: entry ? entry.names.en : tag }),
    reminder: entry ? glossaryDesc(entry, lang)?.text : undefined,
  };
}

/** A localized keyword name from a raw engine [`Kw`] (string variant, or `{SecurityAttack: n}`),
 * via the shared `play.kw.*` labels (same keys the board chips use). */
export function keywordLabel(kw: Kw, t: TFunction): string {
  const name = typeof kw === "string" ? kw : "SecurityAttack";
  const value = typeof kw === "string" ? 0 : kw.SecurityAttack;
  return t(`play.kw.${name}`, { value, defaultValue: name });
}

/** A localized "can't attack / can't block" restriction label, via the shared `play.restrict.*`. */
function restrictionLabel(r: Restriction, t: TFunction): string {
  if (typeof r !== "string") return t("play.restrict.DigivolveToLevel", { level: r.DigivolveToLevel });
  return t(`play.restrict.${r}`, { defaultValue: r });
}

/** Describe one [`ClientEvent`] for the resolution feed (display only). Every card is a
 * [`CardRef`]: it names itself (the engine froze the name at event time); `viewer` resolves
 * the you/opponent wording. */
export function describeEvent(
  ev: ClientEvent,
  opts: { cards: CardMap; iidTop: Map<number, string>; viewer: number; t: TFunction; lang: string },
): EventLine {
  const { cards, iidTop, viewer, t, lang } = opts;
  const name = (num?: string | null) => cardName(cards, num ?? undefined);
  const iidName = (id: number) => {
    const top = iidTop.get(id);
    return top ? name(top) : `#${id}`;
  };
  // Name a CardRef: its frozen name, else the current board via iid, else "?".
  const refName = (ref?: CardRef | null) => (ref?.card ? name(ref.card) : ref?.iid != null ? iidName(ref.iid) : "?");
  // The card number to thumbnail beside the line (frozen name, else the current top).
  const refCard = (ref?: CardRef | null) =>
    ref?.card ?? (ref?.iid != null ? iidTop.get(ref.iid) : undefined);
  const who = (p: number) => (p === viewer ? t("play.event.you") : t("play.event.opp"));
  if ("LoopStopped" in ev) return { text: t("play.event.loopStopped", { player: who(ev.LoopStopped.player), repetitions: ev.LoopStopped.repetitions }) };

  if ("EffectActivated" in ev) {
    const e = ev.EffectActivated;
    const card = refName(e.source);
    const detailOrigin = referencedEffect(cards, e.effect_ref)?.origin;
    if (e.processing_label) {
      return { text: `${card} · ${labelText(e.processing_label, lang)}`, card: refCard(e.source), detail: referencedEffect(cards, e.effect_ref)?.text, detailOrigin };
    }
    // §16 prevent KEYWORD (Fragment/Evade/…): name the keyword and show its glossary reminder
    // as the detail — the generic "X's effect" line + full-card fallback was unattributable.
    if (e.prevent_kw) {
      const { name, reminder } = preventKwInfo(e.prevent_kw, t, lang);
      return { text: t("play.event.effectPrevented", { card, kw: name }), card: refCard(e.source), detail: reminder };
    }
    const heading = triggeredEffectHeading(referencedEffect(cards, e.effect_ref)?.heading, e.timing, t);
    const timing = heading ? `${lang.startsWith("en") ? " " : ""}${heading}` : timingLabel(e.timing, t);
    const detail = effectText(e, cards);
    // Granted boxes read "granted by X", not "inherited from X" — the donor gave the
    // effect via its own resolving effect; nothing of it is printed under the actor.
    // §4-3-5: a [Link Effect] comes from a LINK card — never worded as a digivolution source.
    if (e.invoked_from) {
      return { text: t("play.event.effectInvoked", { card, host: refName(e.invoked_from), timing }), card: refCard(e.source), detail, detailOrigin };
    }
    return e.granted && e.inherited_from
      ? { text: t("play.event.effectGranted", { card, host: refName(e.inherited_from), timing }), card: refCard(e.source), detail, detailOrigin }
      : e.link && e.inherited_from
        ? { text: t("play.event.effectLinked", { card, host: refName(e.inherited_from), timing }), card: refCard(e.source), detail, detailOrigin }
        : e.inherited_from
          ? { text: t("play.event.effectInherited", { card, host: refName(e.inherited_from), timing }), card: refCard(e.source), detail, detailOrigin }
          : { text: t("play.event.effectActivated", { card, timing }), card: refCard(e.source), detail, detailOrigin };
  }
  if ("EffectUnaffected" in ev)
    return {
      text: t("play.event.effectUnaffected", {
        card: refName(ev.EffectUnaffected.card),
        source: refName(ev.EffectUnaffected.source),
      }),
      card: refCard(ev.EffectUnaffected.card),
    };
  // §15-7-2: the "by X" content was not executed, so the processing after it did not happen.
  if ("ProcessingConditionUnmet" in ev)
    return {
      text: t("play.event.processingConditionUnmet", { card: refName(ev.ProcessingConditionUnmet.source) }),
      card: refCard(ev.ProcessingConditionUnmet.source),
    };
  // §8-1-2-6: a REQUIREMENT stopped holding after the Would window — not an unexecuted cost.
  if ("DigivolutionRequirementLost" in ev)
    return {
      text: t("play.event.digivolutionRequirementLost", {
        card: refName(ev.DigivolutionRequirementLost.source),
        into: refName(ev.DigivolutionRequirementLost.card),
      }),
      card: refCard(ev.DigivolutionRequirementLost.source),
    };
  // §15-7-5: the "by X" content WAS executed and the processing after it did nothing.
  if ("PaidForNothing" in ev)
    return {
      text: t("play.event.paidForNothing", { card: refName(ev.PaidForNothing.source) }),
      card: refCard(ev.PaidForNothing.source),
    };
  // Played/Digivolved are folded into the GameLog headline for a play/digivolve ACTION, but an
  // EFFECT-driven one (inside some other action) stays as a sub-line, rendered here.
  if ("Played" in ev)
    return { text: t("play.event.played", { card: refName(ev.Played.card) }), card: refCard(ev.Played.card) };
  if ("Digivolved" in ev) {
    const d = ev.Digivolved;
    return d.from
      ? { text: t("play.event.digivolvedFrom", { from: name(d.from), card: refName(d.card) }), card: refCard(d.card) }
      : { text: t("play.event.digivolved", { card: refName(d.card) }), card: refCard(d.card) };
  }
  if ("DigivolutionAdded" in ev) {
    const a = ev.DigivolutionAdded;
    const host = refName(a.host);
    // §4-3-2/§4-8: only a card under a DIGIMON is a digivolution card. Under a Tamer the same
    // placement is a card "under this card" (BT25-088), so the host's type picks the sentence.
    const dv = underCardsAreDigivolution(cards[refCard(a.host) ?? ""]);
    if (a.from && a.card.card) {
      return {
        text: t(dv ? "play.event.digivolutionAddedFrom" : "play.event.underAddedFrom", {
          host,
          card: refName(a.card),
          from: refName(a.from),
        }),
        card: refCard(a.card),
      };
    }
    return a.card.card
      ? {
          text: t(dv ? "play.event.digivolutionAdded" : "play.event.underAdded", {
            host,
            card: refName(a.card),
          }),
          card: refCard(a.card),
        }
      : { text: t(dv ? "play.event.digivolutionAddedHidden" : "play.event.underAddedHidden", { host }) };
  }
  if ("Drew" in ev) return { text: t("play.event.drew", { who: who(ev.Drew.player), n: ev.Drew.n }) };
  if ("TurnEndBeforeUnsuspend" in ev) return { text: t("play.event.turnEndBeforeUnsuspend") };
  if ("TurnEndPostponed" in ev) return { text: t("play.event.turnEndPostponed") };
  if ("MemoryChanged" in ev) return { text: t("play.event.memoryChanged", { to: ev.MemoryChanged.to }) };
  if ("Deleted" in ev)
    // WHY it died matters (a battle loss after a block reads as a mystery otherwise) — and
    // WHOSE effect: a bare "(by an effect)" gets misread as the victim's own effect firing.
    return {
      text:
        t("play.event.deleted", { card: refName(ev.Deleted.card) }) +
        (ev.Deleted.by && ev.Deleted.cause === "Effect"
          ? t("play.deleteCause.EffectBy", { card: name(ev.Deleted.by) })
          : t(`play.deleteCause.${ev.Deleted.cause}`, { defaultValue: "" })),
      card: refCard(ev.Deleted.card),
    };
  if ("DpChanged" in ev)
    return {
      text: ev.DpChanged.to === null
        ? t("play.event.dpAbsent", { card: refName(ev.DpChanged.card) })
        : t("play.event.dpChanged", { card: refName(ev.DpChanged.card), to: ev.DpChanged.to }),
      card: refCard(ev.DpChanged.card),
    };
  if ("SuspendChanged" in ev)
    return {
      text: t(ev.SuspendChanged.suspended ? "play.event.suspended" : "play.event.unsuspended", {
        card: refName(ev.SuspendChanged.card),
      }),
      card: refCard(ev.SuspendChanged.card),
    };
  if ("LeftField" in ev)
    return {
      text: t("play.event.leftField", { card: refName(ev.LeftField.card), zone: zoneLabel(ev.LeftField.to, t) }) +
        (ev.LeftField.reason ? t("play.leaveReason.suffix", { reason: t(`play.leaveReason.${ev.LeftField.reason}`) }) : ""),
      detail: ev.LeftField.reason === "OptionOnTop" ? "§17-1-3-2-2" : ev.LeftField.reason === "DigimonWithoutDp" ? "§17-1-3-2-1" : ev.LeftField.reason === "FaceDown" ? "§17-1-3-2-4" : undefined,
      card: refCard(ev.LeftField.card),
    };
  if ("KeywordChanged" in ev)
    return {
      text: t("play.event.keywordChanged", { card: refName(ev.KeywordChanged.card), keyword: keywordLabel(ev.KeywordChanged.keyword, t) }),
      card: refCard(ev.KeywordChanged.card),
    };
  if ("KeywordActivated" in ev) {
    const k = ev.KeywordActivated;
    const keyword = keywordLabel(k.keyword, t);
    // An inherited keyword (＜Decode＞ under an Omnimon) names its source card, mirroring
    // effectInherited — otherwise the log read "Omnimon activated ＜Decode＞" with no hint the
    // keyword came from a digivolution source.
    return k.inherited_from
      ? { text: t("play.event.keywordInherited", { card: refName(k.card), host: refName(k.inherited_from), keyword }), card: refCard(k.card) }
      : { text: t("play.event.keywordActivated", { card: refName(k.card), keyword }), card: refCard(k.card) };
  }
  if ("Restricted" in ev)
    return {
      text: t("play.event.restricted", { card: refName(ev.Restricted.card), restriction: restrictionLabel(ev.Restricted.restriction, t) }),
      card: refCard(ev.Restricted.card),
    };
  if ("AttackDeclared" in ev) {
    const a = ev.AttackDeclared;
    const target = a.target ? refName(a.target) : t("play.target.player");
    // A switched re-announcement carries the in-flight attack's NEW target — logged as a
    // target update, not a second "attacks" line.
    const key = a.switched ? "play.event.attackSwitched" : a.by_blitz ? "play.event.attackDeclaredBlitz" : "play.event.attackDeclared";
    return { text: t(key, { card: refName(a.attacker), target }), card: refCard(a.attacker) };
  }
  if ("Blocked" in ev)
    return {
      text: t("play.event.blocked", { attacker: refName(ev.Blocked.attacker), blocker: refName(ev.Blocked.blocker) }),
      card: refCard(ev.Blocked.blocker),
    };
  if ("BattleByEffect" in ev)
    return {
      text: t(ev.BattleByEffect.comparison === "DigivolutionCards" ? "play.event.battleByDigivolutionCards" : "play.event.battleByEffect", { attacker: refName(ev.BattleByEffect.attacker), target: refName(ev.BattleByEffect.target) }),
      card: refCard(ev.BattleByEffect.attacker),
    };
  if ("SecurityCardPubliclyRevealed" in ev || "RevealedSecurityReturnedFaceDown" in ev) {
    const reveal = "SecurityCardPubliclyRevealed" in ev;
    const r = "SecurityCardPubliclyRevealed" in ev ? ev.SecurityCardPubliclyRevealed : ev.RevealedSecurityReturnedFaceDown;
    return { text: t(reveal ? "play.event.securityCardPubliclyRevealed" : "play.event.revealedSecurityReturnedFaceDown", { who: who(reveal ? r.controller : r.player), owner: who(r.player), card: refName(r.card) }), card: refCard(r.card) };
  }
  if ("SecurityChecked" in ev)
    return { text: t("play.event.securityChecked", { card: refName(ev.SecurityChecked.revealed) }), card: refCard(ev.SecurityChecked.revealed) };
  if ("CardsInspected" in ev) {
    const r = ev.CardsInspected;
    const cards = r.cards.filter((card): card is string => card !== null);
    return { text: t(cards.length ? "play.event.inspectedNamed" : "play.event.inspected", {
      who: who(r.viewer), owner: t(r.player === viewer ? "play.dpCause.you" : "play.dpCause.opponent"), zone: zoneLabel(r.zone === "Deck" ? "DeckTop" : r.zone, t),
      n: r.cards.length, cards: cards.map(name).join(t("common.listSeparator")),
    }) };
  }
  if ("Revealed" in ev) {
    const r = ev.Revealed;
    return {
      text: t("play.event.revealed", { who: who(r.player), cards: r.cards.map((c) => name(c)).join(t("common.listSeparator")) }),
    };
  }
  if ("CardDeclared" in ev) {
    const r = ev.CardDeclared;
    return {
      text: t("play.event.cardDeclared", { who: who(r.player), card: name(r.card), zone: zoneLabel(r.from, t) }),
      card: r.card,
    };
  }
  if ("StackTrashed" in ev) {
    const s = ev.StackTrashed;
    if (s.de_digivolve) {
      // The peel chain: old top → … → settled new top (the trashed cards are already in
      // peel order; a face-down/unknown new top just ends the chain at the last trashed).
      const chain = [...s.cards.map((c) => name(c)), ...(s.card.card ? [refName(s.card)] : [])];
      return {
        text: t("play.event.deDigivolved", { n: s.cards.length, chain: chain.join(" → ") }),
        card: refCard(s.card),
      };
    }
    return {
      text: t("play.event.stackTrashed", {
        card: refName(s.card),
        cards: s.cards.map((c) => name(c)).join(t("common.listSeparator")),
      }),
      card: refCard(s.card),
    };
  }
  if ("DeDigivolveNoEffect" in ev) {
    const d = ev.DeDigivolveNoEffect;
    return {
      text: t("play.event.deDigivolveNoEffect", { card: refName(d.card) }),
      card: refCard(d.card),
    };
  }
  if ("SecurityDpModified" in ev) {
    const sd = ev.SecurityDpModified;
    return {
      text: t("play.event.securityDpModified", {
        who: who(sd.player),
        delta: (sd.delta >= 0 ? "+" : "") + sd.delta,
      }),
    };
  }
  if ("SecurityShuffled" in ev) {
    return { text: t("play.event.securityShuffled", { who: who(ev.SecurityShuffled.player) }) };
  }
  if ("SecurityRevealedAll" in ev) {
    const r = ev.SecurityRevealedAll;
    return {
      text: t("play.event.securityRevealedAll", {
        who: who(r.player),
        cards: r.cards.map((c) => name(c)).join(t("common.listSeparator")),
      }),
    };
  }
  if ("SecurityCardFlippedFaceUp" in ev) {
    const s = ev.SecurityCardFlippedFaceUp;
    return {
      text: t("play.event.securityFlippedFaceUp", { who: who(s.player), card: refName(s.card) }),
      card: refCard(s.card),
    };
  }
  if ("SecurityCardFlippedFaceDown" in ev) {
    const s = ev.SecurityCardFlippedFaceDown;
    return {
      text: t("play.event.securityFlippedFaceDown", { who: who(s.player), card: refName(s.card) }),
      card: refCard(s.card),
    };
  }
  if ("LinkAdded" in ev) {
    const l = ev.LinkAdded;
    return {
      text: t("play.event.linkAdded", { host: refName(l.host), card: refName(l.card) }),
      card: refCard(l.card),
    };
  }
  // M1 (BT11-043 KingSukamon): a Digimon's original card info was overridden. Build the
  // change description from whichever facts are present (name / colours / DP).
  if ("CardInfoChanged" in ev) {
    const ci = ev.CardInfoChanged;
    const parts: string[] = [];
    // Both payloads are ENGINE IDENTIFIERS — the English card name the engine matches on,
    // and the `Color` enum's variant names. The chip in the inspector translates them; this line is
    // the other surface the same event reaches, and it printed 「卡名 → Sukamon・顏色 → White」 to
    // players in every language until it did the same.
    if (ci.name != null) parts.push(t("play.event.cardInfoName", { name: renamedTo(ci.name, lang) }));
    if (ci.colors && ci.colors.length > 0)
      parts.push(
        t("play.event.cardInfoColors", {
          colors: ci.colors
            .map((c) => t(`color.${c.toLowerCase()}`, { defaultValue: c }))
            .join(t("common.listSeparator")),
        }),
      );
    if (ci.dp != null) parts.push(t("play.event.cardInfoDp", { dp: ci.dp }));
    return {
      text: t("play.event.cardInfoChanged", {
        card: refName(ci.card),
        changes: parts.join(t("common.listSeparator")),
      }),
      card: refCard(ci.card),
    };
  }
  if ("SecurityCardMoved" in ev) {
    const m = ev.SecurityCardMoved;
    return {
      text: t("play.event.movedCards", {
        who: who(m.player),
        cards: name(m.card),
        from: zoneLabel("Security", t),
        to: zoneLabel(m.to, t),
      }),
    };
  }
  // Forward-compat guard: an event variant this build doesn't know yet (the backend may
  // be ahead, e.g. mid-rollout) must DEGRADE to a generic line — never crash the table.
  if (!("Moved" in ev) || ev.Moved == null) {
    return { text: t("play.event.unknown", { kind: Object.keys(ev)[0] ?? "?" }) };
  }
  const m = ev.Moved;
  const known = m.cards.filter((c): c is string => c != null);
  return known.length > 0
    ? {
        text: t("play.event.movedCards", {
          who: who(m.player),
          cards: known.map((c) => name(c)).join(t("common.listSeparator")),
          from: zoneLabel(m.from, t),
          to: zoneLabel(m.to, t),
        }),
      }
    : { text: t("play.event.moved", { who: who(m.player), n: m.cards.length, from: zoneLabel(m.from, t), to: zoneLabel(m.to, t) }) };
}

/** The headline line of one game-log entry: who did what. Distinct from [`describeAction`]
 * (which labels a *legal* action button from the viewer's CURRENT hand): a log entry is
 * historical, so a hand index no longer resolves to a card — hand-played actions show the
 * verb only, while on-field targets (attack/digivolve/link/activate) are named via the
 * current `iidTop` (falling back to `#iid` once gone). `action == null` is the game opening.
 * The detail (which card's effect resolved, draws, deletions…) lives in the child
 * [`describeEvent`] lines under it. */
export function describeLogAction(
  action: Action | null | undefined,
  actor: number,
  opts: {
    cards: CardMap;
    iidTop: Map<number, string>;
    viewer: number;
    t: TFunction;
    events?: ClientEvent[];
    /** Seat-indexed member display names (online,); falls back to You/Opponent. */
    names?: Record<number, string>;
  },
): EventLine {
  const { cards, iidTop, viewer, t, events, names } = opts;
  const who = names?.[actor] || (actor === viewer ? t("play.event.you") : t("play.event.opp"));
  const iidName = (id: number) => {
    const top = iidTop.get(id);
    return top ? cardName(cards, top) : `#${id}`;
  };
  const refName = (ref?: CardRef | null) => (ref?.card ? cardName(cards, ref.card) : ref?.iid != null ? iidName(ref.iid) : "?");
  const refCard = (ref?: CardRef | null) => ref?.card ?? (ref?.iid != null ? iidTop.get(ref.iid) : undefined);

  if (action == null) return { text: t("play.log.gameStart") };
  if (action === "AdvancePhase") return { text: t("play.log.advancePhase", { who }) };
  if (action === "Pass") return { text: t("play.log.pass", { who }) };
  // The system turn-opening step — the new turn's unsuspend/draw/breeding facts
  // nest under it, attributed to the OPENED turn's player (not whoever ended the turn).
  if (action === "OpenTurn") return { text: t("play.log.turnStart", { who }) };
  const cardAction = "PlayFromHand" in action || "Assembly" in action || "DigiXros" in action ||
    "Digivolve" in action || "BurstDigivolve" in action || "AppFusion" in action ||
    "DnaDigivolve" in action || "Link" in action || "UseOption" in action;
  const declared = events?.find(event => "CardDeclared" in event);
  let actionFacts = events;
  if (cardAction && declared) {
    actionFacts = [];
    // Child processing cannot prove that the outer declaration entered play.
    for (const event of (events ?? []).slice((events ?? []).indexOf(declared) + 1)) {
      if ("CardDeclared" in event) break;
      if ("EffectActivated" in event) {
        if ("UseOption" in action && event.EffectActivated.source.card === declared.CardDeclared.card &&
            event.EffectActivated.source.iid == null && event.EffectActivated.timing === "Main") actionFacts.push(event);
        break;
      }
      const placed = "Played" in event ? event.Played.card : "Digivolved" in event ? event.Digivolved.card :
        "LinkAdded" in event ? event.LinkAdded.card : null;
      if (placed) {
        if (placed.card === declared.CardDeclared.card) actionFacts.push(event);
        break;
      }
    }
  }
  const played = actionFacts?.find(event => "Played" in event);
  const digivolved = actionFacts?.find(event => "Digivolved" in event);
  const linked = actionFacts?.find(event => "LinkAdded" in event);
  const effectEv = actionFacts?.find(event => "EffectActivated" in event);
  const attackEv = events?.find(event => "AttackDeclared" in event);
  // Digivolve family: name the card digivolved FROM → INTO from the Digivolved event.
  if (
    digivolved &&
    ("Digivolve" in action || "BurstDigivolve" in action || "AppFusion" in action || "DnaDigivolve" in action)
  ) {
    const d = digivolved.Digivolved;
    const into = refName(d.card);
    return d.from
      ? { text: t("play.log.digivolveFrom", { who, from: cardName(cards, d.from), card: into }), card: refCard(d.card), foldEvent: digivolved }
      : { text: t("play.log.digivolve", { who, card: into }), card: refCard(d.card), foldEvent: digivolved };
  }
  // Hand plays, effect-driven plays, DigiXros and Assembly all carry a Played event — name the card.
  if (played && ("PlayFromHand" in action || "DigiXros" in action || "Assembly" in action))
    return { text: t("play.log.playNamed", { who, card: refName(played.Played.card) }), card: refCard(played.Played.card), foldEvent: played };
  if (declared && cardAction && !played && !digivolved && !linked && !("UseOption" in action && effectEv)) {
    const r = declared.CardDeclared;
    const owner = names?.[r.player] || t(r.player === viewer ? "play.event.you" : "play.event.opp");
    return { text: t("play.event.cardDeclared", { who: owner, zone: zoneLabel(r.from, t), card: cardName(cards, r.card) }), card: r.card };
  }
  if ("PlayFromHand" in action || "Assembly" in action) return { text: t("play.log.play", { who }) };
  if (effectEv && "UseOption" in action)
    return {
      text: t("play.log.useOptionNamed", { who, card: refName(effectEv.EffectActivated.source) }),
      card: refCard(effectEv.EffectActivated.source),
      foldEvent: effectEv,
    };
  if ("UseOption" in action) return { text: t("play.log.useOption", { who }) };
  if ("DigiXros" in action) return { text: t("play.log.digixros", { who }) };
  // An activation that produced NO facts (condition false / declined gate / empty candidates)
  // still logs — the action happened — but says so, instead of reading as a broken entry.
  const noEff = (events?.every(event => "CardDeclared" in event) ?? true) ? t("play.log.noEffect") : "";
  if ("ActivateMain" in action)
    return {
      text: t("play.log.activate", { who, card: iidName(action.ActivateMain.iid) }) + noEff,
      card: iidTop.get(action.ActivateMain.iid),
    };
  // M7: a hand Digimon's [Hand][Main] — the activating card already left the hand, so
  // name it from the EffectActivated event (like UseOption), falling back to the generic label.
  if ("ActivateHandMain" in action)
    return {
      text:
        t("play.log.activate", {
          who,
          card: effectEv ? refName(effectEv.EffectActivated.source) : t("play.act.unknown"),
        }) + noEff,
      card: effectEv ? refCard(effectEv.EffectActivated.source) : undefined,
    };
  // M13: a {Trash}[Main] — no field instance either, same EffectActivated naming.
  if ("ActivateTrashMain" in action)
    return {
      text:
        t("play.log.activate", {
          who,
          card: effectEv ? refName(effectEv.EffectActivated.source) : t("play.act.unknown"),
        }) + noEff,
      card: effectEv ? refCard(effectEv.EffectActivated.source) : undefined,
    };
  if ("Digivolve" in action)
    return {
      text: t("play.log.digivolve", { who, card: iidName(action.Digivolve.target) }),
      card: iidTop.get(action.Digivolve.target),
    };
  if ("BurstDigivolve" in action)
    return {
      text: t("play.log.digivolve", { who, card: iidName(action.BurstDigivolve.target) }),
      card: iidTop.get(action.BurstDigivolve.target),
    };
  if ("AppFusion" in action)
    return {
      text: t("play.log.digivolve", { who, card: iidName(action.AppFusion.target) }),
      card: iidTop.get(action.AppFusion.target),
    };
  if ("DnaDigivolve" in action)
    return { text: t("play.log.dna", { who, cards: action.DnaDigivolve.sources.map(iidName).join(" + ") }) };
  if ("Link" in action)
    return {
      text: t("play.log.link", { who, card: linked ? refName(linked.LinkAdded.host) : iidName(action.Link.target) }),
      card: linked ? refCard(linked.LinkAdded.host) : iidTop.get(action.Link.target),
    };
  if ("Attack" in action) {
    // Prefer the frozen names on the AttackDeclared event over the current board.
    const ad = attackEv?.AttackDeclared;
    const attacker = ad ? refName(ad.attacker) : iidName(action.Attack.attacker);
    const target = ad
      ? ad.target
        ? refName(ad.target)
        : t("play.target.player")
      : action.Attack.target === "Player"
        ? t("play.target.player")
        : iidName(action.Attack.target.Digimon);
    return {
      text: t("play.log.attack", { who, card: attacker, target }),
      card: ad ? refCard(ad.attacker) : iidTop.get(action.Attack.attacker),
      foldEvent: attackEv,
    };
  }
  return { text: t("play.log.unknown", { who }) };
}

/** A pick's card-authored prompt (mirrors engine `PromptText`): pick the active language's field
 * directly — NOT i18n, the engine already authored all four languages. */
export function labelText(label: PromptText, lang: string): string {
  const key = lang === "ja" ? "ja" : lang === "zh-Hant" ? "zh_hant" : lang === "zh-Hans" ? "zh_hans" : "en";
  return label[key] || label.en;
}
