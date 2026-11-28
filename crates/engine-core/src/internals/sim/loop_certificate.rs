//! A repeat certificate owns its reference and allocation evidence.

use crate::internals::card_instance::{CardInstance, Cid};
use crate::{CardId, Pid};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct TokenBirth {
    pub number: CardId,
    pub owner: Pid,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct FieldBirth {
    pub body: Cid,
}

#[derive(Clone, Default)]
pub(super) struct BirthWitness {
    tokens: BTreeMap<Cid, TokenBirth>,
    fields: BTreeMap<crate::Iid, FieldBirth>,
    conflicting_tokens: BTreeSet<Cid>,
    conflicting_fields: BTreeSet<crate::Iid>,
}

impl BirthWitness {
    pub(super) fn from_game(game: &Game) -> Self {
        let mut witness = Self::default();
        for bytes in &game.stopped_loops {
            let Ok(record) = StoppedRecord::read(bytes) else {
                continue;
            };
            for (iid, birth) in record.evidence.fields {
                if iid == 0
                    || iid >= game.next_iid
                    || birth.body.0 == 0
                    || birth.body.0 >= game.next_cid
                {
                    witness.conflicting_fields.insert(iid);
                } else {
                    witness.merge_field(iid, birth);
                }
            }
            for (cid, birth) in record.evidence.tokens {
                if cid.0 == 0 || cid.0 >= game.next_cid || birth.owner > 1 {
                    witness.conflicting_tokens.insert(cid);
                } else {
                    witness.merge_token(cid, birth);
                }
            }
        }
        witness
    }

    fn merge_field(&mut self, iid: Iid, birth: FieldBirth) {
        match self.fields.get(&iid) {
            Some(previous) if previous != &birth => {
                self.conflicting_fields.insert(iid);
            }
            None => {
                self.fields.insert(iid, birth);
            }
            _ => {}
        }
    }

    fn merge_token(&mut self, cid: Cid, birth: TokenBirth) {
        match self.tokens.get(&cid) {
            Some(previous) if previous != &birth => {
                self.conflicting_tokens.insert(cid);
            }
            None => {
                self.tokens.insert(cid, birth);
            }
            _ => {}
        }
    }

    pub(super) fn record_field(&mut self, iid: Iid, card: &CardInstance) {
        if card.identity.cid.0 != 0 {
            self.merge_field(
                iid,
                FieldBirth {
                    body: card.identity.cid,
                },
            );
        }
    }

    pub(super) fn field(&self, iid: Iid) -> Result<Option<&FieldBirth>, Uncertified> {
        if self.conflicting_fields.contains(&iid) {
            return Err(Uncertified);
        }
        Ok(self.fields.get(&iid))
    }

    pub(super) fn record_token(&mut self, card: &CardInstance, owner: Pid) {
        self.merge_token(
            card.identity.cid,
            TokenBirth {
                number: card.number.clone(),
                owner,
            },
        );
    }

    pub(super) fn token(&self, cid: Cid) -> Result<Option<&TokenBirth>, Uncertified> {
        if self.conflicting_tokens.contains(&cid) {
            return Err(Uncertified);
        }
        Ok(self.tokens.get(&cid))
    }

    fn evidence(
        &self,
        references: impl IntoIterator<Item = LoopReference>,
    ) -> Result<BirthEvidence, Uncertified> {
        let mut evidence = BirthEvidence::default();
        for reference in references {
            let cid = match reference {
                LoopReference::Instance(iid) => {
                    let Some(birth) = self.field(iid)? else {
                        continue;
                    };
                    evidence.fields.insert(iid, birth.clone());
                    birth.body
                }
                LoopReference::Copy(cid) | LoopReference::Card(CardRefId { cid, .. }) => cid,
                _ => continue,
            };
            if let Some(birth) = self.token(cid)? {
                evidence.tokens.insert(cid, birth.clone());
            }
        }
        Ok(evidence)
    }
}

use crate::decision::gateway::DecisionState;
use crate::internals::loop_references::{LoopMapper, LoopReference, LoopReferences, Uncertified};
use crate::internals::reference::ReferenceMapper;
use crate::{CardRefId, Game, Iid, RuntimeIdentities};

#[derive(Clone, Copy, Debug)]
struct Frontiers {
    instance: Iid,
    card: u64,
    grant: u64,
    attack: u64,
    reveal: usize,
    tokens: usize,
    pending: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
enum NameDescription {
    Instance,
    FixedInstance(Iid),
    PhysicalCopy(u64),
    TokenCopy { number: CardId, owner: Pid },
    Lifetime { copy: usize },
    FixedLifetime { copy: usize, generation: u64 },
    Grant,
    FixedGrant,
    Attack,
    FixedAttack,
    Reveal,
}

#[derive(Clone)]
struct StateNames<'a> {
    births: &'a BirthWitness,
    bounds: &'a BTreeMap<Cid, u64>,
    frontiers: Frontiers,
    slots: BTreeMap<LoopReference, usize>,
    references: Vec<LoopReference>,
    descriptions: Vec<NameDescription>,
}

impl StateNames<'_> {
    fn name(
        &mut self,
        reference: LoopReference,
        description: NameDescription,
    ) -> Result<usize, Uncertified> {
        if let Some(&slot) = self.slots.get(&reference) {
            return Ok(slot);
        }
        let slot = self.references.len();
        self.references.push(reference);
        self.descriptions.push(description);
        self.slots.insert(reference, slot);
        Ok(slot)
    }

    fn copy(&mut self, cid: Cid) -> Result<usize, Uncertified> {
        if cid.0 == 0 || cid.0 >= self.frontiers.card {
            return Err(Uncertified);
        }
        let description = match self.births.token(cid)? {
            Some(birth) => NameDescription::TokenCopy {
                number: birth.number.clone(),
                owner: birth.owner,
            },
            None => NameDescription::PhysicalCopy(cid.0),
        };
        self.name(LoopReference::Copy(cid), description)
    }
}

impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for StateNames<'_> {
    type Error = Uncertified;

    fn instance(&mut self, reference: Iid) -> Result<Iid, Self::Error> {
        self.births.field(reference)?;
        let description = if reference == 0 || reference == Iid::MAX {
            NameDescription::FixedInstance(reference)
        } else {
            if reference >= self.frontiers.instance {
                return Err(Uncertified);
            }
            NameDescription::Instance
        };
        Iid::try_from(self.name(LoopReference::Instance(reference), description)?)
            .map_err(|_| Uncertified)
    }

    fn card(&mut self, reference: CardRefId) -> Result<CardRefId, Self::Error> {
        if reference.generation >= u64::MAX.saturating_sub(super::loops::PENDING_STEPS_CAP as u64) {
            return Err(Uncertified);
        }
        let copy = self.copy(reference.cid)?;
        let description = match self.bounds.get(&reference.cid) {
            Some(current) if reference.generation > *current => return Err(Uncertified),
            Some(_) => NameDescription::Lifetime { copy },
            None if self.births.token(reference.cid)?.is_some() && reference.generation == 0 => {
                NameDescription::Lifetime { copy }
            }
            None => NameDescription::FixedLifetime {
                copy,
                generation: reference.generation,
            },
        };
        let lifetime = self.name(LoopReference::Card(reference), description)?;
        Ok(CardRefId {
            cid: Cid(u64::try_from(copy).map_err(|_| Uncertified)?),
            generation: u64::try_from(lifetime).map_err(|_| Uncertified)?,
        })
    }

    fn attack(&mut self, reference: u64) -> Result<u64, Self::Error> {
        if reference >= self.frontiers.attack {
            return Err(Uncertified);
        }
        let description = if reference == 0 {
            NameDescription::FixedAttack
        } else {
            NameDescription::Attack
        };
        u64::try_from(self.name(LoopReference::Attack(reference), description)?)
            .map_err(|_| Uncertified)
    }

    fn reveal(&mut self, reference: usize) -> Result<usize, Self::Error> {
        if reference >= self.frontiers.reveal {
            return Err(Uncertified);
        }
        self.name(LoopReference::Reveal(reference), NameDescription::Reveal)
    }
}

impl LoopMapper for StateNames<'_> {
    fn grant(&mut self, reference: u64) -> Result<u64, Uncertified> {
        if reference >= self.frontiers.grant {
            return Err(Uncertified);
        }
        let description = if reference == 0 {
            NameDescription::FixedGrant
        } else {
            NameDescription::Grant
        };
        u64::try_from(self.name(LoopReference::Grant(reference), description)?)
            .map_err(|_| Uncertified)
    }
}

#[derive(Clone)]
pub(super) struct LoopSnapshot {
    pub(super) key: Vec<u8>,
    cursor_range: std::ops::Range<usize>,
    references: Vec<LoopReference>,
    descriptions: Vec<NameDescription>,
    bounds: BTreeMap<Cid, u64>,
    frontiers: Frontiers,
}

impl LoopSnapshot {
    pub(super) fn capture(
        mut game: Game,
        mut decisions: DecisionState,
        boundary: Option<usize>,
        mut checked: Option<super::security::CheckedSecurityState>,
        used: Option<usize>,
        births: &BirthWitness,
    ) -> Result<Self, Uncertified> {
        #[cfg(test)]
        capture_count::bump();
        let reserve = super::loops::PENDING_STEPS_CAP as u64;
        let frontiers = Frontiers {
            instance: game.next_iid,
            card: game.next_cid,
            grant: game.next_grant_id,
            attack: game.next_attack_id,
            reveal: game
                .owned_reveal_base
                .checked_add(game.owned_reveals.len())
                .ok_or(Uncertified)?,
            tokens: births.tokens.len(),
            pending: game.next_pending_sequence,
        };
        if u64::from(frontiers.instance) >= u64::from(Iid::MAX).saturating_sub(reserve)
            || [
                frontiers.card,
                frontiers.grant,
                frontiers.attack,
                game.next_pending_sequence,
            ]
            .into_iter()
            .any(|next| next >= u64::MAX.saturating_sub(reserve))
            || frontiers.reveal >= usize::MAX.saturating_sub(super::loops::PENDING_STEPS_CAP)
        {
            return Err(Uncertified);
        }
        let mut bounds = game.card_lifetime_bounds();
        if let Some(checked) = &checked {
            let reference = checked.card_reference();
            bounds
                .entry(reference.cid)
                .and_modify(|bound| *bound = (*bound).max(reference.generation))
                .or_insert(reference.generation);
        }
        let mut names = StateNames {
            births,
            bounds: &bounds,
            frontiers,
            slots: BTreeMap::new(),
            references: Vec::new(),
            descriptions: Vec::new(),
        };
        // A reveal's identity is the base plus its vector position.
        for position in 0..game.owned_reveals.len() {
            let reference = game
                .owned_reveal_base
                .checked_add(position)
                .ok_or(Uncertified)?;
            if names.reveal(reference)? != position {
                return Err(Uncertified);
            }
        }
        let counts = std::mem::take(&mut game.used_counts);
        game.map_loop_references(&mut names)?;
        decisions.map_loop_references(&mut names)?;
        checked.map_loop_references(&mut names)?;
        game.next_iid = 0;
        game.next_cid = 0;
        game.next_grant_id = 0;
        game.next_attack_id = 0;
        game.owned_reveal_base = 0;
        let mut encoding = SnapshotEncoding {
            game: &mut game,
            decisions: &decisions,
            boundary,
            checked: &checked,
            used,
        };
        let mut best = None;
        let mut budget = 4096usize;
        search_allowances(
            counts.into_iter().collect(),
            BTreeMap::new(),
            names,
            &mut encoding,
            &mut budget,
            0,
            &mut best,
        )?;
        let best = best.ok_or(Uncertified)?;
        if best.ambiguous {
            return Err(Uncertified);
        }
        Ok(Self {
            key: best.key,
            cursor_range: best.cursor_range,
            references: best.references,
            descriptions: best.descriptions,
            bounds,
            frontiers,
        })
    }

    pub(super) fn with_cursor(&self, used: usize) -> Result<Self, Uncertified> {
        let cursor = serde_json::to_vec(&Some(used)).map_err(|_| Uncertified)?;
        self.key.get(self.cursor_range.clone()).ok_or(Uncertified)?;
        let end = self
            .cursor_range
            .start
            .checked_add(cursor.len())
            .ok_or(Uncertified)?;
        let mut snapshot = self.clone();
        snapshot.key.splice(self.cursor_range.clone(), cursor);
        snapshot.cursor_range.end = end;
        Ok(snapshot)
    }

    pub(super) fn close<'a>(
        &'a self,
        after: &'a Self,
    ) -> Result<Option<ClosedRepeat<'a>>, Uncertified> {
        if self.key != after.key {
            return Ok(None);
        }
        let allocated = after
            .frontiers
            .card
            .checked_sub(self.frontiers.card)
            .ok_or(Uncertified)?;
        let generated = after
            .frontiers
            .tokens
            .checked_sub(self.frontiers.tokens)
            .ok_or(Uncertified)?;
        if allocated != u64::try_from(generated).map_err(|_| Uncertified)?
            || after.frontiers.instance < self.frontiers.instance
            || after.frontiers.grant < self.frontiers.grant
            || after.frontiers.attack < self.frontiers.attack
            || after.frontiers.reveal < self.frontiers.reveal
            || after.frontiers.pending < self.frontiers.pending
            || self.references.len() != after.references.len()
        {
            return Err(Uncertified);
        }
        for (before, next) in [
            (
                u64::from(self.frontiers.instance),
                u64::from(after.frontiers.instance),
            ),
            (self.frontiers.card, after.frontiers.card),
            (self.frontiers.grant, after.frontiers.grant),
            (self.frontiers.attack, after.frontiers.attack),
            (self.frontiers.pending, after.frontiers.pending),
        ] {
            next.checked_add(next.checked_sub(before).ok_or(Uncertified)?)
                .ok_or(Uncertified)?;
        }
        after
            .frontiers
            .instance
            .checked_add(
                after
                    .frontiers
                    .instance
                    .checked_sub(self.frontiers.instance)
                    .ok_or(Uncertified)?,
            )
            .filter(|next| *next < Iid::MAX)
            .ok_or(Uncertified)?;
        after
            .frontiers
            .reveal
            .checked_add(
                after
                    .frontiers
                    .reveal
                    .checked_sub(self.frontiers.reveal)
                    .ok_or(Uncertified)?,
            )
            .ok_or(Uncertified)?;
        for (cid, next) in &after.bounds {
            if let Some(before) = self.bounds.get(cid) {
                next.checked_add(next.checked_sub(*before).ok_or(Uncertified)?)
                    .ok_or(Uncertified)?;
            }
        }
        Ok(Some(ClosedRepeat {
            before: self,
            after,
        }))
    }
}

pub(super) struct ClosedRepeat<'a> {
    before: &'a LoopSnapshot,
    after: &'a LoopSnapshot,
}

impl ClosedRepeat<'_> {
    #[cfg(test)]
    fn transport(
        &self,
        local_births: &std::collections::BTreeSet<LoopReference>,
    ) -> Result<crate::internals::loop_transport::Transport, Uncertified> {
        crate::internals::loop_transport::Transport::close(
            self.before
                .references
                .iter()
                .copied()
                .zip(self.after.references.iter().copied()),
            local_births,
        )
    }
}

pub(super) fn capture_processing(
    sim: &super::Sim<'_>,
    after: Option<u64>,
    checked: Option<&super::security::CheckedSecurity<'_>>,
    include_cursor: bool,
) -> Result<LoopSnapshot, Uncertified> {
    capture_processing_at(
        sim,
        &super::loop_processing::ProcessingResume::pending(after),
        checked,
        include_cursor,
    )
}

pub(super) fn capture_processing_at(
    sim: &super::Sim<'_>,
    resume: &super::loop_processing::ProcessingResume,
    checked: Option<&super::security::CheckedSecurity<'_>>,
    include_cursor: bool,
) -> Result<LoopSnapshot, Uncertified> {
    let reserve = super::loops::PENDING_STEPS_CAP;
    let sequence = sim.game.next_pending_sequence;
    if resume
        .generations()
        .any(|generation| generation >= u32::MAX.saturating_sub(reserve as u32))
        || sequence >= u64::MAX.saturating_sub(reserve as u64)
        || sim
            .game
            .pending
            .iter()
            .any(|pending| pending.generation >= u32::MAX.saturating_sub(reserve as u32))
    {
        return Err(Uncertified);
    }
    let (mut game, mut decisions, boundary, normalized) =
        super::loops::checkpoint_at(sim, resume).ok_or(Uncertified)?;
    game.stopped_loops.clear();
    game.persistent_order
        .normalize_for_cycle(reserve as u64)
        .ok_or(Uncertified)?;
    let next_iid = game.next_iid;
    let live: std::collections::BTreeSet<_> = game
        .players
        .iter()
        .flat_map(|player| player.battle.iter().chain(&player.breeding))
        .map(|instance| instance.iid)
        .collect();
    let dead_target = |iid: Iid| iid > 0 && iid < next_iid && !live.contains(&iid);
    game.burst_pending
        .retain(|pending| !dead_target(pending.iid));
    game.pending_eot_returns
        .retain(|item| !dead_target(item.iid));
    game.pending_eot_deletes
        .retain(|item| !dead_target(item.iid));
    game.pending_future_leaves
        .retain(|item| !dead_target(item.iid));
    // Counts and display history cannot establish their own reachability.
    let counts = std::mem::take(&mut game.used_counts);
    let attribution = std::mem::take(&mut game.dp_attribution);
    let mut checked = checked.map(super::security::CheckedSecurity::fork);
    let mut graph = crate::internals::loop_references::ReferenceGraph::default();
    game.map_loop_references(&mut graph)?;
    decisions.map_loop_references(&mut graph)?;
    checked.map_loop_references(&mut graph)?;
    let references: std::collections::BTreeSet<_> = graph.occurrences.into_iter().collect();
    let bounds = game.card_lifetime_bounds();
    let next_cid = game.next_cid;
    let next_grant = game.next_grant_id;
    let retired = |reference: LoopReference| {
        if references.contains(&reference) {
            return false;
        }
        match reference {
            LoopReference::Instance(iid) => iid > 0 && iid < next_iid,
            LoopReference::Grant(id) => id > 0 && id < next_grant,
            LoopReference::Card(reference)
                if reference.cid.0 > 0 && reference.generation != u64::MAX =>
            {
                match bounds.get(&reference.cid) {
                    Some(current) => reference.generation < *current,
                    None => reference.cid.0 < next_cid,
                }
            }
            _ => false,
        }
    };
    for ((mut origin, source, index), count) in counts {
        let mut graph = crate::internals::loop_references::ReferenceGraph::default();
        origin.map_loop_references(&mut graph)?;
        if !graph.occurrences.into_iter().any(retired) {
            game.used_counts.insert((origin, source, index), count);
        }
    }
    game.dp_attribution = attribution
        .into_iter()
        .filter(|item| !retired(LoopReference::Instance(item.iid)))
        .collect();
    let mut snapshot = LoopSnapshot::capture(
        game,
        decisions,
        boundary,
        checked,
        include_cursor.then_some(sim.used),
        &sim.loop_births,
    )?;
    snapshot.key.push(b'\n');
    snapshot
        .key
        .extend(serde_json::to_vec(&normalized).map_err(|_| Uncertified)?);
    snapshot.frontiers.pending = sequence;
    Ok(snapshot)
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum ReferenceClass {
    Instance,
    FixedInstance(Iid),
    UnprovenInstance(Iid),
    PhysicalCopy(u64),
    TokenCopy { number: CardId, owner: Pid },
    Lifetime,
    FixedLifetime(u64),
    Grant,
    FixedGrant,
    Attack,
    FixedAttack,
    Reveal,
}

impl From<&NameDescription> for ReferenceClass {
    fn from(description: &NameDescription) -> Self {
        match description {
            NameDescription::Instance => Self::Instance,
            NameDescription::FixedInstance(id) => Self::FixedInstance(*id),
            NameDescription::PhysicalCopy(id) => Self::PhysicalCopy(*id),
            NameDescription::TokenCopy { number, owner } => Self::TokenCopy {
                number: number.clone(),
                owner: *owner,
            },
            NameDescription::Lifetime { copy: _ } => Self::Lifetime,
            NameDescription::FixedLifetime {
                copy: _,
                generation,
            } => Self::FixedLifetime(*generation),
            NameDescription::Grant => Self::Grant,
            NameDescription::FixedGrant => Self::FixedGrant,
            NameDescription::Attack => Self::Attack,
            NameDescription::FixedAttack => Self::FixedAttack,
            NameDescription::Reveal => Self::Reveal,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct PathName {
    pub(super) class: ReferenceClass,
    pub(super) orbit: usize,
    pub(super) offset: i64,
    pub(super) period: Option<i64>,
    pub(super) copy: Option<usize>,
}

struct PathNames<'a> {
    transport: &'a crate::internals::loop_transport::Transport,
    births: &'a BirthWitness,
    classes: &'a BTreeMap<LoopReference, ReferenceClass>,
    epoch: i64,
    orbits: BTreeMap<usize, (usize, i64)>,
    slots: BTreeMap<(usize, i64), usize>,
    names: Vec<PathName>,
}

impl<'a> PathNames<'a> {
    fn new(
        transport: &'a crate::internals::loop_transport::Transport,
        classes: &'a BTreeMap<LoopReference, ReferenceClass>,
        births: &'a BirthWitness,
    ) -> Self {
        Self {
            transport,
            births,
            classes,
            epoch: 0,
            orbits: BTreeMap::new(),
            slots: BTreeMap::new(),
            names: Vec::new(),
        }
    }

    fn name(&mut self, reference: LoopReference) -> Result<usize, Uncertified> {
        let mut class = self.classes.get(&reference).ok_or(Uncertified)?.clone();
        let copy = match reference {
            LoopReference::Card(reference) => Some(self.name(LoopReference::Copy(reference.cid))?),
            LoopReference::Instance(iid) if class == ReferenceClass::Instance => {
                if let Some(birth) = self.births.field(iid)? {
                    Some(self.name(LoopReference::Copy(birth.body))?)
                } else {
                    if self.transport.position(reference, 0)?.period != Some(1) {
                        return Err(Uncertified);
                    }
                    class = ReferenceClass::UnprovenInstance(iid);
                    None
                }
            }
            _ => None,
        };
        let position = self.transport.position(reference, self.epoch)?;
        let next_orbit = self.orbits.len();
        let (orbit, origin) = *self
            .orbits
            .entry(position.orbit)
            .or_insert((next_orbit, position.offset));
        let mut offset = position.offset.checked_sub(origin).ok_or(Uncertified)?;
        if let Some(period) = position.period {
            offset = offset.rem_euclid(period);
        }
        let name = PathName {
            class,
            orbit,
            offset,
            period: position.period,
            copy,
        };
        let key = (position.orbit, position.offset);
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

impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for PathNames<'_> {
    type Error = Uncertified;
    fn instance(&mut self, reference: Iid) -> Result<Iid, Uncertified> {
        Iid::try_from(self.name(LoopReference::Instance(reference))?).map_err(|_| Uncertified)
    }
    fn card(&mut self, reference: CardRefId) -> Result<CardRefId, Uncertified> {
        let copy = self.name(LoopReference::Copy(reference.cid))?;
        let lifetime = self.name(LoopReference::Card(reference))?;
        Ok(CardRefId {
            cid: Cid(u64::try_from(copy).map_err(|_| Uncertified)?),
            generation: u64::try_from(lifetime).map_err(|_| Uncertified)?,
        })
    }
    fn attack(&mut self, reference: u64) -> Result<u64, Uncertified> {
        u64::try_from(self.name(LoopReference::Attack(reference))?).map_err(|_| Uncertified)
    }
    fn reveal(&mut self, reference: usize) -> Result<usize, Uncertified> {
        self.name(LoopReference::Reveal(reference))
    }
}
impl LoopMapper for PathNames<'_> {
    fn grant(&mut self, reference: u64) -> Result<u64, Uncertified> {
        u64::try_from(self.name(LoopReference::Grant(reference))?).map_err(|_| Uncertified)
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct LoopTransitionData<E> {
    pending: Option<crate::state::PendingEffectData<E>>,
    answers: Vec<crate::Answer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    execution: Option<Vec<super::loop_execution::ExecutionFact>>,
}

pub(super) type LoopTransition = LoopTransitionData<crate::Event>;
type StoredEvent = crate::EventData<
    crate::CardPlayFacts,
    crate::internals::zone_placement::CardPlacementData,
    crate::internals::deck_trash::DeckTrashBatchData,
>;
pub(super) type StoredTransition = LoopTransitionData<StoredEvent>;

impl<E: LoopReferences> LoopReferences for LoopTransitionData<E> {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        let Self {
            pending,
            answers,
            execution,
        } = self;
        pending.map_loop_references(mapper)?;
        answers.map_loop_references(mapper)?;
        execution.map_loop_references(mapper)
    }
}

impl LoopTransition {
    pub(super) fn executed(
        pending: Option<&crate::state::PendingEffect>,
        answers: &[crate::Answer],
        execution: Vec<super::loop_execution::ExecutionFact>,
    ) -> Self {
        let mut step = Self::observed(pending, answers);
        step.execution = Some(execution);
        step
    }

    pub(super) fn observed(
        pending: Option<&crate::state::PendingEffect>,
        answers: &[crate::Answer],
    ) -> Self {
        let mut pending = pending.cloned();
        if let Some(pending) = &mut pending {
            pending.sequence = 0;
            pending.generation = 0;
        }
        Self {
            pending,
            answers: answers.to_vec(),
            execution: None,
        }
    }
}

#[derive(PartialEq, Eq)]
struct BlockEncoding {
    proof: Vec<u8>,
    procedure: Vec<u8>,
}

#[derive(Default)]
pub(super) struct LoopTrace {
    cuts: Vec<LoopSnapshot>,
    transitions: Vec<Vec<LoopTransition>>,
    encoded_bytes: usize,
}

impl LoopSnapshot {
    fn add_classes(
        &self,
        classes: &mut BTreeMap<LoopReference, ReferenceClass>,
    ) -> Result<(), Uncertified> {
        if self.references.len() != self.descriptions.len() {
            return Err(Uncertified);
        }
        for (&reference, description) in self.references.iter().zip(&self.descriptions) {
            let class = ReferenceClass::from(description);
            if classes
                .insert(reference, class.clone())
                .is_some_and(|previous| previous != class)
            {
                return Err(Uncertified);
            }
        }
        Ok(())
    }
}

const MAX_TRACE_BYTES: usize = 64 * 1024 * 1024;
const MAX_PROOF_WORK: usize = 4 * MAX_TRACE_BYTES;

impl LoopTrace {
    pub(super) fn start(snapshot: LoopSnapshot) -> Result<Self, Uncertified> {
        let encoded_bytes = snapshot.key.len();
        if encoded_bytes > MAX_TRACE_BYTES {
            return Err(Uncertified);
        }
        Ok(Self {
            cuts: vec![snapshot],
            transitions: Vec::new(),
            encoded_bytes,
        })
    }

    #[cfg(test)]
    fn append(
        &mut self,
        transition: LoopTransition,
        after: LoopSnapshot,
    ) -> Result<(), Uncertified> {
        self.append_batch(vec![transition], after)
    }

    pub(super) fn append_batch(
        &mut self,
        transitions: Vec<LoopTransition>,
        after: LoopSnapshot,
    ) -> Result<(), Uncertified> {
        if self.cuts.len() != self.transitions.len().checked_add(1).ok_or(Uncertified)?
            || transitions.is_empty()
            || self
                .transitions
                .iter()
                .map(Vec::len)
                .sum::<usize>()
                .checked_add(transitions.len())
                .is_none_or(|length| length > super::loops::PENDING_STEPS_CAP)
        {
            return Err(Uncertified);
        }
        let added = serde_json::to_vec(&transitions)
            .map_err(|_| Uncertified)?
            .len()
            .checked_add(after.key.len())
            .ok_or(Uncertified)?;
        let encoded_bytes = self.encoded_bytes.checked_add(added).ok_or(Uncertified)?;
        if encoded_bytes > MAX_TRACE_BYTES {
            return Err(Uncertified);
        }
        self.transitions.push(transitions);
        self.cuts.push(after);
        self.encoded_bytes = encoded_bytes;
        Ok(())
    }

    pub(super) fn procedure(&self, births: &BirthWitness) -> Result<Procedure, Uncertified> {
        let closed = self.close()?.ok_or(Uncertified)?;
        Procedure::from_canonical(closed.canonical_procedure(self, births)?)
    }

    pub(super) fn next_answers(
        &self,
        observed: &[crate::Answer],
    ) -> Result<Vec<crate::Answer>, Uncertified> {
        let closed = self.close()?.ok_or(Uncertified)?;
        let recorded = self
            .transitions
            .iter()
            .flatten()
            .flat_map(|step| step.answers.iter())
            .collect::<Vec<_>>();
        if recorded != observed.iter().collect::<Vec<_>>() {
            return Err(Uncertified);
        }
        let mut mapper = AnswerTransport {
            before: closed.before.frontiers.instance,
            after: closed.after.frontiers.instance,
            instances: closed
                .before
                .references
                .iter()
                .zip(&closed.after.references)
                .filter_map(|(before, after)| match (before, after) {
                    (LoopReference::Instance(before), LoopReference::Instance(after)) => {
                        Some((*before, *after))
                    }
                    _ => None,
                })
                .collect(),
        };
        let mut answers = observed.to_vec();
        answers.map_loop_references(&mut mapper)?;
        Ok(answers)
    }

    pub(super) fn legacy_identity(&self) -> Option<Vec<u8>> {
        let before = self.cuts.first()?;
        let after = self.cuts.last()?;
        if before.references != after.references || before.bounds != after.bounds {
            return None;
        }
        #[derive(serde::Serialize)]
        struct Step<'a> {
            pending: &'a crate::state::PendingEffect,
            answers: &'a [crate::Answer],
        }
        let steps = self
            .transitions
            .iter()
            .flatten()
            .map(|transition| {
                Some(Step {
                    pending: transition.pending.as_ref()?,
                    answers: &transition.answers,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let keys = steps
            .iter()
            .map(|step| serde_json::to_vec(step).ok())
            .collect::<Option<Vec<_>>>()?;
        let period = (1..=keys.len()).find(|&period| {
            keys.len() % period == 0
                && keys
                    .iter()
                    .enumerate()
                    .all(|(index, key)| keys.get(index % period) == Some(key))
        })?;
        let steps = steps.get(..period)?;
        let refs = before
            .references
            .iter()
            .filter_map(|reference| match reference {
                LoopReference::Card(card) => Some(*card),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        (0..period)
            .map(|offset| {
                let rotation = steps
                    .get(offset..)?
                    .iter()
                    .chain(steps.get(..offset)?.iter())
                    .collect::<Vec<_>>();
                super::loop_lifetimes::canonical_path(&rotation, &refs, &refs)
            })
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .min()
    }

    pub(super) fn close(&self) -> Result<Option<ClosedRepeat<'_>>, Uncertified> {
        if self.transitions.is_empty() {
            return Ok(None);
        }
        self.cuts
            .first()
            .ok_or(Uncertified)?
            .close(self.cuts.last().ok_or(Uncertified)?)
    }

    fn block(
        &self,
        start: usize,
        end: usize,
        rotation: usize,
        births: &BirthWitness,
        work: &mut usize,
    ) -> Result<Option<BlockEncoding>, Uncertified> {
        let cuts = self.cuts.get(start..=end).ok_or(Uncertified)?;
        let transitions = self.transitions.get(start..end).ok_or(Uncertified)?;
        let length = transitions.len();
        if length == 0 || rotation >= length {
            return Err(Uncertified);
        }
        let first = cuts.first().ok_or(Uncertified)?;
        let last = cuts.last().ok_or(Uncertified)?;
        let Some(_closed) = first.close(last)? else {
            return Ok(None);
        };
        let cut_bytes = cuts
            .iter()
            .try_fold(0usize, |total, cut| total.checked_add(cut.key.len()))
            .ok_or(Uncertified)?;
        let transition_bytes = serde_json::to_vec(transitions)
            .map_err(|_| Uncertified)?
            .len();
        *work = work
            .checked_sub(cut_bytes.checked_add(transition_bytes).ok_or(Uncertified)?)
            .ok_or(Uncertified)?;
        let mut classes = BTreeMap::new();
        for cut in cuts {
            cut.add_classes(&mut classes)?;
        }
        let mut graph = crate::internals::loop_references::ReferenceGraph::default();
        for transition in transitions {
            transition.clone().map_loop_references(&mut graph)?;
        }
        let mut all = graph
            .occurrences
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        all.extend(cuts.iter().flat_map(|cut| cut.references.iter().copied()));
        let endpoints = first
            .references
            .iter()
            .chain(&last.references)
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut local_births = std::collections::BTreeSet::new();
        for reference in all.iter().copied() {
            if !endpoints.contains(&reference) {
                let class = local_birth_class(reference, first, last, births)?;
                if classes
                    .insert(reference, class.clone())
                    .is_some_and(|old| old != class)
                {
                    return Err(Uncertified);
                }
                local_births.insert(reference);
            }
        }
        let mut pairs: Vec<_> = first
            .references
            .iter()
            .copied()
            .zip(last.references.iter().copied())
            .collect();
        for (left, right) in pairs.clone() {
            if let (LoopReference::Instance(left), LoopReference::Instance(right)) = (left, right) {
                match (births.field(left)?, births.field(right)?) {
                    (Some(left), Some(right)) => {
                        add_copy_class(&mut classes, left.body, births, last.frontiers.card)?;
                        add_copy_class(&mut classes, right.body, births, last.frontiers.card)?;
                        pairs.push((
                            LoopReference::Copy(left.body),
                            LoopReference::Copy(right.body),
                        ));
                    }
                    _ if left == right => {}
                    _ => return Err(Uncertified),
                }
            }
        }
        for reference in all.iter().copied() {
            if let LoopReference::Instance(iid) = reference
                && let Some(birth) = births.field(iid)?
            {
                let copy = LoopReference::Copy(birth.body);
                add_copy_class(&mut classes, birth.body, births, last.frontiers.card)?;
                if !pairs
                    .iter()
                    .any(|(left, right)| *left == copy || *right == copy)
                    && !local_births.contains(&copy)
                {
                    if birth.body.0 >= first.frontiers.card {
                        let _ = local_birth_class(copy, first, last, births)?;
                        local_births.insert(copy);
                    } else {
                        pairs.push((copy, copy));
                    }
                }
            }
        }
        let transport = crate::internals::loop_transport::Transport::close(pairs, &local_births)?;
        let mut names = PathNames::new(&transport, &classes, births);
        let mut encoded = Vec::new();
        for offset in 0..length {
            let shifted = rotation.checked_add(offset).ok_or(Uncertified)?;
            let index = shifted % length;
            names.epoch = i64::from(shifted >= length);
            let cut = cuts.get(index).ok_or(Uncertified)?;
            let references = cut
                .references
                .iter()
                .map(|&reference| names.name(reference))
                .collect::<Result<Vec<_>, _>>()?;
            let mut transition = transitions.get(index).ok_or(Uncertified)?.clone();
            transition.map_loop_references(&mut names)?;
            encoded.push((&cut.key, references, transition));
        }
        let closing = cuts.get(rotation).ok_or(Uncertified)?;
        names.epoch = 1;
        let closing_references = closing
            .references
            .iter()
            .map(|&reference| names.name(reference))
            .collect::<Result<Vec<_>, _>>()?;
        let proof = serde_json::to_vec(&(encoded, &closing.key, closing_references, names.names))
            .map_err(|_| Uncertified)?;
        if transitions
            .iter()
            .flatten()
            .any(|step| step.execution.is_some())
        {
            let facts = transitions
                .iter()
                .flatten()
                .map(|step| step.execution.as_ref().ok_or(Uncertified))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            if facts.is_empty() || facts.len() > super::loop_execution::MAX_FACTS {
                return Err(Uncertified);
            }
            let mut names = PathNames::new(&transport, &classes, births);
            let mut steps = Vec::new();
            for fact in facts {
                let mut fact = fact.clone();
                fact.map_loop_references(&mut names)?;
                steps.push(LoopTransition::executed(None, &[], vec![fact]));
            }
            let procedure = serde_json::to_vec(&(steps, names.names)).map_err(|_| Uncertified)?;
            *work = work.checked_sub(procedure.len()).ok_or(Uncertified)?;
            return Ok(Some(BlockEncoding { proof, procedure }));
        }
        let mut names = PathNames::new(&transport, &classes, births);
        let mut procedure = Vec::new();
        for offset in 0..length {
            let shifted = rotation.checked_add(offset).ok_or(Uncertified)?;
            names.epoch = i64::from(shifted >= length);
            let mut transition = transitions
                .get(shifted % length)
                .ok_or(Uncertified)?
                .clone();
            transition.map_loop_references(&mut names)?;
            procedure.extend(transition);
        }
        let procedure = serde_json::to_vec(&(procedure, names.names)).map_err(|_| Uncertified)?;
        Ok(Some(BlockEncoding { proof, procedure }))
    }
}

struct AnswerTransport {
    before: Iid,
    after: Iid,
    instances: BTreeMap<Iid, Iid>,
}
impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for AnswerTransport {
    type Error = Uncertified;
    fn instance(&mut self, iid: Iid) -> Result<Iid, Uncertified> {
        if let Some(&next) = self.instances.get(&iid) {
            return Ok(next);
        }
        if iid >= self.before && iid < self.after {
            return iid
                .checked_add(self.after.checked_sub(self.before).ok_or(Uncertified)?)
                .filter(|next| *next < Iid::MAX)
                .ok_or(Uncertified);
        }
        Err(Uncertified)
    }
    fn card(&mut self, _: CardRefId) -> Result<CardRefId, Uncertified> {
        Err(Uncertified)
    }
    fn attack(&mut self, _: u64) -> Result<u64, Uncertified> {
        Err(Uncertified)
    }
    fn reveal(&mut self, _: usize) -> Result<usize, Uncertified> {
        Err(Uncertified)
    }
}
impl LoopMapper for AnswerTransport {
    fn grant(&mut self, _: u64) -> Result<u64, Uncertified> {
        Err(Uncertified)
    }
}

fn local_birth_class(
    reference: LoopReference,
    before: &LoopSnapshot,
    after: &LoopSnapshot,
    births: &BirthWitness,
) -> Result<ReferenceClass, Uncertified> {
    let class = match reference {
        LoopReference::Instance(id)
            if id >= before.frontiers.instance && id < after.frontiers.instance =>
        {
            ReferenceClass::Instance
        }
        LoopReference::Copy(cid)
            if cid.0 >= before.frontiers.card && cid.0 < after.frontiers.card =>
        {
            let birth = births.token(cid)?.ok_or(Uncertified)?;
            ReferenceClass::TokenCopy {
                number: birth.number.clone(),
                owner: birth.owner,
            }
        }
        LoopReference::Card(card) => {
            let born = match (before.bounds.get(&card.cid), after.bounds.get(&card.cid)) {
                (Some(first), Some(last)) => card.generation > *first && card.generation <= *last,
                (None, Some(last)) => {
                    card.cid.0 >= before.frontiers.card
                        && card.cid.0 < after.frontiers.card
                        && card.generation <= *last
                        && births.token(card.cid)?.is_some()
                }
                (None, None) => {
                    card.cid.0 >= before.frontiers.card
                        && card.cid.0 < after.frontiers.card
                        && card.generation == 0
                        && births.token(card.cid)?.is_some()
                }
                _ => false,
            };
            if !born {
                return Err(Uncertified);
            }
            ReferenceClass::Lifetime
        }
        LoopReference::Grant(id) if id >= before.frontiers.grant && id < after.frontiers.grant => {
            ReferenceClass::Grant
        }
        LoopReference::Attack(id)
            if id >= before.frontiers.attack && id < after.frontiers.attack =>
        {
            ReferenceClass::Attack
        }
        LoopReference::Reveal(id)
            if id >= before.frontiers.reveal && id < after.frontiers.reveal =>
        {
            ReferenceClass::Reveal
        }
        _ => return Err(Uncertified),
    };
    Ok(class)
}

impl ClosedRepeat<'_> {
    fn canonical_procedure(
        &self,
        trace: &LoopTrace,
        births: &BirthWitness,
    ) -> Result<Vec<u8>, Uncertified> {
        if !std::ptr::eq(self.before, trace.cuts.first().ok_or(Uncertified)?)
            || !std::ptr::eq(self.after, trace.cuts.last().ok_or(Uncertified)?)
            || trace.transitions.is_empty()
        {
            return Err(Uncertified);
        }
        trace.verify_continuity(births)?;
        let length = trace.transitions.len();
        let mut work = MAX_PROOF_WORK;
        if trace
            .transitions
            .iter()
            .flatten()
            .any(|step| step.execution.is_some())
        {
            let block = trace
                .block(0, length, 0, births, &mut work)?
                .ok_or(Uncertified)?;
            let mut key = SEMANTIC_PROCEDURE_MAGIC.to_vec();
            key.extend(block.procedure);
            return Ok(key);
        }
        for period in 1..=length {
            if !length.is_multiple_of(period) {
                continue;
            }
            let Some(first) = trace.block(0, period, 0, births, &mut work)? else {
                continue;
            };
            let mut matches = true;
            for start in (period..length).step_by(period) {
                match trace.block(start, start + period, 0, births, &mut work)? {
                    Some(next) if next == first => {}
                    _ => {
                        matches = false;
                        break;
                    }
                }
            }
            if !matches {
                continue;
            }
            let mut canonical = first.procedure;
            let semantic = trace
                .transitions
                .iter()
                .flatten()
                .any(|step| step.execution.is_some());
            for rotation in 1..if semantic { 1 } else { period } {
                canonical = canonical.min(
                    trace
                        .block(0, period, rotation, births, &mut work)?
                        .ok_or(Uncertified)?
                        .procedure,
                );
            }
            let mut key = if semantic {
                SEMANTIC_PROCEDURE_MAGIC
            } else {
                PROCEDURE_MAGIC
            }
            .to_vec();
            key.extend(canonical);
            return Ok(key);
        }
        Err(Uncertified)
    }
}

type AllowanceKey = (crate::state::EffectOrigin, CardId, usize);

struct SnapshotEncoding<'a> {
    game: &'a mut Game,
    decisions: &'a DecisionState,
    boundary: Option<usize>,
    checked: &'a Option<super::security::CheckedSecurityState>,
    used: Option<usize>,
}

impl SnapshotEncoding<'_> {
    fn key(
        &self,
        descriptions: &[NameDescription],
    ) -> Result<(Vec<u8>, std::ops::Range<usize>), Uncertified> {
        let mut key =
            serde_json::to_vec(&(&*self.game, self.decisions, self.boundary, self.checked))
                .map_err(|_| Uncertified)?;
        if key.pop() != Some(b']') {
            return Err(Uncertified);
        }
        key.push(b',');
        let start = key.len();
        serde_json::to_writer(&mut key, &self.used).map_err(|_| Uncertified)?;
        let end = key.len();
        key.push(b',');
        serde_json::to_writer(&mut key, descriptions).map_err(|_| Uncertified)?;
        key.push(b']');
        Ok((key, start..end))
    }
}

struct CanonicalNaming {
    key: Vec<u8>,
    cursor_range: std::ops::Range<usize>,
    references: Vec<LoopReference>,
    descriptions: Vec<NameDescription>,
    ambiguous: bool,
}

fn allowance_is_named(key: &AllowanceKey, names: &StateNames<'_>) -> Result<bool, Uncertified> {
    let mut graph = crate::internals::loop_references::ReferenceGraph::default();
    key.clone().map_loop_references(&mut graph)?;
    Ok(graph
        .occurrences
        .iter()
        .all(|reference| names.slots.contains_key(reference)))
}

#[allow(clippy::too_many_arguments)]
fn search_allowances(
    entries: Vec<(AllowanceKey, u8)>,
    mut mapped: BTreeMap<AllowanceKey, u8>,
    mut names: StateNames<'_>,
    encoding: &mut SnapshotEncoding<'_>,
    budget: &mut usize,
    depth: usize,
    best: &mut Option<CanonicalNaming>,
) -> Result<(), Uncertified> {
    *budget = budget.checked_sub(1).ok_or(Uncertified)?;
    if depth > 64 {
        return Err(Uncertified);
    }
    let mut remaining = Vec::new();
    for (mut key, count) in entries {
        if allowance_is_named(&key, &names)? {
            key.map_loop_references(&mut names)?;
            if mapped.insert(key, count).is_some() {
                return Err(Uncertified);
            }
        } else {
            remaining.push((key, count));
        }
    }
    if remaining.is_empty() {
        encoding.game.used_counts = mapped;
        let (key, cursor_range) = encoding.key(&names.descriptions)?;
        match best {
            Some(previous) if previous.key < key => {}
            Some(previous) if previous.key == key => {
                previous.ambiguous |= previous.references != names.references;
            }
            _ => {
                *best = Some(CanonicalNaming {
                    key,
                    cursor_range,
                    references: names.references,
                    descriptions: names.descriptions,
                    ambiguous: false,
                })
            }
        }
        return Ok(());
    }
    for (index, (original, count)) in remaining.iter().enumerate() {
        let next = remaining
            .iter()
            .enumerate()
            .filter(|(position, _)| *position != index)
            .map(|(_, entry)| entry.clone())
            .collect();
        let mut key = original.clone();
        let count = *count;
        let mut candidate = names.clone();
        key.map_loop_references(&mut candidate)?;
        let mut mapped = mapped.clone();
        if mapped.insert(key, count).is_some() {
            return Err(Uncertified);
        }
        search_allowances(next, mapped, candidate, encoding, budget, depth + 1, best)?;
    }
    Ok(())
}

fn add_copy_class(
    classes: &mut BTreeMap<LoopReference, ReferenceClass>,
    cid: Cid,
    births: &BirthWitness,
    frontier: u64,
) -> Result<(), Uncertified> {
    if cid.0 == 0 || cid.0 >= frontier {
        return Err(Uncertified);
    }
    let class = match births.token(cid)? {
        Some(birth) => ReferenceClass::TokenCopy {
            number: birth.number.clone(),
            owner: birth.owner,
        },
        None => ReferenceClass::PhysicalCopy(cid.0),
    };
    if classes
        .insert(LoopReference::Copy(cid), class.clone())
        .is_some_and(|old| old != class)
    {
        return Err(Uncertified);
    }
    Ok(())
}

impl LoopTrace {
    fn verify_continuity(&self, births: &BirthWitness) -> Result<(), Uncertified> {
        if self.cuts.len() != self.transitions.len().checked_add(1).ok_or(Uncertified)? {
            return Err(Uncertified);
        }
        let mut extents: BTreeMap<LoopReference, (usize, usize)> = BTreeMap::new();
        let mut note = |reference, position| {
            extents
                .entry(reference)
                .and_modify(|(_, last)| *last = position)
                .or_insert((position, position));
        };
        for (index, cut) in self.cuts.iter().enumerate() {
            let position = index.checked_mul(2).ok_or(Uncertified)?;
            for &reference in &cut.references {
                note(reference, position);
            }
            if let Some(transition) = self.transitions.get(index) {
                let mut graph = crate::internals::loop_references::ReferenceGraph::default();
                transition.clone().map_loop_references(&mut graph)?;
                for reference in graph.occurrences {
                    note(reference, position.checked_add(1).ok_or(Uncertified)?);
                }
            }
        }
        let held = self
            .cuts
            .iter()
            .map(|cut| cut.references.iter().copied().collect::<BTreeSet<_>>())
            .collect::<Vec<_>>();
        for (reference, (first, last)) in extents {
            let start = first / 2 + 1;
            let end = last.checked_add(1).ok_or(Uncertified)? / 2;
            for index in start..end {
                if !held.get(index).ok_or(Uncertified)?.contains(&reference) {
                    return Err(Uncertified);
                }
            }
            if first != 0 {
                let after = first.checked_add(1).ok_or(Uncertified)? / 2;
                let before = after.checked_sub(1).ok_or(Uncertified)?;
                let _ = local_birth_class(
                    reference,
                    self.cuts.get(before).ok_or(Uncertified)?,
                    self.cuts.get(after).ok_or(Uncertified)?,
                    births,
                )?;
            }
        }
        Ok(())
    }
}

impl LoopReferences for StoredEvent {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        *self = self.clone().map_contents(
            mapper,
            |play, mapper| play.map_references(mapper),
            |placement, mapper| placement.map_references(mapper),
            |deck, mapper| deck.map_references(mapper),
        )?;
        Ok(())
    }
}

const PROCEDURE_MAGIC: &[u8] = b"DIGIMON-LOOP\0\x02";
const SEMANTIC_PROCEDURE_MAGIC: &[u8] = b"DIGIMON-LOOP\0\x04";
const PREVIOUS_SEMANTIC_PROCEDURE_MAGIC: &[u8] = b"DIGIMON-LOOP\0\x03";
const RECORD_MAGIC: &[u8] = b"DIGIMON-LOOP-RECORD\0\x02";

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BirthEvidence {
    fields: BTreeMap<Iid, FieldBirth>,
    tokens: BTreeMap<Cid, TokenBirth>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StoppedRecord {
    canonical: String,
    evidence: BirthEvidence,
}

impl StoppedRecord {
    fn read(bytes: &[u8]) -> Result<Self, Uncertified> {
        let json = bytes.strip_prefix(RECORD_MAGIC).ok_or(Uncertified)?;
        let record: Self = serde_json::from_slice(json).map_err(|_| Uncertified)?;
        if serde_json::to_vec(&record).map_err(|_| Uncertified)? != json {
            return Err(Uncertified);
        }
        Procedure::from_canonical(record.canonical.as_bytes().to_vec())?;
        Ok(record)
    }
}

type StoredProcedure = (Vec<StoredTransition>, Vec<PathName>);

pub(super) struct Procedure {
    canonical: Vec<u8>,
    data: StoredProcedure,
    semantic: bool,
    version: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HistoryMatch {
    Fresh,
    Stopped,
    Unknown,
}

impl Procedure {
    pub(super) fn from_canonical(canonical: Vec<u8>) -> Result<Self, Uncertified> {
        let (version, magic) = if canonical.starts_with(SEMANTIC_PROCEDURE_MAGIC) {
            (4, SEMANTIC_PROCEDURE_MAGIC)
        } else if canonical.starts_with(PREVIOUS_SEMANTIC_PROCEDURE_MAGIC) {
            (3, PREVIOUS_SEMANTIC_PROCEDURE_MAGIC)
        } else {
            (2, PROCEDURE_MAGIC)
        };
        let semantic = version >= 3;
        let json = canonical.strip_prefix(magic).ok_or(Uncertified)?;
        let data: StoredProcedure = serde_json::from_slice(json).map_err(|_| Uncertified)?;
        if serde_json::to_vec(&data).map_err(|_| Uncertified)? != json {
            return Err(Uncertified);
        }
        if canonical.len() > MAX_TRACE_BYTES
            || data.0.is_empty()
            || data.0.len()
                > if semantic {
                    super::loop_execution::MAX_FACTS
                } else {
                    super::loops::PENDING_STEPS_CAP
                }
            || data.0.iter().any(|step| {
                if semantic {
                    step.pending.is_some()
                        || !step.answers.is_empty()
                        || step.execution.as_ref().is_none_or(|facts| facts.len() != 1)
                } else {
                    step.execution.is_some()
                }
            })
        {
            return Err(Uncertified);
        }
        let mut orbits = BTreeMap::new();
        let mut positions = BTreeSet::new();
        for name in &data.1 {
            if name
                .period
                .is_some_and(|period| period <= 0 || name.offset < 0 || name.offset >= period)
            {
                return Err(Uncertified);
            }
            match orbits.get(&name.orbit) {
                Some((class, period)) if *class != &name.class || *period != name.period => {
                    return Err(Uncertified);
                }
                None => {
                    if name.orbit != orbits.len() || name.offset != 0 {
                        return Err(Uncertified);
                    }
                    orbits.insert(name.orbit, (&name.class, name.period));
                }
                _ => {}
            }
            if !positions.insert((name.orbit, name.offset)) {
                return Err(Uncertified);
            }
            let needs_copy = matches!(
                name.class,
                ReferenceClass::Instance
                    | ReferenceClass::Lifetime
                    | ReferenceClass::FixedLifetime(_)
            );
            if needs_copy != name.copy.is_some() {
                return Err(Uncertified);
            }
            let fixed = matches!(
                name.class,
                ReferenceClass::FixedInstance(_)
                    | ReferenceClass::UnprovenInstance(_)
                    | ReferenceClass::PhysicalCopy(_)
            ) || (!semantic
                && matches!(
                    name.class,
                    ReferenceClass::FixedGrant | ReferenceClass::FixedAttack
                ));
            if semantic
                && matches!(
                    name.class,
                    ReferenceClass::FixedGrant | ReferenceClass::FixedAttack
                )
                && name.period.is_none()
            {
                return Err(Uncertified);
            }
            if fixed && name.period != Some(1) {
                return Err(Uncertified);
            }
            match &name.class {
                ReferenceClass::FixedInstance(id) if *id != 0 && *id != Iid::MAX => {
                    return Err(Uncertified);
                }
                ReferenceClass::UnprovenInstance(id) if *id == 0 || *id == Iid::MAX => {
                    return Err(Uncertified);
                }
                ReferenceClass::PhysicalCopy(0) => return Err(Uncertified),
                ReferenceClass::TokenCopy { owner, .. } if *owner > 1 => return Err(Uncertified),
                _ => {}
            }
            if let Some(copy) = name.copy {
                let parent = data.1.get(copy).ok_or(Uncertified)?;
                if parent.copy.is_some()
                    || !matches!(
                        parent.class,
                        ReferenceClass::PhysicalCopy(_) | ReferenceClass::TokenCopy { .. }
                    )
                {
                    return Err(Uncertified);
                }
            }
        }
        let mut scanner = HistoryShape::canonical(&data.1);
        for transition in &data.0 {
            transition.clone().map_loop_references(&mut scanner)?;
        }
        if scanner.used.len() != data.1.len() {
            return Err(Uncertified);
        }
        let (canonical, data) = if semantic {
            let mut work = MAX_PROOF_WORK;
            let data = super::loop_word::normalize(&data, &mut work)?;
            let mut canonical = magic.to_vec();
            canonical.extend(serde_json::to_vec(&data).map_err(|_| Uncertified)?);
            (canonical, data)
        } else {
            (canonical, data)
        };
        Ok(Self {
            canonical,
            data,
            semantic,
            version,
        })
    }

    pub(super) fn saved(
        &self,
        births: &BirthWitness,
        trace: &LoopTrace,
        game: &Game,
        decisions: &DecisionState,
        checked: Option<&super::security::CheckedSecurity<'_>>,
    ) -> Result<Vec<u8>, Uncertified> {
        let mut graph = crate::internals::loop_references::ReferenceGraph::default();
        game.clone().map_loop_references(&mut graph)?;
        decisions.clone().map_loop_references(&mut graph)?;
        checked
            .map(super::security::CheckedSecurity::fork)
            .map_loop_references(&mut graph)?;
        for transition in &trace.transitions {
            transition.clone().map_loop_references(&mut graph)?;
        }
        let record = StoppedRecord {
            canonical: String::from_utf8(self.canonical.clone()).map_err(|_| Uncertified)?,
            evidence: births.evidence(graph.occurrences)?,
        };
        let mut bytes = RECORD_MAGIC.to_vec();
        bytes.extend(serde_json::to_vec(&record).map_err(|_| Uncertified)?);
        Ok(bytes)
    }

    pub(super) fn check_history(
        &self,
        saved: &std::collections::BTreeSet<Vec<u8>>,
        legacy: Option<&[u8]>,
    ) -> HistoryMatch {
        let Ok(current) = ProcedureShape::read(&self.data.0, Some(&self.data.1)) else {
            return HistoryMatch::Unknown;
        };
        let mut unknown = false;
        for bytes in saved {
            if bytes.starts_with(RECORD_MAGIC) {
                let Ok(record) = StoppedRecord::read(bytes) else {
                    unknown = true;
                    continue;
                };
                let Ok(previous) = Self::from_canonical(record.canonical.into_bytes()) else {
                    unknown = true;
                    continue;
                };
                if previous.version != self.version {
                    unknown = true;
                    continue;
                }
                if previous.canonical == self.canonical {
                    return HistoryMatch::Stopped;
                }
                let Ok(previous) = ProcedureShape::read(&previous.data.0, Some(&previous.data.1))
                else {
                    unknown = true;
                    continue;
                };
                match current.compatible_cycle(&previous) {
                    Ok(None) => {}
                    Ok(Some(uncertain)) => {
                        unknown |= current.unknown || previous.unknown || uncertain
                    }
                    Err(_) => unknown = true,
                }
            } else {
                if self.semantic {
                    unknown = true;
                    continue;
                }
                let Ok(transitions) = serde_json::from_slice::<Vec<StoredTransition>>(bytes) else {
                    unknown = true;
                    continue;
                };
                let Ok(previous) = ProcedureShape::read(&transitions, None) else {
                    unknown = true;
                    continue;
                };
                // The old union codec could erase lifetime aliases even when today's trace is stable.
                if legacy == Some(bytes.as_slice()) && !previous.has_lifetimes {
                    return HistoryMatch::Stopped;
                }
                let result = current.compatible_cycle(&previous);
                if !matches!(result, Ok(None)) {
                    unknown = true;
                }
            }
        }
        if unknown {
            HistoryMatch::Unknown
        } else {
            HistoryMatch::Fresh
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum HistoryAnchor {
    Physical(u64),
    Token(CardId, Pid),
}

struct HistoryShape<'a> {
    names: Option<&'a [PathName]>,
    anchors: Vec<Option<HistoryAnchor>>,
    unknown: bool,
    used: BTreeSet<usize>,
    has_lifetimes: bool,
}

impl<'a> HistoryShape<'a> {
    fn canonical(names: &'a [PathName]) -> Self {
        Self {
            names: Some(names),
            anchors: Vec::new(),
            unknown: false,
            used: BTreeSet::new(),
            has_lifetimes: false,
        }
    }
    fn legacy() -> Self {
        Self {
            names: None,
            anchors: Vec::new(),
            unknown: true,
            used: BTreeSet::new(),
            has_lifetimes: false,
        }
    }
    fn anchor(&mut self, slot: usize, card: bool) -> Result<(), Uncertified> {
        let Some(names) = self.names else {
            self.anchors.push(None);
            return Ok(());
        };
        let name = names.get(slot).ok_or(Uncertified)?;
        self.used.insert(slot);
        if let Some(copy) = name.copy {
            self.used.insert(copy);
        }
        self.unknown |= matches!(name.class, ReferenceClass::FixedLifetime(_));

        let valid = if card {
            matches!(
                name.class,
                ReferenceClass::Lifetime | ReferenceClass::FixedLifetime(_)
            )
        } else {
            matches!(
                name.class,
                ReferenceClass::Instance
                    | ReferenceClass::FixedInstance(_)
                    | ReferenceClass::UnprovenInstance(_)
            )
        };
        if !valid {
            return Err(Uncertified);
        }
        let anchor = match name.copy.and_then(|copy| names.get(copy)) {
            Some(PathName {
                class: ReferenceClass::PhysicalCopy(cid),
                ..
            }) => Some(HistoryAnchor::Physical(*cid)),
            Some(PathName {
                class: ReferenceClass::TokenCopy { number, owner },
                ..
            }) => Some(HistoryAnchor::Token(number.clone(), *owner)),
            _ => {
                self.unknown = true;
                None
            }
        };
        self.anchors.push(anchor);
        Ok(())
    }
    fn kind(
        &mut self,
        slot: usize,
        expected: fn(&ReferenceClass) -> bool,
    ) -> Result<(), Uncertified> {
        self.used.insert(slot);
        if let Some(names) = self.names
            && !names.get(slot).is_some_and(|name| expected(&name.class))
        {
            return Err(Uncertified);
        }
        Ok(())
    }
}

impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for HistoryShape<'_> {
    type Error = Uncertified;
    fn instance(&mut self, reference: Iid) -> Result<Iid, Uncertified> {
        self.anchor(usize::try_from(reference).map_err(|_| Uncertified)?, false)?;
        Ok(0)
    }
    fn card(&mut self, reference: CardRefId) -> Result<CardRefId, Uncertified> {
        self.has_lifetimes = true;
        let lifetime = usize::try_from(reference.generation).map_err(|_| Uncertified)?;
        if self.names.is_none() {
            self.anchors
                .push((reference.cid.0 != 0).then_some(HistoryAnchor::Physical(reference.cid.0)));
        } else {
            self.anchor(lifetime, true)?;
        }
        if let Some(names) = self.names
            && names.get(lifetime).and_then(|name| name.copy)
                != Some(usize::try_from(reference.cid.0).map_err(|_| Uncertified)?)
        {
            return Err(Uncertified);
        }
        Ok(CardRefId {
            cid: Cid(0),
            generation: 0,
        })
    }
    fn attack(&mut self, reference: u64) -> Result<u64, Uncertified> {
        self.kind(
            usize::try_from(reference).map_err(|_| Uncertified)?,
            |class| matches!(class, ReferenceClass::Attack | ReferenceClass::FixedAttack),
        )?;
        Ok(0)
    }
    fn reveal(&mut self, reference: usize) -> Result<usize, Uncertified> {
        self.kind(reference, |class| matches!(class, ReferenceClass::Reveal))?;
        Ok(0)
    }
}
impl LoopMapper for HistoryShape<'_> {
    fn grant(&mut self, reference: u64) -> Result<u64, Uncertified> {
        self.kind(
            usize::try_from(reference).map_err(|_| Uncertified)?,
            |class| matches!(class, ReferenceClass::Grant | ReferenceClass::FixedGrant),
        )?;
        Ok(0)
    }
}

struct ProcedureStepShape {
    encoding: Vec<u8>,
    anchors: Vec<Option<HistoryAnchor>>,
}

struct ProcedureShape {
    steps: Vec<ProcedureStepShape>,
    unknown: bool,
    has_lifetimes: bool,
}

impl ProcedureShape {
    fn read(
        transitions: &[StoredTransition],
        names: Option<&[PathName]>,
    ) -> Result<Self, Uncertified> {
        if transitions.is_empty() || transitions.len() > super::loop_execution::MAX_FACTS {
            return Err(Uncertified);
        }
        let mut scanner = names.map_or_else(HistoryShape::legacy, HistoryShape::canonical);
        let mut steps = Vec::new();
        for transition in transitions {
            let mut transition = transition.clone();
            transition.map_loop_references(&mut scanner)?;
            steps.push(ProcedureStepShape {
                encoding: serde_json::to_vec(&transition).map_err(|_| Uncertified)?,
                anchors: std::mem::take(&mut scanner.anchors),
            });
        }
        Ok(Self {
            steps,
            unknown: scanner.unknown,
            has_lifetimes: scanner.has_lifetimes,
        })
    }

    // None rules out every rotation; Some records whether compatible anchors remain uncertain.
    fn compatible_cycle(&self, other: &Self) -> Result<Option<bool>, Uncertified> {
        let left_len = self.steps.len();
        let right_len = other.steps.len();
        if left_len == 0 || right_len == 0 {
            return Err(Uncertified);
        }
        let (mut a, mut b) = (left_len, right_len);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let length = (left_len / a).checked_mul(right_len).ok_or(Uncertified)?;
        let mut work = MAX_PROOF_WORK;
        let mut possible = None;
        for rotation in 0..right_len {
            let mut matches = true;
            let mut uncertain = false;
            for index in 0..length {
                let left = self.steps.get(index % left_len).ok_or(Uncertified)?;
                let right = other
                    .steps
                    .get(index.checked_add(rotation).ok_or(Uncertified)? % right_len)
                    .ok_or(Uncertified)?;
                work = work
                    .checked_sub(
                        left.encoding
                            .len()
                            .checked_add(right.encoding.len())
                            .ok_or(Uncertified)?,
                    )
                    .ok_or(Uncertified)?;
                if left.encoding != right.encoding || left.anchors.len() != right.anchors.len() {
                    matches = false;
                    break;
                }
                for (left, right) in left.anchors.iter().zip(&right.anchors) {
                    match (left, right) {
                        (
                            Some(HistoryAnchor::Physical(left)),
                            Some(HistoryAnchor::Physical(right)),
                        ) => matches &= left == right,
                        (
                            Some(HistoryAnchor::Token(left, owner)),
                            Some(HistoryAnchor::Token(right, other_owner)),
                        ) => matches &= left == right && owner == other_owner,
                        _ => uncertain = true,
                    }
                }
                if !matches {
                    break;
                }
            }
            if matches {
                if uncertain {
                    return Ok(Some(true));
                }
                possible = Some(false);
            }
        }
        Ok(possible)
    }
}

#[cfg(test)]
pub(super) mod capture_count {
    use std::cell::Cell;
    thread_local! { static CAPTURES: Cell<u64> = const { Cell::new(0) }; }
    pub(super) fn bump() {
        CAPTURES.with(|counter| counter.set(counter.get() + 1));
    }
    pub(in crate::internals::sim) fn measure<T>(run: impl FnOnce() -> T) -> (T, u64) {
        CAPTURES.with(|counter| counter.set(0));
        let value = run();
        (value, CAPTURES.with(Cell::get))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Instance, state::EffectOrigin};

    #[test]
    fn cursor_encoding_preserves_the_existing_six_element_json() {
        let mut game = Game::new();
        game.players[0].hand.push("quoted\"雪\\line\n".into());
        let decisions = DecisionState::default();
        for used in [None, Some(0), Some(9), Some(100), Some(usize::MAX)] {
            let encoding = SnapshotEncoding {
                game: &mut game,
                decisions: &decisions,
                boundary: Some(2),
                checked: &None,
                used,
            };
            let (actual, range) = encoding.key(&[]).unwrap();
            let expected = serde_json::to_vec(&(
                &*encoding.game,
                &decisions,
                Some(2usize),
                None::<super::super::security::CheckedSecurityState>,
                used,
                Vec::<NameDescription>::new(),
            ))
            .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                actual.get(range).unwrap(),
                serde_json::to_vec(&used).unwrap()
            );
        }
    }

    #[test]
    fn shared_checkpoint_has_the_same_cursor_key_and_reference_evidence_as_a_fresh_capture() {
        let registry = crate::Registry::new(vec![]);
        let mut game = game("T-SAME", 7);
        let mut sim = super::super::Sim::new(&mut game, &registry, &[]);
        let resume = super::super::loop_processing::ProcessingResume::pending(None);
        for used in [0, 1, 19, 1000] {
            sim.used = used;
            let shared = capture_processing_at(&sim, &resume, None, false)
                .unwrap()
                .with_cursor(used)
                .unwrap();
            let fresh = capture_processing_at(&sim, &resume, None, true).unwrap();
            assert_eq!(shared.key, fresh.key);
            assert_eq!(shared.references, fresh.references);
            assert_eq!(shared.descriptions, fresh.descriptions);
            assert_eq!(shared.bounds, fresh.bounds);
        }
    }

    fn game(number: &str, iid: Iid) -> Game {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(iid, vec![number.into()]));
        game.ensure_card_ids();
        game.ensure_next_iid(iid + 1);
        game
    }

    fn snapshot(game: &Game, births: &BirthWitness) -> Result<LoopSnapshot, Uncertified> {
        LoopSnapshot::capture(
            game.clone(),
            DecisionState::default(),
            None,
            None,
            None,
            births,
        )
    }

    fn semantic_repeat(grouped: bool, answers: &[i32]) -> (LoopTrace, BirthWitness, Game) {
        let mut game = game("T-SAME", 7);
        game.players[0].battle[0].suspended = true;
        let mut births = BirthWitness::default();
        births.record_field(7, &game.players[0].battle[0].stack[0].card);
        let mut trace = LoopTrace::start(snapshot(&game, &births).unwrap()).unwrap();
        let facts = vec![
            super::super::loop_execution::ExecutionFact::operation(
                &game,
                &crate::Op::Suspend { iid: 7 },
                None,
                0,
            )
            .unwrap(),
            super::super::loop_execution::ExecutionFact::result(&crate::OpReport::Failed).unwrap(),
        ];
        let steps = answers
            .iter()
            .map(|answer| {
                LoopTransition::executed(None, &[crate::Answer::Number(*answer)], facts.clone())
            })
            .collect::<Vec<_>>();
        if grouped {
            trace
                .append_batch(steps, snapshot(&game, &births).unwrap())
                .unwrap();
        } else {
            for step in steps {
                trace
                    .append(step, snapshot(&game, &births).unwrap())
                    .unwrap();
            }
        }
        (trace, births, game)
    }

    fn retirement_fingerprint(mut game: Game) -> Result<Vec<u8>, Uncertified> {
        let registry = crate::Registry::new(vec![]);
        let sim = super::super::Sim::new(&mut game, &registry, &[]);
        capture_processing(&sim, None, None, false).map(|snapshot| snapshot.key)
    }

    #[test]
    fn retirement_removes_only_unreachable_past_granted_origins() {
        use crate::state::{AbsorptionSlot, EffectOrigin};
        let mut base = game("T-SAME", 7);
        base.ensure_next_iid(20);
        base.next_grant_id = 3;
        let donor = base.players[0].battle[0].stack[0].card.identity;
        let clean = retirement_fingerprint(base.clone()).unwrap();
        let origins = [
            EffectOrigin::Granted { host: 8, id: 1 },
            EffectOrigin::BoardGrant {
                host: 8,
                actor: Some(7),
                donor,
                acquisition: None,
                grant: 0,
            },
            EffectOrigin::Absorbed {
                host: 8,
                absorber: donor,
                donor,
                grant: AbsorptionSlot::Acquisition(0),
                via: vec![],
            },
        ];
        for origin in origins {
            let mut retired = base.clone();
            retired
                .used_counts
                .insert((origin.clone(), "T-SAME".into(), 0), 1);
            assert_eq!(
                retirement_fingerprint(retired.clone()).unwrap(),
                clean,
                "{origin:?}"
            );
            assert_eq!(retired.used_counts.len(), 1);
            let mut pending = pending_transition(&retired, 7, 0).pending.unwrap();
            pending.iid = Some(8);
            pending.origin = Some(origin.clone());
            retired.pending.push(pending);
            retired.next_pending_sequence = 2;
            let retained = retirement_fingerprint(retired.clone()).unwrap();
            retired.used_counts.clear();
            assert_ne!(
                retirement_fingerprint(retired).unwrap(),
                retained,
                "{origin:?}"
            );
        }
        for host in [0, 7, 20, Iid::MAX] {
            let mut retained = base.clone();
            retained.used_counts.insert(
                (
                    EffectOrigin::BoardGrant {
                        host,
                        actor: Some(7),
                        donor,
                        acquisition: None,
                        grant: 0,
                    },
                    "T-SAME".into(),
                    0,
                ),
                1,
            );
            assert_ne!(
                retirement_fingerprint(retained),
                Ok(clean.clone()),
                "host {host}"
            );
        }
    }

    fn add_retirement_schedule(game: &mut Game, kind: usize, iid: Iid) {
        match kind {
            0 => game.burst_pending.push(iid.into()),
            1 => game.pending_eot_returns.push(crate::state::PendingReturn {
                iid,
                controller: 0,
                by: None,
            }),
            2 => game
                .pending_eot_deletes
                .push(crate::state::PendingEotDelete {
                    iid,
                    expires_turn: None,
                    by_player: Some(0),
                    by: None,
                }),
            _ => game.pending_future_leaves.push(crate::state::FutureLeave {
                iid,
                repeat: false,
                controller: 0,
                when_turn_count: 1,
                kind: crate::FutureLeaveKind::Delete,
                at: crate::FutureLeaveAt::OpponentTurnEnd,
                by: None,
            }),
        }
    }

    #[test]
    fn retirement_discards_only_permanently_missing_future_targets() {
        let mut base = game("T-SAME", 7);
        base.ensure_next_iid(20);
        let clean = retirement_fingerprint(base.clone()).unwrap();
        for kind in 0..4 {
            let mut retired = base.clone();
            add_retirement_schedule(&mut retired, kind, 8);
            assert_eq!(
                retirement_fingerprint(retired).unwrap(),
                clean,
                "kind {kind}"
            );
            for iid in [0, 7, 20, Iid::MAX] {
                let mut retained = base.clone();
                add_retirement_schedule(&mut retained, kind, iid);
                assert_ne!(
                    retirement_fingerprint(retained),
                    Ok(clean.clone()),
                    "kind {kind}, iid {iid}"
                );
            }
            let mut breeding = base.clone();
            breeding.players[0]
                .breeding
                .push(crate::Instance::new(8, vec!["T-SAME".into()]));
            breeding.ensure_card_ids();
            let without = retirement_fingerprint(breeding.clone()).unwrap();
            add_retirement_schedule(&mut breeding, kind, 8);
            assert_ne!(
                retirement_fingerprint(breeding).unwrap(),
                without,
                "breeding kind {kind}"
            );
        }
        let mut debt = base;
        debt.pending_eot_memory.push(crate::state::PendingMemory {
            player: 0,
            delta: -1,
            by: None,
        });
        let once = retirement_fingerprint(debt.clone()).unwrap();
        assert_ne!(once, clean);
        debt.pending_eot_memory
            .push(debt.pending_eot_memory[0].clone());
        assert_ne!(retirement_fingerprint(debt).unwrap(), once);
    }

    #[test]
    fn semantic_period_does_not_count_alternative_ui_encodings_as_another_loop() {
        let (one, births, game) = semantic_repeat(false, &[0]);
        let (two, _, _) = semantic_repeat(false, &[0, 2]);
        let original = one.procedure(&births).unwrap();
        let repeated = two.procedure(&births).unwrap();
        let saved = original
            .saved(&births, &one, &game, &DecisionState::default(), None)
            .unwrap();
        assert_eq!(
            repeated.check_history(&BTreeSet::from([saved]), None),
            HistoryMatch::Stopped
        );
        assert_eq!(original.canonical, repeated.canonical);
    }

    #[test]
    fn semantic_period_does_not_depend_on_quiet_cut_grouping() {
        let (one, births, _) = semantic_repeat(false, &[0]);
        let (two, _, _) = semantic_repeat(true, &[0, 2]);
        assert_eq!(
            one.procedure(&births).unwrap().canonical,
            two.procedure(&births).unwrap().canonical
        );
    }

    #[test]
    fn semantic_projection_versions_never_claim_a_fresh_restart() {
        let (trace, births, game) = semantic_repeat(false, &[0]);
        let current = trace.procedure(&births).unwrap();
        let mut old = PREVIOUS_SEMANTIC_PROCEDURE_MAGIC.to_vec();
        old.extend(serde_json::to_vec(&current.data).unwrap());
        let previous = Procedure::from_canonical(old).unwrap();
        assert_eq!(previous.version, 3);
        assert_eq!(current.version, 4);
        let saved = |procedure: &Procedure| {
            procedure
                .saved(&births, &trace, &game, &DecisionState::default(), None)
                .unwrap()
        };
        assert_eq!(
            current.check_history(&BTreeSet::from([saved(&previous)]), None),
            HistoryMatch::Unknown
        );
        assert_eq!(
            previous.check_history(&BTreeSet::from([saved(&current)]), None),
            HistoryMatch::Unknown
        );
    }

    #[test]
    fn same_physical_card_can_return_with_new_field_and_lifetime_names() {
        let first = game("T-SAME", 7);
        let mut second = first.clone();
        second.players[0].battle[0].iid = 8;
        second.players[0].battle[0].stack[0].card.renew();
        second.ensure_next_iid(9);
        let births = BirthWitness::default();
        let first = snapshot(&first, &births).unwrap();
        let second = snapshot(&second, &births).unwrap();
        let closed = first.close(&second).unwrap().unwrap();
        let transport = closed
            .transport(&std::collections::BTreeSet::new())
            .unwrap();
        assert_eq!(
            transport.position(LoopReference::Instance(7), 1).unwrap(),
            transport.position(LoopReference::Instance(8), 0).unwrap()
        );
    }

    #[test]
    fn another_same_named_copy_and_changed_resources_do_not_close() {
        let first = game("T-SAME", 7);
        let births = BirthWitness::default();
        let start = snapshot(&first, &births).unwrap();
        let mut changed = first.clone();
        changed.players[0].battle[0].stack[0].card.identity.cid = Cid(99);
        changed.next_cid = 100;
        assert!(
            start
                .close(&snapshot(&changed, &births).unwrap())
                .unwrap()
                .is_none()
        );
        let mut changed = first.clone();
        changed.memory = 1;
        assert!(
            start
                .close(&snapshot(&changed, &births).unwrap())
                .unwrap()
                .is_none()
        );
        let mut changed = first.clone();
        changed.rng ^= 1;
        assert!(
            start
                .close(&snapshot(&changed, &births).unwrap())
                .unwrap()
                .is_none()
        );
        let mut changed = first.clone();
        let reference = changed.players[0].battle[0].stack[0].card.identity;
        changed
            .used_counts
            .insert((EffectOrigin::Card(reference), "T-SAME".into(), 0), 1);
        assert!(
            start
                .close(&snapshot(&changed, &births).unwrap())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn token_copies_need_actual_birth_evidence_at_both_ends() {
        let first = game("T-TOKEN", 7);
        let mut second = first.clone();
        second.players[0].battle[0].iid = 8;
        second.players[0].battle[0].stack[0].card.identity.cid = Cid(first.next_cid);
        second.next_cid += 1;
        second.ensure_next_iid(9);
        let mut births = BirthWitness::default();
        let unknown = snapshot(&first, &births).unwrap();
        births.record_token(&first.players[0].battle[0].stack[0].card, 0);
        let known = snapshot(&first, &births).unwrap();
        births.record_token(&second.players[0].battle[0].stack[0].card, 0);
        let next = snapshot(&second, &births).unwrap();
        assert!(unknown.close(&next).unwrap().is_none());
        assert!(known.close(&next).unwrap().is_some());
        second.next_cid += 1;
        assert!(known.close(&snapshot(&second, &births).unwrap()).is_err());
    }

    #[test]
    fn future_references_and_allocator_exhaustion_are_uncertified() {
        let mut game = game("T-SAME", 7);
        let births = BirthWitness::default();
        game.burst_pending.push(99.into());
        assert!(snapshot(&game, &births).is_err());
        game.burst_pending.clear();
        let mut future = game.players[0].battle[0].stack[0].card.identity;
        future.generation += 1;
        game.used_counts
            .insert((EffectOrigin::Card(future), "T-SAME".into(), 0), 1);
        assert!(snapshot(&game, &births).is_err());
        game.used_counts.clear();
        game.next_iid = Iid::MAX - 10;
        assert!(snapshot(&game, &births).is_err());
    }
    #[test]
    fn allowance_names_do_not_depend_on_raw_map_order() {
        let mut left = game("T-SAME", 7);
        left.next_grant_id = 21;
        for (id, count) in [(10, 1), (20, 2)] {
            left.used_counts.insert(
                (EffectOrigin::Granted { host: 7, id }, "T-GRANT".into(), 0),
                count,
            );
        }
        let mut right = left.clone();
        right.used_counts.clear();
        right.next_grant_id = 41;
        for (id, count) in [(30, 2), (40, 1)] {
            right.used_counts.insert(
                (EffectOrigin::Granted { host: 7, id }, "T-GRANT".into(), 0),
                count,
            );
        }
        let births = BirthWitness::default();
        let left = snapshot(&left, &births).unwrap();
        let right = snapshot(&right, &births).unwrap();
        assert_eq!(left.key, right.key);
        let transport = left
            .close(&right)
            .unwrap()
            .unwrap()
            .transport(&std::collections::BTreeSet::new())
            .unwrap();
        assert_eq!(
            transport.position(LoopReference::Grant(10), 1).unwrap(),
            transport.position(LoopReference::Grant(40), 0).unwrap()
        );
    }

    #[test]
    fn ambiguous_allowance_names_are_not_chosen_by_numeric_order() {
        let mut game = game("T-SAME", 7);
        game.next_grant_id = 21;
        for id in [10, 20] {
            game.used_counts.insert(
                (EffectOrigin::Granted { host: 7, id }, "T-GRANT".into(), 0),
                1,
            );
        }
        assert!(snapshot(&game, &BirthWitness::default()).is_err());
    }

    #[test]
    fn hidden_read_rollback_discards_field_and_token_births() {
        let mut game = Game::new();
        game.players[0]
            .security
            .push(crate::SecCard::down("T-HIDDEN".into()));
        let registry = crate::Registry::new(vec![]);
        let mut sim = super::super::Sim::new(&mut game, &registry, &[]);
        let next_iid = sim.game.next_iid;
        let next_cid = sim.game.next_cid;
        sim.used = 1;
        sim.probe = Some(super::super::ProbeRun::new(0, 0));
        let result = sim.atomic_step(|sim| {
            let token = sim.game.allocate_generated_card("T-TOKEN".into());
            sim.loop_births.record_token(&token, 0);
            assert_eq!(sim.allocate_instance_id(&token), Some(next_iid));
            sim.probe_scan_card(crate::state::ZoneId::Security(0), 0)
        });
        assert!(result.is_err());
        assert_eq!(sim.game.next_iid, next_iid);
        assert_eq!(sim.game.next_cid, next_cid);
        assert!(sim.loop_births.tokens.is_empty());
        assert!(sim.loop_births.fields.is_empty());
        sim.probe = None;
        let ordinary = sim.game.allocate_generated_card("T-ORDINARY".into());
        assert_eq!(ordinary.identity.cid, Cid(next_cid));
        assert_eq!(sim.allocate_instance_id(&ordinary), Some(next_iid));
        assert!(
            sim.loop_births
                .token(ordinary.identity.cid)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            sim.loop_births.field(next_iid).unwrap().unwrap().body,
            ordinary.identity.cid
        );
    }
    fn pending_transition(game: &Game, iid: Iid, effect_idx: usize) -> LoopTransition {
        let host = game.players[0]
            .battle
            .iter()
            .find(|host| host.iid == iid)
            .unwrap();
        let pending = crate::state::PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: Some(EffectOrigin::Card(host.stack[0].card.identity)),
            sequence: 0,
            iid: Some(iid),
            source: "T-SAME".into(),
            effect_idx,
            controller: 0,
            event: crate::Event::InvokedOnPlay { iid },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: crate::state::PendingKind::Effect,
        };
        LoopTransition::observed(Some(&pending), &[])
    }

    fn fresh_trace(
        start: u32,
        steps: u32,
        alternating: bool,
        memory: i32,
        spectator: bool,
    ) -> (LoopTrace, BirthWitness) {
        let mut current = game("T-SAME", 7);
        current.memory = memory;
        if spectator {
            current.players[0].hand.push("T-SPECTATOR".into());
            current.ensure_card_ids();
        }
        let mut births = BirthWitness::default();
        let mut trace = None;
        let mut previous = None;
        for step in start..=start + steps {
            let iid = 7 + step;
            current.players[0].battle[0].iid = iid;
            current.players[0].battle[0].suspended = alternating && step % 2 == 1;
            current.players[0].battle[0].stack[0]
                .card
                .identity
                .generation = u64::from(step);
            current.ensure_next_iid(iid + 1);
            births.record_field(iid, &current.players[0].battle[0].stack[0].card);
            let cut = snapshot(&current, &births).unwrap();
            if let Some(trace) = &mut trace {
                LoopTrace::append(trace, previous.take().unwrap(), cut).unwrap();
            } else {
                trace = Some(LoopTrace::start(cut).unwrap());
            }
            previous = Some(pending_transition(
                &current,
                iid,
                if alternating { (step % 2) as usize } else { 0 },
            ));
        }
        (trace.unwrap(), births)
    }

    fn procedure(trace: &LoopTrace, births: &BirthWitness) -> Vec<u8> {
        trace
            .close()
            .unwrap()
            .unwrap()
            .canonical_procedure(trace, births)
            .unwrap()
    }

    #[test]
    fn procedure_is_independent_of_observed_repetitions_and_rotation() {
        let (one, births_one) = fresh_trace(0, 1, false, 2, false);
        let (two, births_two) = fresh_trace(0, 2, false, 2, false);
        assert_eq!(procedure(&one, &births_one), procedure(&two, &births_two));
        let (cycle, births_cycle) = fresh_trace(0, 2, true, 2, false);
        let (rotated, births_rotated) = fresh_trace(1, 2, true, 2, false);
        let (twice, births_twice) = fresh_trace(0, 4, true, 2, false);
        assert_eq!(
            procedure(&cycle, &births_cycle),
            procedure(&rotated, &births_rotated)
        );
        assert_eq!(
            procedure(&cycle, &births_cycle),
            procedure(&twice, &births_twice)
        );
    }

    #[test]
    fn procedure_does_not_include_unrelated_board_or_memory_baselines() {
        let (plain, plain_births) = fresh_trace(0, 2, true, 2, false);
        let (other, other_births) = fresh_trace(0, 2, true, 5, true);
        assert_eq!(
            procedure(&plain, &plain_births),
            procedure(&other, &other_births)
        );
    }

    #[test]
    fn missing_short_period_birth_proof_cannot_save_a_longer_identity() {
        let (trace, _) = fresh_trace(0, 2, false, 2, false);
        assert!(
            trace
                .close()
                .unwrap()
                .unwrap()
                .canonical_procedure(&trace, &BirthWitness::default())
                .is_err()
        );
    }

    #[test]
    fn a_reference_cannot_disappear_at_a_cut_and_reappear_later() {
        let (mut trace, births) = fresh_trace(0, 2, false, 2, false);
        let first = trace.cuts[0]
            .references
            .iter()
            .copied()
            .find(|reference| matches!(reference, LoopReference::Instance(_)))
            .unwrap();
        let LoopReference::Instance(first) = first else {
            unreachable!()
        };
        trace.transitions[1][0]
            .answers
            .push(crate::Answer::Iids(vec![first]));
        assert!(trace.verify_continuity(&births).is_err());
    }
    #[test]
    fn next_period_answers_transport_born_instances_and_keep_list_indices() {
        let (mut trace, births) = fresh_trace(0, 2, false, 2, false);
        trace.transitions[0][0].answers = vec![
            crate::Answer::Iids(vec![7]),
            crate::Answer::Indices(vec![7]),
        ];
        trace.transitions[1][0].answers = vec![crate::Answer::Optional(Some(Box::new(
            crate::Answer::Iids(vec![8]),
        )))];
        trace.procedure(&births).unwrap();
        let recorded = trace
            .transitions
            .iter()
            .flatten()
            .flat_map(|step| step.answers.clone())
            .collect::<Vec<_>>();
        assert_eq!(
            trace.next_answers(&recorded).unwrap(),
            vec![
                crate::Answer::Iids(vec![9]),
                crate::Answer::Indices(vec![7]),
                crate::Answer::Optional(Some(Box::new(crate::Answer::Iids(vec![10])))),
            ]
        );
        assert!(trace.next_answers(&[]).is_err());
        trace.transitions[1][0].answers = vec![crate::Answer::Iids(vec![999])];
        let recorded = trace
            .transitions
            .iter()
            .flatten()
            .flat_map(|step| step.answers.clone())
            .collect::<Vec<_>>();
        assert!(trace.next_answers(&recorded).is_err());
    }

    #[test]
    fn allocation_reserve_must_cover_the_whole_measured_period() {
        let before = game("T-SAME", 7);
        let mut after = before.clone();
        after.next_iid = Iid::MAX - 5000;
        let births = BirthWitness::default();
        let before = snapshot(&before, &births).unwrap();
        let after = snapshot(&after, &births).unwrap();
        assert!(before.close(&after).is_err());
    }

    #[test]
    fn missing_work_budget_and_malformed_saved_names_cannot_certify_a_procedure() {
        let (trace, births) = fresh_trace(0, 2, true, 2, false);
        assert!(trace.block(0, 2, 0, &births, &mut 0).is_err());
        let canonical = procedure(&trace, &births);
        let parsed = Procedure::from_canonical(canonical).unwrap();
        for change in 0..4 {
            let mut data = parsed.data.clone();
            match change {
                0 => data.1.push(data.1[0].clone()),
                1 => data.1[0].period = Some(0),
                2 => data.1[0].orbit += 10,
                _ => data.1[0].copy = Some(0),
            }
            let mut bytes = PROCEDURE_MAGIC.to_vec();
            bytes.extend(serde_json::to_vec(&data).unwrap());
            assert!(Procedure::from_canonical(bytes).is_err());
        }
    }

    fn saved_procedure(trace: &LoopTrace, births: &BirthWitness, game: &Game) -> Vec<u8> {
        Procedure::from_canonical(procedure(trace, births))
            .unwrap()
            .saved(births, trace, game, &DecisionState::default(), None)
            .unwrap()
    }

    #[test]
    fn history_roundtrip_keeps_trace_and_retained_field_evidence_only() {
        let (trace, mut births) = fresh_trace(0, 2, true, 2, false);
        let mut current = game("T-SAME", 9);
        let body = current.players[0].battle[0].stack[0].card.clone();
        births.record_field(50, &body);
        births.record_field(51, &body);
        current.ensure_next_iid(52);
        let mut pending = pending_transition(&current, 9, 0).pending.unwrap();
        pending.iid = Some(50);
        current.pending.push(pending);
        let saved = saved_procedure(&trace, &births, &current);
        let record = StoppedRecord::read(&saved).unwrap();
        assert!(record.evidence.fields.contains_key(&7));
        assert!(record.evidence.fields.contains_key(&8));
        assert!(record.evidence.fields.contains_key(&9));
        assert!(record.evidence.fields.contains_key(&50));
        assert!(!record.evidence.fields.contains_key(&51));
        current.stopped_loops.insert(saved.clone());
        let restored: Game =
            serde_json::from_slice(&serde_json::to_vec(&current).unwrap()).unwrap();
        let registry = crate::Registry::new(vec![]);
        let mut restored = restored;
        let sim = super::super::Sim::new(&mut restored, &registry, &[]);
        assert_eq!(
            sim.loop_births.field(50).unwrap(),
            births.field(50).unwrap()
        );
        let candidate = Procedure::from_canonical(procedure(&trace, &births)).unwrap();
        assert_eq!(
            candidate.check_history(&sim.game.stopped_loops, None),
            HistoryMatch::Stopped
        );
        let mut less_evidence = StoppedRecord::read(&saved).unwrap();
        less_evidence.evidence = BirthEvidence::default();
        let mut other = RECORD_MAGIC.to_vec();
        other.extend(serde_json::to_vec(&less_evidence).unwrap());
        assert_eq!(
            candidate.check_history(&BTreeSet::from([other]), None),
            HistoryMatch::Stopped
        );
    }

    #[test]
    fn conflicting_restored_births_never_overwrite_each_other() {
        let (trace, births) = fresh_trace(0, 2, true, 2, false);
        let mut current = game("T-SAME", 9);
        current.players[0].hand.push("T-OTHER".into());
        current.ensure_card_ids();
        let saved = saved_procedure(&trace, &births, &current);
        let mut conflicting = StoppedRecord::read(&saved).unwrap();
        conflicting.evidence.fields.insert(
            7,
            FieldBirth {
                body: current.players[0].hand[0].identity.cid,
            },
        );
        let mut conflict = RECORD_MAGIC.to_vec();
        conflict.extend(serde_json::to_vec(&conflicting).unwrap());
        current.stopped_loops.extend([saved, conflict]);
        let mut restored = BirthWitness::from_game(&current);
        assert!(restored.field(7).is_err());
        assert!(restored.field(8).unwrap().is_some());
        restored.record_field(7, &current.players[0].battle[0].stack[0].card);
        assert!(restored.field(7).is_err());
        let token = current.players[0].hand[0].clone();
        restored.record_token(&token, 0);
        restored.record_token(&token, 1);
        assert!(restored.token(token.identity.cid).is_err());
    }

    #[test]
    fn old_or_unknown_history_cannot_be_treated_as_fresh() {
        let (trace, births) = fresh_trace(0, 2, true, 2, false);
        let candidate = Procedure::from_canonical(procedure(&trace, &births)).unwrap();
        let mut legacy = candidate.data.0.clone();
        legacy.rotate_left(1);
        legacy.extend(legacy.clone());
        let legacy = serde_json::to_vec(&legacy).unwrap();
        assert_eq!(
            candidate.check_history(&BTreeSet::from([legacy.clone()]), None),
            HistoryMatch::Unknown
        );
        assert_eq!(
            candidate.check_history(&BTreeSet::from([legacy.clone()]), Some(&legacy)),
            HistoryMatch::Unknown
        );
        let mut different = candidate.data.0.clone();
        different[0].answers.push(crate::Answer::Bool(false));
        assert_eq!(
            candidate.check_history(
                &BTreeSet::from([serde_json::to_vec(&different).unwrap()]),
                None
            ),
            HistoryMatch::Fresh
        );
        for bytes in [
            b"DIGIMON-LOOP-RECORD\0\x03future".to_vec(),
            b"broken".to_vec(),
            b"[]".to_vec(),
        ] {
            assert_eq!(
                candidate.check_history(&BTreeSet::from([bytes]), None),
                HistoryMatch::Unknown
            );
        }
    }
    #[test]
    fn a_known_different_physical_copy_is_not_blocked_by_an_unknown_field_birth() {
        let current = game("T-SAME", 7);
        let births = BirthWitness::default();
        let mut trace = LoopTrace::start(snapshot(&current, &births).unwrap()).unwrap();
        trace
            .append(
                pending_transition(&current, 7, 0),
                snapshot(&current, &births).unwrap(),
            )
            .unwrap();
        let candidate = trace.procedure(&births).unwrap();
        let mut other = candidate.data.clone();
        for name in &mut other.1 {
            if let ReferenceClass::PhysicalCopy(cid) = &mut name.class {
                *cid = 99;
            }
        }
        let mut canonical = PROCEDURE_MAGIC.to_vec();
        canonical.extend(serde_json::to_vec(&other).unwrap());
        let previous = Procedure::from_canonical(canonical).unwrap();
        let record = StoppedRecord {
            canonical: String::from_utf8(previous.canonical).unwrap(),
            evidence: BirthEvidence::default(),
        };
        let mut bytes = RECORD_MAGIC.to_vec();
        bytes.extend(serde_json::to_vec(&record).unwrap());
        assert_eq!(
            candidate.check_history(&BTreeSet::from([bytes]), None),
            HistoryMatch::Fresh
        );

        let mut other = current.clone();
        other.players[0].battle[0].stack[0].card.identity.cid = Cid(99);
        let legacy = serde_json::to_vec(&vec![pending_transition(&other, 7, 0)]).unwrap();
        assert_eq!(
            candidate.check_history(&BTreeSet::from([legacy]), None),
            HistoryMatch::Fresh
        );
    }
    fn stable_history_trace(with_lifetimes: bool) -> (LoopTrace, BirthWitness) {
        let mut game = game("T-SAME", 7);
        game.players[0].battle[0].stack[0].card.identity.generation = 10;
        let births = BirthWitness::default();
        let mut trace = LoopTrace::start(snapshot(&game, &births).unwrap()).unwrap();
        for index in 0..2 {
            let mut transition = pending_transition(&game, 7, index);
            if !with_lifetimes {
                let pending = transition.pending.as_mut().unwrap();
                pending.origin = None;
                pending.event = crate::Event::PhaseStarted(crate::Phase::Main);
            }
            game.players[0].battle[0].suspended = !game.players[0].battle[0].suspended;
            trace
                .append(transition, snapshot(&game, &births).unwrap())
                .unwrap();
        }
        (trace, births)
    }

    #[test]
    fn legacy_history_alias_collision_is_unknown_even_for_a_stable_candidate() {
        let (trace, births) = stable_history_trace(true);
        let candidate = trace.procedure(&births).unwrap();
        let legacy = trace.legacy_identity().unwrap();
        let reference = |generation| CardRefId {
            cid: Cid(1),
            generation,
        };
        let mut rolling = trace
            .transitions
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        for (index, step) in rolling.iter_mut().enumerate() {
            step.pending.as_mut().unwrap().origin =
                Some(EffectOrigin::Card(reference(index as u64)));
        }
        let old = super::super::loop_lifetimes::canonical_path(
            &rolling,
            &BTreeSet::from([reference(0), reference(1)]),
            &BTreeSet::from([reference(1), reference(2)]),
        )
        .unwrap();
        assert_eq!(
            old, legacy,
            "v0 collapsed the two distinct lifetime references"
        );
        assert_eq!(
            candidate.check_history(&BTreeSet::from([old]), Some(&legacy)),
            HistoryMatch::Unknown
        );
    }

    #[test]
    fn legacy_history_without_lifetime_references_keeps_exact_restart_protection() {
        let (trace, births) = stable_history_trace(false);
        let candidate = trace.procedure(&births).unwrap();
        let legacy = trace.legacy_identity().unwrap();
        assert_eq!(
            candidate.check_history(&BTreeSet::from([legacy.clone()]), Some(&legacy)),
            HistoryMatch::Stopped
        );
    }
    #[test]
    fn an_operation_hidden_read_rollback_discards_allocated_birth_evidence() {
        let mut game = Game::new();
        game.players[0]
            .security
            .push(crate::SecCard::down("T-HIDDEN".into()));
        let registry = crate::Registry::new(vec![]);
        let mut sim = super::super::Sim::new(&mut game, &registry, &[]);
        let execution = sim.loop_execution.begin();
        let next_iid = sim.game.next_iid;
        let next_cid = sim.game.next_cid;
        sim.used = 1;
        sim.probe = Some(super::super::ProbeRun::new(0, 0));
        let result = sim.apply_sequence_with(
            vec![crate::Op::Draw { player: 0, n: 0 }],
            None,
            0,
            0,
            |sim, _| {
                let token = sim.game.allocate_generated_card("T-TOKEN".into());
                sim.loop_births.record_token(&token, 0);
                assert_eq!(sim.allocate_instance_id(&token), Some(next_iid));
                let read = sim.probe_scan_card(crate::state::ZoneId::Security(0), 0);
                sim.finish_op_query(read)?;
                Ok(crate::OpReport::Took)
            },
        );
        assert!(result.is_err());
        assert_eq!(sim.game.next_iid, next_iid);
        assert_eq!(sim.game.next_cid, next_cid);
        assert!(sim.loop_births.tokens.is_empty());
        assert!(execution.finish().unwrap().is_empty());
        assert!(sim.loop_births.fields.is_empty());
    }
}
