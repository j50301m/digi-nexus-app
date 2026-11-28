import type { GameResult } from "../types";

/** Older wire payloads contain only the winning seat. */
export function matchResult(state: { result?: GameResult | null; winner: number | null }): GameResult | null {
  if (state.result !== undefined) return state.result;
  return state.winner === 0 || state.winner === 1 ? { kind: "win", player: state.winner } : null;
}
