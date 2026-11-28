//! A repeat transports references across time without equating distinct live objects.

use super::loop_references::{LoopReference, Uncertified};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::internals) struct OrbitPosition {
    pub orbit: usize,
    pub offset: i64,
    pub period: Option<i64>,
}

#[derive(Clone, Debug)]
pub(in crate::internals) struct Transport {
    positions: BTreeMap<LoopReference, OrbitPosition>,
}

impl Transport {
    pub fn close(
        pairs: impl IntoIterator<Item = (LoopReference, LoopReference)>,
        local_births: &BTreeSet<LoopReference>,
    ) -> Result<Self, Uncertified> {
        let mut next = BTreeMap::new();
        let mut previous = BTreeMap::new();
        let mut atoms = local_births.clone();
        for (before, after) in pairs {
            if std::mem::discriminant(&before) != std::mem::discriminant(&after) {
                return Err(Uncertified);
            }
            if next.insert(before, after).is_some_and(|old| old != after)
                || previous
                    .insert(after, before)
                    .is_some_and(|old| old != before)
            {
                return Err(Uncertified);
            }
            atoms.insert(before);
            atoms.insert(after);
        }
        let mut positions = BTreeMap::new();
        let mut orbit = 0usize;
        for &start in atoms.iter().filter(|atom| !previous.contains_key(atom)) {
            let mut current = start;
            let mut offset = 0i64;
            loop {
                if positions
                    .insert(
                        current,
                        OrbitPosition {
                            orbit,
                            offset,
                            period: None,
                        },
                    )
                    .is_some()
                {
                    return Err(Uncertified);
                }
                let Some(&following) = next.get(&current) else {
                    break;
                };
                current = following;
                offset = offset.checked_add(1).ok_or(Uncertified)?;
            }
            orbit = orbit.checked_add(1).ok_or(Uncertified)?;
        }
        for &start in &atoms {
            if positions.contains_key(&start) {
                continue;
            }
            let mut members = Vec::new();
            let mut seen = BTreeSet::new();
            let mut current = start;
            loop {
                if positions.contains_key(&current) || !seen.insert(current) {
                    return Err(Uncertified);
                }
                members.push(current);
                current = *next.get(&current).ok_or(Uncertified)?;
                if current == start {
                    break;
                }
            }
            let period = i64::try_from(members.len()).map_err(|_| Uncertified)?;
            if period == 0 {
                return Err(Uncertified);
            }
            for (offset, atom) in members.into_iter().enumerate() {
                positions.insert(
                    atom,
                    OrbitPosition {
                        orbit,
                        offset: i64::try_from(offset).map_err(|_| Uncertified)?,
                        period: Some(period),
                    },
                );
            }
            orbit = orbit.checked_add(1).ok_or(Uncertified)?;
        }
        Ok(Self { positions })
    }

    pub fn position(
        &self,
        reference: LoopReference,
        epoch: i64,
    ) -> Result<OrbitPosition, Uncertified> {
        let mut position = *self.positions.get(&reference).ok_or(Uncertified)?;
        position.offset = position.offset.checked_add(epoch).ok_or(Uncertified)?;
        if let Some(period) = position.period {
            position.offset = position.offset.rem_euclid(period);
        }
        Ok(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instance(id: u32) -> LoopReference {
        LoopReference::Instance(id)
    }

    #[test]
    fn rolling_references_keep_distinct_offsets_in_one_fresh_orbit() {
        let transport = Transport::close(
            [(instance(10), instance(11)), (instance(11), instance(12))],
            &BTreeSet::new(),
        )
        .unwrap();
        let first = transport.position(instance(10), 0).unwrap();
        let second = transport.position(instance(11), 0).unwrap();
        let third = transport.position(instance(12), 0).unwrap();
        assert_eq!(first.orbit, second.orbit);
        assert_eq!(second.orbit, third.orbit);
        assert_eq!((first.offset, second.offset, third.offset), (0, 1, 2));
        assert_eq!(first.period, None);
        assert_eq!(transport.position(instance(10), 1).unwrap(), second);
        assert_eq!(transport.position(instance(11), 1).unwrap(), third);
        assert_ne!(first, second);
    }

    #[test]
    fn retained_permutation_is_not_a_fixed_reference_or_a_fresh_chain() {
        let transport = Transport::close(
            [
                (instance(1), instance(2)),
                (instance(2), instance(1)),
                (instance(3), instance(3)),
            ],
            &BTreeSet::new(),
        )
        .unwrap();
        let a = transport.position(instance(1), 0).unwrap();
        let b = transport.position(instance(2), 0).unwrap();
        let fixed = transport.position(instance(3), 0).unwrap();
        assert_eq!(a.period, Some(2));
        assert_eq!(fixed.period, Some(1));
        assert_ne!(a, b);
        assert_eq!(transport.position(instance(1), 1).unwrap(), b);
        assert_eq!(transport.position(instance(1), 2).unwrap(), a);
        assert_eq!(transport.position(instance(3), 1).unwrap(), fixed);
    }

    #[test]
    fn transport_rejects_non_bijections_and_cross_family_edges() {
        for pairs in [
            vec![(instance(1), instance(2)), (instance(1), instance(3))],
            vec![(instance(1), instance(3)), (instance(2), instance(3))],
            vec![(instance(1), LoopReference::Attack(1))],
        ] {
            assert!(Transport::close(pairs, &BTreeSet::new()).is_err());
        }
    }

    #[test]
    fn local_births_stay_separate_and_unknown_references_are_not_guessed() {
        let transport = Transport::close([], &BTreeSet::from([instance(4), instance(5)])).unwrap();
        assert_ne!(
            transport.position(instance(4), 0).unwrap().orbit,
            transport.position(instance(5), 0).unwrap().orbit
        );
        assert_ne!(
            transport.position(instance(4), 0).unwrap(),
            transport.position(instance(4), 1).unwrap()
        );
        assert_eq!(transport.position(instance(6), 0), Err(Uncertified));
    }

    #[test]
    fn rotation_moves_the_prefix_to_the_next_epoch() {
        let transport = Transport::close([(instance(0), instance(1))], &BTreeSet::new()).unwrap();
        let suffix = transport.position(instance(1), 0).unwrap();
        let next_prefix = transport.position(instance(0), 1).unwrap();
        assert_eq!(suffix, next_prefix);
        assert_ne!(suffix, transport.position(instance(0), 0).unwrap());
        assert_eq!(transport.position(instance(1), i64::MAX), Err(Uncertified));
    }
}
