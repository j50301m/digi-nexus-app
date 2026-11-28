import type { ClientEvent, InstanceView, PlayerSideView, PlayerView } from "../../types";

export interface HandArrival {
  player: number;
  indices: number[];
  faces: (string | null)[];
}

export interface MotionState {
  before: PlayerView;
  after: PlayerView;
  handView: PlayerView;
  owners: ReadonlyMap<number, number>;
  arrivals: ReadonlyMap<ClientEvent, HandArrival>;
}

// Arrival indices address selectable slots, not the physical zone total.
const size = (player: PlayerSideView) => "Owned" in player.hand ? player.hand.Owned.length : player.hand.Hidden.count;

/** Associate arrivals only when the verified stage proves a surviving appended hand segment. */
export function resolveMotion(before: PlayerView, after: PlayerView, events: readonly ClientEvent[]): MotionState {
  const owners = new Map<number, number>();
  for (const view of [before, after]) view.players.forEach((player, owner) => {
    for (const instance of [...player.battle, ...player.breeding]) owners.set(instance.iid, owner);
  });
  for (const event of events) {
    if ("Played" in event && event.Played.card.iid != null) owners.set(event.Played.card.iid, event.Played.player);
    if ("Moved" in event && event.Moved.from_iid != null) owners.set(event.Moved.from_iid, event.Moved.player);
    if ("AttackDeclared" in event && event.AttackDeclared.owner != null && event.AttackDeclared.attacker.iid != null)
      owners.set(event.AttackDeclared.attacker.iid, event.AttackDeclared.owner);
  }
  const gains = new Map<ClientEvent, { player: number; count: number }>();
  for (const event of events) {
    if ("Drew" in event) gains.set(event, { player: event.Drew.player, count: event.Drew.n });
    if ("Moved" in event && event.Moved.to === "Hand") gains.set(event, { player: event.Moved.player, count: event.Moved.cards.length });
    if ("SecurityCardMoved" in event && event.SecurityCardMoved.to === "Hand") gains.set(event, { player: event.SecurityCardMoved.player, count: 1 });
    if ("LeftField" in event && event.LeftField.to === "Hand" && event.LeftField.card.iid != null) {
      const player = owners.get(event.LeftField.card.iid);
      if (player != null) gains.set(event, { player, count: 1 });
    }
  }
  const arrivals = new Map<ClientEvent, HandArrival>();
  const handSide = (player: number): PlayerSideView => {
    const from = before.players[player], to = after.players[player];
    const entries = [...gains].filter(([, gain]) => gain.player === player);
    const count = entries.reduce((n, [, gain]) => n + gain.count, 0);
    if (count === 0) return to;
    const oldCards = "Owned" in from.hand ? from.hand.Owned : null;
    const newCards = "Owned" in to.hand ? to.hand.Owned : null;
    if (size(to) !== size(from) + count || (oldCards && (!newCards || oldCards.some((card, i) => card !== newCards[i]))))
      return { ...to, hand: from.hand, hand_count: from.hand_count };
    let index = size(from);
    for (const [event, gain] of entries) {
      const indices = Array.from({ length: gain.count }, () => index++);
      arrivals.set(event, { player, indices, faces: indices.map(i => newCards?.[i] ?? null) });
    }
    return to;
  };
  return { before, after, owners, arrivals, handView: { ...after, players: [handSide(0), handSide(1)] } };
}

/** A flying peel may expose only a complete instance from its verified destination stage. */
export function projectPeeling(view: PlayerView, after: PlayerView, ids: ReadonlySet<number>): PlayerView {
  if (ids.size === 0) return view;
  const projected = new Map<number, InstanceView>();
  for (const player of after.players) for (const instance of [...player.battle, ...player.breeding]) projected.set(instance.iid, instance);
  const side = (player: PlayerSideView): PlayerSideView => {
    const instances = (items: InstanceView[]) => items.flatMap(instance => ids.has(instance.iid) ? projected.get(instance.iid) ?? [] : instance);
    return { ...player, battle: instances(player.battle), breeding: instances(player.breeding) };
  };
  return { ...view, players: [side(view.players[0]), side(view.players[1])] };
}
