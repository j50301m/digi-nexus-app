//! Identity knowledge acquired through lawful disclosure, local to one replay pass.
use crate::state::ZoneAnchor;
use crate::{Game, Pid, UnderPile, ZoneId};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub(in crate::internals) enum Recipients {
    Public,
    Private(Pid),
}
impl Recipients {
    fn mask(self) -> u8 {
        match self {
            Self::Public => 3,
            Self::Private(0) => 1,
            Self::Private(1) => 2,
            Self::Private(_) => 0,
        }
    }
}
/// Knowledge travels with a particular moved copy; this never grants new information.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub(in crate::internals) struct KnownIdentity(u8);
impl KnownIdentity {
    /// Only for cards already lawfully revealed to both players.
    pub(in crate::internals) const PUBLIC: Self = Self(3);

    pub(in crate::internals) fn private(viewer: Pid) -> Self {
        Self(Recipients::Private(viewer).mask())
    }
    pub(in crate::internals) fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub(in crate::internals) fn visible_to(self, viewer: Pid) -> bool {
        viewer < 2 && self.0 & (1 << viewer) != 0
    }

    pub(in crate::internals) fn is_public(self) -> bool {
        self.0 == 3
    }

    pub(in crate::internals) fn make_public(&mut self) -> u8 {
        let acquired = 3 & !self.0;
        self.0 = 3;
        acquired
    }
}

#[derive(Clone)]
struct KnownSlot {
    zone: ZoneId,
    index: usize,
    seats: u8,
}

impl serde::Serialize for KnownSlot {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(
            &(
                crate::state::ZoneAnchor::at(self.zone, self.index),
                self.seats,
            ),
            serializer,
        )
    }
}

#[derive(Clone, Default, serde::Serialize)]
pub(in crate::internals) struct Information {
    slots: RefCell<Vec<KnownSlot>>,
    // Operation-local selections; tracking carries no disclosure authority.
    tracked: RefCell<Vec<Option<ZoneAnchor>>>,
}
impl Information {
    pub(in crate::internals) fn track_public(
        &self,
        game: &Game,
        zone: ZoneId,
        index: usize,
    ) -> Option<usize> {
        if !self.capture(game, zone, index)?.is_public() {
            return None;
        }
        let mut tracked = self.tracked.borrow_mut();
        let handle = tracked.len();
        tracked.push(Some(ZoneAnchor::at(zone, index)));
        Some(handle)
    }

    /// Remember an already known copy without revealing it to the other player.
    pub(in crate::internals) fn track_private(
        &self,
        game: &Game,
        zone: ZoneId,
        index: usize,
        viewer: Pid,
    ) -> Option<usize> {
        let mask = Recipients::Private(viewer).mask();
        if mask == 0 || self.capture(game, zone, index)?.0 & mask == 0 {
            return None;
        }
        let mut tracked = self.tracked.borrow_mut();
        let handle = tracked.len();
        tracked.push(Some(ZoneAnchor::at(zone, index)));
        Some(handle)
    }

    pub(in crate::internals) fn tracked_slot(&self, handle: usize) -> Option<(ZoneId, usize)> {
        self.tracked.borrow().get(handle).copied().flatten()?.slot()
    }

    pub(in crate::internals) fn release_tracked(&self, handle: usize) {
        let mut tracked = self.tracked.borrow_mut();
        if let Some(slot) = tracked.get_mut(handle) {
            *slot = None;
        }
        while tracked.last().is_some_and(Option::is_none) {
            tracked.pop();
        }
    }

    pub(in crate::internals) fn capture(
        &self,
        game: &Game,
        zone: ZoneId,
        index: usize,
    ) -> Option<KnownIdentity> {
        if index >= crate::sim::zone_exit::zone_len(game, zone)? {
            return None;
        }
        let inherent = known_before(game, zone, index);
        Some(KnownIdentity(
            self.slots
                .borrow()
                .iter()
                .find(|s| s.zone == zone && s.index == index)
                .map_or(inherent, |s| s.seats | inherent),
        ))
    }

    /// Called after insertion, with the source copy's receipt. No disclosure or revocation.
    pub(in crate::internals) fn remember(&self, zone: ZoneId, index: usize, known: KnownIdentity) {
        let mut slots = self.slots.borrow_mut();
        if let Some(slot) = slots
            .iter_mut()
            .find(|s| s.zone == zone && s.index == index)
        {
            slot.seats |= known.0;
        } else if known.0 != 0 {
            slots.push(KnownSlot {
                zone,
                index,
                seats: known.0,
            });
        }
    }

    /// Returns only recipients for whom at least one identity was new. Slot identity,
    /// not a card number, distinguishes duplicate copies and repeated inspections.
    pub(super) fn deliver(
        &self,
        game: &Game,
        zone: ZoneId,
        indices: &[usize],
        recipients: Recipients,
    ) -> u8 {
        let len = crate::sim::zone_exit::zone_len(game, zone).unwrap_or(0);
        let mut slots = self.slots.borrow_mut();
        let mut acquired = 0;
        for &index in indices.iter().filter(|&&i| i < len) {
            let inherent = known_before(game, zone, index);
            let known = slots
                .iter()
                .find(|s| s.zone == zone && s.index == index)
                .map_or(inherent, |s| s.seats | inherent);
            acquired |= recipients.mask() & !known;
            if let Some(slot) = slots
                .iter_mut()
                .find(|s| s.zone == zone && s.index == index)
            {
                slot.seats |= recipients.mask();
            } else {
                slots.push(KnownSlot {
                    zone,
                    index,
                    seats: known | recipients.mask(),
                });
            }
        }
        acquired
    }
    pub(in crate::internals) fn reordered(&self, zone: ZoneId, mapping: &[(usize, usize)]) {
        for slot in self
            .slots
            .borrow_mut()
            .iter_mut()
            .filter(|s| s.zone == zone)
        {
            if let Some((_, to)) = mapping.iter().find(|(from, _)| *from == slot.index) {
                slot.index = *to;
            }
        }
        for anchor in self.tracked.borrow_mut().iter_mut().flatten() {
            if let Some((z, index)) = anchor.slot()
                && z == zone
                && let Some((_, to)) = mapping.iter().find(|(from, _)| *from == index)
            {
                *anchor = ZoneAnchor::at(zone, *to);
            }
        }
    }

    pub(in crate::internals) fn removed(&self, zone: ZoneId, index: usize) {
        for anchor in self.tracked.borrow_mut().iter_mut().flatten() {
            if let Some((tracked_zone, tracked_index)) = anchor.slot() {
                if tracked_zone == zone && tracked_index == index {
                    *anchor = ZoneAnchor::Departed;
                } else if tracked_zone == zone && tracked_index > index {
                    *anchor = ZoneAnchor::at(zone, tracked_index - 1);
                }
            }
        }
        let mut slots = self.slots.borrow_mut();
        slots.retain(|s| s.zone != zone || s.index != index);
        for slot in slots
            .iter_mut()
            .filter(|s| s.zone == zone && s.index > index)
        {
            slot.index -= 1;
        }
    }
    pub(in crate::internals) fn inserted(&self, zone: ZoneId, index: usize) {
        for anchor in self.tracked.borrow_mut().iter_mut().flatten() {
            if let Some((tracked_zone, tracked_index)) = anchor.slot()
                && tracked_zone == zone
                && tracked_index >= index
            {
                *anchor = ZoneAnchor::at(zone, tracked_index + 1);
            }
        }
        for slot in self
            .slots
            .borrow_mut()
            .iter_mut()
            .filter(|s| s.zone == zone && s.index >= index)
        {
            slot.index += 1;
        }
    }
    pub(in crate::internals) fn shuffled(&self, zone: ZoneId) {
        for anchor in self.tracked.borrow_mut().iter_mut().flatten() {
            if anchor
                .slot()
                .is_some_and(|(tracked_zone, _)| tracked_zone == zone)
            {
                *anchor = ZoneAnchor::Departed;
            }
        }
        self.slots.borrow_mut().retain(|s| s.zone != zone);
    }
}

fn known_before(game: &Game, zone: ZoneId, index: usize) -> u8 {
    match zone {
        ZoneId::Deck(_) | ZoneId::EggDeck(_) => 0,
        ZoneId::Security(p) => {
            if game
                .players
                .get(p)
                .and_then(|pl| pl.security.get(index))
                .is_some_and(|s| s.faceup)
            {
                3
            } else {
                0
            }
        }
        ZoneId::Hand(p) => Recipients::Private(p).mask(),
        // §4-7-9/10: a face-down slot of the stack is known to its owner alone.
        ZoneId::Under(iid, UnderPile::Stack)
            if crate::state::stack_slot_face_down(game, iid, index) == Some(true) =>
        {
            game.players
                .iter()
                .enumerate()
                .find(|(_, p)| {
                    p.battle
                        .iter()
                        .chain(p.breeding.iter())
                        .any(|i| i.iid == iid)
                })
                .map_or(0, |(p, _)| Recipients::Private(p).mask())
        }
        _ => 3,
    }
}

impl crate::internals::loop_references::LoopReferences for Information {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self { slots, tracked } = self;
        for KnownSlot {
            zone,
            index: _,
            seats: _,
        } in slots.get_mut()
        {
            crate::internals::loop_references::LoopReferences::map_loop_references(zone, mapper)?;
        }
        crate::internals::loop_references::LoopReferences::map_loop_references(
            tracked.get_mut(),
            mapper,
        )
    }
}

#[cfg(test)]
mod tracked_tests {
    use super::*;

    #[test]
    fn public_selection_shifts_but_never_rebinds_to_another_copy() {
        let mut game = Game::new();
        game.players[0].hand = vec!["A".into(), "A".into()];
        let information = Information::default();
        assert!(
            information
                .track_public(&game, ZoneId::Hand(0), 1)
                .is_none()
        );
        information.deliver(&game, ZoneId::Hand(0), &[1], Recipients::Public);
        let handle = information.track_public(&game, ZoneId::Hand(0), 1).unwrap();
        information.removed(ZoneId::Hand(0), 0);
        assert_eq!(information.tracked_slot(handle), Some((ZoneId::Hand(0), 0)));
        information.inserted(ZoneId::Hand(0), 0);
        assert_eq!(information.tracked_slot(handle), Some((ZoneId::Hand(0), 1)));
        let checkpoint = information.clone();
        information.removed(ZoneId::Hand(0), 1);
        information.inserted(ZoneId::Hand(0), 1);
        assert_eq!(information.tracked_slot(handle), None);
        assert_eq!(checkpoint.tracked_slot(handle), Some((ZoneId::Hand(0), 1)));
        checkpoint.shuffled(ZoneId::Hand(0));
        assert_eq!(checkpoint.tracked_slot(handle), None);
        information.release_tracked(handle);
        assert!(information.tracked.borrow().is_empty());
    }
}
