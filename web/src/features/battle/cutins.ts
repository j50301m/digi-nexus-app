// Shared event classification used before the presentation planner builds typed cues.
import type { MatchState, Zone } from "../../types";

/** A hatch or an intact Digimon moving between breeding and battle. */
export function isBreedingMove(m: { from: Zone; to: Zone }): boolean {
  return (
    (m.from === "EggDeck" && m.to === "Breeding") ||
    (m.from === "Breeding" && m.to === "BattleArea") ||
    (m.from === "BattleArea" && m.to === "Breeding")
  );
}

/** The attack pause is public even when the opponent's decision payload is private. */
export function isGated(
  state: Pick<MatchState, "decision" | "pending_chooser" | "pending_attack">,
): boolean {
  if (state.decision != null) return state.decision.prompt.attack != null;
  return state.pending_attack ?? state.pending_chooser != null;
}
