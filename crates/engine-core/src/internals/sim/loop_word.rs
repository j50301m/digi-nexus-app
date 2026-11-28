//! A semantic period preserves temporal reference aliases independently of observation cuts.

use super::loop_certificate::{PathName, ReferenceClass, StoredTransition};
use crate::internals::card_instance::Cid;
use crate::internals::loop_references::{LoopMapper, LoopReferences, Uncertified};
use crate::internals::reference::ReferenceMapper;
use crate::{CardRefId, Iid, RuntimeIdentities};
use std::collections::{BTreeMap, BTreeSet};

type Word = (Vec<StoredTransition>, Vec<PathName>);

fn spend(work: &mut usize, amount: usize) -> Result<(), Uncertified> {
    *work = work.checked_sub(amount).ok_or(Uncertified)?;
    Ok(())
}

#[derive(Default)]
struct Scan(Vec<usize>);
impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for Scan {
    type Error = Uncertified;
    fn instance(&mut self, id: Iid) -> Result<Iid, Uncertified> {
        self.0.push(usize::try_from(id).map_err(|_| Uncertified)?);
        Ok(0)
    }
    fn card(&mut self, id: CardRefId) -> Result<CardRefId, Uncertified> {
        self.0
            .push(usize::try_from(id.cid.0).map_err(|_| Uncertified)?);
        self.0
            .push(usize::try_from(id.generation).map_err(|_| Uncertified)?);
        Ok(CardRefId {
            cid: Cid(0),
            generation: 0,
        })
    }
    fn attack(&mut self, id: u64) -> Result<u64, Uncertified> {
        self.0.push(usize::try_from(id).map_err(|_| Uncertified)?);
        Ok(0)
    }
    fn reveal(&mut self, id: usize) -> Result<usize, Uncertified> {
        self.0.push(id);
        Ok(0)
    }
}
impl LoopMapper for Scan {
    fn grant(&mut self, id: u64) -> Result<u64, Uncertified> {
        self.0.push(usize::try_from(id).map_err(|_| Uncertified)?);
        Ok(0)
    }
}

struct Step {
    shape: Vec<u8>,
    names: Vec<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Edge {
    target: usize,
    delta: i64,
}
#[derive(Clone, Copy)]
struct Position {
    orbit: usize,
    phase: i64,
    period: Option<i64>,
}
struct Root {
    factor: i64,
    positions: BTreeMap<usize, Position>,
}

fn reduced(value: i64, period: Option<i64>) -> Result<i64, Uncertified> {
    match period {
        Some(period) if period > 0 => Ok(value.rem_euclid(period)),
        Some(_) => Err(Uncertified),
        None => Ok(value),
    }
}

fn root(
    steps: &[Step],
    names: &[PathName],
    period: usize,
    work: &mut usize,
) -> Result<Option<Root>, Uncertified> {
    let length = steps.len();
    let factor = length
        .checked_div(period)
        .filter(|factor| *factor > 0)
        .ok_or(Uncertified)?;
    let mut orbits: BTreeMap<usize, (&ReferenceClass, Option<i64>)> = BTreeMap::new();
    for name in names {
        if let Some(old) = orbits.insert(name.orbit, (&name.class, name.period))
            && old != (&name.class, name.period)
        {
            return Err(Uncertified);
        }
    }
    let mut edges = BTreeMap::new();
    let mut incoming = BTreeMap::new();
    for (index, left) in steps.iter().enumerate() {
        let shifted = index.checked_add(period).ok_or(Uncertified)?;
        let right = steps.get(shifted % length).ok_or(Uncertified)?;
        spend(
            work,
            left.shape
                .len()
                .checked_add(right.shape.len())
                .ok_or(Uncertified)?,
        )?;
        if left.shape != right.shape || left.names.len() != right.names.len() {
            return Ok(None);
        }
        let epoch = i64::from(shifted >= length);
        let mut pairs = left
            .names
            .iter()
            .copied()
            .zip(right.names.iter().copied())
            .collect::<Vec<_>>();
        while let Some((left, right)) = pairs.pop() {
            spend(work, 1)?;
            let left = names.get(left).ok_or(Uncertified)?;
            let right = names.get(right).ok_or(Uncertified)?;
            if left.class != right.class || left.period != right.period {
                return Ok(None);
            }
            let delta = right
                .offset
                .checked_add(epoch)
                .and_then(|value| value.checked_sub(left.offset))
                .ok_or(Uncertified)?;
            let edge = Edge {
                target: right.orbit,
                delta: reduced(delta, left.period)?,
            };
            if edges
                .insert(left.orbit, edge)
                .is_some_and(|old| old != edge)
                || incoming
                    .insert(right.orbit, left.orbit)
                    .is_some_and(|old| old != left.orbit)
            {
                return Ok(None);
            }
            match (left.copy, right.copy) {
                (Some(left), Some(right)) => pairs.push((left, right)),
                (None, None) => {}
                _ => return Ok(None),
            }
        }
    }
    if edges.len() != orbits.len() {
        return Err(Uncertified);
    }
    for (&start, &(_, period)) in &orbits {
        let mut current = start;
        let mut shift = 0i64;
        for _ in 0..factor {
            spend(work, 1)?;
            let edge = edges.get(&current).ok_or(Uncertified)?;
            shift = reduced(shift.checked_add(edge.delta).ok_or(Uncertified)?, period)?;
            current = edge.target;
        }
        if current != start || shift != reduced(1, period)? {
            return Ok(None);
        }
    }
    let factor = i64::try_from(factor).map_err(|_| Uncertified)?;
    let mut seen = BTreeSet::new();
    let mut positions = BTreeMap::new();
    let mut orbit = 0usize;
    for &start in orbits.keys() {
        if seen.contains(&start) {
            continue;
        }
        let mut members = Vec::new();
        let mut current = start;
        loop {
            spend(work, 1)?;
            if !seen.insert(current) {
                return Err(Uncertified);
            }
            members.push(current);
            current = edges.get(&current).ok_or(Uncertified)?.target;
            if current == start {
                break;
            }
        }
        let size = i64::try_from(members.len()).map_err(|_| Uncertified)?;
        let period = orbits
            .get(&start)
            .ok_or(Uncertified)?
            .1
            .map(|period| period.checked_mul(size).ok_or(Uncertified))
            .transpose()?;
        let mut phase = 0i64;
        for member in members {
            positions.insert(
                member,
                Position {
                    orbit,
                    phase,
                    period,
                },
            );
            let delta = edges.get(&member).ok_or(Uncertified)?.delta;
            phase = reduced(
                phase
                    .checked_add(1)
                    .and_then(|phase| phase.checked_sub(factor.checked_mul(delta)?))
                    .ok_or(Uncertified)?,
                period,
            )?;
        }
        if phase != 0 {
            return Err(Uncertified);
        }
        orbit = orbit.checked_add(1).ok_or(Uncertified)?;
    }
    Ok(Some(Root { factor, positions }))
}

struct Naming<'a> {
    old: &'a [PathName],
    root: &'a Root,
    epoch: i64,
    orbits: BTreeMap<usize, (usize, i64)>,
    slots: BTreeMap<(usize, i64), usize>,
    names: Vec<PathName>,
}
impl Naming<'_> {
    fn name(&mut self, old: usize) -> Result<usize, Uncertified> {
        let old = self.old.get(old).ok_or(Uncertified)?.clone();
        let copy = old.copy.map(|copy| self.name(copy)).transpose()?;
        let position = self.root.positions.get(&old.orbit).ok_or(Uncertified)?;
        let offset = reduced(
            self.root
                .factor
                .checked_mul(old.offset)
                .and_then(|offset| offset.checked_add(position.phase))
                .and_then(|offset| offset.checked_add(self.epoch))
                .ok_or(Uncertified)?,
            position.period,
        )?;
        let next_orbit = self.orbits.len();
        let (orbit, origin) = *self
            .orbits
            .entry(position.orbit)
            .or_insert((next_orbit, offset));
        let name = PathName {
            class: old.class,
            orbit,
            offset: reduced(
                offset.checked_sub(origin).ok_or(Uncertified)?,
                position.period,
            )?,
            period: position.period,
            copy,
        };
        let key = (position.orbit, offset);
        if let Some(&slot) = self.slots.get(&key) {
            return if self.names.get(slot) == Some(&name) {
                Ok(slot)
            } else {
                Err(Uncertified)
            };
        }
        let slot = self.names.len();
        self.names.push(name);
        self.slots.insert(key, slot);
        Ok(slot)
    }
}
impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for Naming<'_> {
    type Error = Uncertified;
    fn instance(&mut self, id: Iid) -> Result<Iid, Uncertified> {
        Iid::try_from(self.name(usize::try_from(id).map_err(|_| Uncertified)?)?)
            .map_err(|_| Uncertified)
    }
    fn card(&mut self, id: CardRefId) -> Result<CardRefId, Uncertified> {
        Ok(CardRefId {
            cid: Cid(u64::try_from(
                self.name(usize::try_from(id.cid.0).map_err(|_| Uncertified)?)?,
            )
            .map_err(|_| Uncertified)?),
            generation: u64::try_from(
                self.name(usize::try_from(id.generation).map_err(|_| Uncertified)?)?,
            )
            .map_err(|_| Uncertified)?,
        })
    }
    fn attack(&mut self, id: u64) -> Result<u64, Uncertified> {
        u64::try_from(self.name(usize::try_from(id).map_err(|_| Uncertified)?)?)
            .map_err(|_| Uncertified)
    }
    fn reveal(&mut self, id: usize) -> Result<usize, Uncertified> {
        self.name(id)
    }
}
impl LoopMapper for Naming<'_> {
    fn grant(&mut self, id: u64) -> Result<u64, Uncertified> {
        u64::try_from(self.name(usize::try_from(id).map_err(|_| Uncertified)?)?)
            .map_err(|_| Uncertified)
    }
}

pub(super) fn normalize(word: &Word, work: &mut usize) -> Result<Word, Uncertified> {
    if word.0.is_empty() {
        return Err(Uncertified);
    }
    let steps = word
        .0
        .iter()
        .map(|step| {
            let mut step = step.clone();
            let mut scan = Scan::default();
            step.map_loop_references(&mut scan)?;
            let shape = serde_json::to_vec(&step).map_err(|_| Uncertified)?;
            spend(work, shape.len())?;
            Ok(Step {
                shape,
                names: scan.0,
            })
        })
        .collect::<Result<Vec<_>, Uncertified>>()?;
    for period in 1..=steps.len() {
        if steps.len() % period != 0 {
            continue;
        }
        let Some(root) = root(&steps, &word.1, period, work)? else {
            continue;
        };
        let mut best: Option<(Vec<u8>, Word)> = None;
        for rotation in 0..period {
            let mut names = Naming {
                old: &word.1,
                root: &root,
                epoch: 0,
                orbits: BTreeMap::new(),
                slots: BTreeMap::new(),
                names: Vec::new(),
            };
            let mut output = Vec::new();
            for offset in 0..period {
                let shifted = rotation.checked_add(offset).ok_or(Uncertified)?;
                names.epoch = i64::from(shifted >= period);
                let mut step = word.0.get(shifted % period).ok_or(Uncertified)?.clone();
                step.map_loop_references(&mut names)?;
                output.push(step);
            }
            let candidate = (output, names.names);
            let bytes = serde_json::to_vec(&candidate).map_err(|_| Uncertified)?;
            spend(work, bytes.len())?;
            if best.as_ref().is_none_or(|(previous, _)| bytes < *previous) {
                best = Some((bytes, candidate));
            }
        }
        return best.map(|(_, word)| word).ok_or(Uncertified);
    }
    Err(Uncertified)
}

#[cfg(test)]
mod tests {
    use super::super::loop_certificate::LoopTransition;
    use super::super::loop_execution::{ExecutionFact, FactKind};
    use super::*;

    fn step(ids: &[usize], names: &[PathName], lifetime: bool) -> StoredTransition {
        let fact = if lifetime {
            let cards = ids
                .iter()
                .map(|&id| CardRefId {
                    cid: Cid(names[id].copy.unwrap() as u64),
                    generation: id as u64,
                })
                .collect::<Vec<_>>();
            ExecutionFact::from_value(FactKind::RuleTargets, &cards).unwrap()
        } else {
            let op = crate::Op::Simultaneous(crate::Simultaneous::Suspend {
                targets: ids.iter().map(|id| Iid::try_from(*id).unwrap()).collect(),
            });
            ExecutionFact::operation(&crate::Game::new(), &op, None, 0).unwrap()
        };
        serde_json::from_slice(
            &serde_json::to_vec(&LoopTransition::executed(None, &[], vec![fact])).unwrap(),
        )
        .unwrap()
    }

    fn fresh(repetitions: usize, token: bool, lifetime: bool) -> Word {
        let count = repetitions + 1;
        let copies = if token { count } else { 1 };
        let mut names = Vec::new();
        for index in 0..copies {
            names.push(PathName {
                class: if token {
                    ReferenceClass::TokenCopy {
                        number: "T-TOKEN".into(),
                        owner: 0,
                    }
                } else {
                    ReferenceClass::PhysicalCopy(19)
                },
                orbit: if token { index % repetitions } else { 0 },
                offset: if token {
                    (index / repetitions) as i64
                } else {
                    0
                },
                period: if token { None } else { Some(1) },
                copy: None,
            });
        }
        let first_orbit = if token { repetitions } else { 1 };
        for index in 0..count {
            names.push(PathName {
                class: if lifetime {
                    ReferenceClass::Lifetime
                } else {
                    ReferenceClass::Instance
                },
                orbit: first_orbit + index % repetitions,
                offset: (index / repetitions) as i64,
                period: None,
                copy: Some(if token { index } else { 0 }),
            });
        }
        let steps = (0..repetitions)
            .map(|index| step(&[copies + index, copies + index + 1], &names, lifetime))
            .collect();
        (steps, names)
    }

    fn fixed(copies: usize, token: bool, duplicate: bool) -> Word {
        let mut names = Vec::new();
        for index in 0..copies {
            names.push(PathName {
                class: if token {
                    ReferenceClass::TokenCopy {
                        number: "T-TOKEN".into(),
                        owner: 0,
                    }
                } else {
                    ReferenceClass::PhysicalCopy(19 + index as u64)
                },
                orbit: index * 2,
                offset: 0,
                period: Some(1),
                copy: None,
            });
            names.push(PathName {
                class: ReferenceClass::Instance,
                orbit: index * 2 + 1,
                offset: 0,
                period: Some(1),
                copy: Some(index * 2),
            });
        }
        let steps = (0..copies)
            .map(|index| {
                let id = index * 2 + 1;
                step(
                    &if duplicate { vec![id, id] } else { vec![id] },
                    &names,
                    false,
                )
            })
            .collect();
        (steps, names)
    }

    fn encoded(word: &Word) -> Vec<u8> {
        serde_json::to_vec(&normalize(word, &mut (256 * 1024 * 1024)).unwrap()).unwrap()
    }

    #[test]
    fn fresh_instances_and_lifetimes_have_one_semantic_period_with_their_parent_copies() {
        for token in [false, true] {
            for lifetime in [false, true] {
                let expected = encoded(&fresh(1, token, lifetime));
                for repeats in [2, 3, 4] {
                    let word = fresh(repeats, token, lifetime);
                    assert_eq!(expected, encoded(&word));
                    let normalized = normalize(&word, &mut 10_000_000).unwrap();
                    assert_eq!(expected, encoded(&normalized));
                    let mut first = normalized.0[0].clone();
                    let mut references = Scan::default();
                    first.map_loop_references(&mut references).unwrap();
                    if lifetime {
                        assert_eq!(references.0.len(), 4);
                        assert_ne!(references.0[1], references.0[3]);
                        assert_eq!(references.0[0] == references.0[2], !token);
                    } else {
                        assert_eq!(references.0.len(), 2);
                        assert_ne!(references.0[0], references.0[1]);
                    }
                }
            }
        }
    }

    #[test]
    fn retained_permutations_and_rolling_overlap_do_not_collapse_distinct_aliases() {
        let one = fixed(1, true, false);
        let two = fixed(2, true, false);
        let permutation = normalize(&two, &mut 10_000_000).unwrap();
        assert_eq!(permutation.0.len(), 1);
        assert!(permutation.1.iter().all(|name| name.period == Some(2)));
        assert_ne!(encoded(&one), encoded(&two));
        assert_eq!(encoded(&permutation), encoded(&two));
        assert_ne!(
            encoded(&fixed(1, true, true)),
            encoded(&fresh(1, true, false))
        );
        assert_eq!(
            normalize(&fixed(2, false, false), &mut 10_000_000)
                .unwrap()
                .0
                .len(),
            2
        );
        let mut other_owner = fresh(1, true, false);
        for name in &mut other_owner.1 {
            if let ReferenceClass::TokenCopy { owner, .. } = &mut name.class {
                *owner = 1;
            }
        }
        assert_ne!(encoded(&fresh(1, true, false)), encoded(&other_owner));
    }

    #[test]
    fn finite_transport_roots_keep_nontrivial_translation_and_fail_closed_on_limits() {
        let mut word = fixed(4, true, false);
        for (index, name) in word.1.iter_mut().enumerate() {
            let token = index / 2;
            name.orbit = token % 2 * 2 + index % 2;
            name.offset = if token < 2 { 0 } else { 2 };
            name.period = Some(3);
        }
        let normalized = normalize(&word, &mut 10_000_000).unwrap();
        assert_eq!(normalized.0.len(), 1);
        assert!(normalized.1.iter().all(|name| name.period == Some(6)));
        assert_eq!(encoded(&word), encoded(&normalized));
        assert!(normalize(&word, &mut 0).is_err());
        let mut overflow = fresh(1, false, true);
        overflow.1.last_mut().unwrap().offset = i64::MAX;
        assert!(normalize(&overflow, &mut 10_000_000).is_err());
    }
}
