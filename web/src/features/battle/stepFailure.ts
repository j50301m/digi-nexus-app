import { matchResult } from "../../lib/matchResult";
// Which sentence an abandoned engine step gets. The server sends ONE marker for a step it gave up
// on, and the player needs three different things from it — so the choice lives here, next to the
// board fact it turns on, rather than inline in the view.
import { ENGINE_OPENING_FAILED, ENGINE_STEP_FAILED } from "../../lib/serverError";
import type { MatchState } from "../../types";

/** A board this client cannot move on: nobody has won, the seat to act is not the one this client
 * plays, and there is no decision pending for anyone to answer. The server's own `dead_ends_on_bot`
 * asks the same three questions.
 *
 * Only a bot table can reach it — a hot-seat client's viewer follows the acting seat — and only
 * when the engine abandoned a step of the bot's turn. `legal_actions` is no help here: it belongs
 * to the seat that is to act, which on this board is precisely not this client's. With a decision
 * pending the board is NOT dead: that is the stranded-bot case the server's read heals by driving
 * it on, so a re-fetch gets the player moving again.
 */
export function isStuckOnOpponent(state: MatchState | undefined): boolean {
  if (!state || matchResult(state) != null) return false;
  return state.to_act !== state.view.viewer && state.decision == null && state.pending_chooser == null;
}

/** What the table around the board can still do, which the board alone does not say. */
export interface TableFacts {
  /** Nobody else will move this table (hot-seat, bot, playground), so a board this client cannot
   * move on is dead for good. Online has an opponent who has yet to act and a replay has more
   * tape: there the same board is just someone else's turn. A fact about the table, not about
   * the screen — which controls are rendered only happens to coincide with it. */
  standalone: boolean;
  /** The end-battle control is on screen. The dead-board sentence names it by its label, so it
   * is only said beside it. */
  exitControlShown: boolean;
  /** A step is still playing out (a submitted action, a bot drive mid-animation). Those pushes
   * blank `decision` on purpose, so the board they show is not evidence of anything yet. */
  resolving: boolean;
}

/** The i18n key for the error line, or `null` when there is nothing of our own to say — either
 * the board is fine and no marker arrived, or the marker is already a sentence to show as it
 * stands (the online transport localizes its own, and every other server error is prose). */
export function stepFailureKey(
  message: string | null,
  state: MatchState | undefined,
  table: TableFacts,
): string | null {
  // A dead board is read off the BOARD, ahead of any marker. The marker rides on the read that
  // healed the record, and the next read does not heal — so it is gone after a reload while the
  // board it described is still on screen and still unplayable.
  if (table.standalone && table.exitControlShown && !table.resolving && isStuckOnOpponent(state)) {
    return "play.engineStepStuck";
  }
  if (message === ENGINE_OPENING_FAILED) return "play.engineOpeningFailed";
  if (message === ENGINE_STEP_FAILED) return "play.engineStepFailed";
  return null;
}
