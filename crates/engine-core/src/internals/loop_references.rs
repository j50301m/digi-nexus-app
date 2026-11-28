//! Typed identity traversal for processing certificates.

use super::reference::ReferenceMapper;
use crate::RuntimeIdentities;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::internals) enum LoopReference {
    Instance(crate::Iid),
    Copy(crate::internals::card_instance::Cid),
    Card(crate::CardRefId),
    Grant(u64),
    Attack(u64),
    Reveal(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::internals) struct ReferenceGraph {
    pub occurrences: Vec<LoopReference>,
}

impl ReferenceGraph {
    #[cfg(test)]
    pub fn capture<T: LoopReferences + Clone>(value: &T) -> Result<Self, Uncertified> {
        let mut graph = Self::default();
        value.clone().map_loop_references(&mut graph)?;
        Ok(graph)
    }
}

impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for ReferenceGraph {
    type Error = Uncertified;

    fn instance(&mut self, id: crate::Iid) -> Result<crate::Iid, Self::Error> {
        self.occurrences.push(LoopReference::Instance(id));
        Ok(id)
    }

    fn card(&mut self, id: crate::CardRefId) -> Result<crate::CardRefId, Self::Error> {
        self.occurrences.push(LoopReference::Copy(id.cid));
        self.occurrences.push(LoopReference::Card(id));
        Ok(id)
    }

    fn attack(&mut self, id: u64) -> Result<u64, Self::Error> {
        self.occurrences.push(LoopReference::Attack(id));
        Ok(id)
    }

    fn reveal(&mut self, id: usize) -> Result<usize, Self::Error> {
        self.occurrences.push(LoopReference::Reveal(id));
        Ok(id)
    }
}

impl LoopMapper for ReferenceGraph {
    fn grant(&mut self, id: u64) -> Result<u64, Uncertified> {
        self.occurrences.push(LoopReference::Grant(id));
        Ok(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::internals) struct Uncertified;

pub(in crate::internals) trait LoopMapper:
    ReferenceMapper<RuntimeIdentities, RuntimeIdentities, Error = Uncertified>
{
    fn grant(&mut self, id: u64) -> Result<u64, Uncertified>;
}

pub(in crate::internals) trait LoopReferences {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified>;
}

impl<T: LoopReferences> LoopReferences for Option<T> {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        if let Some(value) = self {
            value.map_loop_references(mapper)?;
        }
        Ok(())
    }
}

impl<T: LoopReferences> LoopReferences for Vec<T> {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        for value in self {
            value.map_loop_references(mapper)?;
        }
        Ok(())
    }
}

impl<T: LoopReferences> LoopReferences for Box<T> {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        self.as_mut().map_loop_references(mapper)
    }
}

impl<T: LoopReferences, const N: usize> LoopReferences for [T; N] {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        for value in self {
            value.map_loop_references(mapper)?;
        }
        Ok(())
    }
}

impl<A: LoopReferences, B: LoopReferences> LoopReferences for (A, B) {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        self.0.map_loop_references(mapper)?;
        self.1.map_loop_references(mapper)
    }
}

impl<A: LoopReferences, B: LoopReferences, C: LoopReferences> LoopReferences for (A, B, C) {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        self.0.map_loop_references(mapper)?;
        self.1.map_loop_references(mapper)?;
        self.2.map_loop_references(mapper)
    }
}

impl<K: LoopReferences + Ord, V: LoopReferences> LoopReferences
    for std::collections::BTreeMap<K, V>
{
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        let entries = std::mem::take(self);
        for (mut key, mut value) in entries {
            key.map_loop_references(mapper)?;
            value.map_loop_references(mapper)?;
            if self.insert(key, value).is_some() {
                return Err(Uncertified);
            }
        }
        Ok(())
    }
}

macro_rules! fixed_value {
    ($($ty:ty),* $(,)?) => {$ (
        impl LoopReferences for $ty {
            fn map_loop_references<M: LoopMapper>(
                &mut self,
                _mapper: &mut M,
            ) -> Result<(), Uncertified> {
                Ok(())
            }
        }
    )*};
}

// Integer identities are visited by their owning field's explicit role.
fixed_value!(u8, u64, usize, String);

impl LoopReferences for crate::CardRefId {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        *self = mapper.card(*self)?;
        Ok(())
    }
}

macro_rules! mapped_shape {
    ($($ty:ty),* $(,)?) => {$ (
        impl LoopReferences for $ty {
            fn map_loop_references<M: LoopMapper>(
                &mut self,
                mapper: &mut M,
            ) -> Result<(), Uncertified> {
                *self = self.clone().map_references(mapper)?;
                Ok(())
            }
        }
    )*};
}

mapped_shape!(
    crate::Event,
    crate::EventEffect,
    crate::Duration,
    crate::AttackState,
    crate::PlacementZone,
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internals::card_instance::Cid;
    use crate::state::{EffectOrigin, GrantedSource, PendingEffect, PendingKind};
    use crate::*;

    struct Shift {
        reverse: bool,
    }
    impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for Shift {
        type Error = Uncertified;
        fn instance(&mut self, id: Iid) -> Result<Iid, Self::Error> {
            if self.reverse {
                id.checked_sub(100)
            } else {
                id.checked_add(100)
            }
            .ok_or(Uncertified)
        }
        fn card(&mut self, id: CardRefId) -> Result<CardRefId, Self::Error> {
            let cid = if self.reverse {
                id.cid.0.checked_sub(100_000)
            } else {
                id.cid.0.checked_add(100_000)
            }
            .ok_or(Uncertified)?;
            Ok(CardRefId {
                cid: Cid(cid),
                generation: id.generation,
            })
        }
        fn attack(&mut self, id: u64) -> Result<u64, Self::Error> {
            if self.reverse {
                id.checked_sub(10_000)
            } else {
                id.checked_add(10_000)
            }
            .ok_or(Uncertified)
        }
        fn reveal(&mut self, id: usize) -> Result<usize, Self::Error> {
            if self.reverse {
                id.checked_sub(10)
            } else {
                id.checked_add(10)
            }
            .ok_or(Uncertified)
        }
    }
    impl LoopMapper for Shift {
        fn grant(&mut self, id: u64) -> Result<u64, Uncertified> {
            if self.reverse {
                id.checked_sub(1_000)
            } else {
                id.checked_add(1_000)
            }
            .ok_or(Uncertified)
        }
    }

    fn game() -> Game {
        let mut game = Game::new();
        let mut first = Instance::new(7, vec!["T-COPY".into(), "T-TOP".into()]);
        first.installed.push(Installed {
            display_origin: None,
            id: 3,
            source: "T-GRANT".into(),
            effect_idx: 2,
            expires: Duration::UntilEndOfAttack(13),
            granter: Some(1),
            granted_source: Some(GrantedSource {
                iid: Some(8),
                types: EffectTypeSet::default(),
                inherited: false,
            }),
        });
        game.players[0].battle.push(first);
        game.players[1]
            .breeding
            .push(Instance::new(8, vec!["T-COPY".into()]));
        game.players[0].hand.push("T-COPY".into());
        game.ensure_card_ids();
        let card = game.players[0].battle[0].stack[0].card.identity;
        let origin = EffectOrigin::BoardGrant {
            host: 7,
            actor: Some(8),
            donor: card,
            acquisition: Some(Box::new(EffectOrigin::Granted { host: 8, id: 3 })),
            grant: 2,
        };
        game.used_counts
            .insert((origin.clone(), "T-GRANT".into(), 2), 1);
        game.pending.push(PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: Some(origin),
            sequence: 17,
            iid: Some(7),
            source: "T-TOP".into(),
            effect_idx: 0,
            controller: 0,
            event: Event::Attacking {
                facts: None,
                iid: 7,
                target: AttackTarget::Digimon(8),
            },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: Some(1),
            granted_source: Some(GrantedSource {
                iid: Some(8),
                types: EffectTypeSet::default(),
                inherited: false,
            }),
            anchor: Some(crate::state::ZoneAnchor::Under {
                host: 8,
                pile: UnderPile::Stack,
                ix: 0,
            }),
            kind: PendingKind::Piercing { attack_id: 13 },
        });
        game
    }

    #[test]
    fn typed_walk_keeps_shared_references_separate_from_counts_and_positions() {
        let original = game();
        let before = serde_json::to_value(&original).unwrap();
        let graph = ReferenceGraph::capture(&original).unwrap();
        assert_eq!(serde_json::to_value(&original).unwrap(), before);
        assert!(
            graph
                .occurrences
                .iter()
                .filter(|id| **id == LoopReference::Grant(3))
                .count()
                >= 3
        );
        let copies = graph
            .occurrences
            .iter()
            .filter_map(|id| match id {
                LoopReference::Card(id) => Some(*id),
                _ => None,
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(copies.len(), 4);
        let mut moved = original.clone();
        moved
            .map_loop_references(&mut Shift { reverse: false })
            .unwrap();
        assert_eq!(moved.players[0].battle[0].iid, 107);
        assert_eq!(moved.players[1].breeding[0].iid, 108);
        assert_eq!(moved.players[0].battle[0].installed[0].id, 1003);
        assert_eq!(
            moved.players[0].battle[0].installed[0].expires,
            Duration::UntilEndOfAttack(10013)
        );
        let pending = &moved.pending[0];
        assert_eq!(pending.iid, Some(107));
        assert!(matches!(
            &pending.event,
            Event::Attacking {
                iid: 107,
                target: AttackTarget::Digimon(108),
                ..
            }
        ));
        assert!(matches!(
            pending.kind,
            PendingKind::Piercing { attack_id: 10013 }
        ));
        assert!(matches!(
            pending.anchor,
            Some(crate::state::ZoneAnchor::Under {
                host: 108,
                ix: 0,
                ..
            })
        ));
        assert_eq!(pending.sequence, 17);
        assert_eq!(
            moved.used_counts.values().copied().collect::<Vec<_>>(),
            vec![1]
        );
        moved
            .map_loop_references(&mut Shift { reverse: true })
            .unwrap();
        assert_eq!(serde_json::to_value(&moved).unwrap(), before);
    }

    #[test]
    fn answer_walk_keeps_slot_indices_and_player_numbers_fixed() {
        let mut answers = vec![
            Answer::Iids(vec![7, 8]),
            Answer::Optional(Some(Box::new(Answer::Iids(vec![7])))),
            Answer::Indices(vec![7, 8]),
            Answer::Number(7),
            Answer::LoopCount("8".into()),
        ];
        answers
            .map_loop_references(&mut Shift { reverse: false })
            .unwrap();
        assert_eq!(
            answers,
            vec![
                Answer::Iids(vec![107, 108]),
                Answer::Optional(Some(Box::new(Answer::Iids(vec![107])))),
                Answer::Indices(vec![7, 8]),
                Answer::Number(7),
                Answer::LoopCount("8".into())
            ]
        );
    }
    #[test]
    fn colliding_identity_map_cannot_drop_an_effect_allowance() {
        struct Collapse;
        impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for Collapse {
            type Error = Uncertified;
            fn instance(&mut self, id: Iid) -> Result<Iid, Self::Error> {
                Ok(id)
            }
            fn card(&mut self, id: CardRefId) -> Result<CardRefId, Self::Error> {
                Ok(id)
            }
            fn attack(&mut self, id: u64) -> Result<u64, Self::Error> {
                Ok(id)
            }
            fn reveal(&mut self, id: usize) -> Result<usize, Self::Error> {
                Ok(id)
            }
        }
        impl LoopMapper for Collapse {
            fn grant(&mut self, _: u64) -> Result<u64, Uncertified> {
                Ok(1)
            }
        }
        let mut allowances = std::collections::BTreeMap::from([
            (
                (
                    EffectOrigin::Granted { host: 7, id: 1 },
                    "T-GRANT".to_owned(),
                    0usize,
                ),
                1u8,
            ),
            (
                (
                    EffectOrigin::Granted { host: 7, id: 2 },
                    "T-GRANT".to_owned(),
                    0usize,
                ),
                0u8,
            ),
        ]);
        assert_eq!(
            allowances.map_loop_references(&mut Collapse),
            Err(Uncertified)
        );
    }
}
