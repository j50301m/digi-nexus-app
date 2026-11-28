// The numbers a decision window puts on screen on the player's behalf: the value its stepper
// opens at, and the position a selected tile carries. Both encode a rule the JSX cannot state,
// so both live here where a test can hold them.
import type { NumberSense } from "../../types";

/** Keep click order separate from the card's stable reveal or pile position. */
export function withSelectionOrder<T extends { value: number; ordinal?: number }>(
  options: T[],
  sel: number[],
): (T & { selectionOrder?: number })[] {
  return options.map((o) => {
    const at = sel.indexOf(o.value);
    return at < 0 ? o : { ...o, selectionOrder: at + 1 };
  });
}

/** The value the declare-a-number stepper opens at.
 *
 * Which END of the range serves the declarer is not something `min`/`max` can say, so the engine
 * states it (`NumberSense`,) and the opening value follows THAT rather than a blanket
 * rule. Only `AgainstOpponent` opens at the top: it is spent on the opponent and costs the
 * declarer nothing (＜De-Digivolve x＞ peels), so the largest answer is the one the player almost
 * always wants and starting at `min` charged them a click per peel, every time.
 *
 * Everything else keeps `min`, because at the top end it would be a trap: `SelfCost` mills the
 * player's OWN deck, `Tradeoff` buys a proportional benefit they may not want to pay for
 * (＜Digi-Burst up to 4＞ trashes their digivolution cards), and `Position` is not a magnitude at
 * all but an index naming WHICH card — "the largest" is meaningless there. An absent sense (older
 * wire/replay data) lands on `min` too, matching the engine's `#[default] Tradeoff`.
 */
export function initialNumber(min: number, max: number, sense?: NumberSense): number {
  return sense === "AgainstOpponent" ? max : min;
}
