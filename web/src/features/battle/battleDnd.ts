// Shared drag context so board droppables (instances, the battle zone, the opponent
// player) can highlight themselves while a drag is in flight, without prop-drilling.
import { createContext, useContext } from "react";
import { buildDragIndex, type DragIndex } from "./legalIndex";

export interface BattleDndState {
  index: DragIndex;
  /** The dnd-kit id of the card currently being dragged, or null. */
  activeSource: string | null;
  /** A submitted action is still in flight (or the opponent is being replayed): the board is
   * ONE action at a time, so nothing is grabbable until the server has answered. The buttons
   * already grey out on the same signal; without this the cards stayed invitingly draggable
   * and a second drop would race a board the server has already moved on from. */
  busy: boolean;
  /** Narrower than `busy`: true only while a request is genuinely unresolved. Hand SORTING is
   * view-local (it never submits anything), so it must not freeze for the presentation-drain
   * tail that `busy` also covers — locking it there read as "the hand is stuck" after every
   * action while cut-ins/ghosts played out. */
  sortBusy: boolean;
}

export const BattleDndContext = createContext<BattleDndState>({
  index: buildDragIndex([]),
  activeSource: null,
  busy: false,
  sortBusy: false,
});

export const useBattleDnd = () => useContext(BattleDndContext);
