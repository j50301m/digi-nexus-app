//! Validated answers and replay-local authority for declining optional processing.
use super::information::{Information, Recipients};
use crate::{Answer, CardRefId, Game, Pid, PrivateEvent, ZoneId};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::internals) struct DecisionScope(Option<(Pid, u64)>);
impl DecisionScope {
    pub(in crate::internals) fn pending(actor: Pid, sequence: u64) -> Self {
        Self(Some((actor, sequence)))
    }
}

#[derive(Clone, Default, serde::Serialize)]
pub(in crate::internals) struct DecisionState {
    #[serde(skip)]
    questions: Cell<usize>,
    #[serde(skip)]
    manual_questions: Cell<usize>,
    #[serde(skip)]
    choices: RefCell<BTreeMap<usize, Pid>>,
    declined: RefCell<BTreeSet<(Pid, u64)>>,
    pub information: Information,
    #[serde(skip)]
    inspections: RefCell<Vec<PrivateEvent>>,
    unordered_answers: RefCell<BTreeSet<usize>>,
    #[serde(skip)]
    authorized_card_uses: RefCell<Vec<(Option<usize>, ZoneId, CardRefId)>>,
}
impl DecisionState {
    pub(in crate::internals) fn authorize_card_use(
        &self,
        run: Option<usize>,
        zone: ZoneId,
        card: CardRefId,
    ) {
        let mut authorized = self.authorized_card_uses.borrow_mut();
        if !authorized.contains(&(run, zone, card)) {
            authorized.push((run, zone, card));
        }
    }

    pub(in crate::internals) fn can_use_card(
        &self,
        run: Option<usize>,
        zone: ZoneId,
        card: CardRefId,
    ) -> bool {
        self.authorized_card_uses
            .borrow()
            .contains(&(run, zone, card))
    }

    pub(in crate::internals) fn question_count(&self) -> usize {
        self.questions.get()
    }
    pub(in crate::internals) fn manual_question_count(&self) -> usize {
        self.manual_questions.get()
    }

    pub(in crate::internals) fn loop_choices(&self, start: usize, end: usize) -> Vec<(usize, Pid)> {
        self.choices
            .borrow()
            .range(start..end)
            .map(|(&cursor, &chooser)| (cursor, chooser))
            .collect()
    }
    pub(in crate::internals) fn loop_choosers(&self, start: usize, end: usize) -> BTreeSet<Pid> {
        self.choices
            .borrow()
            .range(start..end)
            .map(|(_, &chooser)| chooser)
            .collect()
    }

    pub(in crate::internals) fn checkpoint(
        &self,
        cursor: usize,
        pending: &[(Pid, u64, u64)],
    ) -> Self {
        let state = self.clone();
        state.authorized_card_uses.borrow_mut().clear();
        // No active payment crosses a loop checkpoint; only future tape positions can be queried.
        state
            .unordered_answers
            .borrow_mut()
            .retain(|&index| index >= cursor);
        *state.declined.borrow_mut() = self
            .declined
            .borrow()
            .iter()
            .filter_map(|&(player, sequence)| {
                pending.iter().find_map(|&(owner, old, new)| {
                    (owner == player && old == sequence).then_some((player, new))
                })
            })
            .collect();
        state
    }

    pub(in crate::internals) fn retire_generated_answers(&self, cursor: usize) {
        self.choices.borrow_mut().retain(|&index, _| index < cursor);
        self.unordered_answers
            .borrow_mut()
            .retain(|&index| index < cursor);
    }

    pub(in crate::internals) fn record_inspection(&self, event: PrivateEvent) {
        self.inspections.borrow_mut().push(event);
    }
    pub(in crate::internals) fn take_inspections(&self) -> Vec<PrivateEvent> {
        std::mem::take(&mut *self.inspections.borrow_mut())
    }
    pub(in crate::internals) fn mark_unordered(&self, cursor: usize) {
        self.unordered_answers.borrow_mut().insert(cursor);
    }
    pub(in crate::internals) fn is_unordered(&self, cursor: usize) -> bool {
        self.unordered_answers.borrow().contains(&cursor)
    }

    pub(in crate::internals) fn disclose(
        &self,
        game: &Game,
        zone: ZoneId,
        indices: &[usize],
        recipients: Recipients,
    ) {
        let acquired = self.information.deliver(game, zone, indices, recipients);
        for recipient in 0..2 {
            if acquired & (1 << recipient) != 0 {
                self.acquired(recipient);
            }
        }
    }
    pub(in crate::internals) fn covers(&self, scope: DecisionScope, chooser: Pid) -> bool {
        scope
            .0
            .is_some_and(|key| key.0 == chooser && self.declined.borrow().contains(&key))
    }
    pub(in crate::internals) fn cover(&self, actor: Pid, sequences: &[u64]) {
        self.declined
            .borrow_mut()
            .extend(sequences.iter().map(|&s| (actor, s)));
    }
    pub(in crate::internals) fn status(&self, actor: Pid, sequences: &[u64]) -> (bool, bool) {
        let declined = self.declined.borrow();
        (
            sequences.iter().any(|&s| declined.contains(&(actor, s))),
            sequences.iter().any(|&s| !declined.contains(&(actor, s))),
        )
    }
    pub(in crate::internals) fn finish(&self, scope: DecisionScope) {
        if let Some(key) = scope.0 {
            self.declined.borrow_mut().remove(&key);
        }
    }
    pub(in crate::internals) fn acquired(&self, recipient: Pid) {
        self.declined
            .borrow_mut()
            .retain(|&(actor, _)| actor != recipient);
    }
}

pub(in crate::internals) struct AnswerPolicy {
    pub chooser: Pid,
    pub scope: DecisionScope,
    /// A semantic refusal supplied by this question, validated like a real answer.
    pub decline: Option<Answer>,
    /// A forced answer or one-use activation confirmation, independent of the tape.
    pub automatic: Option<Answer>,
}

/// Invalid input stays at the pause cursor. Engine discards that unconsumed suffix
/// before accepting a correction; a later question's answer cannot be swallowed.
pub(in crate::internals) fn read<T>(
    answers: &[Answer],
    cursor: &mut usize,
    state: Option<&DecisionState>,
    policy: AnswerPolicy,
    mut parse: impl FnMut(&Answer) -> Option<T>,
) -> Option<T> {
    if let Some(state) = state {
        state.questions.set(state.questions.get().saturating_add(1));
    }
    if state.is_some_and(|s| s.covers(policy.scope, policy.chooser))
        && let Some(answer) = policy.decline.as_ref()
        && let Some(value) = parse(answer)
    {
        return Some(value);
    }
    if let Some(answer) = policy.automatic.as_ref()
        && let Some(value) = parse(answer)
    {
        return Some(value);
    }
    if let Some(state) = state {
        state
            .manual_questions
            .set(state.manual_questions.get().saturating_add(1));
    }
    let value = parse(answers.get(*cursor)?)?;
    if let Some(state) = state {
        state.choices.borrow_mut().insert(*cursor, policy.chooser);
    }
    *cursor += 1;
    Some(value)
}

impl crate::internals::loop_references::LoopReferences for DecisionState {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            questions: _,
            manual_questions: _,
            choices: _,
            declined: _,
            information,
            inspections: _,
            unordered_answers: _,
            authorized_card_uses: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(information, mapper)
    }
}
