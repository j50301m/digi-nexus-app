// Which board cards are currently hidden because a ghost is speaking for them.
//
// `Ghost.sourceIid` names the tile a ghost stands in for, whichever way the card is moving: a
// `leave` ghost carries the card away from that spot, a `land`/`lunge` ghost masks a destination
// until the card arrives. While the ghost is in the air both mean the same thing — do not draw
// that tile twice — so the hidden set is simply what is airborne right now.
//
// The two ends used to differ. the board only advanced once the WHOLE push had
// been told, so a departing card's ghost landed seconds before the board that no longer holds it:
// Had to REMEMBER departures and keep hiding them across that gap. The board stream
// removed the gap instead — the board advances to the frame a cue was explaining as that cue
// completes, in the same paint that drops the ghost (MatchView advances in a layout effect for
// exactly this reason). On the board after a departure the card is gone from the data, so there
// is nothing left to remember.
import { type Ghost } from "./ghostPlan";
import { trace } from "./presentationTrace";

const sameSet = (a: ReadonlySet<number>, b: ReadonlySet<number>) =>
  a.size === b.size && [...a].every((v) => b.has(v));

export const NO_HIDDEN: ReadonlySet<number> = new Set();

/** The next hidden set for `airborne`. Returns `prev` unchanged when nothing moved, so the board
 * does not re-render on every ghost tick. */
export function nextHidden(
  prev: ReadonlySet<number>,
  airborne: readonly Ghost[],
): ReadonlySet<number> {
  const next = new Set<number>();
  for (const g of airborne) {
    if (g.sourceIid != null) next.add(g.sourceIid);
  }
  if (sameSet(prev, next)) return prev;
  // WHEN each board card stops being drawn, so a "it vanished and only then flew" report can be
  // read against the ghost spawn times instead of guessed at from video frames.
  trace("hide", next.size === 0 ? "-" : [...next].join(","));
  return next;
}
