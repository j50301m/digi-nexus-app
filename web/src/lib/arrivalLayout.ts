import type { ClientEvent, PlayerView } from "../types";
import { battleLane, topFace, type CardMap } from "../features/battle/format";

export interface ArrivalSlot {
  iid: number;
  suspended: boolean;
  lane: ReturnType<typeof battleLane>;
  arriving: boolean;
}

/** Measure the cue's destination row without rendering future card faces or moving its sources. */
export function arrivalLayout(held: PlayerView, next: PlayerView, events: ClientEvent[], cards: CardMap): ArrivalSlot[][] {
  if (held.viewer !== next.viewer) return [];
  const targets = new Set(events.flatMap(event => {
    if ("Played" in event) return event.Played.card.iid ?? [];
    if ("SecurityCardMoved" in event && event.SecurityCardMoved.to === "BattleArea")
      return event.SecurityCardMoved.to_iid ?? [];
    if ("Moved" in event && event.Moved.from === "Breeding" && event.Moved.to === "BattleArea")
      return event.Moved.from_iid ?? [];
    return [];
  }));
  return next.players.map((side, player) => {
    const existing = new Set(held.players[player].battle.map(inst => inst.iid));
    if (!side.battle.some(inst => targets.has(inst.iid) && !existing.has(inst.iid))) return [];
    return side.battle.map(inst => ({
      iid: inst.iid, suspended: inst.suspended, lane: battleLane(topFace(inst), cards),
      arriving: targets.has(inst.iid) && !existing.has(inst.iid),
    }));
  });
}
