import { useCallback, useEffect, useState, type CSSProperties } from "react";
import { useDroppable } from "@dnd-kit/core";
import { SortableContext, horizontalListSortingStrategy, useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { useTranslation } from "react-i18next";
import type { CardDisplay } from "../../types";
import { cardTheme, evoRingFill } from "../../lib/cardColors";
import CardImg from "./CardImg";
import { cardName, type CardMap } from "./format";
import { HAND_SORT_ZONE_ID, handDragId } from "./legalIndex";
import { useBattleDnd } from "./battleDnd";
import { useBattleHover } from "./HoverDetail";
import TapIcon from "../../components/ui/TapIcon";
import { useBoardAnchor } from "./battleAnchors";
import { useFitRow } from "./useFitRow";
import type { HandEntry } from "./handOrder";

function handCardStyle(disp: CardDisplay | undefined): CSSProperties {
  const theme = cardTheme(disp?.colors?.[0] ?? "blue");
  return {
    ["--glow"]: theme.glow,
    ["--c1"]: theme.c1,
    ["--c2"]: theme.c2,
    ["--ink"]: theme.ink,
    ["--evo-fill"]: evoRingFill(disp?.colors ?? []),
  } as CSSProperties;
}

function HandCardFace({ number, cards, disp }: { number: string; cards: CardMap; disp: CardDisplay | undefined }) {
  return (
    <>
      <CardImg number={number} cards={cards} cover className="dc-art" />
      <div className="dc-overlay">
        <div className="dc-scrim" />
        {disp?.play_cost != null && (
          <div className="dc-cost">
            <span className="dc-cost-num">{disp.play_cost}</span>
          </div>
        )}
        {disp?.digivolve_cost != null && (
          <div className="dc-evo">
            <span className="dc-evo-num">
              <span className="dc-evo-digit">{disp.digivolve_cost}</span>
            </span>
          </div>
        )}
        {disp?.level != null && (
          <div className="dc-lv">
            <span className="dc-lv-label">Lv.</span>
            <span className="dc-lv-num">{disp.level}</span>
          </div>
        )}
      </div>
    </>
  );
}

/** Visible drag body for a hand card. The sortable source stays in the row as its layout placeholder. */
export function HandDragCard({ number, cards }: { number: string; cards: CardMap }) {
  const disp = cards[number];
  return (
    <div className="hand-slot hand-drag-overlay dc-card" style={handCardStyle(disp)}>
      <HandCardFace number={number} cards={cards} disp={disp} />
    </div>
  );
}

/** The viewer's hand as a flat row along the bottom edge: drag a card to play/digivolve/link,
 * tap to inspect. Each card lifts on hover and a colour-tinted glow marks a legal play.
 * `anchorKey` registers the row as a movement-animation anchor (play/draw origin/dest). */
export default function HandFan({
  hand,
  cards,
  handActivatable,
  drawingIndices,
  onInspect,
  anchorKey,
  pins,
  scaleRef,
}: {
  hand: HandEntry[];
  cards: CardMap;
  /** Engine hand indices with a legal `[Hand][Main]` activation. They have no drag target, so
   * without this a card whose only legal action is its own printed effect looks exactly like a
   * dead card — and the panel holding its button is behind a tap the player has no reason to
   * make. Same affordance as a legal play, because it is the same fact: this card can act. */
  handActivatable?: ReadonlySet<number>;
  /** Canonical indices of cards still represented by flying ghosts. */
  drawingIndices?: ReadonlySet<number>;
  /** `sourceIndex` — the ENGINE hand index, not the display slot. The hand can be re-sorted
   * locally, and an activation is addressed by index, so the panel this opens has to know which
   * of two identical cards it is showing. */
  onInspect: (number: string, sourceIndex: number) => void;
  anchorKey?: string;
  /** Hand indices just released over a legal drop target, with where to hold them (an offset from
   * their slot) until the play resolves — so a released card does NOT snap back into the hand for
   * the action's round trip. Keyed: a second play can start before the first one's response. */
  pins?: ReadonlyMap<number, { dx: number; dy: number }>;
  /** The stage may be visually scaled; sortable transforms are viewport pixels and must be
   * converted back to the stage's local coordinate system before CSS applies that scale. */
  scaleRef: Readonly<{ current: number }>;
}) {
  const { t } = useTranslation();
  const { sortBusy } = useBattleDnd();
  const anchor = useBoardAnchor(anchorKey ?? null);
  const sortZone = useDroppable({ id: HAND_SORT_ZONE_ID, disabled: sortBusy });
  // Fan/overlap the hand into a single row when many cards no longer fit the width (same `useFitRow`
  // the board zones use) — so a crowded hand stays one card tall instead of wrapping and crowding
  // the board out. Merge its ref with the movement-anchor callback ref onto the one row element.
  const fit = useFitRow(hand.length);
  const setRow = useCallback(
    (el: HTMLDivElement | null) => {
      fit.current = el;
      anchor(el);
      sortZone.setNodeRef(el);
    },
    [fit, anchor, sortZone.setNodeRef],
  );

  return (
    <div ref={setRow} className="player-hand" aria-label={t("play.zone.hand")}>
      {hand.length === 0 && <span className="text-xs text-fg-muted">—</span>}
      <SortableContext items={hand.map((entry) => handDragId(entry.sourceIndex))} strategy={horizontalListSortingStrategy}>
        {hand.map((entry) => (
          <HandCard
            key={entry.key}
            flipKey={entry.key}
            number={entry.number}
            drawing={drawingIndices?.has(entry.sourceIndex) ?? false}
            idx={entry.sourceIndex}
            activatable={handActivatable?.has(entry.sourceIndex) ?? false}
            cards={cards}
            pin={pins?.get(entry.sourceIndex)}
            scaleRef={scaleRef}
            onInspect={() => onInspect(entry.number, entry.sourceIndex)}
          />
        ))}
      </SortableContext>
    </div>
  );
}

function HandCard({
  number,
  idx,
  activatable,
  cards,
  onInspect,
  flipKey,
  drawing,
  pin,
  scaleRef,
}: {
  number: string;
  idx: number;
  /** Has a `[Hand][Main]` activation — reachable by tapping, not by dragging. */
  activatable: boolean;
  cards: CardMap;
  onInspect: () => void;
  /** Stable local identity: hand sorting must not remount an unchanged card. */
  flipKey?: string;
  /** This slot's card is mid-draw — hidden (`.is-drawing`) while its ghost flies in (#2). */
  drawing?: boolean;
  /** Released over a legal target: hold the card at this offset from its slot (`.is-dropped`)
   * until the play resolves, instead of letting dnd-kit snap it home on pointerup. */
  pin?: { dx: number; dy: number };
  scaleRef: Readonly<{ current: number }>;
}) {
  const { t } = useTranslation();
  const { index, sortBusy } = useBattleDnd();
  const hover = useBattleHover();
  // Every card can be dragged to another hand slot for local sorting. `playable` only controls
  // the legal-action affordance; the canonical index remains the drag source identity.
  // It reads "this card can act", not "this card can be dragged" — an activation is reached by
  // tapping into the detail panel, and a card that can only do that still has something to do.
  const playable = index.sources.has(handDragId(idx)) || activatable;
  // The narrow sort lock: sorting is view-local, so the presentation drain must not freeze it
  // (only a genuinely unresolved request does). Plays stay gated at the drop/commit points.
  const sort = useSortable({ id: handDragId(idx), disabled: sortBusy });

  const disp = cards[number];
  // dnd-kit's drag transform overrides the resting position; the static z-lift rides on a class.
  const dragging = sort.isDragging;
  // The lift arms only on a REAL pointer entry, not on CSS :hover: after a sort drop the cursor
  // is already sitting on the released card, and :hover re-lifted it with zero mouse movement —
  // the card visibly bounced up the instant it landed. Boundary events don't fire on a layout
  // change under a stationary cursor, so state driven by them leaves the dropped card at rest
  // until the player actually moves onto it.
  const [lifted, setLifted] = useState(false);
  useEffect(() => {
    if (dragging) setLifted(false);
  }, [dragging]);
  const style: CSSProperties = {
    ...handCardStyle(disp),
    // Runtime positions: the live drag transform, or the frozen drop offset once released.
    ...(sort.transform
      ? {
          // DndContext already unscales the active card through `unscaleDrag`; sortable
          // siblings are strategy transforms in viewport pixels and need the conversion here.
          transform: CSS.Transform.toString(
            dragging
              ? sort.transform
              : { ...sort.transform, x: sort.transform.x / scaleRef.current, y: sort.transform.y / scaleRef.current },
          ),
        }
      : {}),
    ...(!dragging && pin ? { ["--pin-x"]: `${pin.dx}px`, ["--pin-y"]: `${pin.dy}px` } : {}),
  } as CSSProperties;

  return (
    <div
      ref={sort.setNodeRef}
      style={style}
      data-flipkey={flipKey}
      data-hand-index={idx}
      className={`hand-slot dc-card ${sort.isSorting ? "is-sorting" : ""} ${dragging ? "is-dragging z-30" : ""} ${
        playable ? "is-active" : ""
      } ${lifted ? "is-lifted" : ""} ${sortBusy ? "is-busy cursor-default" : "cursor-grab active:cursor-grabbing"} ${drawing ? "is-drawing" : ""} ${!dragging && pin ? "is-dropped" : ""}`}
      {...sort.listeners}
      {...sort.attributes}
      role="button"
      tabIndex={0}
      title={activatable ? `${cardName(cards, number)} · ${t("play.act.canActivate")}` : cardName(cards, number)}
      onClick={onInspect}
      onMouseEnter={(e) => {
        setLifted(true);
        hover.onEnter({ kind: "card", number }, e.currentTarget);
      }}
      onMouseLeave={() => {
        setLifted(false);
        hover.onLeave();
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onInspect();
        }
      }}
    >
      <HandCardFace number={number} cards={cards} disp={disp} />
      {/* The ring says "this card can act"; for an activation-only card the gesture is a TAP,
          and dragging it does nothing and says nothing. The glyph is decorative and the words ride
          an `sr-only` node beside it — `title` alone reaches only the accessible DESCRIPTION, so a
          keyboard or touch user would never get them (measured in Chrome's AX tree). */}
      {activatable && (
        <span className="dc-tap">
          <TapIcon />
          <span className="sr-only">{t("play.act.canActivate")}</span>
        </span>
      )}
    </div>
  );
}
