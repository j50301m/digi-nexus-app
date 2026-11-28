import type { MotionState } from "./motionState";
import type { ArrivalSlot } from "../../lib/arrivalLayout";
import { matchResult } from "../../lib/matchResult";
import { forwardRef, useCallback, useEffect, useImperativeHandle, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { createPortal } from "react-dom";
import {
  DndContext,
  DragOverlay,
  PointerSensor,
  defaultDropAnimationSideEffects,
  pointerWithin,
  useDroppable,
  useSensor,
  useSensors,
  type DragEndEvent,
  type DragMoveEvent,
  type DragStartEvent,
  type DropAnimation,
  type Modifier,
} from "@dnd-kit/core";
import { CSS } from "@dnd-kit/utilities";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { Action, ActionCost, Answer, AttackContext, InstanceView, MatchState, PlayerSideView } from "../../types";
import { MATCH_POST_TIMEOUT_MS } from "../../api/client";
import { BattleDndContext, useBattleDnd } from "./battleDnd";
import {
  BATTLE_ZONE_ID,
  HAND_SORT_ZONE_ID,
  breedingMoveId,
  buildCostLookup,
  buildDragIndex,
  costUnion,
  handDragIndex,
  isBreedingMoveId,
  OPP_PLAYER_ID,
  type DragOption,
} from "./legalIndex";
import { battleLane, labelText, breedingChoiceLabels, buildIidTop, costLabel, describeAction, cardName, handNumbers, topFace, type CardMap, type LabelCtx } from "./format";
import type { Ghost } from "./ghostPlan";
import { nextHidden, NO_HIDDEN } from "./hiddenInstances";
import InstanceCard from "./InstanceCard";
import HandFan, { HandDragCard } from "./HandFan";
import { useHandOrder } from "./handOrder";
import MemoryBar from "./MemoryBar";
import SecurityStack from "./SecurityStack";
import ZoneStack from "./ZoneStack";
import CardInspector, { useInspector, type InspectSubject } from "./CardInspector";
import DeclaredCards from "./DeclaredCards";
import { useBattleHover } from "./HoverDetail";
import AttackLine from "./AttackLine";
import BoardOverlay, { type ArrowTone, type BoardLine } from "./BoardOverlay";
import CutInLayer from "./CutInLayer";
import MoveLayer from "./MoveLayer";
import type { PresentationCue } from "./presentationPlan";
import { useFitRow } from "./useFitRow";
import { useBarFitScale } from "./useBarFitScale";
import { useStageScale } from "./useStageScale";
import { BoardAnchorProvider, useBoardAnchor } from "./battleAnchors";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";

type HandDropTarget = { index: number };

/* dnd-kit's DEFAULT drop animation measures the released card transform-AGNOSTICALLY — that
 * strips the stage's fit-scale, so its glide delta mixes unscaled layout coordinates with the
 * overlay's visual position. Under a scaled stage the "glide" degenerated into ~250ms of the
 * card hanging at the release point, after which the real card popped in — the reported
 * "release, stall, then it moves". Both rects here are LIVE client rects, so the delta lives
 * in the same visual space the overlay animates in and the slide starts at once. */
const SORT_DROP_ANIMATION: DropAnimation = {
  duration: 200,
  easing: "ease",
  keyframes({ active, dragOverlay, transform }) {
    const initial = transform.initial;
    const last = { transform: CSS.Transform.toString(initial) };
    const a = active.node?.getBoundingClientRect();
    const o = dragOverlay.node?.getBoundingClientRect();
    if (!a || !o) return [last, last];
    return [
      last,
      {
        transform: CSS.Transform.toString({
          ...initial,
          x: initial.x + a.left - o.left,
          y: initial.y + a.top - o.top,
        }),
      },
    ];
  },
  sideEffects: defaultDropAnimationSideEffects({ styles: { active: { opacity: "0" } } }),
};

export function handCountOf(side: PlayerSideView | undefined): number {
  const h = side?.hand;
  return side?.hand_count ?? (h ? ("Owned" in h ? h.Owned.length : h.Hidden.count) : 0);
}

/** Re-measure key for a lane's fit/overlap pass: suspension flips change a card's footprint
 * (a suspended card lies sideways, wider than upright), so the fan must recompute without
 * waiting for a ResizeObserver round-trip through a wrapped (taller) row. */
function fitKeyOf(insts: InstanceView[]): string {
  return insts.map((i) => (i.suspended ? "s" : "u")).join("");
}

export default function BattleTable({
  state,
  onAct,
  onAnswer,
  disabled,
  resolving,
  waitingOpponent,
  statusHint,
  onCutInBusy,
  nonce,
  boardSeq,
  cutInSpeed,
  arrivals,
  presentationJobs,
  onPresentationComplete,
  nextHand,
  motion,
  onPeeling,
  presentationStage,
  oppHandCount,
  youHandCount,
  dropDecorative,
  boardCatchingUp,
  resyncing,
  pendingAttack,
}: {
  state: MatchState;
  onAct: (a: Action) => void;
  onAnswer: (a: Answer) => void;
  disabled: boolean;
  /** A server action is resolving. Today this always equals `disabled` (the presentation
   * queue no longer locks input) — the split is a deliberately kept seam: anything gating on
   * `resolving` (spinner, hand sorting) must never be re-frozen by a future wider lock. */
  resolving: boolean;
  /** The opponent (bot replay / PvP opponent's turn) is acting — the centre-bar note reads
   * "waiting for opponent" and stays up for the whole wait, not just while a submit flies. */
  waitingOpponent?: boolean;
  /** Transport-specific note shown in the centre-bar slot INSTEAD of the default
   * waiting/resolving text (online: ⏳ opponent deciding / ✓ mulligan locked). */
  statusHint?: React.ReactNode;
  /** ④: bubbled up so MatchView holds the decision modal while a cut-in is on screen. */
  onCutInBusy?: (busy: boolean) => void;
  /** Advances once per committed step (= `dataUpdatedAt`); keys the movement-animation pass. */
  nonce: number;
  /** Which board of the push the table is showing — forwarded to MoveLayer so its
   *  anchor snapshot rotates with the board rather than only with the push. */
  boardSeq?: number;
  /** Replay playback factor for the cut-in queue (see MatchView). */
  cutInSpeed?: number;
  arrivals?: ArrivalSlot[][];
  presentationJobs: PresentationCue[];
  onPresentationComplete: (id: number) => void;
  /** The current stage's hand, with proven arrivals masked while airborne. */
  nextHand: string[];
  /** Verified destination board for the current move cue. */
  motion: MotionState;
  onPeeling: (ids: readonly number[]) => void;
  presentationStage?: number | null;
  /** The current stage's opponent hand size before subtracting airborne arrivals. */
  oppHandCount?: number;
  youHandCount?: number;
  /** Presentation is behind: draw only the ghosts that carry meaning (see presentedView). */
  dropDecorative?: boolean;
  /** The AUTHORITATIVE pending attack context (`decision.prompt.attack`), for the block
   *  indicator — a decision affordance must not lag with the board. */
  pendingAttack?: AttackContext | null;
  /** Cards the hand holds but the presentation has not reached yet — masked until it does, so
  /** The board is still catching up with what already happened. Board-aimed input is locked
   *  for this whole window, so it MUST be visible — a locked board with no sign of life is
   *  exactly what reads as "the game froze". Deliberately not folded into `resolving`, which
   *  gates hand sorting and must stay free. */
  boardCatchingUp?: boolean;
  /** The board stream did not add up and MatchView is showing its own "re-syncing"
   *  panel. The centre HUD must not narrate a second, different story underneath it. */
  resyncing?: boolean;
}) {
  const { t } = useTranslation();
  const reduced = usePrefersReducedMotion();
  const viewer = state.view.viewer;
  const opp = viewer === 0 ? 1 : 0;
  const cards = state.cards;
  // Reserve verified arrival slots before their ghosts land.
  const viewerHand = nextHand;
  const { entries: orderedHand, move: moveHand } = useHandOrder(viewerHand, viewer);
  const breedingLabels = breedingChoiceLabels(state);
  // The ChooseMode index for "move a breeding Digimon to the battle area", when offered.
  const breedingMoveIdx = breedingLabels?.indexOf("move") ?? -1;
  // The "nothing" mode = skip breeding — the phase-advance during the breeding choice (Pass /
  // AdvancePhase aren't legal then). Surfaced as a prominent control in the centre HUD bar so it
  // is as discoverable as the normal phase controls; the small link by the egg deck is contextual
  // but easy to miss (read as "can't pass breeding").
  const breedingSkipIdx = breedingLabels?.indexOf("nothing") ?? -1;
  const onSkipBreeding =
    breedingLabels && breedingSkipIdx >= 0 ? () => onAnswer({ Number: breedingSkipIdx }) : undefined;
  // "Nothing" as the ONLY breeding mode = the player literally has no other move this phase —
  // breathe the skip button so they see where to go (no pulse when hatch/move are on offer).
  const skipPulse = breedingLabels?.length === 1 && breedingSkipIdx >= 0;

  const index = useMemo(
    () => buildDragIndex(state.legal_actions, state.action_costs),
    [state.legal_actions, state.action_costs],
  );
  // The two zones whose cards can act without being dragged anywhere. They need their own
  // affordance for exactly that reason: nothing in the drag index knows about them.
  const handActivatable = useMemo(
    () =>
      new Set(
        state.legal_actions.flatMap((a) =>
          typeof a !== "string" && "ActivateHandMain" in a ? [a.ActivateHandMain.hand_idx] : [],
        ),
      ),
    [state.legal_actions],
  );
  const activatableIids = useMemo(
    () =>
      new Set(
        state.legal_actions.flatMap((a) =>
          typeof a !== "string" && "ActivateMain" in a ? [a.ActivateMain.iid] : [],
        ),
      ),
    [state.legal_actions],
  );
  const trashHasAction = useMemo(
    () => state.legal_actions.some((a) => typeof a !== "string" && "ActivateTrashMain" in a),
    [state.legal_actions],
  );
  // Same labels the fallback list uses — an activation button says what it activates whichever
  // door the player came through.
  const labelCtx = useActionLabelCtx(state);
  const [activeSource, setActiveSource] = useState<string | null>(null);
  const insp = useInspector(state.view);
  const [choice, setChoice] = useState<DragOption[] | null>(null);
  // #23: sides whose breeding slot has an airborne hatch ghost — the resting card there is
  // hidden (`.egg-pile.is-hatching`) until the ghost lands, so the egg doesn't show under the
  // hatch reveal. MoveLayer reports the live set; guard the setState to skip no-op renders.
  const [hatchingSides, setHatchingSides] = useState<Set<"you" | "opp">>(new Set());
  const onHatching = useCallback((sides: ("you" | "opp")[]) => {
    setHatchingSides((prev) =>
      prev.size === sides.length && sides.every((s) => prev.has(s)) ? prev : new Set(sides),
    );
  }, []);
  const [handDrawHide, setHandDrawHide] = useState<ReadonlySet<number>>(NO_HIDDEN);
  const onHandDraw = useCallback((indices: readonly number[]) => {
    setHandDrawHide(prev => prev.size === indices.length && indices.every(i => prev.has(i)) ? prev : new Set(indices));
  }, []);
  // Opponent card backs appear as their corresponding ghosts land.
  const [oppDrawInFlight, setOppDrawInFlight] = useState(0);
  const onOppHandDraw = useCallback((count: number) => {
    setOppDrawInFlight((prev) => (prev === count ? prev : count));
  }, []);
  const youHandDisplay = Math.max(0, (youHandCount ?? handCountOf(state.view.players[viewer])) - handDrawHide.size);
  const oppHandDisplay = Math.max(
    0,
    (oppHandCount ?? handCountOf(state.view.players[opp])) - oppDrawInFlight,
  );
  // A ghost speaking for a board card hides that card's tile while it flies — and only while it
  // flies: the board advances to the frame the ghost was explaining in the same paint the ghost
  // disappears, so there is no window in which a departed card could stand back up.
  const [hidden, setHidden] = useState<ReadonlySet<number>>(NO_HIDDEN);
  const onSourceGhosts = useCallback((airborne: readonly Ghost[]) => {
    setHidden((prev) => nextHidden(prev, airborne));
  }, []);
  const onPeeledFaces = useCallback((peels: { iid: number; face: string }[]) => {
    onPeeling([...new Set(peels.map(peel => peel.iid))]);
  }, [onPeeling]);
  const cutInJob = presentationJobs.find(
    (cue): cue is Extract<PresentationCue, { kind: "cutin" }> => cue.kind === "cutin",
  );
  const moveJob = presentationJobs.find(
    (cue): cue is Extract<PresentationCue, { kind: "move" }> => cue.kind === "move",
  );
  const lineJob = presentationJobs.find(
    (cue): cue is Extract<PresentationCue, { kind: "attack-line" }> => cue.kind === "attack-line",
  );
  // A hand card released over a legal target lands on that target IMMEDIATELY, without waiting for
  // the action's ~100ms round trip. dnd-kit drops its drag transform on pointerup, so the card used
  // to snap back into the hand for that window — the release read as "nothing happened", and then
  // the card flew off on its own. Held as an offset from the card's own slot (per hand index, so a
  // second play mid-flight can't disturb the first), released when the next state lands or by the
  // safety timer below if the action was refused.
  const [handPins, setHandPins] = useState<ReadonlyMap<number, { dx: number; dy: number }>>(
    () => new Map(),
  );
  // Where the released card is sitting on screen — MoveLayer starts its flight from here instead
  // of the hand row's centre, so the card continues from the drop rather than jumping back first.
  const playOriginRef = useRef<{ x: number; y: number; w: number; h: number } | null>(null);
  const pinTimers = useRef<number[]>([]);
  const pinPlayed = (idx: number, dx: number, dy: number) => {
    setHandPins((prev) => new Map(prev).set(idx, { dx, dy }));
    // Last-resort release for a request that never settles at all, so the card can't sit off-hand
    // forever. Borrowed from the HTTP transport's own abort bound — NOT an animation duration: a
    // hold is meant to last however long the round trip does, and a bot drive runs inside that
    // same request (a hard/expert SearchBot turn is seconds, not milliseconds). Hard-coding 2s
    // here snapped the card back into the hand mid-flight, which is exactly the jump the pin
    // exists to prevent. On hotseat the two paths below settle first (the fetch aborts on this
    // same bound); on the WS transport, whose `pending` has no per-request timeout, this timer
    // can be the only thing that fires — hence a ballpark that suits both, not a guarantee.
    pinTimers.current.push(
      window.setTimeout(
        () =>
          setHandPins((prev) => {
            if (!prev.has(idx)) return prev;
            const next = new Map(prev);
            next.delete(idx);
            return next;
          }),
        MATCH_POST_TIMEOUT_MS,
      ),
    );
  };
  const clearPinTimers = () => {
    pinTimers.current.forEach(window.clearTimeout);
    pinTimers.current = [];
  };
  // A LAYOUT effect, not a passive one: MoveLayer spawns the incoming ghost in its own layout
  // effect, so clearing after paint left one frame where the NEW hand (re-indexed by the played
  // card leaving) still wore the old pin — and since pins are keyed by slot index, that frame
  // teleported whichever neighbour had shifted into the vacated slot.
  useLayoutEffect(() => {
    // A new push landed — whatever it did to the hand is now the truth.
    setHandPins((prev) => (prev.size === 0 ? prev : new Map()));
    clearPinTimers();
  }, [state]);
  // The action settled without changing the state = it was refused. `disabled` mirrors the
  // in-flight mutation, so this releases the card as soon as the game knows, instead of leaving it
  // sitting on the board for the rest of the safety window with the error already on screen.
  const wasDisabled = useRef(disabled);
  useEffect(() => {
    const settled = wasDisabled.current && !disabled;
    wasDisabled.current = disabled;
    if (!settled) return;
    setHandPins((prev) => (prev.size === 0 ? prev : new Map()));
    // The origin dies with the pins here too — a refused action produces no ghost to consume it,
    // so leaving it set handed the next unrelated Played/Digivolved flight this stale drop point.
    playOriginRef.current = null;
    clearPinTimers();
  }, [disabled]);
  useEffect(() => clearPinTimers, []);
  // The drag arrow updates every pointer frame — keep it OFF React state so the whole board
  // doesn't re-render on each move (that lagged the dragged card). It is driven imperatively.
  const dragArrowRef = useRef<DragArrowHandle>(null);
  const dragActiveRef = useRef(false);
  const handDropRef = useRef<HandDropTarget | null>(null);
  // The cost preview shown as a ghost landing on the memory gauge. Unlike the
  // arrow it only changes when the hovered TARGET changes, so React state is fine — the
  // ref-guard bails per-frame drag moves that resolve to the same cost (no board re-render).
  const [memPreview, setMemPreview] = useState<ActionCost | null>(null);
  const memPreviewRef = useRef<ActionCost | null>(null);
  const setPreview = (c: ActionCost | null) => {
    const prev = memPreviewRef.current;
    if (prev === c || (prev != null && c != null && prev.min === c.min && prev.max === c.max)) return;
    memPreviewRef.current = c;
    setMemPreview(c);
  };
  // A committed step can remove the hovered control without a mouseleave (React fires none
  // on unmount — e.g. the turn flips or a bot step lands mid-hover), which would strand the
  // ghost against the NEW memory value. Every step delivers a fresh legal_actions array, so
  // its identity is the "board moved on" signal; the next pointer move re-derives the preview.
  useEffect(() => {
    memPreviewRef.current = null;
    setMemPreview(null);
  }, [state.legal_actions]);
  // Stable context value so dnd consumers don't churn when this component re-renders.
  // Sorting locks only on `resolving` (a real unresolved request): the presentation-drain
  // part of `disabled` must not freeze the local-only hand sort (behaviour).
  const dndValue = useMemo(
    () => ({ index, activeSource, busy: disabled, sortBusy: resolving }),
    [index, activeSource, disabled, resolving],
  );
  // Any pending decision raised during an attack carries who is attacking what (display
  // only — blocks explicitly, every other mid-attack pause via the engine post-fill)
  // → indicator line, so retarget/counter prompts aren't answered blind.
  // The block indicator belongs to the DECISION, not to the board, so it follows the
  // authoritative state like the dialog does. Reading it off the held board kept the line
  // drawn after the player had already answered — so the old line and the re-aimed one were
  // on screen together until the board caught up.
  const blockAttack = pendingAttack ?? null;
  // A Player target anchors to the DEFENDER's security — the opponent's when the pending
  // attack was declared by the viewer's own Digimon (when-attacking picks), the viewer's
  // otherwise (block/retarget windows).
  const attackerIsYours =
    blockAttack != null && state.view.players[viewer].battle.some((i) => i.iid === blockAttack.attacker);
  // The field instance whose effect raised the pending decision — ring it on the board so
  // the player sees which copy is firing when several are out. `null` for off-field / system picks.
  const firingIid = state.decision?.prompt.source_iid ?? null;

  // Pointer (mouse + touch) only; a small activation distance lets a tap fall through to the
  // inspect handler. Keyboard users act via the always-on fallback action list.
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 6 } }));

  // Short-viewport fit: the stage lays out at its natural size and is scaled down to the
  // available height.
  const { stageRef, scaleRef, frozenRef, reapply } = useStageScale();
  // Board actions keep the original visual-centre collision contract. Hand sorting is a
  // separate fallback that is considered only inside the hand-row droppable.
  const collide = useMemo(
    () =>
      (args: Parameters<typeof pointerWithin>[0]) => {
        const { initial, translated } = args.active.rect.current;
        let point = args.pointerCoordinates;
        if (initial && translated) {
          const s = scaleRef.current;
          point = {
            x: initial.left + initial.width / 2 + (translated.left - initial.left) * s,
            y: initial.top + initial.height / 2 + (translated.top - initial.top) * s,
          };
        }
        const hits = pointerWithin({ ...args, pointerCoordinates: point });
        const src = String(args.active.id);
        // While input is locked (presentation drain) the only live drag is a hand sort —
        // board targets must not light up / resolve, or the drop would read as a refused play.
        const wanted = disabled
          ? new Set<string>()
          : isBreedingMoveId(src)
            ? new Set([BATTLE_ZONE_ID])
            : index.targetsFor(src);
        const handSource = handDragIndex(src);
        const valid = hits.filter((hit) => wanted.has(String(hit.id)));
        if (valid.length > 0) {
          handDropRef.current = null;
          return valid;
        }
        if (handSource != null && point && hits.some((hit) => String(hit.id) === HAND_SORT_ZONE_ID)) {
          const slots = Array.from(args.droppableRects.entries())
            .map(([id, rect]) => ({ id, index: handDragIndex(String(id)), rect }))
            .filter(
              (slot): slot is { id: typeof slot.id; index: number; rect: typeof slot.rect } => slot.index != null,
            )
            .sort((a, b) => a.rect.left - b.rect.left);
          const target = slots.reduce<(typeof slots)[number] | null>((closest, slot) => {
            if (!closest) return slot;
            const distance = Math.abs(point.x - (slot.rect.left + slot.rect.width / 2));
            const closestDistance = Math.abs(point.x - (closest.rect.left + closest.rect.width / 2));
            return distance < closestDistance ? slot : closest;
          }, null);
          if (target) {
            handDropRef.current = { index: target.index };
            return [{ id: target.id }];
          }
        }
        handDropRef.current = null;
        return hits;
      },
    [index, scaleRef, disabled],
  );

  // dnd-kit applies drag deltas in the card's LOCAL space, so under a scaled stage the
  // pointer delta (client px) must be divided by the scale or the dragged card trails
  // the pointer.
  const unscaleDrag = useMemo<Modifier>(
    () => (args) => {
      const s = scaleRef.current;
      const t = args.transform;
      return s === 1 ? t : { ...t, x: t.x / s, y: t.y / s };
    },
    [scaleRef],
  );
  // The sortable source stops moving when a hand card crosses onto a non-sortable board target.
  // dnd-kit's DragOverlay is viewport-fixed, so cancel the stage unscale that the shared
  // DndContext applies to in-stage cards.
  const overlayModifiers = useMemo<Modifier[]>(
    () => [
      ({ transform }) => {
        const s = scaleRef.current;
        return s === 1 ? transform : { ...transform, x: transform.x * s, y: transform.y * s };
      },
    ],
    [scaleRef],
  );
  // The fit-scale is frozen while EITHER a drag or a cut-in is in flight — both are moments
  // the board must not silently rescale under the player (a drag would drift the card; a
  // cut-in would zoom the whole table as breeding controls / played cards reflow it). Two
  // independent reasons so one clearing can't unfreeze while the other still holds.
  const dragFreeze = useRef(false);
  const cutFreeze = useRef(false);
  const applyFreeze = () => {
    frozenRef.current = dragFreeze.current || cutFreeze.current;
    if (!frozenRef.current) reapply(); // settle to the real scale once BOTH clear
  };
  // Wave 6: a cut-in freezes the board so its cinematic never coincides with a
  // fit-scale jump. `onCutInBusy` still bubbles up (it also holds the decision modal).
  const onCutBusy = (busy: boolean) => {
    cutFreeze.current = busy;
    applyFreeze();
    onCutInBusy?.(busy);
  };
  // The hover-detail popup must not linger over the board while dragging —
  // pointer capture keeps mouseleave from ever firing on the grabbed card, so the popup
  // otherwise stays anchored where the drag began.
  const hover = useBattleHover();
  // A release that COMMITS an action holds the card at the drop point (the pin) — the overlay
  // must vanish instantly there. Every other release (sort / cancel / refused) glides the
  // overlay home instead of teleporting it into its slot, which read as a stutter on each drop.
  const [overlayAnimOff, setOverlayAnimOff] = useState(false);
  const onDragStart = (e: DragStartEvent) => {
    dragActiveRef.current = true;
    handDropRef.current = null;
    setOverlayAnimOff(false);
    setActiveSource(String(e.active.id));
    dragArrowRef.current?.set(null);
    setPreview(null);
    hover.onLeave();
    // Freeze the fit-scale for the whole drag (see useStageScale) — cleared in onDragEnd /
    // onDragCancel (a concurrent cut-in keeps its own hold via cutFreeze).
    dragFreeze.current = true;
    applyFreeze();
  };
  // Draw an arrow from the card's origin to where it's being dragged, labelled with the
  // action the current drop target would fire (the cursor-end affordance) and its cost.
  const onDragMove = (e: DragMoveEvent) => {
    if (!dragActiveRef.current) return;
    // Input locked ⇒ the live drag can only be a hand sort: no action arrow, no cost preview.
    if (disabled) {
      dragArrowRef.current?.set(null);
      setPreview(null);
      return;
    }
    const { initial, translated } = e.active.rect.current;
    if (!initial || !translated) return;
    const src = String(e.active.id);
    const over = e.over ? String(e.over.id) : undefined;
    if (handDragIndex(src) != null) {
      if (handDropRef.current) {
        dragArrowRef.current?.set(null);
        setPreview(null);
        return;
      }
    }
    let tone: ArrowTone = "accent";
    let label: string | undefined;
    if (isBreedingMoveId(src)) {
      tone = "accent-2"; // breeding move → green
      if (over !== BATTLE_ZONE_ID) {
        dragArrowRef.current?.set(null);
        setPreview(null);
        return;
      }
      label = t("play.dragKind.move");
      setPreview(null);
    } else {
      const opts = over ? index.resolve(src, over) : [];
      if (opts.length === 0) {
        dragArrowRef.current?.set(null);
        setPreview(null);
        return;
      }
      const kind = opts[0]?.kind;
      if (kind === "attack") tone = "danger";
      label = kind ? t(`play.dragKind.${kind}`) : undefined;
      // An ambiguous drop (digivolve vs link) previews the combined span; the ChoiceMenu
      // that follows the drop shows each option's exact cost. The cost itself is shown
      // only on the memory gauge (the readout + the ghost landing) — a label on the arrow
      // or drop badge sits under the dragged card and gets covered.
      setPreview(costUnion(opts));
    }
    // `translated` moves by the (unscale-modified) LOCAL delta; map it back to client px for
    // the fixed-position arrow overlay so the arrow head stays on the visually dragged card.
    const s = scaleRef.current;
    dragArrowRef.current?.set({
      x1: initial.left + initial.width / 2,
      y1: initial.top + initial.height / 2,
      x2: initial.left + initial.width / 2 + (translated.left - initial.left) * s,
      y2: initial.top + initial.height / 2 + (translated.top - initial.top) * s,
      label,
      tone,
    });
  };
  const onDragEnd = (e: DragEndEvent) => {
    dragActiveRef.current = false;
    const src = String(e.active.id);
    // Read the fit-scale BEFORE unfreezing: `applyFreeze` re-measures and can change it, and the
    // drop offset below must be un-scaled by the scale the drag actually happened under — using
    // the post-unfreeze value put the released card in the wrong place.
    const dragScale = scaleRef.current || 1;
    const handSource = handDragIndex(src);
    const handTarget = handSource != null ? handDropRef.current : null;
    handDropRef.current = null;
    setActiveSource(null);
    dragArrowRef.current?.set(null);
    setPreview(null);
    dragFreeze.current = false;
    applyFreeze();
    // A sort commit is local-only — it needs the narrow sort lock, not the presentation lock.
    if (handSource != null && handTarget != null) {
      if (!resolving) moveHand(handSource, handTarget.index);
      return;
    }
    if (disabled) return;
    if (!e.over) return;
    // One action at a time. `busy` already stops a drag from STARTING, but a drag that began
    // while the board was idle can still be in the player's hand when the previous action goes
    // in flight (dnd-kit does not cancel a live drag when its `disabled` flips) — so the commit
    // point needs the same gate, or that release would queue a second action against a board
    // the server has already moved past. Dropping it here also means no pin is left behind.
    // Breeding move: drag the breeding Digimon onto the battle area to answer ChooseMode "move".
    if (isBreedingMoveId(src)) {
      if (String(e.over.id) === BATTLE_ZONE_ID && breedingMoveIdx >= 0) onAnswer({ Number: breedingMoveIdx });
      return;
    }
    const opts = index.resolve(src, String(e.over.id));
    if (opts.length === 0) return;
    if (src.startsWith("hand:")) {
      const idx = Number(src.slice(5));
      const from = e.active.rect.current.initial;
      // Remember the release point for BOTH direct and ambiguous drops. A digivolve/link choice
      // may be answered later, but its landing animation must still start where the card was
      // released instead of falling back to the hand-row anchor.
      const raw = e.delta;
      if (Number.isFinite(raw.x) && Number.isFinite(raw.y)) {
        if (opts.length === 1) {
          // The pin owns this release: the real card holds at the drop point, so the overlay
          // must cut out instantly (its glide-home would also blank the pinned card).
          setOverlayAnimOff(true);
          pinPlayed(idx, raw.x, raw.y);
        }
        // The ghost layer is viewport-fixed, so convert the stage-local delta back to client px.
        if (from) {
          playOriginRef.current = {
            x: from.left + from.width / 2 + raw.x * dragScale,
            y: from.top + from.height / 2 + raw.y * dragScale,
            w: from.width,
            h: from.height,
          };
        }
      }
    }
    if (opts.length === 1) {
      onAct(opts[0].action);
    } else setChoice(opts); // ambiguous (e.g. digivolve vs link onto the same target)
  };
  const draggedHandIndex = activeSource == null ? null : handDragIndex(activeSource);
  const draggedHand =
    draggedHandIndex == null ? undefined : orderedHand.find((entry) => entry.sourceIndex === draggedHandIndex);

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={collide}
      modifiers={[unscaleDrag]}
      onDragStart={onDragStart}
      onDragMove={onDragMove}
      onDragEnd={onDragEnd}
      onDragCancel={() => {
        dragActiveRef.current = false;
        handDropRef.current = null;
        setActiveSource(null);
        dragArrowRef.current?.set(null);
        setPreview(null);
        dragFreeze.current = false;
        applyFreeze();
      }}
    >
      <BattleDndContext.Provider value={dndValue}>
        <BoardAnchorProvider>
          <div
            ref={stageRef}
            className="stage app-grid flex flex-col gap-1 rounded-lg border border-border bg-bg/40 p-1.5 sm:p-2"
            onContextMenu={(e) => e.preventDefault()}
          >
            {/* Full-board cut-in overlay (phase / turn / attack / verdict). */}
            <CutInLayer
              job={cutInJob}
              onComplete={onPresentationComplete}
              onBusyChange={onCutBusy}
              speed={cutInSpeed}
            />

            {/* The board (opponent hand + both halves + centre HUD) takes all height left above
                the player's hand, which is pinned full-height below — so the hand is never clipped. */}
            <div className="board-region">
              <div className="board-topline">
                <DeclaredCards view={state.view} cards={cards} onInspect={insp.open} />
                <OppHandRow count={oppHandDisplay} t={t} />
              </div>

              <PlayerHalf
                side={state.view.players[opp]}
                arrivals={arrivals?.[opp]}
                owner="opp"
                cards={cards}
                isTurn={state.view.turn === opp}
                onInspect={insp.open}
                firingIid={firingIid}
                hatching={hatchingSides.has("opp")}
                hidden={hidden}
              />

              <CentreBar
                state={state}
                viewer={viewer}
                opp={opp}
                disabled={disabled}
                resolving={resolving}
                boardCatchingUp={boardCatchingUp}
                resyncing={resyncing}
                onAct={onAct}
                onSkipBreeding={onSkipBreeding}
                skipPulse={skipPulse}
                memPreview={memPreview}
                waitingOpponent={waitingOpponent}
                statusHint={statusHint}
                oppHand={oppHandDisplay}
                youHand={youHandDisplay}
                t={t}
              />

              <PlayerHalf
                side={state.view.players[viewer]}
                arrivals={arrivals?.[viewer]}
                owner="you"
                trashHint={trashHasAction ? t("play.act.canActivate") : undefined}
                activatableIids={activatableIids}
                cards={cards}
                isTurn={state.view.turn === viewer}
                onInspect={insp.open}
                breedingLabels={breedingLabels}
                onAnswer={onAnswer}
                disabled={disabled}
                firingIid={firingIid}
                hatching={hatchingSides.has("you")}
                hidden={hidden}
              />
            </div>

            <HandFan
              hand={orderedHand}
              cards={cards}
              handActivatable={handActivatable}
              anchorKey="hand:you"
              drawingIndices={handDrawHide}
              pins={handPins}
              scaleRef={scaleRef}
              onInspect={(number, sourceIndex) =>
                insp.open({ kind: "card", number, origin: { zone: "hand", index: sourceIndex, owner: "you" } })
              }
            />

            <Fallback state={state} onAct={onAct} disabled={disabled} onPreview={setPreview} />
          </div>
          {/* Stays MOUNTED (children conditional): unmounting at drag end would kill the
              drop animation that glides a sorted/cancelled card into its slot. */}
          {/* `reduced`: the drop glide is WAAPI (JS-driven) — the global reduced-motion CSS
              guard can't reach it, so it must gate here like every other JS animation layer. */}
          <DragOverlay
            dropAnimation={overlayAnimOff || reduced ? null : SORT_DROP_ANIMATION}
            modifiers={overlayModifiers}
          >
            {draggedHand ? <HandDragCard number={draggedHand.number} cards={cards} /> : null}
          </DragOverlay>
          <DragArrow ref={dragArrowRef} />
          {/* Card-movement ghosts (play / digivolve / draw / delete / attack lunge) — a fixed,
              click-through overlay that reads anchors; never touches the board or dnd transforms. */}
          <MoveLayer
            job={moveJob}
            stageId={presentationStage}
            onComplete={onPresentationComplete}
            cards={cards}
            viewer={viewer}
            nonce={nonce}
            boardSeq={boardSeq}
            motion={motion}
            speed={cutInSpeed}
            suppressShake={activeSource != null}
            onHatching={onHatching}
            onHandDraw={onHandDraw}
            onOppHandDraw={onOppHandDraw}
            onSourceGhosts={onSourceGhosts}
            onPeeledFaces={onPeeledFaces}
            playOriginRef={playOriginRef}
            dropDecorative={dropDecorative}
          />
          <AttackLine pending={blockAttack} mine={attackerIsYours} job={lineJob}
            label={t("play.dragKind.attack")} onComplete={onPresentationComplete}
            speed={cutInSpeed} reduced={reduced} />
        </BoardAnchorProvider>
      </BattleDndContext.Provider>

      {insp.subject && (
        <CardInspector
          view={state.view}
          subject={insp.subject}
          handAdvisory={insp.subject.kind === "card" ? state.view.assembly_notes?.find(([card]) => card === (insp.subject?.kind === "card" ? insp.subject.number : undefined))?.[1] : undefined}
          cards={cards}
          actions={state.legal_actions}
          describe={(a) => describeAction(a, labelCtx)}
          onAct={(a) => {
            insp.close();
            onAct(a);
          }}
          onInspect={insp.push}
          onBack={insp.canBack ? insp.back : undefined}
          onClose={insp.close}
          returnFocusRef={insp.returnFocusRef}
          disabled={disabled}
        />
      )}

      {choice && (
        <ChoiceMenu
          options={choice}
          state={state}
          onPick={(a) => {
            setChoice(null);
            setPreview(null);
            onAct(a);
          }}
          onClose={() => {
            setChoice(null);
            setPreview(null);
            playOriginRef.current = null;
          }}
          onPreview={setPreview}
          escEnabled={!insp.subject}
        />
      )}
    </DndContext>
  );
}

interface DragArrowHandle {
  set: (line: BoardLine | null) => void;
}

/** The live drag arrow, owning its own per-frame state so updating it never re-renders the board.
 * The parent drives it imperatively via a ref from the dnd handlers. */
const DragArrow = forwardRef<DragArrowHandle>(function DragArrow(_props, ref) {
  const [line, setLine] = useState<BoardLine | null>(null);
  useImperativeHandle(ref, () => ({ set: setLine }), []);
  return <BoardOverlay lines={line ? [line] : []} markerId="drag-line" />;
});

/** The opponent's hand as a compact row of card backs across the top of the board. */
function OppHandRow({ count, t }: { count: number; t: TFunction }) {
  const anchor = useBoardAnchor("hand:opp");
  return (
    <div ref={anchor} className="opp-hand-row" aria-label={`${t("play.opponent")} · ${t("play.zone.hand")} ${count}`}>
      <div className="opp-hand">
        {Array.from({ length: count }).map((_, i) => (
          <span key={i} className="opp-hand-card card-back" />
        ))}
      </div>
    </div>
  );
}

/** One player's half — mirrored for the opponent (CSS `.half--opp`). Three columns:
 * left = security + support stack (Option over Egg/Breeding), centre = battle band
 * (Digimon over Tamer), right = deck / trash. */
function PlayerHalf({
  side,
  arrivals = [],
  owner,
  cards,
  isTurn,
  onInspect,
  breedingLabels,
  onAnswer,
  disabled,
  firingIid,
  hatching,
  hidden,
  trashHint,
  activatableIids,
}: {
  side: PlayerSideView;
  arrivals?: ArrivalSlot[];
  owner: "you" | "opp";
  cards: CardMap;
  isTurn: boolean;
  onInspect: (s: InspectSubject) => void;
  breedingLabels?: string[] | null;
  onAnswer?: (a: Answer) => void;
  disabled?: boolean;
  /** Iid of the instance whose effect raised the pending decision (ring it). */
  firingIid?: number | null;
  /** #23: a hatch ghost is landing on this side — hide the resting breeding card under it. */
  hatching?: boolean;
  /** Live card ids currently represented by a flying overlay card. */
  hidden: ReadonlySet<number>;
  /** Shown on the trash pile when something in it can be activated. Only ever passed for the
   * seat to act — `legal_actions` describes nobody else. */
  trashHint?: string;
  /** Instances with a legal `[Main]` activation (same seat caveat as `trashHint`). */
  activatableIids?: ReadonlySet<number>;
}) {
  const { t } = useTranslation();
  const eggDeckAnchor = useBoardAnchor(`eggdeck:${owner}`);
  const breedingAnchor = useBoardAnchor(`breeding:${owner}`);
  const digimon = side.battle.filter((i) => battleLane(topFace(i), cards) === "battle");
  const tamers = side.battle.filter((i) => battleLane(topFace(i), cards) === "tamer");
  const options = side.battle.filter((i) => battleLane(topFace(i), cards) === "option");

  const instCard = (inst: InstanceView) => (
    <InstanceCard
      key={inst.iid}
      inst={inst}
      cards={cards}
      owner={owner}
      activatable={activatableIids?.has(inst.iid) ?? false}
      firing={firingIid != null && inst.iid === firingIid}
      presentationHidden={hidden.has(inst.iid)}
      onInspect={() => onInspect({ kind: "instance", inst })}
    />
  );
  const security = (
    <SecurityStack
      count={side.security_count}
      faceup={side.security_faceup}
      cards={cards}
      side={owner}
      anchorKey={`sec:${owner}`}
      onInspect={onInspect}
    />
  );

  // Breeding-phase interactions (viewer only): the ChooseMode is answered by tapping the egg deck
  // (hatch), dragging the breeding Digimon to the battle area (move), or the skip button — instead
  // of a modal prompt.
  const breedingActive = owner === "you" && !!breedingLabels && !!onAnswer;
  const hatchIdx = breedingLabels?.indexOf("hatch") ?? -1;
  const moveIdx = breedingLabels?.indexOf("move") ?? -1;
  const eggDeckShown = side.egg_deck_count;
  const canHatch = breedingActive && hatchIdx >= 0 && side.egg_deck_count > 0;
  const breedingCard = (inst: InstanceView) => (
    <InstanceCard
      key={inst.iid}
      inst={inst}
      inBreeding
      cards={cards}
      owner={owner}
      moveDragId={breedingActive && moveIdx >= 0 ? breedingMoveId(inst.iid) : undefined}
      activatable={activatableIids?.has(inst.iid) ?? false}
      firing={firingIid != null && inst.iid === firingIid}
      presentationHidden={hidden.has(inst.iid)}
      onInspect={() => onInspect({ kind: "instance", inst, inBreeding: true })}
    />
  );

  return (
    <section className={`half half--${owner} ${isTurn ? "is-turn" : ""}`}>
      {/* Left: security + support stack (Option over Egg deck + Breeding). */}
      <div className="col col--left">
        <div className="sec-col">
          {owner === "opp" ? (
            <OppPlayerDropZone>{security}</OppPlayerDropZone>
          ) : (
            <SelfPlayerAnchor>{security}</SelfPlayerAnchor>
          )}
        </div>
        <div className="left-stack">
          <div className="option-zone">
            <span className="group-label">{t("play.zone.option")}</span>
            <FitRow count={options.length} fitKey={fitKeyOf(options)}>
              {options.map(instCard)}
            </FitRow>
            <ArrivalRow slots={arrivals.filter(slot => slot.lane === "option")} />
          </div>
          <div className="egg-zone">
            <span className="group-label">{t("play.zone.breeding")}</span>
            <div className="egg-row">
              <div className="egg-pile" ref={eggDeckAnchor}>
                {canHatch ? (
                  <button
                    type="button"
                    className="zone-stack zone-stack--egg is-clickable"
                    disabled={!!disabled}
                    onClick={() => onAnswer?.({ Number: hatchIdx })}
                    title={t("play.breedingTap")}
                  >
                    <span className="zone-stack-count">{eggDeckShown}</span>
                    <span className="egg-tap">{t("play.breedingTap")}</span>
                  </button>
                ) : eggDeckShown > 0 ? (
                  <div className="zone-stack zone-stack--egg">
                    <span className="zone-stack-count">{eggDeckShown}</span>
                  </div>
                ) : (
                  // An exhausted egg deck is an empty slot, not a card back labelled 0.
                  <div className="slot-empty" title={`${t("play.zone.breeding")}: 0`} />
                )}
              </div>
              <div className={`egg-pile ${hatching ? "is-hatching" : ""}`} ref={breedingAnchor}>
                <FitRow count={side.breeding.length} fitKey={fitKeyOf(side.breeding)}>
                  {side.breeding.map(breedingCard)}
                </FitRow>
              </div>
            </div>
          </div>
          {/* No secondary skip-breeding button here: it appeared ONLY during breeding, so the
              left column (and thus the whole player half) grew ~23px at every turn start —
              which recomputed the fit-scale exactly as the 育成/主要 phase cut-in played, the
              "cut-in zooms the board" report. The prominent centre-HUD skip button (CentreBar
              `onSkipBreeding`) is the sole, layout-stable skip affordance. */}
        </div>
      </div>

      {/* Centre: battle band — Digimon (top) over Tamer (bottom). */}
      <div className="col col--centre">
        <div className="battle-band">
          {owner === "you" ? (
            <ViewerDigimonGroup label={t("play.zone.battle")} count={digimon.length} fitKey={fitKeyOf(digimon)} arrivals={arrivals.filter(slot => slot.lane === "battle")}>
              {digimon.map(instCard)}
            </ViewerDigimonGroup>
          ) : (
            <Group label={t("play.zone.battle")} count={digimon.length} fitKey={fitKeyOf(digimon)} arrivals={arrivals.filter(slot => slot.lane === "battle")} corner>
              {digimon.map(instCard)}
            </Group>
          )}
          <div className="band-bottom">
            <Group label={t("play.zone.tamer")} count={tamers.length} fitKey={fitKeyOf(tamers)} arrivals={arrivals.filter(slot => slot.lane === "tamer")} corner>
              {tamers.map(instCard)}
            </Group>
          </div>
        </div>
      </div>

      {/* Right: deck / trash. */}
      <div className="col col--right">
        <div className="zone-row">
          <ZoneStack
            labelKey="play.zone.deck"
            count={side.deck_count}
            variant="deck"
            anchorKey={`deck:${owner}`}
          />
          <ZoneStack
            labelKey="play.zone.trash"
            count={side.trash_count ?? side.trash.length}
            variant="trash"
            anchorKey={`trash:${owner}`}
            hint={trashHint}
            onClick={side.trash.length ? () =>
              onInspect({
                kind: "list",
                titleKey: "play.zone.trash",
                numbers: side.trash,
                zone: "trash",
                owner,
              }) : undefined
            }
          />
        </div>
      </div>
    </section>
  );
}

/** A lane of cards that fans/overlaps to always fit its width (`useFitRow`), with a faint empty
 * slot when there are none. The single `.group-row` building block reused by every zone.
 * `fitKey` (when given) also re-fans on non-count width changes — suspension flips. */
function FitRow({ count, fitKey, children }: { count: number; fitKey?: string; children: React.ReactNode }) {
  const ref = useFitRow(fitKey ?? count);
  return (
    <div ref={ref} className="group-row">
      {count > 0 ? children : <span className="slot-empty" />}
    </div>
  );
}

function ArrivalRow({ slots = [] }: { slots?: ArrivalSlot[] }) {
  if (!slots.some(slot => slot.arriving)) return null;
  return <div className="arrival-layout" aria-hidden="true" inert>
    <FitRow count={slots.length} fitKey={slots.map(slot => `${slot.iid}:${slot.suspended}`).join(",")}>
      {slots.map(slot => <ArrivalCell key={slot.iid} slot={slot} />)}
    </FitRow>
  </div>;
}

function ArrivalCell({ slot }: { slot: ArrivalSlot }) {
  const ref = useBoardAnchor(slot.arriving ? `arrival:${slot.iid}` : null);
  return <div ref={ref} className={`board-card ${slot.suspended ? "is-suspended" : ""}`} />;
}

/** A labelled group of cards (no drop behaviour). Shows a faint empty slot when empty. */
function Group({
  label,
  count,
  fitKey,
  arrivals,
  corner,
  children,
}: {
  label: string;
  count: number;
  fitKey?: string;
  arrivals?: ArrivalSlot[];
  corner?: boolean;
  children: React.ReactNode;
}) {
  return (
    <div className={`group ${corner ? "group--corner" : ""}`}>
      <span className={`group-label ${corner ? "group-label--corner" : ""}`}>{label}</span>
      <FitRow count={count} fitKey={fitKey}>
        {children}
      </FitRow>
      <ArrivalRow slots={arrivals} />
    </div>
  );
}

/** The viewer's Digimon group — also the `PlayFromHand` / `UseOption` drop zone. Rendered once
 * (viewer half only), so the `BATTLE_ZONE_ID` droppable id stays unique. */
function ViewerDigimonGroup({
  label,
  count,
  fitKey,
  arrivals,
  children,
}: {
  label: string;
  count: number;
  fitKey?: string;
  arrivals?: ArrivalSlot[];
  children: React.ReactNode;
}) {
  const { index, activeSource, busy } = useBattleDnd();
  const drop = useDroppable({ id: BATTLE_ZONE_ID });
  // A breeding-move drag also targets the battle area (it answers ChooseMode, not a legal action).
  const breedMove = activeSource != null && isBreedingMoveId(activeSource);
  // `!busy`: a hand-sort drag during the presentation drain must not light the play zone.
  const valid = !busy && (breedMove || (activeSource != null && index.targetsFor(activeSource).has(BATTLE_ZONE_ID)));
  const kind =
    valid && drop.isOver ? (breedMove ? "move" : index.resolve(activeSource!, BATTLE_ZONE_ID)[0]?.kind) : undefined;
  return (
    <div ref={drop.setNodeRef} className={`group group--corner ${valid ? "is-playzone" : ""}`}>
      <span className="group-label group-label--corner">{label}</span>
      <FitRow count={count} fitKey={fitKey}>
        {children}
      </FitRow>
      <ArrivalRow slots={arrivals} />
      {kind && <ZoneDropLabel kind={kind} />}
    </div>
  );
}

/** Anchors the viewer's own player area (its security stack) for the block indicator line. */
function SelfPlayerAnchor({ children }: { children: React.ReactNode }) {
  const ref = useBoardAnchor("player:self");
  return <div ref={ref}>{children}</div>;
}

/** Wraps the opponent's security as the "attack the player" drop zone. Rendered once. */
function OppPlayerDropZone({ children }: { children: React.ReactNode }) {
  const { index, activeSource, busy } = useBattleDnd();
  const drop = useDroppable({ id: OPP_PLAYER_ID });
  const valid = !busy && activeSource != null && index.targetsFor(activeSource).has(OPP_PLAYER_ID);
  const kind = valid && drop.isOver ? index.resolve(activeSource, OPP_PLAYER_ID)[0]?.kind : undefined;
  return (
    <div ref={drop.setNodeRef} className={`relative rounded-md ${valid ? "drop-ok" : ""} ${valid && drop.isOver ? "drop-ok--over" : ""}`}>
      {children}
      {kind && <ZoneDropLabel kind={kind} />}
    </div>
  );
}

/** The "what this drop does" badge shown on a hovered drop zone. The action's cost is NOT
 * repeated here — the dragged card covers this badge; the memory gauge owns the cost display. */
function ZoneDropLabel({ kind }: { kind: string }) {
  const { t } = useTranslation();
  return (
    <span className="absolute inset-x-0 top-1/2 z-10 mx-auto w-fit -translate-y-1/2 rounded bg-accent-fill px-1.5 py-0.5 text-[11px] font-bold text-bg">
      {t(`play.dragKind.${kind}`)}
    </span>
  );
}

/** The centre HUD bar: opponent / phase / you status | memory gauge | controls. */
function CentreBar({
  state,
  viewer,
  opp,
  disabled,
  resolving,
  onAct,
  onSkipBreeding,
  skipPulse,
  memPreview,
  waitingOpponent,
  boardCatchingUp,
  resyncing,
  statusHint,
  oppHand,
  youHand,
  t,
}: {
  state: MatchState;
  viewer: number;
  opp: number;
  disabled: boolean;
  resolving: boolean;
  onAct: (a: Action) => void;
  /** When the viewer has the breeding-phase choice, the "skip breeding" (phase-advance) action. */
  onSkipBreeding?: () => void;
  /** Skip is the ONLY breeding option — breathe the button. */
  skipPulse?: boolean;
  /** The opponent (bot or PvP human) is acting — persistent "waiting for opponent" note. */
  waitingOpponent?: boolean;
  /** The board stream did not add up — see BattleTable's prop doc. */
  resyncing?: boolean;
  /** The board is still replaying what already happened — see BattleTable's prop doc. */
  boardCatchingUp?: boolean;
  /** Replaces the default note text (and its spinner) when set — see BattleTable's prop doc. */
  statusHint?: React.ReactNode;
  /** The opponent's hand size as the player should currently see it (ghost-aware). */
  oppHand: number;
  youHand: number;
  /** Fast-forward the running bot replay (rendered only while waiting on it). */
  /** The hovered action's cost — MemoryBar shows its ghost landing. */
  memPreview?: ActionCost | null;
  t: TFunction;
}) {
  const turn = state.view.turn;
  // Re-measure whenever anything that moves the bar's natural width changes; the observers in
  // the hook cover the rest.
  const { barRef, fitRef } = useBarFitScale(
    `${state.view.phase}|${state.view.turn_count}|${oppHand}|${state.legal_actions.join()}|${onSkipBreeding ? 1 : 0}`,
  );
  return (
    <div className="centre-bar" ref={barRef}>
      <div className="centre-bar__fit" ref={fitRef}>
      <div className="hud-status">
        <div className={`hud-status-row hud-status-row--opp ${turn === opp ? "is-active--opp" : ""}`}>
          <span className="hud-dot" aria-hidden="true" />
          <span className="hud-side-name">{t("play.opponent")}</span>
          <span className="hud-hand">
            {oppHand} {t("play.zone.hand")}
          </span>
        </div>
        <div className={`hud-status-row hud-status-row--you ${turn === viewer ? "is-active--you" : ""}`}>
          <span className="hud-dot" aria-hidden="true" />
          <span className="hud-side-name">{t("play.you")}</span>
          <span className="hud-hand">
            {youHand} {t("play.zone.hand")}
          </span>
        </div>
      </div>
      <MemoryBar memory={state.view.memory} viewer={viewer} preview={memPreview} />
      <div className="centre-controls">
        {/* Phase + turn counter, sitting with the controls (next to the AdvancePhase button). The
            phase mostly reads "Main" (the engine auto-resolves the empty Unsuspend/Draw phases and
            DCG has no separate attack phase), so the turn number carries the changing info.
            turn_count is 0-based (first turn == 0), shown 1-based. */}
        <div className="phase-label">
          <span className="phase-name">{t(`play.phaseName.${state.view.phase}`)}</span>
          <span className="phase-turn">{t("play.turnCount", { n: state.view.turn_count + 1 })}</span>
        </div>
        {/* A step is in flight or the opponent is acting — show life, not a freeze. The
            opponent acting (bot replay / PvP turn) reads "waiting for opponent" and persists;
            own-submit resolution reads "resolving". */}
        {/* While the re-sync panel is up it owns the narration. Two notes saying
            different things about the same pause ("resolving" over a table that has stopped)
            is worse than one. */}
        {!resyncing && (resolving || boardCatchingUp || waitingOpponent || statusHint != null) && (
          <span className="resolving-note" role="status">
            {statusHint ?? (
              <>
                <span
                  aria-hidden="true"
                  className="inline-block h-3 w-3 animate-spin rounded-full border-2 border-accent border-t-transparent"
                />
                {t(waitingOpponent ? "play.waitingOpponent" : "play.resolving")}
              </>
            )}
          </span>
        )}
        <Controls
          legal={state.legal_actions}
          disabled={disabled}
          onAct={onAct}
          onSkipBreeding={onSkipBreeding}
          skipPulse={skipPulse}
          t={t}
        />
      </div>
      </div>
    </div>
  );
}

/** Phase / pass controls — always-on, non-spatial actions, styled as HUD buttons. During the
 * breeding choice, neither AdvancePhase nor Pass is legal, so the skip-breeding action stands in
 * as the phase-advance here (mirrors the contextual link by the egg deck).
 *
 * In the Main phase both AdvancePhase and Pass force the turn to end (engine `sim::mod` treats them
 * identically there), and Main has no "next phase" — so we surface only "End turn" (Pass) and hide
 * the redundant "Advance phase". AdvancePhase stays the sole control for the non-Main phases (where
 * Pass isn't legal): `hasAdvance` ⇔ AdvancePhase legal AND Pass is not. */
function Controls({
  legal,
  disabled,
  onAct,
  onSkipBreeding,
  skipPulse,
  t,
}: {
  legal: Action[];
  disabled: boolean;
  onAct: (a: Action) => void;
  onSkipBreeding?: () => void;
  skipPulse?: boolean;
  t: TFunction;
}) {
  const hasPass = legal.includes("Pass");
  const hasAdvance = legal.includes("AdvancePhase") && !hasPass;
  if (!hasAdvance && !hasPass && !onSkipBreeding) return null;
  return (
    <>
      {onSkipBreeding && (
        <button
          type="button"
          className={`hud-btn hud-btn--accent ${skipPulse ? "hud-btn--pulse" : ""}`}
          disabled={disabled}
          onClick={onSkipBreeding}
        >
          {t("play.breedingSkip")}
        </button>
      )}
      {hasAdvance && (
        <button type="button" className="hud-btn hud-btn--accent" disabled={disabled} onClick={() => onAct("AdvancePhase")}>
          {t("play.act.advancePhase")}
        </button>
      )}
      {hasPass && (
        <button type="button" className="hud-btn" disabled={disabled} onClick={() => onAct("Pass")}>
          {t("play.act.pass")}
        </button>
      )}
    </>
  );
}

/** The label context both action lists need. `buildIidTop` walks every instance on both sides,
 * so it is memoized on the view rather than rebuilt on each render of a list that re-renders
 * on unrelated state (hover previews, collapse toggles). */
function useActionLabelCtx(state: MatchState): LabelCtx {
  const { t } = useTranslation();
  return useMemo(
    () => ({
      cards: state.cards,
      iidTop: buildIidTop(state.view),
      hand: handNumbers(state.view, state.to_act),
      // The acting seat's trash, in engine order — `ActivateTrashMain` is addressed by index, and
      // its button now sits on the card's own detail panel where a nameless "Activate" would be
      // the only thing on screen.
      trash: state.view.players[state.to_act]?.trash ?? [],
      t,
    }),
    [state.cards, state.view, state.to_act, t],
  );
}

/** A collapsible list of EVERY legal action — the keyboard-reachable fallback, and the sole
 * entry point for the non-drag specials (DigiXros / Assembly / Burst / App Fusion). Each
 * button carries the action's engine cost; hover/focus previews its memory landing. */
function Fallback({
  state,
  onAct,
  disabled,
  onPreview,
}: {
  state: MatchState;
  onAct: (a: Action) => void;
  disabled: boolean;
  onPreview: (c: ActionCost | null) => void;
}) {
  const { t, i18n } = useTranslation();
  const ctx = useActionLabelCtx(state);
  const costOf = useMemo(
    () => buildCostLookup(state.legal_actions, state.action_costs),
    [state.legal_actions, state.action_costs],
  );
  const [open, setOpen] = useState(false);
  const barRef = useRef<HTMLDivElement | null>(null);
  const panelRef = useRef<HTMLDivElement | null>(null);
  const toggleRef = useRef<HTMLButtonElement | null>(null);
  // Where to draw the panel. Measured on open: the bar sits inside the fit-scaled stage, so its
  // on-screen box is the only thing that knows where "just above the bar" actually is.
  const [anchor, setAnchor] = useState<{ left: number; bottom: number; width: number } | null>(null);
  useLayoutEffect(() => {
    if (!open) return;
    const measure = () => {
      const r = barRef.current?.getBoundingClientRect();
      if (r) setAnchor({ left: r.left, bottom: window.innerHeight - r.top + 6, width: r.width });
    };
    measure();
    window.addEventListener("resize", measure);
    // The bar's on-screen box also moves when the BOARD box changes without the window doing
    // anything — an action error message appearing above the board re-runs the fit-scale, and
    // that is exactly when a player is most likely to have this list open. Watch the same
    // element `useStageScale` watches rather than trusting `window resize` alone.
    const fitBox = barRef.current?.closest(".board-fit");
    const ro = fitBox ? new ResizeObserver(measure) : null;
    if (fitBox && ro) ro.observe(fitBox);
    return () => {
      window.removeEventListener("resize", measure);
      ro?.disconnect();
    };
  }, [open]);
  // Tab order follows the DOM, and the panel is portalled to <body> — i.e. AFTER the game log
  // and everything else. Without moving focus into it, a keyboard player who opens the list has
  // to tab through the rest of the page to reach the actions it just revealed, which defeats the
  // point of the list existing (it is the project's named keyboard-reachable path). Focusing the
  // panel itself rather than the first action keeps Tab landing on action #1 without firing that
  // action's cost preview just for opening the list.
  // Once per opening, not once per `anchor`. `measure()` hands back a fresh object on every
  // window resize and every board-box change, so keying the focus on it yanked a keyboard player
  // out of whatever action they had tabbed to the moment anything reflowed — and the code that
  // re-measures names an action error appearing above the board as a real trigger.
  const focusedForOpen = useRef(false);
  useEffect(() => {
    if (!open) {
      focusedForOpen.current = false;
      return;
    }
    if (focusedForOpen.current || !panelRef.current) return;
    panelRef.current.focus();
    focusedForOpen.current = true;
  }, [open, anchor]);
  const close = useCallback((returnFocus: boolean) => {
    setOpen(false);
    // Escape / the toggle put focus back where the player was; an outside click does not steal it.
    if (returnFocus) toggleRef.current?.focus();
  }, []);
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close(true);
    };
    const onDown = (e: PointerEvent) => {
      const target = e.target as Node;
      if (panelRef.current?.contains(target) || barRef.current?.contains(target)) return;
      close(false);
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("pointerdown", onDown);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("pointerdown", onDown);
    };
  }, [open, close]);
  // Stay MOUNTED even with no legal actions (every pending decision empties
  // them) — unmounting shrank the stage's natural height, and the fit-scale then zoomed
  // the whole table in/out on every decision open/close. Game over is the exception:
  // actions never return, so an empty expandable "(0)" bar would just confuse keyboard/AT
  // users (the one terminal unmount can't pulse anything mid-play).
  if (matchResult(state) != null) return null;
  const list = (
    <div className="fallback-body">
      {state.view.assembly_notes?.map(([card, note]) => <p key={card} className="text-sm text-fg-muted">{cardName(state.cards, card)}: {labelText(note, i18n.language)}</p>)}
      {state.legal_actions.map((a, i) => {
        const suffix = costLabel(costOf(a));
        return (
          <button
            key={i}
            type="button"
            className="btn btn-ghost border border-border"
            disabled={disabled}
            onClick={() => {
              onPreview(null);
              // Close on commit. The list has served its purpose, and an action that opens a
              // decision would otherwise leave this panel floating over the modal's scrim —
              // every other route into a decision starts with a pointerdown outside the panel,
              // which already closes it; this one does not.
              close(true);
              onAct(a);
            }}
            onMouseEnter={() => onPreview(costOf(a))}
            onMouseLeave={() => onPreview(null)}
            onFocus={() => onPreview(costOf(a))}
            onBlur={() => onPreview(null)}
          >
            {describeAction(a, ctx)}
            {suffix && <span className="stat text-fg-muted">{suffix}</span>}
          </button>
        );
      })}
    </div>
  );
  return (
    <div ref={barRef} className="rounded-md border border-border bg-surface/60 px-2 py-1">
      <button
        ref={toggleRef}
        type="button"
        // `focus-visible:`, NOT `.focus-ring` — that class rings unconditionally (see the same
        // correction already recorded on `.field` in chrome.css), which would paint a permanent
        // cyan ring on the board and tell a keyboard player nothing when they arrive.
        className="flex w-full cursor-pointer items-center gap-1 text-left text-[10px] uppercase tracking-wide text-fg-muted outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-bg"
        aria-expanded={open}
        aria-controls="fallback-actions"
        onClick={() => (open ? close(true) : setOpen(true))}
      >
        {/* The native <summary> drew a disclosure triangle for free; a bare <button> does not, and
            without it nothing on screen says this row opens. */}
        <span className={`fallback-caret ${open ? "is-open" : ""}`} aria-hidden="true" />
        {t("play.actions")} ({state.legal_actions.length})
      </button>
      {/* Portalled OUT of the stage on purpose. Expanding it in place grew the stage by ~92px
          while the fit-scale — which only watches the board box — stayed put, so the panel was
          simply pushed off the bottom of the viewport, scrollbar and all. Out of flow it costs
          the board no height, so the table never resizes when this opens. */}
      {open &&
        anchor &&
        createPortal(
          <div
            ref={panelRef}
            id="fallback-actions"
            role="group"
            tabIndex={-1}
            aria-label={t("play.actions")}
            className="fallback-panel"
            style={
              {
                "--fb-left": `${anchor.left}px`,
                "--fb-bottom": `${anchor.bottom}px`,
                "--fb-width": `${anchor.width}px`,
              } as CSSProperties
            }
          >
            {list}
          </div>,
          document.body,
        )}
    </div>
  );
}

/** Disambiguate a drop that maps to more than one action (e.g. digivolve vs link). Each
 * option names its engine cost; hover/focus previews that option's memory landing. */
function ChoiceMenu({
  options,
  state,
  onPick,
  onClose,
  onPreview,
  escEnabled,
}: {
  options: DragOption[];
  state: MatchState;
  onPick: (a: Action) => void;
  onClose: () => void;
  onPreview: (c: ActionCost | null) => void;
  escEnabled: boolean;
}) {
  const { t, i18n } = useTranslation();
  useEffect(() => {
    if (!escEnabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose, escEnabled]);
  const ctx = useActionLabelCtx(state);
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-bg/70 p-4" onClick={onClose}>
      <div
        role="dialog"
        aria-modal="true"
        aria-label={t("play.drag.chooseAction")}
        className="panel w-full max-w-xs p-4"
        onClick={(e) => e.stopPropagation()}
      >
        <h2 className="mb-2 font-semibold text-accent-text">{t("play.drag.chooseAction")}</h2>
        {state.view.assembly_notes?.filter(([card]) => options.some(o => typeof o.action === "object" && "PlayFromHand" in o.action && handNumbers(state.view, state.view.viewer)[o.action.PlayFromHand.idx] === card)).map(([card, note]) => <p key={card} className="mb-2 text-sm text-fg-muted">{labelText(note, i18n.language)}</p>)}
        <div className="flex flex-col gap-2">
          {options.map((o, i) => {
            const suffix = costLabel(o.cost);
            return (
              <button
                key={i}
                type="button"
                className="btn btn-accent"
                onClick={() => onPick(o.action)}
                onMouseEnter={() => onPreview(o.cost ?? null)}
                onMouseLeave={() => onPreview(null)}
                onFocus={() => onPreview(o.cost ?? null)}
                onBlur={() => onPreview(null)}
              >
                {describeAction(o.action, ctx)}
                {suffix && <span className="stat">{suffix}</span>}
              </button>
            );
          })}
          <button type="button" className="btn btn-ghost" onClick={onClose}>
            {t("play.inspect.close")}
          </button>
        </div>
      </div>
    </div>
  );
}
