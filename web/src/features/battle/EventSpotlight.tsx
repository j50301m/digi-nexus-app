import { reductionSummary } from "./DpExplanation";
import { referencedEffect, triggeredEffectHeading } from "./effectReference";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { TextOrigin, ClientEvent, EffectTiming, PlayerView } from "../../types";
import CardImg from "./CardImg";
import EffectText from "../../components/EffectText";
import { cardName, describeEvent, labelText, keywordLabel, preventKwInfo, type CardMap } from "./format";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";
import { trace } from "./presentationTrace";
import type { AttackKeyword, PresentationCue } from "./presentationPlan";

/** How long a SHOWN spotlight holds — its read window AND its on-screen lifetime,
 * as ONE timer (the old design kept a separate, longer visual dismiss that was still up when
 * the next cut-in fired — the "顯示很久/不連貫" complaint). Content-scaled: a name-only popup
 * dismisses sooner than one carrying a sliced effect box / deletion list. Divided by the replay
 * speed factor so 2× actually paces 2×. */
const SPOTLIGHT_HOLD_PLAIN_MS = 1200;
// ~2s for a sliced effect box / deletion list: enough to read a few lines, without dragging the
// beat before the phase cut-in that now follows it.
const SPOTLIGHT_HOLD_RICH_MS = 2000;
/** The gap between taking the panel down and letting the board move.
 *
 * `.spot-layer` sits over the middle of the table, so for the whole hold it covers the very cards
 * the effect is about to move. Reporting completion in the same frame the panel is removed means
 * the next cue's ghosts launch in that frame too: the card is replaced by its ghost before anyone
 * can see it again, and what the player watches is a panel vanishing and something already in
 * flight appearing from nowhere. The card must be visible, at rest, in between — that is the only
 * thing this pause buys, so it only has to be long enough to register. */
const BOARD_REVEAL_MS = 260;

type Side = "you" | "opp" | null;

/** Cap on how many cards one reveal contributes. Matches the row's own render cap below: a
 *  larger number here would be a lie, since the extra cards would be sliced off with nothing on
 *  screen to say so — and a reveal is exactly the moment a player counts what came up. */
/** How many spotlight tiles fit in one readable row. */
const SPOT_ROW_CAP = 3;

interface Spot {
  card: string;
  text: string;
  side: Side;
  /** The activated box's coarse timing — the chip beside the caption. */
  timing?: EffectTiming | null;
  heading?: string;
  provenance?: string;
  /** The activated box's SLICED text (never the full card — a transient popup
   * shows nothing when no safe slice exists; the log/inspector carry the whole card). */
  boxText?: string | null;
  boxOrigin?: TextOrigin | null;
}

interface EventSpotlightProps {
  job?: Extract<PresentationCue, { kind: "spotlight" }> | null;
  onComplete: (id: number) => void;
  cards: CardMap;
  view: PlayerView;
  /** Replay playback factor — the hold scales with it so 2× actually paces 2×. */
  speed?: number;
}

export type { AttackKeyword };

/** The cards worth surfacing from one resolution step: an effect activating, or a security
 * card revealed in a check. `side` tints the spotlight by owner — both events carry the owning
 * player authoritatively (`EffectActivated.owner`, `SecurityChecked.player`), so off-board
 * sources (security / option cards with no field iid) still tint correctly. */
function notable(
  events: ClientEvent[],
  cards: CardMap,
  t: TFunction,
  lang: string,
  viewer: number,
): Spot[] {
  const out: Spot[] = [];
  for (const ev of events) {
    if ("EffectActivated" in ev) {
      const ea = ev.EffectActivated;
      if (ea.source.card) {
        const side: Side = ea.owner === viewer ? "you" : "opp";
        if (ea.processing_label) {
          out.push({
            card: ea.source.card,
            text: `${cardName(cards, ea.source.card)} · ${labelText(ea.processing_label, lang)}`,
            side,
            timing: ea.timing,
            provenance: ea.effect_ref ? t("play.decision.processingFrom", { card: cardName(cards, ea.effect_ref.card) }) : undefined,
            boxText: referencedEffect(cards, ea.effect_ref)?.text ?? null,
            boxOrigin: referencedEffect(cards, ea.effect_ref)?.origin,
          });
          continue;
        }
        // §16 prevent KEYWORD (Fragment/Evade/…): name the keyword + show its glossary reminder.
        // These keywords have no printed box, so the timing-crop below would surface nothing.
        if (ea.prevent_kw) {
          const { name, reminder } = preventKwInfo(ea.prevent_kw, t, lang);
          out.push({
            card: ea.source.card,
            text: t("play.event.effectPrevented", { card: cardName(cards, ea.source.card), kw: name }),
            side,
            // The caption already reads "prevented ... with ＜kw＞" — a redundant "Prevent" timing
            // chip beside it just clutters; drop it (the reminder box carries the mechanics).
            timing: null,
            boxText: reminder ?? null,
          });
          continue;
        }
        const granted = ea.granted ?? false;
        const donor = ea.inherited_from?.card ?? null;
        const invoked = ea.invoked_from?.card;
        const boxText = referencedEffect(cards, ea.effect_ref)?.text ?? null;
        out.push({
          card: ea.source.card,
          text: t("play.spotlight.effect", { card: cardName(cards, ea.source.card) }),
          side,
          timing: ea.timing,
          heading: triggeredEffectHeading(referencedEffect(cards, ea.effect_ref)?.heading, ea.timing, t),
          provenance: invoked
            ? t("play.decision.invokedFrom", { card: cardName(cards, invoked) })
            : donor
              ? t(granted ? "play.decision.pendingGrantedBy" : ea.link ? "play.decision.linkedFrom" : "play.decision.inheritedFrom", { card: cardName(cards, donor) })
              : undefined,
          boxText,
          boxOrigin: referencedEffect(cards, ea.effect_ref)?.origin,
        });
      }
    } else if ("EffectUnaffected" in ev) {
      const unaffected = ev.EffectUnaffected;
      if (unaffected.card.card) {
        out.push({
          card: unaffected.card.card,
          text: t("play.event.effectUnaffected", {
            card: cardName(cards, unaffected.card.card),
            source: cardName(cards, unaffected.source.card ?? undefined),
          }),
          side: null,
          boxText: cards[unaffected.card.card]?.effect ?? null,
          boxOrigin: cards[unaffected.card.card]?.text_origins?.effect,
        });
      }
    } else if ("ProcessingConditionUnmet" in ev) {
      // §15-7-2: the "by X" content was not executed, so nothing printed after it happened. Same
      // presentation as the "unaffected" line — the source card, with the sentence that says why
      // the benefit never came. Tinted by owner (the engine names it), so the player reads it as
      // their own effect falling through rather than as something done to them.
      const unmet = ev.ProcessingConditionUnmet;
      if (unmet.source.card) {
        out.push({
          card: unmet.source.card,
          text: t("play.event.processingConditionUnmet", { card: cardName(cards, unmet.source.card) }),
          side: unmet.owner === viewer ? "you" : "opp",
          // No box: this card's own activation was spotlit a beat earlier with its box, and the
          // line is about a cost that did not go through, not about more printed text to read.
          boxText: null,
        });
      }
    } else if ("DigivolutionRequirementLost" in ev) {
      // §8-1-2-6: the line the player chose stopped holding on the board the Would window left,
      // so the card went back. Shown on the EFFECT that tried, like the two lines above.
      const lost = ev.DigivolutionRequirementLost;
      if (lost.source.card) {
        out.push({
          card: lost.source.card,
          text: t("play.event.digivolutionRequirementLost", {
            card: cardName(cards, lost.source.card),
            into: cardName(cards, lost.card.card ?? undefined),
          }),
          side: lost.owner === viewer ? "you" : "opp",
          boxText: null,
        });
      }
    } else if ("PaidForNothing" in ev) {
      // §15-7-5: the mirror of the line above — the "by X" content WAS executed and what follows
      // it did nothing. Same presentation, because the player's question is the same one ("why did
      // nothing happen?") and only the answer differs.
      const paid = ev.PaidForNothing;
      if (paid.source.card) {
        out.push({
          card: paid.source.card,
          text: t("play.event.paidForNothing", { card: cardName(cards, paid.source.card) }),
          side: paid.owner === viewer ? "you" : "opp",
          boxText: null,
        });
      }
    } else if ("SecurityCardPubliclyRevealed" in ev || "RevealedSecurityReturnedFaceDown" in ev) {
      const r = "SecurityCardPubliclyRevealed" in ev ? ev.SecurityCardPubliclyRevealed : ev.RevealedSecurityReturnedFaceDown;
      if (r.card.card) out.push({
        card: r.card.card,
        text: describeEvent(ev, { cards, iidTop: new Map(), viewer, t, lang }).text,
        side: r.player === viewer ? "you" : "opp",
        boxText: null,
      });
    } else if ("Revealed" in ev) {
      // One spot per card, so the row IS the reveal: the player counts what was turned up and
      // reads each face. Capped — a mass reveal would otherwise fill the screen with popups,
      // and the log still carries the full list.
      for (const card of ev.Revealed.cards) {
        out.push({
          card,
          text: t("play.spotlight.revealed", { card: cardName(cards, card) }),
          side: ev.Revealed.player === viewer ? "you" : "opp",
          boxText: null,
        });
      }
    } else if ("Deleted" in ev && ev.Deleted.cause === "DpZero") {
      // A Digimon reduced to 0 DP is deleted by the rules, not by an effect that announced
      // itself — so this is the only thing that tells the player what happened to it. Name the
      // cards that did the reducing when the engine could attribute them (several is normal:
      // two debuffs can add up, and blaming whichever one crossed the line would be a guess).
      const del = ev.Deleted;
      // Two copies of the same card both shaving DP off one target are two entries but one
      // name — listing it twice reads as a rendering fault, not as "two sources".
      const blame = [...new Set((del.by_cards ?? []).map((c) => cardName(cards, c)))];
      if (del.card.card) {
        out.push({
          card: del.card.card,
          text:
            del.dp_explanation || blame.length === 0
              ? t("play.spotlight.dpZero", { card: cardName(cards, del.card.card) })
              : t("play.spotlight.dpZeroBy", {
                  card: cardName(cards, del.card.card),
                  source: blame.join(t("play.spotlight.causeJoin")),
                }),
          side: null,
          boxText: del.dp_explanation?.reductions.map(r => reductionSummary(r, cards, t, viewer)).join("\n"),
        });
      }
    } else if ("SecurityChecked" in ev) {
      const sc = ev.SecurityChecked;
      if (sc.revealed.card) {
        out.push({ card: sc.revealed.card, text: t("play.spotlight.securityReveal"), side: sc.player === viewer ? "you" : "opp" });
      }
    }
  }
  return out;
}

/** A transient, non-blocking popup that spotlights the notable cards of the last resolution
 * step (effect activations, revealed security) with their art — so they are seen, not just
 * logged. Auto-dismisses; click to clear. `nonce` re-triggers it per step. */
export default function EventSpotlight({
  job,
  onComplete,
  cards,
  view,
  speed,
}: EventSpotlightProps) {
  const { t, i18n } = useTranslation();
  const reduced = usePrefersReducedMotion();
  const spd = Math.max(speed ?? 1, 0.25);
  const [visible, setVisible] = useState(false);
  let spots = job ? notable(job.events, cards, t, i18n.language, view.viewer) : [];
  if (job?.keyword) {
    const event = job.keyword;
    const card = event.card.card;
    const key = typeof event.keyword === "string" ? event.keyword : "SecurityAttack";
    spots = card ? [{
      card, side: null,
      text: t("play.event.keywordActivated", { card: cardName(cards, card), keyword: keywordLabel(event.keyword, t) }),
      boxText: preventKwInfo(key, t, i18n.language).reminder ?? null,
    }] : [];
  }
  const killed = job && !job.keyword ? job.events
    .filter((e): e is Extract<ClientEvent, { Deleted: unknown }> => "Deleted" in e && e.Deleted.cause !== "DpZero")
    .map(e => e.Deleted.card.card ? cardName(cards, e.Deleted.card.card) : null)
    .filter((name): name is string => name != null) : [];
  const holdTimer = useRef<number | null>(null);
  const activeJob = useRef<number | null>(null);
  const onCompleteRef = useRef(onComplete);
  onCompleteRef.current = onComplete;
  const revealTimer = useRef<number | null>(null);
  useEffect(
    () => () => {
      if (revealTimer.current != null) window.clearTimeout(revealTimer.current);
    },
    [],
  );
  const clearVisible = () => {
    if (holdTimer.current != null) window.clearTimeout(holdTimer.current);
    holdTimer.current = null;
    // The reveal timer too. Left armed, a `reduced` flip during the reveal wait re-runs the
    // effect below, which re-adopts the job id `clear()` had already nulled and completes it a
    // second time when the stale timer lands. Harmless only because the runner's `complete` is
    // idempotent — which is a guard to lean on, not a reason to leak.
    if (revealTimer.current != null) window.clearTimeout(revealTimer.current);
    revealTimer.current = null;
    setVisible(false);
  };
  const clear = () => {
    clearVisible();
    const id = activeJob.current;
    activeJob.current = null;
    if (id == null) return;
    // Panel down first, board moves after — see BOARD_REVEAL_MS. Reduced motion has no ghosts to
    // wait for and no covered board to reveal, so it reports at once.
    if (reduced) {
      onCompleteRef.current(id);
      return;
    }
    trace("spot", `panel down #${id}, board visible for ${Math.round(BOARD_REVEAL_MS / spd)}ms`);
    revealTimer.current = window.setTimeout(() => {
      revealTimer.current = null;
      onCompleteRef.current(id);
    }, BOARD_REVEAL_MS / spd);
  };

  useLayoutEffect(() => {
    clearVisible();
    activeJob.current = null;
    if (!job) return;
    activeJob.current = job.id;
    if (reduced) {
      clear();
      return;
    }
    if (spots.length === 0) {
      clear();
      return;
    }
    const rich = !job.keyword && (killed.length > 0 || spots.some(spot => spot.boxText));
    const hold = (rich ? SPOTLIGHT_HOLD_RICH_MS : SPOTLIGHT_HOLD_PLAIN_MS) / spd;
    setVisible(true);
    holdTimer.current = window.setTimeout(clear, hold);
  }, [job?.id, reduced]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(
    () => () => {
      if (holdTimer.current != null) window.clearTimeout(holdTimer.current);
      if (revealTimer.current != null) window.clearTimeout(revealTimer.current);
      activeJob.current = null;
    },
    [],
  );

  // Colour the whole popup by the first notable card's side (neutral accent if unknown).
  const side = spots.find((s) => s.side)?.side ?? null;

  // The aria-live region stays mounted (screen readers only track regions present at load);
  // only its contents are conditional.
  return (
    <div className="spot-layer" aria-live="polite" aria-atomic="true">
      {visible && spots.length > 0 && (
        <button
          type="button"
          className={`spot ${side ? `spot--${side}` : ""}`}
          onClick={clear}
          title={t("play.inspect.close")}
        >
          <span className="spot-row">
            {spots.slice(0, SPOT_ROW_CAP).map((s, i) => (
              <span key={i} className={`spot-card ${s.boxText ? "spot-card--rich" : ""}`}>
                <span className="spot-art">
                  <CardImg number={s.card} cards={cards} cover className="h-full w-full" />
                </span>
                <span className="spot-cap">
                  {s.text}
                  {s.provenance && <span className="block text-sm font-normal text-fg-muted">{s.provenance}</span>}
                  {(s.heading || s.timing) && <span className="dlg-tag">{s.heading || t(`play.timing.${s.timing}`)}</span>}
                </span>
                {s.boxText && (
                  <span className="spot-eff">
                    {/* Inside the spotlight's dismiss <button> — no nested glossary buttons. */}
                    <EffectText text={s.boxText} origin={s.boxOrigin} interactive={false} />
                  </span>
                )}
              </span>
            ))}
          </span>
          {/* The row holds SPOT_ROW_CAP tiles; a bigger reveal would otherwise drop the rest with
              nothing on screen to say so, and counting what came up is the point of a reveal. */}
          {spots.length > SPOT_ROW_CAP && (
            <span className="spot-kill">
              {t("play.spotlight.andMore", { count: spots.length - SPOT_ROW_CAP })}
            </span>
          )}
          {killed.length > 0 && (
            <span className="spot-kill">
              {t("play.spotlight.deleted", { names: killed.join(t("common.listSeparator")) })}
            </span>
          )}
        </button>
      )}
    </div>
  );
}
