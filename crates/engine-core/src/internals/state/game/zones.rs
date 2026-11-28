//! Attached card movement updates identity and pending anchors together.
use super::*;

/// The zone's backing `Vec<CardId>` — `None` for an unknown host/owner, for
/// [`ZoneId::Security`] (whose elements are [`SecCard`]s; see [`remove_security_at`]) and for
/// the stack pile (whose elements are [`StackCard`]s with a face; see [`stack_vec_mut`]).
fn owner_vec_mut(g: &mut Game, zone: ZoneId) -> Option<&mut Vec<CardInstance>> {
    match zone {
        ZoneId::Trash(p) => g.board.players.get_mut(p).map(|pl| &mut pl.trash),
        ZoneId::Hand(p) => g.board.players.get_mut(p).map(|pl| &mut pl.hand),
        ZoneId::Deck(p) => g.board.players.get_mut(p).map(|pl| &mut pl.deck),
        ZoneId::EggDeck(p) => g.board.players.get_mut(p).map(|pl| &mut pl.egg_deck),
        ZoneId::Security(_) => None,
        ZoneId::Under(_, UnderPile::Stack) => None,
        ZoneId::Under(host, UnderPile::Links) => {
            for pl in g.board.players.iter_mut() {
                for inst in pl.battle.iter_mut().chain(pl.breeding.iter_mut()) {
                    if inst.iid == host {
                        return Some(&mut inst.links);
                    }
                }
            }
            None
        }
    }
}

/// The zone's current length — `None` for an unknown host/owner.
pub(in crate::internals) fn zone_len(g: &Game, zone: ZoneId) -> Option<usize> {
    match zone {
        ZoneId::Trash(p) => g.board.players.get(p).map(|pl| pl.trash.len()),
        ZoneId::Hand(p) => g.board.players.get(p).map(|pl| pl.hand.len()),
        ZoneId::Deck(p) => g.board.players.get(p).map(|pl| pl.deck.len()),
        ZoneId::EggDeck(p) => g.board.players.get(p).map(|pl| pl.egg_deck.len()),
        ZoneId::Security(p) => g.board.players.get(p).map(|pl| pl.security.len()),
        ZoneId::Under(host, pile) => {
            for pl in g.board.players.iter() {
                for inst in pl.battle.iter().chain(pl.breeding.iter()) {
                    if inst.iid == host {
                        return Some(match pile {
                            UnderPile::Stack => inst.stack.len(),
                            UnderPile::Links => inst.links.len(),
                        });
                    }
                }
            }
            None
        }
    }
}

/// Internal copy lookup; card programs receive only their authorized zone position.
pub(in crate::internals) fn card_ref_at(
    game: &Game,
    zone: ZoneId,
    index: usize,
) -> Option<CardRefId> {
    Some(card_at(game, zone, index)?.identity)
}

pub(in crate::internals) fn card_at(
    game: &Game,
    zone: ZoneId,
    index: usize,
) -> Option<&CardInstance> {
    let card = match zone {
        ZoneId::Hand(p) => game.players.get(p)?.hand.get(index)?,
        ZoneId::Trash(p) => game.players.get(p)?.trash.get(index)?,
        ZoneId::Deck(p) => game.players.get(p)?.deck.get(index)?,
        ZoneId::EggDeck(p) => game.players.get(p)?.egg_deck.get(index)?,
        ZoneId::Security(p) => &game.players.get(p)?.security.get(index)?.card,
        ZoneId::Under(iid, pile) => {
            let (p, zone, at) = crate::state::find_field_instance(game, iid)?;
            let host = match zone {
                FieldZone::Battle => game.players[p].battle.get(at)?,
                FieldZone::Breeding => game.players[p].breeding.get(at)?,
            };
            match pile {
                UnderPile::Stack => &host.stack.get(index)?.card,
                UnderPile::Links => host.links.get(index)?,
            }
        }
    };
    Some(card)
}

fn card_area(game: &Game, zone: ZoneId) -> Option<CardArea> {
    Some(match zone {
        ZoneId::Hand(p) if game.players.get(p).is_some() => CardArea::Hand(p),
        ZoneId::Trash(p) if game.players.get(p).is_some() => CardArea::Trash(p),
        ZoneId::Deck(p) if game.players.get(p).is_some() => CardArea::Deck(p),
        ZoneId::EggDeck(p) if game.players.get(p).is_some() => CardArea::EggDeck(p),
        ZoneId::Security(p) if game.players.get(p).is_some() => CardArea::Security(p),
        ZoneId::Under(host, _) => CardArea::Field(crate::state::find_field_instance(game, host)?.0),
        _ => return None,
    })
}

/// Anchor rewrite for "slot `ix` of `zone` was removed": same slot → [`ZoneAnchor::Departed`]
/// (the card left — Q6819), higher slot → shift down. Departed anchors have no slot and are
/// never touched again (crossed out stays crossed out).
fn note_removed(pending: &mut [PendingEffect], zone: ZoneId, ix: usize) {
    for pe in pending.iter_mut() {
        let Some((z, aix)) = pe.anchor.and_then(ZoneAnchor::slot) else {
            continue;
        };
        if z != zone {
            continue;
        }
        if aix == ix {
            pe.anchor = Some(ZoneAnchor::Departed);
        } else if aix > ix {
            pe.anchor = Some(ZoneAnchor::at(z, aix - 1));
        }
    }
}

/// Anchor rewrite for "a card was inserted at slot `ix` of `zone`": slots at or above shift up.
fn note_inserted(pending: &mut [PendingEffect], zone: ZoneId, ix: usize) {
    for pe in pending.iter_mut() {
        let Some((z, aix)) = pe.anchor.and_then(ZoneAnchor::slot) else {
            continue;
        };
        if z == zone && aix >= ix {
            pe.anchor = Some(ZoneAnchor::at(z, aix + 1));
        }
    }
}

/// Remove the card at slot `ix` of `zone`, rewriting every pending's anchor. Out-of-range /
/// unknown host = `None` (and no anchor moves — nothing was removed). For a security zone the
/// face flag is dropped ([`SecCard::card`]); use [`remove_security_at`] to keep it.
pub(in crate::internals) fn remove_at(
    g: &mut Game,
    zone: ZoneId,
    ix: usize,
) -> Option<CardInstance> {
    if let ZoneId::Security(p) = zone {
        return remove_security_at(g, p, ix).map(|s| s.card);
    }
    // A face-down stack card leaves face up (Q6173): the face is dropped with the slot.
    let card = if let ZoneId::Under(host, UnderPile::Stack) = zone {
        let v = stack_vec_mut(g, host)?;
        if ix >= v.len() {
            return None;
        }
        v.remove(ix).card
    } else {
        let v = owner_vec_mut(g, zone)?;
        if ix >= v.len() {
            return None;
        }
        v.remove(ix)
    };
    note_removed(&mut g.pending, zone, ix);
    Some(card)
}

/// Remove the LAST card of `zone` (the `pop` shape — still a removal: an anchor on the tail
/// slot dies). Empty / unknown = `None`.
pub(in crate::internals) fn remove_top(g: &mut Game, zone: ZoneId) -> Option<CardInstance> {
    let n = zone_len(g, zone)?;
    remove_at(g, zone, n.checked_sub(1)?)
}

/// Insert `card` at slot `ix` of `zone` (e.g. deck bottom = index 0), rewriting every
/// pending's anchor. An index beyond the tail clamps to a push (zero-panic); an unknown
/// host/owner is a no-op — the caller still holds nothing (the card came from somewhere else
/// and such sites re-validate their zone first). For a security zone the card goes in face
/// DOWN (§3-1-3-5 default); use [`insert_security_at`] for a face-up placement.
pub(in crate::internals) fn insert_at(g: &mut Game, zone: ZoneId, ix: usize, card: CardInstance) {
    if let ZoneId::Security(p) = zone {
        return insert_security_at(g, p, ix, SecCard::down(card));
    }
    if let ZoneId::Under(host, UnderPile::Stack) = zone {
        return insert_stack_at(g, host, ix, StackCard::up(card));
    }
    let Some(area) = card_area(g, zone) else {
        return;
    };
    let owner = match area {
        CardArea::Field(p) => p,
        _ => 0,
    };
    let card = g.arrive_card(card, PlacementZone::from_zone(zone, owner), true);
    let Some(v) = owner_vec_mut(g, zone) else {
        return;
    };
    let ix = ix.min(v.len());
    v.insert(ix, card);
    note_inserted(&mut g.pending, zone, ix);
}

/// [`insert_at`] for a field instance's stack, with an explicit face (§4-7-9: a face-down slot
/// has no card information). `ix` 0 = the bottom; beyond the tail clamps to a push.
pub(in crate::internals) fn insert_stack_at(
    g: &mut Game,
    host: Iid,
    ix: usize,
    mut slot: StackCard,
) {
    let Some(area) = card_area(g, ZoneId::Under(host, UnderPile::Stack)) else {
        return;
    };
    let CardArea::Field(owner) = area else {
        return;
    };
    let Some((_, field_zone, _)) = crate::state::find_field_instance(&*g, host) else {
        return;
    };
    let Some(len) = zone_len(g, ZoneId::Under(host, UnderPile::Stack)) else {
        return;
    };
    let destination = if ix >= len {
        PlacementZone::field(owner, field_zone)
    } else {
        PlacementZone::Under { owner, host }
    };
    slot.card = g.arrive_card(slot.card, destination, !slot.face_down);
    let Some(v) = stack_vec_mut(g, host) else {
        return;
    };
    let ix = ix.min(v.len());
    if ix == v.len()
        && let Some(top) = v.last_mut()
    {
        top.card.effect_placed = false;
    }
    v.insert(ix, slot);
    let zone = ZoneId::Under(host, UnderPile::Stack);
    note_inserted(&mut g.pending, zone, ix);
}

/// [`remove_at`] for the security stack, keeping the [`SecCard`] face flag.
pub(in crate::internals) fn remove_security_at(
    g: &mut Game,
    owner: Pid,
    ix: usize,
) -> Option<SecCard> {
    let pl = g.board.players.get_mut(owner)?;
    if ix >= pl.security.len() {
        return None;
    }
    let sec = pl.security.remove(ix);
    note_removed(&mut g.pending, ZoneId::Security(owner), ix);
    Some(sec)
}

/// [`remove_top`] for the security stack (tail = top, what a §13 check pops).
#[cfg(test)]
pub(in crate::internals) fn remove_security_top(g: &mut Game, owner: Pid) -> Option<SecCard> {
    let n = g.board.players.get(owner)?.security.len();
    remove_security_at(g, owner, n.checked_sub(1)?)
}

/// [`insert_at`] for the security stack, with an explicit face flag.
pub(in crate::internals) fn insert_security_at(
    g: &mut Game,
    owner: Pid,
    ix: usize,
    mut sec: SecCard,
) {
    if g.board.players.get(owner).is_none() {
        return;
    }
    sec.card = g.arrive_card(sec.card, PlacementZone::Security(owner), sec.faceup);
    let Some(pl) = g.board.players.get_mut(owner) else {
        return;
    };
    let ix = ix.min(pl.security.len());
    pl.security.insert(ix, sec);
    note_inserted(&mut g.pending, ZoneId::Security(owner), ix);
}

/// Shuffle copies and their pending positions with the same permutation.
pub(super) fn shuffle_zone_slots(g: &mut Game, zone: ZoneId) {
    let Some(len) = zone_len(g, zone) else {
        return;
    };
    let mut order: Vec<_> = (0..len).collect();
    shuffle(&mut g.rng, &mut order);
    // The shuffle yields bottom-to-top slots; the shared reorder accepts top first.
    order.reverse();
    reorder_zone_slots(g, zone, &order);
}

/// The stack of the field instance `iid`, battle or breeding, for the zone-move exit alone.
fn stack_vec_mut(g: &mut Game, iid: Iid) -> Option<&mut Vec<StackCard>> {
    for pl in g.board.players.iter_mut() {
        for inst in pl.battle.iter_mut().chain(pl.breeding.iter_mut()) {
            if inst.iid == iid {
                return Some(&mut inst.stack);
            }
        }
    }
    None
}
/// A same-area permutation preserves copies, face flags, knowledge and pending anchors.
pub(in crate::internals) fn reorder_zone_slots(
    g: &mut Game,
    zone: ZoneId,
    top_first: &[usize],
) -> Option<Vec<(usize, usize)>> {
    let len = zone_len(g, zone).unwrap_or(0);
    let mut positions = top_first.to_vec();
    positions.sort_unstable_by(|a, b| b.cmp(a));
    positions.dedup();
    if positions.len() != top_first.len() || positions.iter().any(|&i| i >= len) {
        return None;
    }
    let mapping: Vec<_> = top_first.iter().copied().zip(positions).collect();
    fn permute<T: Clone>(items: &mut [T], mapping: &[(usize, usize)]) {
        let selected: Vec<_> = mapping
            .iter()
            .map(|&(from, to)| (to, items[from].clone()))
            .collect();
        for (to, item) in selected {
            items[to] = item;
        }
    }
    match zone {
        ZoneId::Security(p) => {
            let player = g.board.players.get_mut(p)?;
            permute(&mut player.security, &mapping);
        }
        ZoneId::Under(host, UnderPile::Stack) => {
            let stack = stack_vec_mut(g, host)?;
            permute(stack, &mapping);
        }
        _ => {
            let cards = owner_vec_mut(g, zone)?;
            permute(cards, &mapping);
        }
    }
    for pending in &mut g.pending {
        if let Some((z, index)) = pending.anchor.and_then(ZoneAnchor::slot)
            && z == zone
            && let Some((_, to)) = mapping.iter().find(|(from, _)| *from == index)
        {
            pending.anchor = Some(ZoneAnchor::at(zone, *to));
        }
    }
    Some(mapping)
}
