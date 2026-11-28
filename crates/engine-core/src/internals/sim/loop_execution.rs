//! Scoped execution evidence is observed only after a whole processing step completes.

use crate::internals::card_instance::Cid;
use crate::internals::loop_references::{LoopMapper, LoopReferences, Uncertified};
use crate::internals::reference::ReferenceMapper;
use crate::{CardRefId, Iid, Op, RuntimeIdentities};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const MAX_BYTES: usize = 64 * 1024 * 1024;
pub(super) const MAX_FACTS: usize = 65_536;
const MAX_SCOPES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum FactReference {
    Instance(Iid),
    Card(CardRefId),
    Grant(u64),
    Attack(u64),
    Reveal(usize),
}

impl LoopReferences for FactReference {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        match self {
            Self::Instance(id) => *id = mapper.instance(*id)?,
            Self::Card(id) => *id = mapper.card(*id)?,
            Self::Grant(id) => *id = mapper.grant(*id)?,
            Self::Attack(id) => *id = mapper.attack(*id)?,
            Self::Reveal(id) => *id = mapper.reveal(*id)?,
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum FactKind {
    RuleTargets,
    Program,
    Keyword,
    Operation,
    OperationResult,
    Replacement,
    PreventionResult,
    ZoneDeparture,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExecutionFact {
    kind: FactKind,
    shape: Vec<u8>,
    references: Vec<FactReference>,
}

impl LoopReferences for ExecutionFact {
    fn map_loop_references<M: LoopMapper>(&mut self, mapper: &mut M) -> Result<(), Uncertified> {
        self.references.map_loop_references(mapper)
    }
}

impl ExecutionFact {
    pub(super) fn build(
        kind: FactKind,
        make: impl FnOnce(&mut ErasedReferences) -> Result<serde_json::Value, Uncertified>,
    ) -> Result<Self, Uncertified> {
        let mut references = ErasedReferences::default();
        let value = make(&mut references)?;
        Ok(Self {
            kind,
            shape: serde_json::to_vec(&value).map_err(|_| Uncertified)?,
            references: references.references,
        })
    }

    pub(super) fn from_value<T: Clone + serde::Serialize + LoopReferences>(
        kind: FactKind,
        value: &T,
    ) -> Result<Self, Uncertified> {
        let mut value = value.clone();
        let mut references = ErasedReferences::default();
        value.map_loop_references(&mut references)?;
        Ok(Self {
            kind,
            shape: serde_json::to_vec(&value).map_err(|_| Uncertified)?,
            references: references.references,
        })
    }

    pub(super) fn operation(
        game: &crate::Game,
        operation: &Op,
        source: Option<super::EffectSource<'_>>,
        controller: crate::Pid,
    ) -> Result<Self, Uncertified> {
        let mut mapper = ErasedReferences {
            references: Vec::new(),
            board: Some((game, controller)),
        };
        let value = operation.clone().map_references(&mut mapper)?;
        let value = serde_json::json!({ "operation": value, "source": source.map(|source| source.loop_value(&mut mapper)).transpose()?, "controller": controller });
        Ok(Self {
            kind: FactKind::Operation,
            shape: serde_json::to_vec(&value).map_err(|_| Uncertified)?,
            references: mapper.references,
        })
    }

    pub(super) fn result(report: &crate::OpReport) -> Result<Self, Uncertified> {
        let mut references = ErasedReferences::default();
        let value = report.clone().map_references(&mut references)?;
        Ok(Self {
            kind: FactKind::OperationResult,
            shape: serde_json::to_vec(&value.loop_value()).map_err(|_| Uncertified)?,
            references: references.references,
        })
    }
}

#[derive(Default)]
pub(super) struct ErasedReferences<'a> {
    references: Vec<FactReference>,
    board: Option<(&'a crate::Game, crate::Pid)>,
}

impl ReferenceMapper<RuntimeIdentities, RuntimeIdentities> for ErasedReferences<'_> {
    type Error = Uncertified;
    fn zone_position(
        &mut self,
        player: Option<crate::Pid>,
        zone: crate::Zone,
        index: usize,
    ) -> Result<usize, Uncertified> {
        let (game, controller) = self.board.ok_or(Uncertified)?;
        let player = player.unwrap_or(controller);
        let zone = match zone {
            crate::Zone::Hand => crate::state::ZoneId::Hand(player),
            crate::Zone::Trash => crate::state::ZoneId::Trash(player),
            crate::Zone::DeckTop | crate::Zone::DeckBottom => crate::state::ZoneId::Deck(player),
            crate::Zone::Security => crate::state::ZoneId::Security(player),
            crate::Zone::EggDeck => crate::state::ZoneId::EggDeck(player),
            crate::Zone::Breeding | crate::Zone::BattleArea => return Err(Uncertified),
        };
        self.card(super::zone_exit::card_ref_at(game, zone, index).ok_or(Uncertified)?)?;
        Ok(0)
    }
    fn zone_positions(
        &mut self,
        player: Option<crate::Pid>,
        zone: crate::Zone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Uncertified> {
        indices
            .into_iter()
            .map(|index| self.zone_position(player, zone, index))
            .collect()
    }
    fn card_zone_positions(
        &mut self,
        player: crate::Pid,
        zone: crate::CardZone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Uncertified> {
        let zone = match zone {
            crate::CardZone::Hand => crate::Zone::Hand,
            crate::CardZone::Trash => crate::Zone::Trash,
            crate::CardZone::Security => crate::Zone::Security,
            crate::CardZone::Deck => crate::Zone::DeckTop,
            _ => return Err(Uncertified),
        };
        self.zone_positions(Some(player), zone, indices)
    }
    fn host_zone_position(
        &mut self,
        host: &Iid,
        zone: crate::Zone,
        index: usize,
    ) -> Result<usize, Uncertified> {
        let (game, _) = self.board.ok_or(Uncertified)?;
        let (owner, _, _) = crate::state::find_field_instance(game, *host).ok_or(Uncertified)?;
        self.zone_position(Some(owner), zone, index)
    }
    fn host_zone_positions(
        &mut self,
        host: &Iid,
        zone: crate::Zone,
        indices: Vec<usize>,
    ) -> Result<Vec<usize>, Uncertified> {
        indices
            .into_iter()
            .map(|index| self.host_zone_position(host, zone, index))
            .collect()
    }
    fn under_position(
        &mut self,
        host: &Iid,
        pile: crate::state::UnderPile,
        index: usize,
    ) -> Result<usize, Uncertified> {
        let (game, _) = self.board.ok_or(Uncertified)?;
        self.card(
            super::zone_exit::card_ref_at(game, crate::state::ZoneId::Under(*host, pile), index)
                .ok_or(Uncertified)?,
        )?;
        Ok(0)
    }
    fn reveal_position(&mut self, batch: &usize, index: usize) -> Result<usize, Uncertified> {
        let (game, _) = self.board.ok_or(Uncertified)?;
        let batch = batch
            .checked_sub(game.owned_reveal_base)
            .ok_or(Uncertified)?;
        let reference = game
            .owned_reveals
            .get(batch)
            .and_then(Option::as_ref)
            .and_then(|reveal| reveal.slots.get(index))
            .and_then(Option::as_ref)
            .map(|card| card.identity)
            .ok_or(Uncertified)?;
        self.card(reference)?;
        Ok(0)
    }
    fn reveal_offsets(
        &mut self,
        batch: &usize,
        offsets: Vec<crate::DeckOffset>,
    ) -> Result<Vec<crate::DeckOffset>, Uncertified> {
        offsets
            .into_iter()
            .map(|offset| Ok(crate::DeckOffset(self.reveal_position(batch, offset.0)?)))
            .collect()
    }
    fn position_hint(&mut self, _: usize) -> Result<usize, Uncertified> {
        Ok(0)
    }
    fn selected_position(
        &mut self,
        host: &Iid,
        reference: &Option<CardRefId>,
        position: usize,
    ) -> Result<usize, Uncertified> {
        if reference.is_none() {
            self.under_position(host, crate::state::UnderPile::Stack, position)?;
        }
        Ok(0)
    }
    fn unproven_position(&mut self, _: usize) -> Result<usize, Uncertified> {
        Err(Uncertified)
    }
    fn instance(&mut self, id: Iid) -> Result<Iid, Uncertified> {
        self.references.push(FactReference::Instance(id));
        Ok(0)
    }
    fn card(&mut self, id: CardRefId) -> Result<CardRefId, Uncertified> {
        self.references.push(FactReference::Card(id));
        Ok(CardRefId {
            cid: Cid(0),
            generation: 0,
        })
    }
    fn attack(&mut self, id: u64) -> Result<u64, Uncertified> {
        self.references.push(FactReference::Attack(id));
        Ok(0)
    }
    fn reveal(&mut self, id: usize) -> Result<usize, Uncertified> {
        self.references.push(FactReference::Reveal(id));
        Ok(0)
    }
    fn executable(&mut self) -> Result<(), Uncertified> {
        Err(Uncertified)
    }
}
impl LoopMapper for ErasedReferences<'_> {
    fn grant(&mut self, id: u64) -> Result<u64, Uncertified> {
        self.references.push(FactReference::Grant(id));
        Ok(0)
    }
}

#[derive(Default)]
struct JournalState {
    next: u64,
    scopes: Vec<Scope>,
}

struct Scope {
    id: u64,
    facts: Vec<ExecutionFact>,
    bytes: usize,
    failed: bool,
}

#[derive(Default)]
struct Storage {
    state: RefCell<JournalState>,
    poisoned: Cell<bool>,
}

#[derive(Default)]
pub(super) struct ExecutionJournal {
    storage: Rc<Storage>,
}

pub(super) struct ExecutionCapture {
    storage: Rc<Storage>,
    id: Option<u64>,
    finished: bool,
}

pub(super) struct JournalMark {
    scopes: Vec<(u64, usize, usize, bool)>,
}

impl ExecutionJournal {
    pub(super) fn begin(&self) -> ExecutionCapture {
        let id = match self.storage.state.try_borrow_mut() {
            Ok(mut state) if state.scopes.len() < MAX_SCOPES => match state.next.checked_add(1) {
                Some(next) => {
                    state.next = next;
                    state.scopes.push(Scope {
                        id: next,
                        facts: Vec::new(),
                        bytes: 0,
                        failed: false,
                    });
                    Some(next)
                }
                None => {
                    self.storage.poisoned.set(true);
                    None
                }
            },
            _ => {
                self.storage.poisoned.set(true);
                None
            }
        };
        ExecutionCapture {
            storage: Rc::clone(&self.storage),
            id,
            finished: false,
        }
    }

    pub(super) fn record(&self, make: impl FnOnce() -> Result<ExecutionFact, Uncertified>) {
        match self.storage.state.try_borrow() {
            Ok(state) if state.scopes.is_empty() => return,
            Ok(_) => {}
            Err(_) => {
                self.storage.poisoned.set(true);
                return;
            }
        }
        let fact = make().and_then(|fact| {
            let bytes = serde_json::to_vec(&fact).map_err(|_| Uncertified)?.len();
            Ok((fact, bytes))
        });
        let Ok(mut state) = self.storage.state.try_borrow_mut() else {
            self.storage.poisoned.set(true);
            return;
        };
        for scope in &mut state.scopes {
            if scope.failed {
                continue;
            }
            let Ok((fact, bytes)) = &fact else {
                scope.failed = true;
                continue;
            };
            let total = scope.bytes.checked_add(*bytes);
            if total.is_none_or(|bytes| bytes > MAX_BYTES) || scope.facts.len() >= MAX_FACTS {
                scope.failed = true;
                continue;
            }
            scope.bytes = total.unwrap_or(MAX_BYTES);
            scope.facts.push(fact.clone());
        }
    }

    pub(super) fn append(&self, facts: Result<Vec<ExecutionFact>, Uncertified>) {
        match facts {
            Ok(facts) => {
                for fact in facts {
                    self.record(|| Ok(fact));
                }
            }
            Err(error) => self.record(|| Err(error)),
        }
    }

    pub(super) fn checkpoint(&self) -> JournalMark {
        match self.storage.state.try_borrow() {
            Ok(state) => JournalMark {
                scopes: state
                    .scopes
                    .iter()
                    .map(|scope| (scope.id, scope.facts.len(), scope.bytes, scope.failed))
                    .collect(),
            },
            Err(_) => {
                self.storage.poisoned.set(true);
                JournalMark { scopes: Vec::new() }
            }
        }
    }

    pub(super) fn rollback(&self, mark: JournalMark) {
        let Ok(mut state) = self.storage.state.try_borrow_mut() else {
            self.storage.poisoned.set(true);
            return;
        };
        if state.scopes.len() != mark.scopes.len()
            || state
                .scopes
                .iter()
                .zip(&mark.scopes)
                .any(|(scope, (id, length, _, _))| scope.id != *id || scope.facts.len() < *length)
        {
            self.storage.poisoned.set(true);
            return;
        }
        for (scope, (_, length, bytes, failed)) in state.scopes.iter_mut().zip(mark.scopes) {
            scope.facts.truncate(length);
            scope.bytes = bytes;
            scope.failed = failed;
        }
    }
}

impl ExecutionCapture {
    pub(super) fn finish(mut self) -> Result<Vec<ExecutionFact>, Uncertified> {
        self.finished = true;
        let id = self.id.ok_or(Uncertified)?;
        let mut state = self.storage.state.try_borrow_mut().map_err(|_| {
            self.storage.poisoned.set(true);
            Uncertified
        })?;
        if state.scopes.last().map(|scope| scope.id) != Some(id) {
            self.storage.poisoned.set(true);
            return Err(Uncertified);
        }
        let scope = state.scopes.pop().ok_or(Uncertified)?;
        if scope.failed || self.storage.poisoned.get() {
            Err(Uncertified)
        } else {
            Ok(scope.facts)
        }
    }
}

impl Drop for ExecutionCapture {
    fn drop(&mut self) {
        if self.finished || self.id.is_none() {
            return;
        }
        let Ok(mut state) = self.storage.state.try_borrow_mut() else {
            self.storage.poisoned.set(true);
            return;
        };
        if state.scopes.last().map(|scope| scope.id) == self.id {
            state.scopes.pop();
            for scope in &mut state.scopes {
                scope.failed = true;
            }
        } else {
            self.storage.poisoned.set(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suspend(id: Iid) -> ExecutionFact {
        ExecutionFact::operation(&crate::Game::new(), &Op::Suspend { iid: id }, None, 0).unwrap()
    }

    #[test]
    fn selected_card_positions_name_physical_copies_without_changing_live_operations() {
        let mut game = crate::Game::new();
        game.players[0].hand = vec!["T-SAME".into(), "T-SAME".into()];
        game.ensure_card_ids();
        let take = |index| Op::TrashFromHand {
            player: 0,
            indices: vec![index],
        };
        let first = ExecutionFact::operation(&game, &take(0), None, 1).unwrap();
        assert_ne!(
            first,
            ExecutionFact::operation(&game, &take(1), None, 1).unwrap()
        );
        game.players[0].hand.swap(0, 1);
        assert_eq!(
            first,
            ExecutionFact::operation(&game, &take(1), None, 1).unwrap()
        );
        let operation = take(1);
        let mut identities = crate::internals::loop_references::ReferenceGraph::default();
        assert_eq!(
            serde_json::to_vec(&operation).unwrap(),
            serde_json::to_vec(&operation.clone().map_references(&mut identities).unwrap())
                .unwrap()
        );
    }

    #[test]
    fn link_and_reveal_selection_capture_the_actual_card_in_the_selected_slot() {
        let mut game = crate::Game::new();
        let mut host = crate::Instance::new(7, vec!["T-HOST".into()]);
        host.links = vec!["T-SAME".into(), "T-SAME".into()];
        game.players[1].battle.push(host);
        game.ensure_next_iid(8);
        game.owned_reveals.push(Some(crate::state::OwnedReveal {
            requested: 2,
            root: None,
            player: 1,
            slots: vec![Some("T-SAME".into()), Some("T-SAME".into())],
            from_hand: false,
            security: None,
        }));
        game.ensure_card_ids();
        let link = |index| Op::TrashLinkAt { iid: 7, index };
        let first = ExecutionFact::operation(&game, &link(0), None, 0).unwrap();
        assert_ne!(
            first,
            ExecutionFact::operation(&game, &link(1), None, 0).unwrap()
        );
        game.players[1].battle[0].links.swap(0, 1);
        assert_eq!(
            first,
            ExecutionFact::operation(&game, &link(1), None, 0).unwrap()
        );
        let reveal = |index| Op::AddRevealedToHand {
            batch: crate::RevealBatch::new(0),
            offsets: vec![crate::DeckOffset(index)],
        };
        assert_ne!(
            ExecutionFact::operation(&game, &reveal(0), None, 0).unwrap(),
            ExecutionFact::operation(&game, &reveal(1), None, 0).unwrap()
        );
        assert!(ExecutionFact::operation(&game, &reveal(2), None, 0).is_err());
    }

    #[test]
    fn recorders_are_lazy_outside_a_capture_and_forks_do_not_share_storage() {
        let live = ExecutionJournal::default();
        live.record(|| panic!("inactive journal must not inspect execution"));
        let capture = live.begin();
        let fork = ExecutionJournal::default();
        let speculative = fork.begin();
        fork.record(|| Ok(suspend(5)));
        live.record(|| Ok(suspend(7)));
        assert_eq!(capture.finish().unwrap(), vec![suspend(7)]);
        assert_eq!(speculative.finish().unwrap(), vec![suspend(5)]);
    }

    #[test]
    fn nested_capture_keeps_outer_evidence_and_rollback_discards_a_failed_suffix() {
        let journal = ExecutionJournal::default();
        let outer = journal.begin();
        journal.record(|| Ok(suspend(1)));
        let inner = journal.begin();
        journal.record(|| Ok(suspend(2)));
        assert_eq!(inner.finish().unwrap(), vec![suspend(2)]);
        let mark = journal.checkpoint();
        journal.record(|| Err(Uncertified));
        journal.rollback(mark);
        journal.record(|| Ok(suspend(3)));
        assert_eq!(
            outer.finish().unwrap(),
            vec![suspend(1), suspend(2), suspend(3)]
        );
    }

    #[test]
    fn unfinished_nested_processing_cannot_leave_a_valid_outer_certificate() {
        let journal = ExecutionJournal::default();
        let outer = journal.begin();
        let inner = journal.begin();
        journal.record(|| Ok(suspend(2)));
        drop(inner);
        assert!(outer.finish().is_err());
    }

    #[test]
    fn capacity_failure_is_rolled_back_with_the_speculative_processing() {
        let journal = ExecutionJournal::default();
        let capture = journal.begin();
        journal.record(|| Ok(suspend(1)));
        let mark = journal.checkpoint();
        journal
            .storage
            .state
            .borrow_mut()
            .scopes
            .last_mut()
            .unwrap()
            .bytes = MAX_BYTES;
        journal.record(|| Ok(suspend(2)));
        assert!(journal.storage.state.borrow().scopes.last().unwrap().failed);
        journal.rollback(mark);
        journal.record(|| Ok(suspend(3)));
        assert_eq!(capture.finish().unwrap(), vec![suspend(1), suspend(3)]);
    }

    #[test]
    fn incomplete_unknown_and_out_of_order_captures_never_return_partial_proof() {
        let journal = ExecutionJournal::default();
        let incomplete = journal.begin();
        journal.record(|| Ok(suspend(1)));
        drop(incomplete);
        assert!(journal.begin().finish().unwrap().is_empty());
        let unknown = journal.begin();
        journal.record(|| Err(Uncertified));
        assert!(unknown.finish().is_err());
        let outer = journal.begin();
        let inner = journal.begin();
        assert!(outer.finish().is_err());
        assert!(inner.finish().is_err());
    }
}
