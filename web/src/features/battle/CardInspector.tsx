import EffectSourceDetails, { effectExpiryText } from "./EffectSourceDetails";
import { referencedEffect } from "./effectReference";
import CardRevisionNote from "../../components/CardRevisionNote";
import type { ProtectedSource, PromptText } from "../../types";
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { renamedTo } from "../../lib/card-name-override";
import type { TFunction } from "i18next";
import type { Action, CardDisplay, InstanceView, ModifierView, PlayerView, SecurityFaceUp, StackSlotView } from "../../types";
import CardImg from "./CardImg";
import EffectText from "../../components/EffectText";
import ZoomableImage from "../../components/ZoomableImage";
import { imageUrl } from "../../api/client";
import { labelText, cardImagePath, cardName, stackSlots, topFace, underCardsAreDigivolution, underSlots, type CardMap } from "./format";
import { instanceActions, subjectActions, type CardOrigin } from "./legalIndex";
import { useBattleHover } from "./HoverDetail";
import TapIcon from "../../components/ui/TapIcon";
import EyeIcon from "../../components/ui/EyeIcon";
import { useFocusTrap } from "../../hooks/useFocusTrap";

/** What the inspector is showing: a single card, a board instance (with its stack), a
 * list of cards (e.g. the trash) to drill into, or a security stack's public order.
 *
 * A "card" subject optionally carries its `origin`. A card number alone cannot identify WHICH
 * copy is being shown — two identical cards in hand are the same string — so without it the
 * panel can display a `[Hand][Main]` effect while being unable to say which card would fire. */
export type InspectSubject =
  | { kind: "card"; number: string; origin?: CardOrigin }
  | { kind: "instance"; inst: InstanceView; inBreeding?: boolean }
  | { kind: "list"; titleKey: string; numbers: string[]; zone?: CardOrigin["zone"]; owner?: CardOrigin["owner"] }
  | { kind: "security"; count: number; faceup: SecurityFaceUp[] };

/** Resolve an open field detail against the same frame the table is presenting. */
export function resolveInspectSubject(subject: InspectSubject, view: PlayerView): InspectSubject | null {
  if (subject.kind !== "instance") return subject;
  for (const side of view.players) {
    for (const inBreeding of [false, true]) {
      const inst = (inBreeding ? side.breeding : side.battle).find((i) => i.iid === subject.inst.iid);
      if (inst) return { kind: "instance", inst, inBreeding };
    }
  }
  return null;
}

/** A subject history for the inspector: `open` starts fresh, `push` drills deeper (e.g. a
 * stack card), `back` returns one level. Lets owners give the inspector a Back button. */
export function useInspector(view: PlayerView) {
  const [history, setHistory] = useState<InspectSubject[]>([]);
  const returnFocusRef = useRef<HTMLElement | null>(null);
  // Stable callbacks so consumers' effects (e.g. the Escape listener keyed on `onClose`)
  // don't re-subscribe every render.
  const open = useCallback((s: InspectSubject, trigger?: HTMLElement) => {
    const target = trigger ?? document.activeElement;
    returnFocusRef.current = target instanceof HTMLElement ? target : null;
    setHistory([s]);
  }, []);
  const push = useCallback((s: InspectSubject) => setHistory((h) => [...h, s]), []);
  const back = useCallback(() => setHistory((h) => h.slice(0, -1)), []);
  const close = useCallback(() => setHistory([]), []);
  const current = history.map((s) => resolveInspectSubject(s, view)).filter((s) => s != null);
  if (current.length !== history.length) setHistory(current);
  return { subject: current.at(-1) ?? null, canBack: current.length > 1, returnFocusRef, open, push, back, close };
}

/** Label for an action button. Narrower than handing the inspector a whole `LabelCtx`: all it
 * ever needs is the sentence. Read-only mounts pass [`NO_LABEL`] alongside `actions={[]}`. */
export type DescribeAction = (a: Action) => string;

/** For inspector mounts that offer no actions at all (the hover popup, the in-decision panel).
 * Unreachable by construction — they pass an empty `actions`, the same contract their no-op
 * `onAct` already relies on. */
export const NO_LABEL: DescribeAction = () => "";

export default function CardInspector({
  subject,
  view,
  cards,
  actions,
  describe,
  onAct,
  onInspect,
  onBack,
  onClose,
  returnFocusRef,
  disabled,
  handAdvisory,
}: {
  subject: InspectSubject;
  view?: Pick<PlayerView, "viewer" | "turn_count">;
  cards: CardMap;
  actions: Action[];
  describe: DescribeAction;
  onAct: (a: Action) => void;
  onInspect: (s: InspectSubject) => void;
  /** Provided when there's a previous subject to return to (a drilled-in card). */
  onBack?: () => void;
  onClose: () => void;
  returnFocusRef?: RefObject<HTMLElement | null>;
  disabled: boolean;
  handAdvisory?: PromptText;
}) {
  const { t, i18n } = useTranslation();

  const panelRef = useRef<HTMLDivElement>(null);
  const closeRef = useRef<HTMLButtonElement>(null);
  useFocusTrap(panelRef, true);

  // Capture once before inert commits; StrictMode effect replay must not recapture Close.
  const [trigger] = useState(() => returnFocusRef?.current ?? document.activeElement);
  useEffect(() => {
    closeRef.current?.focus();
    return () => {
      const target = trigger instanceof HTMLElement && trigger.isConnected ? trigger : returnFocusRef?.current;
      if (target instanceof HTMLElement && target.isConnected) target.focus();
    };
  }, [trigger, returnFocusRef]);

  // Close on Escape — overlay parity with the decision modal.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    // z-[59]: ABOVE the decision-pending attack line (z-[55]) and the cut-in layer (z-58 —
    // a banner must never cover the panel a player opened to read a card) yet below the
    // dialog/hover layer (z-[60]).
    <div
      className="fixed inset-0 z-[59] flex items-start justify-center overflow-y-auto bg-bg/70 p-4"
      onClick={onClose}
    >

      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("play.inspect.title")}
        className="inspector mt-[6vh]"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-3 flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            {onBack && (
              <button type="button" className="btn btn-ghost px-2 py-1" onClick={onBack}>
                ← {t("play.inspect.back")}
              </button>
            )}
            <h2 className="font-semibold text-accent-text">{t("play.inspect.title")}</h2>
          </div>
          <button ref={closeRef} type="button" className="btn btn-ghost px-2 py-1" onClick={onClose}>
            {t("play.inspect.close")}
          </button>
        </div>

        {handAdvisory && subject.kind === "card" && subject.origin?.owner === "you" && subject.origin.zone === "hand" && <p className="mb-3 text-sm text-fg-muted">{labelText(handAdvisory, i18n.language)}</p>}
        <InspectorBody
          view={view}
          subject={subject}
          cards={cards}
          actions={actions}
          describe={describe}
          disabled={disabled}
          interactive
          onAct={onAct}
          onInspect={onInspect}
        />
      </div>
    </div>
  );
}

/** The inspector's body for one subject (card / instance / list) WITHOUT the modal chrome —
 * shared by the click modal above and the battle hover popup, so both show identical detail.
 * For a read-only context (hover), pass `actions={[]}` + `disabled` and no-op callbacks, plus
 * `interactive={false}`: the hover popup is `pointer-events-none`, which blocks clicks but NOT
 * keyboard focus/Enter — so the flag drops the "click to look" invites (they would be lies)
 * and renders the face-down piles as the same COVERED tiles the opponent sees (nothing
 * focusable): the confirmed interaction model is backs-by-default + click-to-flip on every
 * INSPECTOR surface (user ruling 2026-08-25), and this surface cannot click. (The board
 * badge tooltip's name list is the user's explicit carve-out — 拷問定案 預設 2, spec
 * Backlog #1 — not an inspector surface.) */
export function InspectorBody({
  subject,
  view,
  cards,
  actions,
  describe,
  disabled,
  interactive,
  onAct,
  onInspect,
}: {
  subject: InspectSubject;
  view?: Pick<PlayerView, "viewer" | "turn_count">;
  cards: CardMap;
  actions: Action[];
  describe: DescribeAction;
  disabled: boolean;
  /** False on a surface that cannot receive clicks (the hover popup): peek invites are dropped. */
  interactive: boolean;
  onAct: (a: Action) => void;
  onInspect: (s: InspectSubject) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {subject.kind === "card" && (
        <CardBody
          number={subject.number}
          origin={subject.origin}
          cards={cards}
          actions={actions}
          describe={describe}
          disabled={disabled}
          onAct={onAct}
          t={t}
        />
      )}
      {subject.kind === "list" && (
        <ListBody
          titleKey={subject.titleKey}
          numbers={subject.numbers}
          zone={subject.zone}
          owner={subject.owner}
          cards={cards}
          actions={actions}
          t={t}
          onInspect={onInspect}
        />
      )}
      {subject.kind === "security" && (
        <SecurityBody count={subject.count} faceup={subject.faceup} cards={cards} t={t} onInspect={onInspect} />
      )}
      {subject.kind === "instance" && (
        <InstanceBody
          view={view}
          inst={subject.inst}
          inBreeding={subject.inBreeding}
          cards={cards}
          actions={actions}
          describe={describe}
          disabled={disabled}
          interactive={interactive}
          onAct={onAct}
          onInspect={onInspect}
          t={t}
        />
      )}
    </>
  );
}

/** Full printed data for one card number, plus — when the subject knows where the card is
 * sitting — the `[Hand][Main]` / `{Trash}[Main]` activations legal on it right now.
 *
 * This is the same door the board has always used: read the card, press the thing it says it
 * does. Before this, those two actions existed only in the collapsed fallback list at the bottom
 * of the table, which asks the player to already know the effect is there. */
function CardBody({
  number,
  origin,
  cards,
  actions,
  describe,
  disabled,
  onAct,
  t,
}: {
  number: string;
  origin?: CardOrigin;
  cards: CardMap;
  actions: Action[];
  describe: DescribeAction;
  disabled: boolean;
  onAct: (a: Action) => void;
  t: TFunction;
}) {
  const d = cards[number];
  const directActions = origin ? subjectActions(actions, origin) : [];
  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-3">
        <div className="w-32 shrink-0">
          <InspectorImage number={number} cards={cards} />
        </div>
        <div className="min-w-0 flex-1">
          <div className="stat text-xs text-fg-muted">{number}</div>
          <h3 className="font-semibold">{cardName(cards, number)}</h3>
          <Meta d={d} t={t} />
        </div>
      </div>
      <ActionButtons actions={directActions} describe={describe} disabled={disabled} onAct={onAct} />
      <Effects d={d} t={t} />
    </div>
  );
}

/** The activation buttons shared by the card and instance panels. Each button says what IT would
 * do: a card can offer several actions that differ only in a field the card name doesn't show
 * (which Tamer goes back, whose link card is spent), and rendering them all as one generic word
 * turns a choice into a coin flip. */
function ActionButtons({
  actions,
  describe,
  disabled,
  onAct,
}: {
  actions: Action[];
  describe: DescribeAction;
  disabled: boolean;
  onAct: (a: Action) => void;
}) {
  if (actions.length === 0) return null;
  return (
    <div className="flex flex-wrap gap-2">
      {actions.map((a, i) => (
        <button key={i} type="button" className="btn btn-accent" disabled={disabled} onClick={() => onAct(a)}>
          {describe(a)}
        </button>
      ))}
    </div>
  );
}

/** The inspector's main card image: hover-magnifier + click-to-enlarge (shared with the
 * browse pages via `ZoomableImage`), falling back to the card name when there's no art. */
function InspectorImage({ number, cards }: { number: string; cards: CardMap }) {
  const path = cardImagePath(cards, number);
  if (path) return <ZoomableImage src={imageUrl(path)} alt={cardName(cards, number)} />;
  return (
    <div className="flex aspect-[5/7] w-full items-center justify-center rounded-lg border border-border bg-surface-raised p-1 text-center">
      <span className="stat text-[11px] leading-tight text-fg-muted">{cardName(cards, number)}</span>
    </div>
  );
}

/** A board Digimon: live DP, modifiers, the digivolution stack, links, and any direct
 * (click-to-activate) actions the server allows on it. */
function InstanceBody({
  view,
  inst,
  inBreeding = false,
  cards,
  actions,
  describe,
  disabled,
  interactive,
  onAct,
  onInspect,
  t,
}: {
  inst: InstanceView;
  view?: Pick<PlayerView, "viewer" | "turn_count">;
  inBreeding?: boolean;
  cards: CardMap;
  actions: Action[];
  describe: DescribeAction;
  disabled: boolean;
  interactive: boolean;
  onAct: (a: Action) => void;
  onInspect: (s: InspectSubject) => void;
  t: TFunction;
}) {
  // The top card carries the printed effect; every slot below it is a source whose INHERITED
  // effect is what's active under it (§4-3-3). `top` is undefined when the top slot is FACE
  // DOWN — a state only effect processing can leave behind (§17-1-2-2), cleared at the next
  // rule check (§17-1-3-2-4) — so the header draws a card back instead of a name.
  const slots = stackSlots(inst);
  const top = topFace(inst);
  const topFaceDown = slots.length > 0 && top == null;
  // The pile below the top, TOP FIRST, each slot keeping its real position (#1 = the bottom).
  // ONE list for every host: a Tamer's face-down stored cards are slots of this same pile.
  const sources = underSlots(inst);
  const topD = top ? cards[top] : undefined;
  const printedDp = topD?.dp ?? null;
  const directActions = instanceActions(actions, inst.iid);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-3">
        {/* A face-down top card shows its back; an empty stack (which the engine never projects)
            draws nothing rather than an empty frame. */}
        <div className="w-32 shrink-0">
          {top ? (
            <InspectorImage number={top} cards={cards} />
          ) : (
            topFaceDown && <span className="card-back block aspect-[5/7] w-full rounded-lg" aria-hidden="true" />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="stat text-xs text-fg-muted">
            #{inst.iid}
            {top ? ` · ${top}` : ""}
          </div>
          <h3 className="font-semibold">
            {top ? cardName(cards, top) : topFaceDown ? t("play.inspect.facedown") : `#${inst.iid}`}
          </h3>
          <Meta d={topD} t={t} />
          {/* Live battle DP — flag it when modifiers move it off the printed value. */}
          {inst.effective_dp != null && (
            <div className="mt-1 text-sm">
              <span className="text-fg-muted">{t("play.inspect.dp")}: </span>
              <span className="stat font-semibold text-accent-text">{inst.effective_dp}</span>
              {printedDp != null && inst.effective_dp !== printedDp && (
                <span className="stat ml-1 text-xs text-fg-muted">
                  ({printedDp} {inst.effective_dp > printedDp ? "↑" : "↓"})
                </span>
              )}
            </div>
          )}
          <div className="mt-1 flex flex-wrap gap-1">
            {inst.suspended && <Badge text={t("play.inspect.suspended")} tone="warn" />}
            {!inBreeding && inst.played_this_turn && <Badge text={t("play.inspect.summoningSick")} tone="warn" />}
          </div>
          <ModifierChips modifiers={inst.modifiers} t={t} />
        </div>
      </div>

      <ActionButtons actions={directActions} describe={describe} disabled={disabled} onAct={onAct} />

      {/* The top card's own printed boxes. */}
      {top && <Effects d={topD} t={t} />}
      <AcquiredEffects inst={inst} cards={cards} t={t} />
      <LastingEffects inst={inst} cards={cards} view={view} interactive={interactive} />

      {/* The pile below the top, as ONE ordered list of positions (Q4785 counts face-down and
          face-up cards as a single ordered pile) — top row first, numbered from the BOTTOM
          (#1 = the bottom card, what a "trash the bottom …" cost spends). Every host shares
          this list: under a Tamer the cards sit in the same pile, only the wording differs
          (they are not digivolution cards — §4-3-2/§4-8, a Tamer is not a Digimon). */}
      {sources.length > 0 && (
        <div>
          <SectionLabel text={t(underTitleKey(topD), { n: sources.length })} />
          <StackRows
            key={`stack-${inst.iid}`}
            sources={sources}
            protections={inst.protected_sources}
            cards={cards}
            interactive={interactive}
            label={underRowLabel(topD, t)}
            t={t}
            onInspect={onInspect}
          />
        </div>
      )}

      <LinksBlock links={inst.links} cards={cards} t={t} onInspect={onInspect} />
    </div>
  );
}

const underTitleKey = (topD: CardDisplay | undefined) =>
  underCardsAreDigivolution(topD) ? "play.inspect.stack" : "play.inspect.under";

// A Tamer's rows name themselves too: a bare number cannot be matched against a pick window that
// offers the same cards by name, and §4-8 forbids calling them digivolution cards.
const underRowLabel = (topD: CardDisplay | undefined, t: TFunction) => {
  const key = underCardsAreDigivolution(topD) ? "play.inspect.source" : "play.inspect.underCard";
  return (n: number) => t(key, { n });
};

/** The host's pile as an ordered list of positions, top first. Each row is one of three things:
 * a face-up card (its name + inherited effect, click to drill in), a face-down card the viewer
 * MAY identify (§4-7-10 — the owner, on an interactive surface: a back that flips on click and
 * keeps saying it is face down), or a face-down card the viewer may not (an inert back). */
function ProtectionNote({ protection, interactive = true }: { protection?: ProtectedSource; interactive?: boolean }) {
  const { t, i18n } = useTranslation();
  if (!protection) return null;
  const label = t(protection.opponent_only ? "play.protection.opponent" : "play.protection.effects");
  const name = protection.name ? labelText(protection.name, i18n.language) : null;
  if (!interactive || !name) return <div className="source-protection">{label}</div>;
  return <details className="source-protection">
    <summary className="cursor-pointer">{label}</summary>
    <div className="text-sm">{name ? t(protection.alias ? "play.protection.alias" : "play.protection.name", { name }) : label}</div>
  </details>;
}

function StackRows({
  sources,
  protections,
  cards,
  interactive,
  label,
  t,
  onInspect,
}: {
  sources: { slot: StackSlotView; position: number }[];
  protections?: ProtectedSource[];
  cards: CardMap;
  interactive: boolean;
  label: (n: number) => string;
  t: TFunction;
  onInspect: (s: InspectSubject) => void;
}) {
  const [revealed, reveal] = useRevealedPeeks(sources.map(({ slot }) => `${slot.face_down ? "d" : "u"}${slot.card ?? "?"}`));
  return (
    <ol className="flex flex-col gap-1">
      {sources.map(({ slot, position }, j) => {
        const protection = protections?.find(p => p.position === position);
        if (!slot.face_down && slot.card) {
          const num = slot.card;
          return (
            <li key={`${position}-${num}`}>
              {/* Click a source to drill into its own printed card face/effect. */}
              <button
                type="button"
                onClick={() => onInspect({ kind: "card", number: num })}
                className="card-tile flex w-full items-start gap-2 border-border bg-surface-raised p-1 text-left hover:border-accent"
              >
                <div className="h-14 w-10 shrink-0 overflow-hidden rounded">
                  <CardImg number={num} cards={cards} className="h-full w-full" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1">
                    <span className="stat text-[10px] text-fg-muted">{label(position)}</span>
                    <span className="truncate text-sm font-medium">{cardName(cards, num)}</span>
                  </div>
                  <InheritedLine d={cards[num]} top={false} t={t} />
                </div>
              </button>
              <ProtectionNote protection={protection} interactive={interactive} />
            </li>
          );
        }
        // The owner may look at their own face-down cards (§4-7-10, Q6188/Q6219: never the
        // opponent). A NON-interactive surface (the hover popup) draws the same inert back a
        // non-owner gets: it cannot click, so it can never flip.
        if (slot.card && interactive) {
          return (
            <PeekRow
              key={`${position}-fd`}
              protection={protection}
              number={slot.card}
              label={label(position)}
              shown={revealed[j] ?? false}
              onReveal={() => reveal(j)}
              cards={cards}
              t={t}
              onInspect={onInspect}
            />
          );
        }
        return <CoveredRow interactive={interactive} protection={protection} key={`${position}-fdc`} label={label(position)} t={t} />;
      })}
    </ol>
  );
}

/** Transient per-row peek state for the pile's face-down rows.
 * Guards the pile changing shape while the inspector is open (a cost
 * resolves and the subject refreshes): ANY change to the numbers list resets every peek to
 * face-down, so a reveal can never carry over to a different card that slid into the same
 * slot. The reset is React's render-time adjustment (a state set during render is applied
 * before commit), not an effect — no revealed frame is ever painted. */
function useRevealedPeeks(numbers: string[]): [boolean[], (i: number) => void] {
  // A space can't appear in a card number, so the joined signature is collision-free.
  const sig = numbers.join(" ");
  const [state, setState] = useState({ sig, revealed: numbers.map(() => false) });
  if (state.sig !== sig) setState({ sig, revealed: numbers.map(() => false) });
  const revealed = state.sig === sig ? state.revealed : numbers.map(() => false);
  const reveal = (i: number) =>
    setState((s) => ({ sig, revealed: numbers.map((_, k) => k === i || (s.sig === sig && (s.revealed[k] ?? false))) }));
  return [revealed, reveal];
}

/** Covered face-down rows — same row visual and the same bottom-up position numbers as the
 * owner's flippable list, built from the public COUNT alone (zero identity): a plain div per
 * row, no eye, no flip, no handler, nothing focusable. Serves the OPPONENT (U1 ruling —
 * count-only data), the owner's non-interactive hover popup (hover ruling 2026-08-25 — a
 * surface that cannot click never flips, so it shows the same backs), and the SECURITY stack
 * (acceptance ruling 2026-08-25: one display logic and one numbering convention for every
 * pile in the inspector). `label` renders the position number: a Digimon's pile passes its
 * "Source n" wording, a Tamer's pile and the security stack the bare number (a stored card
 * is NOT a digivolution card — §4-3-2/§4-8, a Tamer is not a Digimon).
 *
 * The face-DOWN rows are inert BY CONSTRUCTION, and that is the security stack's rule
 * compliance, not a styling choice: the component is never handed the identity of a covered
 * card, so it has nothing to reveal. §3-1-2 makes a Private area's contents/order inspectable
 * by NEITHER player and §3-7 lists the security stack as Private — the opposite of the
 * §4-7-10 pile above, where the owner may look. The flippable [`PeekRow`] must
 * therefore never render a security position. */
function FaceDownCoveredRows({
  count,
  label,
  t,
  faceUp,
  cards,
  onInspect,
}: {
  count: number;
  label: (n: number) => string;
  t: TFunction;
  /** Positions — indexed from the TOP, matching `SecurityFaceUp.from_top`, row 0 = the first
   * row drawn — whose card is FACE UP and so public to both seats (§3-7). Only the security
   * stack has any; such a row shows its face and drills in like any face-up row, while every
   * other row stays an inert back. Face-DOWN identities are never passed in at all. */
  faceUp?: Map<number, string>;
  cards?: CardMap;
  onInspect?: (s: InspectSubject) => void;
}) {
  return (
    <>
      {Array.from({ length: count }, (_, j) => {
        const up = faceUp?.get(j);
        return up && cards && onInspect ? (
          <li key={`fdc-${j}`}>
            <button
              type="button"
              onClick={() => onInspect({ kind: "card", number: up })}
              className="card-tile flex w-full items-center gap-2 border-border bg-surface-raised p-1 text-left hover:border-accent"
              title={cardName(cards, up)}
            >
              <div className="h-8 w-6 shrink-0 overflow-hidden rounded">
                <CardImg number={up} cards={cards} cover className="h-full w-full" />
              </div>
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-1">
                  <span className="stat text-[10px] text-fg-muted">{label(count - j)}</span>
                  <span className="truncate text-sm font-medium">{cardName(cards, up)}</span>
                </div>
              </div>
            </button>
          </li>
        ) : (
          <CoveredRow key={`fdc-${j}`} label={label(count - j)} t={t} />
        );
      })}
    </>
  );
}

/** One face-down row the viewer may not identify: an inert card back with its position number.
 * Nothing focusable, no handler — it is never handed an identity, so it has nothing to reveal.
 *
 * ROW HEIGHT (user ruling 2026-08-25 "做 C"): compressed to a 32×24 thumbnail instead of the
 * 56×40 the other rows wear. The rule is content, not component: a row that can only ever show
 * ONE line compresses; a row that can show more keeps the full height. This one is one line by
 * construction. The rows that stay tall are the ones that can grow — [`PeekRow`] adds a second
 * line the moment it is flipped (compressing it would make the row JUMP on click), and a
 * face-up source carries its whole inherited effect. Alignment is `items-center`, not the
 * `items-start` the taller rows use: against a 32px thumbnail a single 20px text line pinned to
 * the top reads as detached from its own card back. */
function CoveredRow({ label, t, protection, interactive = false }: { label: string; t: TFunction; protection?: ProtectedSource; interactive?: boolean }) {
  return (
    <li>
      <div className="card-tile flex w-full items-center gap-2 border-border bg-surface-raised p-1 text-left">
        <div className="h-8 w-6 shrink-0">
          <span className="card-back block h-full w-full rounded" aria-hidden="true" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1">
            <span className="stat text-[10px] text-fg-muted">{label}</span>
            <span className="text-sm text-fg-muted">{t("play.inspect.facedown")}</span>
          </div>
        </div>
      </div>
      <ProtectionNote protection={protection} interactive={interactive} />
    </li>
  );
}

/** One face-down row the viewer MAY identify (§4-7-10 — the owner): a card back that flips on
 * click, then drills into the card like any face-up row. The flipped row keeps saying the card
 * is face down, so looking at it never reads as "this one is face up".
 *
 * Rendered on INTERACTIVE surfaces only (the caller's gate) — pointer-events:none blocks
 * clicks but not keyboard focus/Enter, so a button on the hover popup would still flip, and
 * the confirmed interaction model (backs by default, click to flip) holds on every INSPECTOR
 * surface. */
function PeekRow({
  number,
  protection,
  label,
  shown,
  onReveal,
  cards,
  t,
  onInspect,
}: {
  number: string;
  protection?: ProtectedSource;
  label: string;
  shown: boolean;
  onReveal: () => void;
  cards: CardMap;
  t: TFunction;
  onInspect: (s: InspectSubject) => void;
}) {
  return (
    <li>
      <button
        type="button"
        onClick={() => (shown ? onInspect({ kind: "card", number }) : onReveal())}
        className="card-tile fd-peek flex w-full items-start gap-2 border-border bg-surface-raised p-1 text-left hover:border-accent"
        title={
          shown
            ? `${cardName(cards, number)} · ${t("play.inspect.facedown")} · ${t("play.inspect.detailHint")}`
            : t("play.inspect.peek")
        }
      >
        <div className="h-14 w-10 shrink-0">
          <FlipCard shown={shown} number={number} cards={cards} />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1">
            <span className="stat text-[10px] text-fg-muted">{label}</span>
            {/* Covered: the face-down label names what the back is. Flipped: the
                card name replaces it. */}
            {shown ? (
              <span className="truncate text-sm font-medium">{cardName(cards, number)}</span>
            ) : (
              <span className="text-sm text-fg-muted">{t("play.inspect.facedown")}</span>
            )}
          </div>
          {/* Flipped, the status line keeps the face-down fact next to the look-at word — the
              card is still face down on the table, the owner is only permitted to look. */}
          {shown ? (
            <p className="mt-0.5 text-[11px] leading-snug text-fg-muted">
              {t("play.inspect.facedown")} · {t("play.inspect.peeking")}
            </p>
          ) : (
            <span className="sr-only">{t("play.inspect.peek")}</span>
          )}
        </div>
      </button>
      <ProtectionNote protection={protection} />
    </li>
  );
}

/** A two-faced flip tile: the card back at rest, the art after a ~180ms rotateY (the base
 * layer's reduced-motion rule collapses the transition to instant). Decorative on its own —
 * the OWNING `.fd-peek` button carries the accessible text, and its hover/focus lights the
 * eye centred on the card back (user ruling 2026-08-24: on the back itself, both places). */
function FlipCard({ shown, number, cards }: { shown: boolean; number: string; cards: CardMap }) {
  return (
    <span className={`fd-flip${shown ? " fd-flip--shown" : ""}`} aria-hidden="true">
      <span className="fd-flip__cover card-back">
        <span className="fd-flip__eye">
          <span className="fd-flip__eye-badge">
            <EyeIcon size={16} />
          </span>
        </span>
      </span>
      <span className="fd-flip__face">
        <CardImg number={number} cards={cards} cover className="h-full w-full" />
      </span>
    </span>
  );
}

/** A security stack's public order, top card first: face-up cards (public, §3-7) show
 * their face and drill into detail; face-down slots stay hidden — a card back only.
 *
 * Acceptance ruling 2026-08-25: the stack is laid out like a digivolution pile — the SAME
 * rows as the two face-down piles above, top of the pile first, numbered from the BOTTOM
 * (#1 = the physical bottom card, the last one a check would reach). The row with the
 * HIGHEST number is therefore the top card — the one §13-1-8-1 reveals first. The engine
 * stores this pile the other way round from the §4-7-10 piles (`security`'s `Vec` TAIL is
 * the top, so a check is a `pop`; the face-down piles' tail is their BOTTOM), which is
 * exactly why `from_top` is mapped rather than reused as a display number: the player must
 * see one convention, not the two storage orders.
 *
 * The rows come from [`FaceDownCoveredRows`], never the flippable [`FaceDownRows`]: the
 * security stack is Private to BOTH players (§3-1-2 "neither may inspect contents/order";
 * §3-7 lists it Private), so its owner may not peek either — the opposite of the §4-7-10
 * piles. The covered rows cannot leak it because the covered identities never reach them. */
function SecurityBody({
  count,
  faceup,
  cards,
  t,
  onInspect,
}: {
  count: number;
  faceup: SecurityFaceUp[];
  cards: CardMap;
  t: TFunction;
  onInspect: (s: InspectSubject) => void;
}) {
  // `from_top` 0 = the top card, and rows are drawn top-first, so the key IS the row index.
  const upByPos = new Map(faceup.map((f) => [f.from_top, f.card]));
  return (
    <div>
      <SectionLabel text={`${t("play.zone.security")} · ${count}`} />
      {count === 0 ? (
        <p className="text-xs text-fg-muted">—</p>
      ) : (
        <ol className="flex flex-col gap-1">
          <FaceDownCoveredRows
            count={count}
            label={(n) => String(n)}
            t={t}
            faceUp={upByPos}
            cards={cards}
            onInspect={onInspect}
          />
        </ol>
      )}
    </div>
  );
}

/** A grid of card numbers (the trash) to drill into. */
function ListBody({
  titleKey,
  numbers,
  zone,
  owner,
  cards,
  actions,
  t,
  onInspect,
}: {
  titleKey: string;
  numbers: string[];
  /** Set when this list IS a zone (the trash), so drilling into a tile keeps the position the
   * engine indexes actions by. A list with no zone drills in as a bare card, unchanged. */
  zone?: CardOrigin["zone"];
  owner?: CardOrigin["owner"];
  cards: CardMap;
  /** So a tile can say which card in the pile is the one that can act — otherwise the pile
   * advertises "something here can activate" and then shows five identical-looking tiles. */
  actions: Action[];
  t: TFunction;
  onInspect: (s: InspectSubject) => void;
}) {
  return (
    <div>
      <SectionLabel text={`${t(titleKey)} · ${numbers.length}`} />
      {numbers.length === 0 ? (
        <p className="text-xs text-fg-muted">—</p>
      ) : (
        <div className="grid grid-cols-4 gap-2 sm:grid-cols-5">
          {numbers.map((num, i) => {
            const origin: CardOrigin | undefined = zone && owner ? { zone, index: i, owner } : undefined;
            const canAct = !!origin && subjectActions(actions, origin).length > 0;
            return (
              <button
                key={`${num}-${i}`}
                type="button"
                className="card-tile relative h-24"
                onClick={() => onInspect({ kind: "card", number: num, origin })}
                title={canAct ? `${cardName(cards, num)} · ${t("play.act.canActivate")}` : cardName(cards, num)}
              >
                <CardImg number={num} cards={cards} className="h-full w-full" />
                {canAct && (
                  <span className="dc-tap dc-tap--inset">
                    <TapIcon />
                    <span className="sr-only">{t("play.act.canActivate")}</span>
                  </span>
                )}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

function Meta({ d, t }: { d: CardMap[string] | undefined; t: TFunction }) {
  if (!d) return null;
  const parts = [
    d.card_type,
    d.form ?? null,
    d.level != null ? `${t("play.inspect.lv")}${d.level}` : null,
    d.dp != null ? `${d.dp} ${t("play.inspect.dp")}` : null,
    d.attribute ?? null,
    d.digi_types?.length ? d.digi_types.join("/") : null,
    d.colors.length ? d.colors.join("/") : null,
  ].filter(Boolean);
  return <div className="mt-0.5 text-xs text-fg-muted">{parts.join(" · ")}</div>;
}

function AcquiredEffects({ inst, cards, t }: { inst: InstanceView; cards: CardMap; t: TFunction }) {
  const sources = inst.acquired_effects ?? [];
  if (sources.length === 0) return null;
  return <section className="flex flex-col gap-2">
    <h4 className="text-sm font-semibold">{t("play.inspect.acquiredEffects")}</h4>
    {sources.map((source, index) => <details key={`${source.position}-${index}`} className="source-protection">
      <summary className="cursor-pointer">
        {cardName(cards, source.source)} · {t("play.inspect.source", { n: source.position })}
        {source.copies > 1 && <span className="stat ml-2">×{source.copies}</span>}
      </summary>
      <div className="mt-2 flex flex-col gap-2 text-sm">
        {source.effects.map(reference => {
          const effect = referencedEffect(cards, reference);
          return effect && <EffectBox key={reference.id} text={effect.text} origin={effect.origin} />;
        })}
      </div>
    </details>)}
  </section>;
}

function Effects({ d, t }: { d: CardMap[string] | undefined; t: TFunction }) {
  if (!d) return null;
  return (
    <div className="flex flex-col gap-2">
      <EffectBox label={t("play.inspect.effect")} text={d.effect} origin={d.text_origins?.effect} />
      {d.effect && <CardRevisionNote note={d.effect_note} />}
      <EffectBox label={t("play.inspect.inherited")} text={d.inherited_effect} origin={d.text_origins?.inherited_effect} />
      <EffectBox label={t("play.inspect.security")} text={d.security_effect} origin={d.text_origins?.security_effect} />
    </div>
  );
}

function EffectBox({ label, text, origin }: { label?: string; text?: string | null; origin?: import("../../types").TextOrigin }) {
  if (!text) return null;
  return (
    <div className="effect-box">
      {label && <div className="effect-box__label">{label}</div>}
      <p className="effect-box__text">
        <EffectText text={text} origin={origin} />
      </p>
    </div>
  );
}

function InheritedLine({ d, top, t }: { d: CardMap[string] | undefined; top: boolean; t: TFunction }) {
  const text = top ? d?.effect : d?.inherited_effect;
  if (!text) return null;
  return (
    <p className="mt-0.5 whitespace-pre-line text-[11px] leading-snug text-fg-muted">
      {!top && <span className="text-fg-muted">{t("play.inspect.inherited")}: </span>}
      {/* This line only ever renders inside a drill-in <button> (the stack source row), so tags
          stay inert spans — a nested button is invalid DOM and would steal the row's click. */}
      <EffectText text={text} origin={top ? d?.text_origins?.effect : d?.text_origins?.inherited_effect} interactive={false} />
    </p>
  );
}

function LinksBlock({
  links,
  cards,
  t,
  onInspect,
}: {
  links: InstanceView["links"];
  cards: CardMap;
  t: TFunction;
  onInspect: (s: InspectSubject) => void;
}) {
  const hover = useBattleHover();
  if (links.Visible.length === 0) return null;
  return (
    <div>
      <SectionLabel text={t("play.inspect.links", { n: links.Visible.length })} />
      <div className="flex flex-wrap gap-2">
        {/* Each linked card (e.g. an ＜Link＞ Option) drills into its own printed face/effect — the
            link grants the host effects, so the player must be able to read it. Hover
            floats the same detail (the hover popup is pointer-events-none, so this fires only here in
            the interactive inspector, never recursively inside the popup). */}
        {links.Visible.map((num, i) => (
          <button
            key={`${num}-${i}`}
            type="button"
            onClick={() => onInspect({ kind: "card", number: num })}
            onMouseEnter={(e) => hover.onEnter({ kind: "card", number: num }, e.currentTarget)}
            onMouseLeave={hover.onLeave}
            className="card-tile h-20 w-14 overflow-hidden border-border hover:border-accent"
            title={cardName(cards, num)}
          >
            <CardImg number={num} cards={cards} className="h-full w-full" />
          </button>
        ))}
      </div>
    </div>
  );
}

function LastingEffects({ inst, cards, view, interactive }: {
  inst: InstanceView; cards: CardMap; view?: Pick<PlayerView, "viewer" | "turn_count">; interactive: boolean;
}) {
  const { t, i18n } = useTranslation();
  const rows = inst.lasting_effects ?? [];
  if (!rows.length) return null;
  const content = <ul className="flex flex-col gap-3 text-sm">
    {rows.map((row, index) => {
      const kind = row.kind;
      const granted = referencedEffect(cards, row.granted_effect);
      return <li key={index} className="flex flex-col gap-1 border-b border-border pb-3 last:border-0">
        <p className="font-semibold">{t(`play.lasting.${row.state}`)}</p>
        {typeof kind === "object" && ("Processing" in kind ? <p>{labelText(kind.Processing, i18n.language)}</p> : <p>{t("play.restrict.Unsuspend")}{kind.SkipUnsuspend.dp_at_most != null && ` · ${t("play.lasting.ifDpAtMost", { value: kind.SkipUnsuspend.dp_at_most })}`}</p>)}
        <ModifierChips modifiers={row.modifiers} t={t} />
        {kind === "GrantedEffect" && (granted ? <EffectText text={granted.text} origin={granted.origin} interactive={interactive} /> : <p>{t("play.fieldEffects.granted")}</p>)}
        <p className="text-fg-muted">{effectExpiryText(row.expiry, view?.viewer, t, view?.turn_count, row.state === "Scheduled")}</p>
        {row.state === "Scheduled" && <p className="text-fg-muted">{t("play.lasting.recheck")}</p>}
        {row.repeated && <p className="text-fg-muted">{t("play.lasting.repeated")}</p>}
        <EffectSourceDetails source={row.origin} cards={cards} viewer={view?.viewer} interactive={interactive} />
      </li>;
    })}
  </ul>;
  return interactive ? <details className="panel p-3">
    <summary className="min-h-10 cursor-pointer py-2 font-semibold outline-none focus-visible:ring-2 focus-visible:ring-accent">{t("play.lasting.title", { n: rows.length })}</summary>
    {content}
  </details> : <section aria-label={t("play.lasting.title", { n: rows.length })}>{content}</section>;
}

export function ModifierChips({ modifiers, t }: { modifiers: ModifierView[]; t: TFunction }) {
  const { i18n } = useTranslation();
  if (modifiers.length === 0) return null;
  return (
    <div className="mt-1 flex flex-wrap gap-1">
      {modifiers.map((m, i) => {
        const c = modifierChip(m, t, i18n.language);
        return (
          <span key={i} className={`kw-chip ${c.tone}`} title={c.superseded ? t("play.superseded") : undefined}>
            {c.label}
            {/* The strikethrough carries this for sighted players; spell it out for the rest. */}
            {c.superseded && <span className="sr-only"> — {t("play.superseded")}</span>}
          </span>
        );
      })}
    </div>
  );
}

function modifierChip(m: ModifierView, t: TFunction, lang: string): { label: string; tone: string; superseded?: boolean } {
  if ("Superseded" in m) {
    // This contribution lost its §15-12 competition — a competing "change the original
    // DP" governs instead. Shown struck through rather than dropped: the effect DID happen, and a
    // player reading two live numbers side by side cannot tell which one the DP field came from.
    const inner = modifierChip(m.Superseded, t, lang);
    return { ...inner, tone: `${inner.tone} kw-chip--superseded`, superseded: true };
  }
  if ("DigivolveToLevel" in m) {
    return { label: t("play.restrict.DigivolveToLevel", { level: m.DigivolveToLevel }), tone: "kw-chip--debuff" };
  }
  if ("AttackUnsuspendedLevelAtMost" in m) {
    return { label: t("play.attackUnsuspendedLevelAtMost", { level: m.AttackUnsuspendedLevelAtMost }), tone: "kw-chip--buff" };
  }
  if ("Dp" in m) {
    const sign = m.Dp >= 0 ? "+" : "";
    return { label: `${sign}${m.Dp} DP`, tone: m.Dp >= 0 ? "kw-chip--buff" : "kw-chip--debuff" };
  }
  if ("BaseDp" in m) {
    // The original DP was overwritten (e.g. BT1-105 → 3000).
    return { label: t("play.baseDp", { value: m.BaseDp, defaultValue: `Original DP → ${m.BaseDp}` }), tone: "kw-chip--debuff" };
  }
  if ("OverrideColors" in m) {
    // The colours this override replaced the printed ones with (BT11-043, Q2080).
    const names = m.OverrideColors.map((c) => t(`color.${c.toLowerCase()}`, { defaultValue: c })).join("/");
    return {
      label: t("play.overrideColors", { colors: names, defaultValue: `Original color → ${names}` }),
      tone: "kw-chip--neutral",
    };
  }
  if ("NameOverride" in m) {
    // Which name the rename put on this card — it decides whether [name]-naming effects reach it.
    const name = renamedTo(m.NameOverride, lang);
    return {
      label: t("play.nameOverride", { name, defaultValue: `Original name → ${name}` }),
      tone: "kw-chip--neutral",
    };
  }
  if ("TreatedAsDigimon" in m) {
    // The DP the grant supplies — §17-1-3-1 deletes a Digimon at 0 DP, so the number matters.
    return {
      label: t("play.treatedAsDigimon", {
        value: m.TreatedAsDigimon,
        defaultValue: `Also treated as a ${m.TreatedAsDigimon} DP Digimon`,
      }),
      tone: "kw-chip--neutral",
    };
  }
  if ("MinDp" in m) {
    // Which floor. Several can apply (the highest binds) and none supersedes another, so
    // they all render plainly — unlike the §15-12 overrides, where one strikes the other out.
    return {
      label: t("play.minDp", { value: m.MinDp, defaultValue: `Can't have less than ${m.MinDp} DP` }),
      tone: "kw-chip--buff",
    };
  }
  if ("Keyword" in m) {
    const label = t(`play.kw.${m.Keyword.name}`, {
      value: m.Keyword.value ?? 0,
      defaultValue: m.Keyword.name,
    });
    return { label, tone: "kw-chip--neutral" };
  }
  if ("UnderCardGuard" in m) {
    return { label: t("play.protection.named", { name: labelText(m.UnderCardGuard, lang) }), tone: "kw-chip--buff" };
  }
  if ("Immune" in m) {
    return { label: t(`play.immune.${m.Immune}`, { defaultValue: m.Immune }), tone: "kw-chip--buff" };
  }
  if ("Color" in m) {
    // NEW-5: "also treated as [colour]" — a neutral chip naming the added colour.
    const colorName = t(`color.${m.Color.toLowerCase()}`, { defaultValue: m.Color });
    return { label: t("play.alsoColor", { color: colorName, defaultValue: `Also treated as ${colorName}` }), tone: "kw-chip--neutral" };
  }
  if ("AddTiming" in m) {
    return { label: t("play.addTiming", {
      from: t(`play.timing.${m.AddTiming.from}`),
      added: t(`play.timing.${m.AddTiming.added}`),
    }), tone: "kw-chip--buff" };
  }
  if ("AddTrait" in m) {
    const name = m.AddTrait[lang === "ja" ? 1 : lang === "zh-Hant" ? 2 : lang === "zh-Hans" ? 3 : 0];
    return { label: t("play.addTrait", { name }), tone: "kw-chip--buff" };
  }
  if ("PlayCost" in m) {
    // N2 (BT16-060): a turn play-cost debuff on a board Digimon. Situational on the field
    // (only "delete/return by play cost ≤ N" reads it), so a neutral chip naming the signed delta.
    const sign = m.PlayCost >= 0 ? "+" : "";
    return { label: t("play.playCost", { value: `${sign}${m.PlayCost}`, defaultValue: `${sign}${m.PlayCost} Cost` }), tone: "kw-chip--neutral" };
  }
  return { label: t(`play.restrict.${m.Restrict}`, { defaultValue: m.Restrict }), tone: "kw-chip--debuff" };
}

function SectionLabel({ text }: { text: string }) {
  return <div className="mb-1 mt-1 text-[10px] uppercase tracking-wide text-fg-muted">{text}</div>;
}

function Badge({ text, tone }: { text: string; tone: "warn" }) {
  const cls = tone === "warn" ? "border-warning/50 bg-warning/10 text-warning-text" : "";
  return <span className={`kw-chip ${cls}`}>{text}</span>;
}

