//! Rules-lifetime relationships in a processing certificate; physical copies remain distinct.
use crate::internals::card_instance::{CARD_REF_TAG, CardRefId};
use serde::Serialize;
use serde::ser::{
    self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
    SerializeTupleStruct, SerializeTupleVariant,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
enum Mode<'a> {
    Collect(&'a RefCell<BTreeMap<CardRefId, usize>>),
    Normalize(&'a BTreeMap<CardRefId, CardRefId>),
}
struct Wrapped<'a, T: ?Sized> {
    value: &'a T,
    mode: Mode<'a>,
}
impl<T: Serialize + ?Sized> Serialize for Wrapped<'_, T> {
    fn serialize<S: ser::Serializer>(&self, inner: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(LifetimeSerializer {
            inner,
            mode: self.mode,
        })
    }
}
fn reference_order<T: Serialize + ?Sized>(value: &T) -> Option<BTreeMap<CardRefId, usize>> {
    let references = RefCell::new(BTreeMap::new());
    serde_json::to_writer(
        std::io::sink(),
        &Wrapped {
            value,
            mode: Mode::Collect(&references),
        },
    )
    .ok()?;
    Some(references.into_inner())
}
#[cfg(test)]
pub(super) fn references<T: Serialize + ?Sized>(value: &T) -> Option<BTreeSet<CardRefId>> {
    Some(reference_order(value)?.into_keys().collect())
}
#[cfg(test)]
pub(super) fn canonical<T: Serialize + ?Sized>(value: &T) -> Option<Vec<u8>> {
    canonical_with_bounds(value, None)
}

#[cfg(test)]
pub(super) fn canonical_in_game<T: Serialize + ?Sized>(
    value: &T,
    bounds: &BTreeMap<crate::internals::card_instance::Cid, u64>,
) -> Option<Vec<u8>> {
    canonical_with_bounds(value, Some(bounds))
}

#[cfg(test)]
fn canonical_with_bounds<T: Serialize + ?Sized>(
    value: &T,
    bounds: Option<&BTreeMap<crate::internals::card_instance::Cid, u64>>,
) -> Option<Vec<u8>> {
    let references = references(value)?;
    let mut generations = BTreeMap::new();
    let mut normalized = BTreeMap::new();
    for reference in references {
        if let Some(bounds) = bounds {
            match bounds.get(&reference.cid) {
                Some(current) if reference.generation > *current => return None,
                None => {
                    normalized.insert(reference, reference);
                    continue;
                }
                _ => {}
            }
        }
        // Near exhaustion, preserve the concrete allocator state instead of certifying a repeat.
        if reference.generation >= u64::MAX.saturating_sub(super::loops::PENDING_STEPS_CAP as u64) {
            return None;
        }
        generations
            .entry(reference.cid)
            .or_insert_with(BTreeSet::new)
            .insert(reference.generation);
    }
    for (cid, generations) in generations {
        for (rank, generation) in generations.into_iter().enumerate() {
            normalized.insert(
                CardRefId { cid, generation },
                CardRefId {
                    cid,
                    generation: u64::try_from(rank).ok()?,
                },
            );
        }
    }
    serde_json::to_vec(&Wrapped {
        value,
        mode: Mode::Normalize(&normalized),
    })
    .ok()
}
// §18-3-3: close corresponding lifetimes across the repeat before rotating its path.
pub(super) fn canonical_path<T: Serialize + ?Sized>(
    value: &T,
    before: &BTreeSet<CardRefId>,
    after: &BTreeSet<CardRefId>,
) -> Option<Vec<u8>> {
    if before.len() != after.len() {
        return None;
    }
    let mut bindings = BTreeMap::new();
    for (&left, &right) in before.iter().zip(after) {
        if left.cid != right.cid {
            return None;
        }
        let left = representative(&bindings, left)?;
        let right = representative(&bindings, right)?;
        if left != right {
            bindings.insert(left.max(right), left.min(right));
        }
    }
    let mut ordered = reference_order(value)?.into_iter().collect::<Vec<_>>();
    ordered.sort_unstable_by_key(|(_, order)| *order);
    let mut names = BTreeMap::new();
    let mut next = BTreeMap::new();
    let mut normalized = BTreeMap::new();
    for (reference, _) in ordered {
        if reference.generation >= u64::MAX.saturating_sub(super::loops::PENDING_STEPS_CAP as u64) {
            return None;
        }
        let binding = representative(&bindings, reference)?;
        let name = if let Some(name) = names.get(&binding) {
            *name
        } else {
            let generation = next.entry(reference.cid).or_insert(0u64);
            let name = CardRefId {
                cid: reference.cid,
                generation: *generation,
            };
            *generation = generation.checked_add(1)?;
            names.insert(binding, name);
            name
        };
        normalized.insert(reference, name);
    }
    serde_json::to_vec(&Wrapped {
        value,
        mode: Mode::Normalize(&normalized),
    })
    .ok()
}
fn representative(
    bindings: &BTreeMap<CardRefId, CardRefId>,
    mut reference: CardRefId,
) -> Option<CardRefId> {
    for _ in 0..=bindings.len() {
        let Some(&parent) = bindings.get(&reference) else {
            return Some(reference);
        };
        if parent >= reference {
            return None;
        }
        reference = parent;
    }
    None
}
struct LifetimeSerializer<'a, S> {
    inner: S,
    mode: Mode<'a>,
}
struct Compound<'a, S> {
    inner: S,
    mode: Mode<'a>,
}
macro_rules! scalar {
    ($($method:ident($ty:ty)),* $(,)?) => { $(
        fn $method(self, value: $ty) -> Result<S::Ok, S::Error> { self.inner.$method(value) }
    )* };
}
impl<'a, S: ser::Serializer> ser::Serializer for LifetimeSerializer<'a, S> {
    type Ok = S::Ok;
    type Error = S::Error;
    type SerializeSeq = Compound<'a, S::SerializeSeq>;
    type SerializeTuple = Compound<'a, S::SerializeTuple>;
    type SerializeTupleStruct = Compound<'a, S::SerializeTupleStruct>;
    type SerializeTupleVariant = Compound<'a, S::SerializeTupleVariant>;
    type SerializeMap = Compound<'a, S::SerializeMap>;
    type SerializeStruct = Compound<'a, S::SerializeStruct>;
    type SerializeStructVariant = Compound<'a, S::SerializeStructVariant>;
    scalar!(
        serialize_bool(bool),
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_i128(i128),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u32(u32),
        serialize_u64(u64),
        serialize_u128(u128),
        serialize_f32(f32),
        serialize_f64(f64),
        serialize_char(char),
        serialize_str(&str),
        serialize_bytes(&[u8])
    );
    fn serialize_none(self) -> Result<S::Ok, S::Error> {
        self.inner.serialize_none()
    }
    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<S::Ok, S::Error> {
        self.inner.serialize_some(&Wrapped {
            value,
            mode: self.mode,
        })
    }
    fn serialize_unit(self) -> Result<S::Ok, S::Error> {
        self.inner.serialize_unit()
    }
    fn serialize_unit_struct(self, name: &'static str) -> Result<S::Ok, S::Error> {
        self.inner.serialize_unit_struct(name)
    }
    fn serialize_unit_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
    ) -> Result<S::Ok, S::Error> {
        self.inner.serialize_unit_variant(name, index, variant)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        value: &T,
    ) -> Result<S::Ok, S::Error> {
        if name == CARD_REF_TAG {
            let encoded = serde_json::to_value(value).map_err(ser::Error::custom)?;
            let mut reference: CardRefId =
                serde_json::from_value(encoded).map_err(ser::Error::custom)?;
            match self.mode {
                Mode::Collect(references) => {
                    let mut references = references.try_borrow_mut().map_err(ser::Error::custom)?;
                    let order = references.len();
                    references.entry(reference).or_insert(order);
                }
                Mode::Normalize(references) => {
                    reference = *references.get(&reference).ok_or_else(|| {
                        <S::Error as ser::Error>::custom("missing rules lifetime")
                    })?;
                }
            }
            #[derive(Serialize)]
            struct Reference {
                cid: crate::internals::card_instance::Cid,
                generation: u64,
            }
            self.inner.serialize_newtype_struct(
                name,
                &Reference {
                    cid: reference.cid,
                    generation: reference.generation,
                },
            )
        } else {
            self.inner.serialize_newtype_struct(
                name,
                &Wrapped {
                    value,
                    mode: self.mode,
                },
            )
        }
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<S::Ok, S::Error> {
        self.inner.serialize_newtype_variant(
            name,
            index,
            variant,
            &Wrapped {
                value,
                mode: self.mode,
            },
        )
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, S::Error> {
        Ok(Compound {
            inner: self.inner.serialize_seq(len)?,
            mode: self.mode,
        })
    }
    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, S::Error> {
        Ok(Compound {
            inner: self.inner.serialize_tuple(len)?,
            mode: self.mode,
        })
    }
    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, S::Error> {
        Ok(Compound {
            inner: self.inner.serialize_tuple_struct(name, len)?,
            mode: self.mode,
        })
    }
    fn serialize_tuple_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, S::Error> {
        Ok(Compound {
            inner: self
                .inner
                .serialize_tuple_variant(name, index, variant, len)?,
            mode: self.mode,
        })
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, S::Error> {
        Ok(Compound {
            inner: self.inner.serialize_map(len)?,
            mode: self.mode,
        })
    }
    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, S::Error> {
        Ok(Compound {
            inner: self.inner.serialize_struct(name, len)?,
            mode: self.mode,
        })
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, S::Error> {
        Ok(Compound {
            inner: self
                .inner
                .serialize_struct_variant(name, index, variant, len)?,
            mode: self.mode,
        })
    }
    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}
macro_rules! sequence {
    ($trait:ident, $method:ident) => {
        impl<S: $trait> $trait for Compound<'_, S> {
            type Ok = S::Ok;
            type Error = S::Error;
            fn $method<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), S::Error> {
                self.inner.$method(&Wrapped {
                    value,
                    mode: self.mode,
                })
            }
            fn end(self) -> Result<S::Ok, S::Error> {
                self.inner.end()
            }
        }
    };
}
sequence!(SerializeSeq, serialize_element);
sequence!(SerializeTuple, serialize_element);
sequence!(SerializeTupleStruct, serialize_field);
sequence!(SerializeTupleVariant, serialize_field);
macro_rules! object {
    ($trait:ident) => {
        impl<S: $trait> $trait for Compound<'_, S> {
            type Ok = S::Ok;
            type Error = S::Error;
            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                key: &'static str,
                value: &T,
            ) -> Result<(), S::Error> {
                self.inner.serialize_field(
                    key,
                    &Wrapped {
                        value,
                        mode: self.mode,
                    },
                )
            }
            fn skip_field(&mut self, key: &'static str) -> Result<(), S::Error> {
                self.inner.skip_field(key)
            }
            fn end(self) -> Result<S::Ok, S::Error> {
                self.inner.end()
            }
        }
    };
}
object!(SerializeStruct);
object!(SerializeStructVariant);
impl<S: SerializeMap> SerializeMap for Compound<'_, S> {
    type Ok = S::Ok;
    type Error = S::Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), S::Error> {
        self.inner.serialize_key(&Wrapped {
            value: key,
            mode: self.mode,
        })
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), S::Error> {
        self.inner.serialize_value(&Wrapped {
            value,
            mode: self.mode,
        })
    }
    fn end(self) -> Result<S::Ok, S::Error> {
        self.inner.end()
    }
}

#[cfg(test)]
mod tests {
    use super::{canonical, canonical_in_game, canonical_path, references};
    use crate::internals::card_instance::{CardRefId, Cid};
    use serde::Serialize;
    fn reference(cid: u64, generation: u64) -> CardRefId {
        CardRefId {
            cid: Cid(cid),
            generation,
        }
    }
    #[derive(Serialize)]
    struct Board {
        card: CardRefId,
        anchored: Vec<Option<CardRefId>>,
    }
    #[derive(Serialize)]
    struct State {
        #[serde(flatten)]
        board: Board,
        resource: i32,
        lookalike: serde_json::Value,
    }
    fn state(base: u64) -> State {
        State {
            board: Board {
                card: reference(1, base),
                anchored: vec![Some(reference(1, base + 2)), Some(reference(2, 0))],
            },
            resource: 7,
            lookalike: serde_json::json!({"cid":1,"generation":0}),
        }
    }
    #[test]
    fn typed_flattened_lifetimes_and_json_wire() {
        let left = state(10);
        let right = state(40);
        assert_eq!(references(&left).unwrap().len(), 3);
        assert_eq!(canonical(&left).unwrap(), canonical(&right).unwrap());
        assert_eq!(
            serde_json::to_value(reference(1, 10)).unwrap(),
            serde_json::json!({"cid":1,"generation":10})
        );
        let restored: CardRefId =
            serde_json::from_value(serde_json::json!({"cid":1,"generation":10})).unwrap();
        assert_eq!(restored, reference(1, 10));
    }
    #[test]
    fn aliases_physical_copies_and_resources_stay_distinct() {
        assert_ne!(canonical(&reference(1, 10)), canonical(&reference(2, 40)));
        let left = state(10);
        let mut right = state(40);
        right.board.anchored[0] = Some(reference(1, 40));
        assert_ne!(canonical(&left), canonical(&right));
        let mut right = state(40);
        right.board.card.cid = Cid(2);
        assert_ne!(canonical(&left), canonical(&right));
        let mut right = state(40);
        right.resource = 8;
        assert_ne!(canonical(&left), canonical(&right));
    }
    #[test]
    fn a_json_lookalike_and_exhaustion_do_not_become_lifetimes() {
        let left = state(10);
        let mut right = state(40);
        right.lookalike = serde_json::json!({"cid":1,"generation":1});
        assert_ne!(canonical(&left), canonical(&right));
        assert_eq!(references(&left.lookalike).unwrap().len(), 0);
        assert!(canonical(&reference(1, u64::MAX - 2)).is_none());
    }

    #[test]
    fn future_owned_lifetimes_decline_and_unowned_lifetimes_remain_concrete() {
        let bounds = std::collections::BTreeMap::from([(Cid(1), 40)]);
        assert!(canonical_in_game(&reference(1, 41), &bounds).is_none());
        assert_eq!(
            canonical_in_game(&(reference(1, 39), reference(1, 40)), &bounds),
            canonical_in_game(
                &(reference(1, 79), reference(1, 80)),
                &std::collections::BTreeMap::from([(Cid(1), 80)])
            )
        );
        assert_ne!(
            canonical_in_game(&reference(2, 0), &bounds),
            canonical_in_game(&reference(2, 1), &bounds)
        );
        assert!(
            canonical_in_game(
                &reference(1, u64::MAX - 2),
                &std::collections::BTreeMap::from([(Cid(1), u64::MAX - 2)])
            )
            .is_none()
        );
    }

    fn refs(generations: &[u64]) -> std::collections::BTreeSet<CardRefId> {
        generations
            .iter()
            .map(|&generation| reference(1, generation))
            .collect()
    }
    #[test]
    fn path_closes_lifetimes_across_a_cycle_boundary_without_losing_cross_step_aliases() {
        let left = vec![
            ("A", vec![reference(1, 10), reference(1, 11)]),
            ("B", vec![reference(1, 12)]),
        ];
        let right = vec![
            ("A", vec![reference(1, 40), reference(1, 41)]),
            ("B", vec![reference(1, 40)]),
        ];
        assert_eq!(
            canonical_path(&left, &refs(&[10, 11]), &refs(&[12, 13])).unwrap(),
            canonical_path(&right, &refs(&[40]), &refs(&[42])).unwrap()
        );
        let unrelated = vec![
            ("A", vec![reference(1, 40), reference(1, 41)]),
            ("B", vec![reference(1, 41)]),
        ];
        assert_ne!(
            canonical_path(&right, &refs(&[40]), &refs(&[42])).unwrap(),
            canonical_path(&unrelated, &refs(&[40]), &refs(&[42])).unwrap()
        );
    }
    #[test]
    fn fixed_old_references_stay_separate_from_renewing_lifetimes() {
        let left = vec![
            ("A", vec![reference(1, 1), reference(1, 3)]),
            ("B", vec![reference(1, 5)]),
        ];
        let aliased = vec![
            ("A", vec![reference(1, 1), reference(1, 3)]),
            ("B", vec![reference(1, 1)]),
        ];
        assert_ne!(
            canonical_path(&left, &refs(&[1, 3]), &refs(&[1, 5])).unwrap(),
            canonical_path(&aliased, &refs(&[1, 3]), &refs(&[1, 5])).unwrap()
        );
        assert!(canonical_path(&left, &refs(&[1]), &refs(&[1, 5])).is_none());
        assert!(
            canonical_path(
                &left,
                &refs(&[1]),
                &std::collections::BTreeSet::from([reference(2, 1)])
            )
            .is_none()
        );
    }
}

#[cfg(test)]
mod legacy_path_tests {
    use super::*;
    use crate::*;
    #[derive(serde::Serialize)]
    struct LoopStep {
        pending: PendingEffect,
        answers: Vec<Answer>,
    }
    use crate::internals::card_instance::{CardRefId, Cid};
    fn step(generation: u64, effect_idx: usize) -> LoopStep {
        LoopStep {
            pending: PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: Some(crate::state::EffectOrigin::Card(CardRefId {
                    cid: Cid(1),
                    generation,
                })),
                sequence: 0,
                iid: Some(1),
                source: "T531-PATH".into(),
                effect_idx,
                controller: 0,
                event: crate::LiveEvent::PhaseStarted(Phase::Main),
                generation: 0,
                owned_scan: true,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: None,
                kind: crate::state::PendingKind::Effect,
            },
            answers: vec![Answer::Bool(true)],
        }
    }
    fn identity(steps: Vec<LoopStep>) -> Vec<u8> {
        let references = references(&steps).unwrap();
        let min = references.first().unwrap().generation;
        let max = references.last().unwrap().generation;
        let before = std::collections::BTreeSet::from([CardRefId {
            cid: Cid(1),
            generation: min,
        }]);
        let after = std::collections::BTreeSet::from([CardRefId {
            cid: Cid(1),
            generation: max + 2,
        }]);
        let keys = steps
            .iter()
            .map(|step| serde_json::to_vec(step).unwrap())
            .collect::<Vec<_>>();
        let period = (1..=steps.len())
            .find(|&period| {
                steps.len().is_multiple_of(period)
                    && keys
                        .iter()
                        .enumerate()
                        .all(|(i, key)| keys.get(i % period) == Some(key))
            })
            .unwrap();
        (0..period)
            .map(|offset| {
                let rotation = steps[offset..period]
                    .iter()
                    .chain(steps[..offset].iter())
                    .collect::<Vec<_>>();
                canonical_path(&rotation, &before, &after).unwrap()
            })
            .min()
            .unwrap()
    }
    #[test]
    fn processing_path_keeps_aliases_across_steps_and_ignores_observation_phase() {
        assert_eq!(
            identity(vec![step(10, 0), step(12, 1)]),
            identity(vec![step(42, 1), step(40, 0)])
        );
        assert_ne!(
            identity(vec![step(10, 0), step(12, 1)]),
            identity(vec![step(40, 0), step(40, 1)])
        );
        assert_ne!(
            identity(vec![step(10, 0), step(12, 0)]),
            identity(vec![step(40, 0), step(40, 0)])
        );
        assert_eq!(
            identity(vec![step(10, 0), step(12, 1)]),
            identity(vec![step(10, 0), step(12, 1), step(10, 0), step(12, 1)])
        );
    }

    #[test]
    fn a_closed_processing_path_has_the_same_identity_from_the_other_phase() {
        assert_eq!(
            identity(vec![step(10, 0), step(12, 1)]),
            identity(vec![step(40, 1), step(42, 0)])
        );
    }
}
