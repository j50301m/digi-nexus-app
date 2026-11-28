//! Card-program identities carry the authority of their game.

use crate::Iid;
use std::sync::Arc;

#[derive(Default, PartialEq, Eq)]
pub(in crate::internals) struct ReferenceDomain {
    _private: (),
}

macro_rules! opaque_reference {
    ($name:ident, $key:ty, $description:literal) => {
        #[doc = $description]
        #[derive(Clone)]
        pub struct $name {
            domain: Arc<ReferenceDomain>,
            key: $key,
        }

        impl $name {
            pub(in crate::internals) fn new(domain: &Arc<ReferenceDomain>, key: $key) -> Self {
                Self {
                    domain: Arc::clone(domain),
                    key,
                }
            }

            pub(in crate::internals) fn resolve(
                &self,
                domain: &Arc<ReferenceDomain>,
            ) -> Option<$key> {
                Arc::ptr_eq(&self.domain, domain).then_some(self.key)
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                Arc::ptr_eq(&self.domain, &other.domain) && self.key == other.key
            }
        }

        impl Eq for $name {}

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(concat!(stringify!($name), "(..)"))
            }
        }
    };
}

opaque_reference!(
    InstanceRef,
    Iid,
    "An instance identity in the game that issued it."
);
opaque_reference!(
    CardLifetimeRef,
    crate::CardRefId,
    "One physical card's current rules lifetime in its issuing game."
);
opaque_reference!(AttackRef, u64, "One attack in the game that declared it.");

opaque_reference!(
    RevealRef,
    usize,
    "One reveal handle in the game that issued it."
);

mod sealed {
    pub trait Family {}
}

/// The shared shape of engine wire data and card-program projections.
pub trait IdentityFamily:
    sealed::Family + Clone + std::fmt::Debug + Default + Eq + 'static
{
    type Instance: Clone + std::fmt::Debug + Eq + 'static;
    type Card: Clone + std::fmt::Debug + Eq + 'static;
    type Attack: Clone + std::fmt::Debug + Eq + 'static;
    type Reveal: Clone + std::fmt::Debug + Eq + 'static;
    type AttackRead<'a>;
    #[doc(hidden)]
    const RUNTIME: bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimeIdentities;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardIdentities;

impl sealed::Family for RuntimeIdentities {}
impl sealed::Family for CardIdentities {}

impl IdentityFamily for RuntimeIdentities {
    type Instance = Iid;
    type Card = crate::CardRefId;
    type Attack = u64;
    type Reveal = usize;
    type AttackRead<'a> = &'a crate::AttackState;
    const RUNTIME: bool = true;
}

impl IdentityFamily for CardIdentities {
    type Instance = InstanceRef;
    type Card = CardLifetimeRef;
    type Attack = AttackRef;
    type Reveal = RevealRef;
    type AttackRead<'a> = crate::AttackStateData<CardIdentities>;
    const RUNTIME: bool = false;
}

pub(in crate::internals) trait ReadIdentity: IdentityFamily + Copy {
    fn attack<'a>(game: &'a crate::Game, attack: &'a crate::AttackState) -> Self::AttackRead<'a>;
    fn expose(domain: &Arc<ReferenceDomain>, iid: Iid) -> Self::Instance;
    fn resolve(domain: &Arc<ReferenceDomain>, reference: &Self::Instance) -> Option<Iid>;
}

impl ReadIdentity for RuntimeIdentities {
    fn attack<'a>(_: &'a crate::Game, attack: &'a crate::AttackState) -> Self::AttackRead<'a> {
        attack
    }
    fn expose(_: &Arc<ReferenceDomain>, iid: Iid) -> Iid {
        iid
    }
    fn resolve(_: &Arc<ReferenceDomain>, reference: &Iid) -> Option<Iid> {
        Some(*reference)
    }
}

impl ReadIdentity for CardIdentities {
    fn attack<'a>(game: &'a crate::Game, attack: &'a crate::AttackState) -> Self::AttackRead<'a> {
        match attack
            .clone()
            .map_references(&mut ExposeReferences::new(game))
        {
            Ok(attack) => attack,
            Err(never) => match never {},
        }
    }
    fn expose(domain: &Arc<ReferenceDomain>, iid: Iid) -> InstanceRef {
        InstanceRef::new(domain, iid)
    }
    fn resolve(domain: &Arc<ReferenceDomain>, reference: &InstanceRef) -> Option<Iid> {
        reference.resolve(domain)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::internals) struct ForeignReference;

pub(in crate::internals) fn exposed<T>(value: Result<T, std::convert::Infallible>) -> T {
    match value {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(in crate::internals) trait ReferenceMapper<From: IdentityFamily, To: IdentityFamily> {
    type Error;
    fn executable(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn zone_position(
        &mut self,
        _player: Option<crate::Pid>,
        _zone: crate::Zone,
        index: usize,
    ) -> Result<usize, Self::Error> {
        Ok(index)
    }
    fn card_zone_positions(
        &mut self,
        _player: crate::Pid,
        _zone: crate::CardZone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Self::Error> {
        Ok(indices)
    }
    fn zone_positions(
        &mut self,
        _player: Option<crate::Pid>,
        _zone: crate::Zone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Self::Error> {
        Ok(indices)
    }
    fn host_zone_position(
        &mut self,
        _host: &From::Instance,
        _zone: crate::Zone,
        index: usize,
    ) -> Result<usize, Self::Error> {
        Ok(index)
    }
    fn host_zone_positions(
        &mut self,
        _host: &From::Instance,
        _zone: crate::Zone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Self::Error> {
        Ok(indices)
    }
    fn under_position(
        &mut self,
        _host: &From::Instance,
        _pile: crate::state::UnderPile,
        index: usize,
    ) -> Result<usize, Self::Error> {
        Ok(index)
    }
    fn reveal_position(
        &mut self,
        _batch: &From::Reveal,
        index: usize,
    ) -> Result<usize, Self::Error> {
        Ok(index)
    }
    fn reveal_offsets(
        &mut self,
        _batch: &From::Reveal,
        offsets: Vec<crate::DeckOffset>,
    ) -> Result<Vec<crate::DeckOffset>, Self::Error> {
        Ok(offsets)
    }
    fn position_hint(&mut self, position: usize) -> Result<usize, Self::Error> {
        Ok(position)
    }
    fn selected_position(
        &mut self,
        _host: &From::Instance,
        _reference: &Option<From::Card>,
        position: usize,
    ) -> Result<usize, Self::Error> {
        Ok(position)
    }
    fn unproven_position(&mut self, index: usize) -> Result<usize, Self::Error> {
        Ok(index)
    }
    fn instance(&mut self, reference: From::Instance) -> Result<To::Instance, Self::Error>;
    fn card(&mut self, reference: From::Card) -> Result<To::Card, Self::Error>;
    fn attack(&mut self, reference: From::Attack) -> Result<To::Attack, Self::Error>;
    fn reveal(&mut self, reference: From::Reveal) -> Result<To::Reveal, Self::Error>;
}

pub(in crate::internals) struct ExposeReferences<'a> {
    domain: &'a Arc<ReferenceDomain>,
}

impl<'a> ExposeReferences<'a> {
    pub(in crate::internals) fn new(game: &'a crate::Game) -> Self {
        Self {
            domain: &game.reference_domain,
        }
    }
}

impl ReferenceMapper<RuntimeIdentities, CardIdentities> for ExposeReferences<'_> {
    type Error = std::convert::Infallible;
    fn instance(&mut self, reference: Iid) -> Result<InstanceRef, Self::Error> {
        Ok(InstanceRef::new(self.domain, reference))
    }
    fn card(&mut self, reference: crate::CardRefId) -> Result<CardLifetimeRef, Self::Error> {
        Ok(CardLifetimeRef::new(self.domain, reference))
    }
    fn attack(&mut self, reference: u64) -> Result<AttackRef, Self::Error> {
        Ok(AttackRef::new(self.domain, reference))
    }
    fn reveal(&mut self, reference: usize) -> Result<RevealRef, Self::Error> {
        Ok(RevealRef::new(self.domain, reference))
    }
}

pub(in crate::internals) struct LowerReferences<'a> {
    domain: &'a Arc<ReferenceDomain>,
}

impl<'a> LowerReferences<'a> {
    pub(in crate::internals) fn new(game: &'a crate::Game) -> Self {
        Self {
            domain: &game.reference_domain,
        }
    }
}

impl ReferenceMapper<CardIdentities, RuntimeIdentities> for LowerReferences<'_> {
    type Error = ForeignReference;
    fn instance(&mut self, reference: InstanceRef) -> Result<Iid, Self::Error> {
        reference.resolve(self.domain).ok_or(ForeignReference)
    }
    fn card(&mut self, reference: CardLifetimeRef) -> Result<crate::CardRefId, Self::Error> {
        reference.resolve(self.domain).ok_or(ForeignReference)
    }
    fn attack(&mut self, reference: AttackRef) -> Result<u64, Self::Error> {
        reference.resolve(self.domain).ok_or(ForeignReference)
    }
    fn reveal(&mut self, reference: RevealRef) -> Result<usize, Self::Error> {
        reference.resolve(self.domain).ok_or(ForeignReference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BoardRead, Game, Instance, query_board};

    fn game() -> Game {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(50, vec!["T-REFERENCE".into()]));
        game
    }

    fn reference(game: &Game) -> InstanceRef {
        query_board(game, 0, |board| board.battle(0).next().unwrap().reference()).unwrap()
    }

    #[test]
    fn equal_numeric_instances_in_distinct_games_cannot_forge_a_live_reference() {
        let real = game();
        let forged = game();
        let live = reference(&real);
        let fake = reference(&forged);
        assert_ne!(live, fake);
        assert_eq!(
            query_board(&real, 0, |board| board
                .instance_by_reference(&fake)
                .is_none()),
            Err(crate::EngineFault::InvalidCardIdentity)
        );
        assert!(
            query_board(&real, 0, |board| board
                .instance_by_reference(&live)
                .is_some())
            .unwrap()
        );
        assert_eq!(format!("{live:?}"), "InstanceRef(..)");
    }

    #[test]
    fn card_lifetimes_and_attacks_keep_their_issuing_domain() {
        let mut real = game();
        real.ensure_card_ids();
        let forged = game();
        let key = real.players[0].battle[0].stack[0].card.identity;
        let live = CardLifetimeRef::new(&real.reference_domain, key);
        let fake = CardLifetimeRef::new(&forged.reference_domain, key);
        assert_ne!(live, fake);
        assert_eq!(live.resolve(&real.reference_domain), Some(key));
        assert_eq!(fake.resolve(&real.reference_domain), None);
        let mut renewed = key;
        renewed.generation += 1;
        assert_ne!(live, CardLifetimeRef::new(&real.reference_domain, renewed));
        assert_eq!(format!("{live:?}"), "CardLifetimeRef(..)");

        let attack = AttackRef::new(&real.reference_domain, 50);
        let false_attack = AttackRef::new(&forged.reference_domain, 50);
        assert_ne!(attack, false_attack);
        assert_eq!(attack.resolve(&real.reference_domain), Some(50));
        assert_eq!(false_attack.resolve(&real.reference_domain), None);
        assert_eq!(format!("{attack:?}"), "AttackRef(..)");
    }

    #[test]
    fn draft_clones_share_authority_while_saved_games_reissue_it() {
        let real = game();
        let live = reference(&real);
        assert_eq!(live, reference(&real.clone()));
        let saved = serde_json::to_value(&real).unwrap();
        assert_eq!(saved["players"][0]["battle"][0]["iid"], 50);
        assert!(saved.get("reference_domain").is_none());
        let restored: Game = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(saved, serde_json::to_value(&restored).unwrap());
        assert!(real.board_eq(&restored));
        assert_ne!(live, reference(&restored));
    }
}
