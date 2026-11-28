import { useDraggable, useDroppable } from "@dnd-kit/core";
import { CSS } from "@dnd-kit/utilities";
import { useTranslation } from "react-i18next";
import type { InstanceView } from "../../types";
import { boardDpFill } from "../../lib/cardColors";
import CardImg from "./CardImg";
import { stackSlots, topFace, underCardsAreDigivolution, type CardMap } from "./format";
import { instDropId } from "./legalIndex";
import TapIcon from "../../components/ui/TapIcon";
import { useBattleDnd } from "./battleDnd";
import { useBoardAnchor } from "./battleAnchors";
import { useBattleHover } from "./HoverDetail";
import { useCountUp } from "../../hooks/useCountUp";

/** The "can't do X" restriction tags worth surfacing ON the board tile — the ones a player
 * would otherwise discover by dragging/clicking and getting no reaction. Positive permissions
 * (Unblockable, AttackUnsuspended…) stay inspector-only. */
const BLOCKING_RESTRICTS = new Set([
  "Attack",
  "Block",
  "AttackPlayers",
  "AttackDigimon",
  "Suspend",
  "Unsuspend",
  "Digivolve",
  "WhenDigivolvingEffects",
  "WhenAttackingEffects",
  "OnPlayEffects",
]);

/** One battle/breeding Digimon tile: top art + live DP / digivolution / link / state badges.
 * It is a drop target (digivolve / link / attack), a drag source when the server lists it as
 * an attacker, and always tap-to-inspect. `owner` tints the faction accent (you = blue, opp = red). */
export default function InstanceCard({
  inst,
  activatable,
  cards,
  owner,
  moveDragId,
  inBreeding = false,
  firing,
  presentationHidden,
  onInspect,
}: {
  inst: InstanceView;
  cards: CardMap;
  owner: "you" | "opp";
  /** The server lists a `[Main]` activation on this instance. A placed Delay Option is the
   * clearest case: it sits in its zone looking inert, and the only way to find out it can act
   * is to open every card. Same glyph as a hand card's — one meaning, one look. */
  activatable?: boolean;
  /** When set (a breeding Digimon during the breeding phase), the card drags via this id to the
   * battle area to MOVE (a ChooseMode answer), instead of the legal-attacker drag. */
  moveDragId?: string;
  inBreeding?: boolean;
  /** This instance's effect raised the pending decision — ring it so the player sees the
   * exact Digimon firing when several copies of one card are on the board. */
  firing?: boolean;
  /** An overlay ghost is representing this live card; hide the duplicate without changing layout. */
  presentationHidden?: boolean;
  onInspect: () => void;
}) {
  const { t } = useTranslation();
  const id = instDropId(inst.iid);
  const { index, activeSource, busy } = useBattleDnd();
  // Draggable when the server lists this instance as a legal attacker, or (breeding) to move.
  const draggable = moveDragId != null || index.sources.has(id);
  const dragId = moveDragId ?? id;

  // `busy` = an action is still in flight; the board is one action at a time (see BattleDndState).
  const drag = useDraggable({ id: dragId, disabled: !draggable || busy });
  const drop = useDroppable({ id });
  const anchor = useBoardAnchor(id); // so the block indicator line can find this Digimon
  const hover = useBattleHover();

  const slots = stackSlots(inst);
  const top = topFace(inst);
  // Every slot below the active top, face-down ones included — their COUNT is public to both
  // seats even when the identities are not (§4-7-9). What they are CALLED depends on the top
  // card (see `underBadgeKey`).
  const underCount = Math.max(0, slots.length - 1);
  const links = inst.links.Visible.length;
  // The top slot is face down only while effect processing is mid-flight (§17-1-2-2); the tile
  // draws a card back until the next rule check clears it (§17-1-3-2-4).
  const topFaceDown = slots.length > 0 && top == null;

  const restricts = inst.modifiers.flatMap((m) => {
    if ("DigivolveToLevel" in m) return [t("play.restrict.DigivolveToLevel", { level: m.DigivolveToLevel })];
    if ("Restrict" in m && BLOCKING_RESTRICTS.has(m.Restrict)) {
      return [t(`play.restrict.${m.Restrict}`, { defaultValue: m.Restrict })];
    }
    return [];
  });

  const disp = top ? cards[top] : undefined;
  // §4-3-2/§4-8: only the cards under a DIGIMON are digivolution cards. Under a Tamer the same
  // slots are "cards under this card" (BT25-088) — one count, two names, same rule the inspector
  // titles its pile section with.
  const underBadgeKey = underCardsAreDigivolution(disp) ? "play.badge.digivolution" : "play.badge.under";
  const level = disp?.level;
  // Live battle DP, else the printed value (breeding / non-DP read the printed dp or nothing).
  const dp = useCountUp(inst.effective_dp ?? disp?.dp ?? null);
  // DP tint by card colour(s); a flat gradient for a single colour (see boardDpFill).
  const dpFill = boardDpFill(disp?.colors ?? []);
  // Summoning sickness: dim a freshly-played Digimon (has live DP) that the server does NOT list
  // as a legal attacker. Excluding `draggable` keeps Rush Digimon (a legal attacker the turn they
  // are played) un-dimmed. Breeding is identified by its zone, independently of DP.
  const summoningSick = !inBreeding && inst.played_this_turn && inst.effective_dp != null && !draggable;

  // Highlight when this instance is a valid drop for the in-flight drag; show the action
  // label (e.g. "Digivolve") on the hovered target — the cursor-end affordance.
  // `!busy`: a hand-sort drag during the presentation drain must not light board targets.
  const isValidTarget = !busy && activeSource != null && activeSource !== id && index.targetsFor(activeSource).has(id);
  const dropKind = isValidTarget && drop.isOver ? index.resolve(activeSource, id)[0]?.kind : undefined;

  // dnd-kit's drag translate (a runtime value) is the one sanctioned inline style.
  const dragging = drag.transform != null;
  const style = dragging
    ? { transform: CSS.Translate.toString(drag.transform), ["--dp-fill"]: dpFill }
    : { ["--dp-fill"]: dpFill };

  return (
    <div
      ref={(el) => {
        drag.setNodeRef(el);
        drop.setNodeRef(el);
        anchor(el);
      }}
      style={style as React.CSSProperties}
      className={`board-card board-card--${owner} ${dragging ? "is-dragging z-30" : ""} ${
        inst.suspended ? "is-suspended" : ""
      } ${draggable ? "is-attacker" : ""} ${isValidTarget ? "is-target" : ""} ${
        summoningSick ? "is-noattack" : ""
      } ${firing ? "is-firing" : ""} ${presentationHidden ? "is-presentation-hidden" : ""} ${
        draggable && busy ? "is-busy" : ""
      }`}
      {...(draggable ? drag.listeners : {})}
      {...(draggable ? drag.attributes : {})}
      role="button"
      tabIndex={0}
      title={`#${inst.iid}${topFaceDown ? ` · ${t("play.inspect.facedown")}` : ""}${
        inst.suspended ? ` · ${t("play.inspect.suspended")}` : ""
      }${summoningSick ? ` · ${t("play.inspect.summoningSick")}` : ""}${
        activatable ? ` · ${t("play.act.canActivate")}` : ""
      }`}
      onClick={onInspect}
      onMouseEnter={(e) => hover.onEnter({ kind: "instance", inst, inBreeding }, e.currentTarget)}
      onMouseLeave={hover.onLeave}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onInspect();
        }
      }}
    >
      {/* Outside `.bc-rot` on purpose: a suspended card turns 90°, and a rotated hint glyph is
          harder to read than an upright one. The words ride the `sr-only` node, not `title` —
          `title` reaches only the accessible DESCRIPTION. */}
      {activatable && (
        <span className="dc-tap dc-tap--board">
          <TapIcon />
          <span className="sr-only">{t("play.act.canActivate")}</span>
        </span>
      )}
      {/* `.bc-rot` owns the suspended 90° turn so the droppable box above stays
          transform-free (dnd-kit's droppable measurement mangles rotation matrices). */}
      <div className="bc-rot">
        <div className="bc-frame">
          {!top ? (
            <div className="card-back absolute inset-0" />
          ) : (
            <CardImg number={top} cards={cards} cover className="bc-art" />
          )}
          <div className="bc-scrim" />

          {level != null && (
            <div className="bc-lv">
              <span className="bc-lv-label">Lv</span>
              <span className="bc-lv-num">{level}</span>
            </div>
          )}
          {dp != null && (
            <div className="bc-dp">
              <span className="bc-dp-num">{dp.toLocaleString()}</span>
            </div>
          )}
          {underCount > 0 && (
            <span className="bc-badge bc-badge-evo" title={t(underBadgeKey)}>
              {underCount}
            </span>
          )}
          {restricts.length > 0 && (
            <span
              className="bc-badge bc-badge-restrict"
              title={restricts.join(" · ")}
            >
              <svg className="bc-lock-icon" viewBox="0 0 24 24" aria-hidden="true">
                <rect x="5" y="10" width="14" height="10" rx="2" fill="currentColor" />
                <path
                  d="M8 10V7a4 4 0 0 1 8 0v3"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2.4"
                  strokeLinecap="round"
                />
              </svg>
              {restricts.length > 1 ? restricts.length : null}
            </span>
          )}
        </div>

        {/* Link badge lives outside the clipped frame so it can protrude past the card edge,
            but inside `.bc-rot` so it turns with a suspended card. */}
        {links > 0 && (
          <span className="bc-badge bc-badge-link" title={t("play.badge.link")}>
            <svg className="bc-link-icon" viewBox="0 0 24 24" aria-hidden="true">
              <path
                d="M9.5 14.5a3.5 3.5 0 0 1 0-5l2-2a3.5 3.5 0 0 1 5 5l-1 1"
                fill="none"
                stroke="currentColor"
                strokeWidth="2.2"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
              <path
                d="M14.5 9.5a3.5 3.5 0 0 1 0 5l-2 2a3.5 3.5 0 0 1-5-5l1-1"
                fill="none"
                stroke="currentColor"
                strokeWidth="2.2"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
            {links}
          </span>
        )}
      </div>

      {/* Kept OUTSIDE `.bc-rot`: the drop-action label should read upright on a suspended target. */}
      {dropKind && (
        <span className="absolute inset-x-0 bottom-1/2 z-[5] mx-auto w-fit rounded bg-accent-fill px-1 text-[10px] font-bold text-bg">
          {t(`play.dragKind.${dropKind}`)}
        </span>
      )}
    </div>
  );
}
