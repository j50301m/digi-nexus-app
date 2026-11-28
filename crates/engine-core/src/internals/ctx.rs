//! [`Ctx`] — the read-only context handed to an effect's `run`. Its `pick_*`
//! decision primitives return a recorded answer (replay) or raise [`NeedDecision`].

use crate::decision::gateway::{AnswerPolicy, DecisionScope, DecisionState};
use crate::decision::information::{KnownIdentity, Recipients};
use crate::*;
use std::cell::{Cell, RefCell};

mod budget_selection;
pub use budget_selection::{
    BudgetSource, BudgetSourceData, CardBudget, SelectedBudgetCard, SelectedBudgetCardData,
};

pub(crate) use crate::decision::prompt::catalog::engine_ctx::CHOSEN_TRASH_PICK;

pub(crate) use crate::decision::prompt::catalog::engine_ctx::DIGIBURST_TRASH_PICK;

/// The card a running box is printed on when that is NOT the actor's own face, plus WHICH
/// relation it is: an inherited box comes from a digivolution source (§15-3-1), a
/// `[Link Effect]` from a link card (§4-3-5) — the two are different zones and different
/// text boxes, so a single "inherited from" channel would mislabel one of them. Display only.
#[derive(Clone, Debug)]
pub(crate) struct PrintedOn {
    pub(in crate::internals) card: CardId,
    pub(in crate::internals) link: bool,
    pub(in crate::internals) invoked: bool,
}

impl PrintedOn {
    /// A borrowed printed Top box; this is not an inherited or link relation.
    pub(crate) fn invoked(card: CardId) -> Self {
        PrintedOn {
            card,
            link: false,
            invoked: true,
        }
    }

    /// A box printed on a DIGIVOLUTION SOURCE under the actor (§15-3-1).
    pub(crate) fn inherited(card: CardId) -> Self {
        PrintedOn {
            card,
            link: false,
            invoked: false,
        }
    }

    /// A `[Link Effect]` printed on one of the actor's LINK CARDS (§4-3-5).
    pub(crate) fn link(card: CardId) -> Self {
        PrintedOn {
            card,
            link: true,
            invoked: false,
        }
    }
}

/// One option of a [`Ctx::pick_from_faces_prompt`] list: a card the effect already holds, or a
/// FIELD INSTANCE whose current face the engine looks up. The second form exists so an effect can
/// offer a board card as a choice without holding its printed id.
#[derive(Clone)]
pub enum PickFaceData<I: crate::IdentityFamily> {
    Card(CardId),
    FieldTop(I::Instance),
}

pub type PickFace = PickFaceData<crate::RuntimeIdentities>;

/// Proposed link sources; only the chooser issues sources accepted by an under-card link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkCandidateData<I: crate::IdentityFamily> {
    Hand(usize),
    Trash(usize),
    OwnStack(usize),
    SourceStack { src: I::Instance, stack_idx: usize },
    Battle { iid: I::Instance },
}

pub type LinkCandidate = LinkCandidateData<crate::RuntimeIdentities>;

/// Read-only context handed to an effect's `run`. Queries state, never mutates —
/// `run` returns ops for the engine to apply. Its `pick_*` methods are how an
/// effect asks the player a question: they return the recorded answer (replay) or
/// raise [`NeedDecision`] (pause).
#[derive(Clone)]
pub struct Ctx<'a> {
    rules_source: Option<crate::sim::EffectSource<'a>>,
    effect_ref: Option<EffectRef>,
    view: EffectContextView<'a>,
    actor_iid: Option<Iid>,
    /// The card to display as the asking effect's source — ALREADY RESOLVED by the engine
    /// (see `Sim::run_display_source`): an ordinary Top box retains its printed card across
    /// top changes; inherited, link, granted and invoked boxes keep their actor/donor relation.
    /// An off-field effect names its explicit card. Display only; never affects rules.
    source: Option<CardId>,
    engine_event: Event,
    /// The running effect's own timing (its `When`) — the accurate source for the
    /// prompt's display timing, since the trigger `event` can be a placeholder (a
    /// `[Main]` activation carries `Event::Played`, which would otherwise read as OnPlay).
    when: When,
    /// Set when the running box is printed on a card OTHER than the actor's face: the
    /// digivolution source of an inherited box, or the link card of a `[Link Effect]`.
    /// `None` for a top/printed effect. Display only.
    printed_on: Option<PrintedOn>,
    /// N9b (ST22-10): set when this run is a SECURITY-ZONE responder (a face-up security
    /// card's `When::WouldLeave` + `ActiveAt::Security` immediate) — the card's own
    /// `(owner, security index)`, threaded explicitly by the poll site so the `run` can
    /// self-reference (e.g. pay "by trashing this card" via `Op::TrashThisSecurityCardAt`).
    /// `None` for every other run.
    security_slot: Option<(Pid, usize)>,
    /// M7 (BT9-029/042/054): set when this run is a `[Hand][Main]` activation — the
    /// activating card's own index in the controller's hand, threaded explicitly by
    /// `Sim::activate_hand_main` so the `run` can place THE activating card (the §15-14 "this card")
    /// without a fragile name lookup. `None` for every other run.
    activating_hand_idx: Option<usize>,
    deletion_source: Option<crate::state::ZoneAnchor>,
    /// One-use activation confirmation supplied by the selected row or declared action.
    /// Batch decline authority is separate and survives required answers until information
    /// acquisition revokes it or the pending finishes.
    gate_preanswer: Cell<Option<bool>>,
    decisions: Option<&'a DecisionState>,
    decision_scope: DecisionScope,
    answers: &'a [Answer],
    used: Cell<usize>,
    /// Deck positions this run's earlier reveal picks have already consumed, so a later
    /// pause can say "you took that one" instead of the untrue "does not qualify" — in BT19-017's
    /// second pick the copy just taken qualifies perfectly well, it is simply gone.
    ///
    /// This is a replay accumulator of the same kind as `used` above, not ambient state: it is
    /// rebuilt from nothing on every re-run, lives only for this one effect, and is written to
    /// exactly one display-only field. **Rules logic must never read it.** The moment a candidate
    /// filter or a cost wants to know what is in here, this design is wrong and the card should be
    /// passing the exclusion explicitly instead.
    taken_reveal_offsets: RefCell<Vec<DeckOffset>>,
    /// The answer cursor at run start — [`ActivationCtx::activation_gate`] honours a pre-answer only
    /// while `used` still equals this (no earlier question consumed an answer), so a
    /// mid-effect gate (a sub-choice after a real pick) can never swallow a picker
    /// pre-answer meant for the run's ACTIVATION decision.
    used_start: usize,
    selection_offer: Option<usize>,
    read_root: Option<usize>,
}

/// Read-only authority and observations for the currently executing effect.
#[derive(Clone)]
pub struct EffectContextView<'a> {
    pub game: CardBoard<'a>,
    pub registry: CardReader<'a>,
    pub self_iid: Option<InstanceRef>,
    pub controller: Pid,
    pub event: CardEvent,
}

impl<'a> std::ops::Deref for Ctx<'a> {
    type Target = EffectContextView<'a>;

    fn deref(&self) -> &Self::Target {
        &self.view
    }
}

/// Initial effect invocation. A continuation receives only [`Ctx`].
///
/// ```compile_fail
/// use engine_core::{Ctx, PromptRef};
/// fn restart(ctx: &Ctx<'_>, prompt: &PromptRef) {
///     let _ = ctx.activation_gate(prompt);
/// }
/// ```
///
/// ```
/// use engine_core::{ActivationCtx, Ctx, PromptRef};
/// fn start(ctx: &ActivationCtx<'_>, prompt: &PromptRef) {
///     let _ = ctx.activation_gate(prompt);
/// }
/// fn optional_step(ctx: &Ctx<'_>, prompt: &PromptRef) {
///     let _ = ctx.pick_yesno_prompt(prompt);
/// }
/// ```
pub struct ActivationCtx<'a> {
    context: Ctx<'a>,
}

/// Capability issued only for the incoming card, subject to its printed origin constraint.
pub struct IncomingDigivolutionCtx<'a, 'g> {
    context: &'a ActivationCtx<'g>,
}

impl<'a, 'g> IncomingDigivolutionCtx<'a, 'g> {
    pub(in crate::internals) fn new(
        context: &'a ActivationCtx<'g>,
        required_origin: Option<DigivolveOrigin>,
    ) -> Option<Self> {
        let Event::WouldDigivolve { into, origin, .. } = &context.engine_event else {
            return None;
        };
        (required_origin.is_none_or(|required| required == *origin)
            && context.self_iid.is_none()
            && context.source.as_deref() == Some(into.as_str()))
        .then_some(Self { context })
    }
}

impl<'g> std::ops::Deref for IncomingDigivolutionCtx<'_, 'g> {
    type Target = ActivationCtx<'g>;

    fn deref(&self) -> &Self::Target {
        self.context
    }
}

impl<'a> std::ops::Deref for ActivationCtx<'a> {
    type Target = Ctx<'a>;

    fn deref(&self) -> &Self::Target {
        &self.context
    }
}

impl<'a> ActivationCtx<'a> {
    pub(in crate::internals) fn new(context: Ctx<'a>) -> Self {
        Self { context }
    }

    /// [`Ctx::pick_yesno_from_revealed_prompt`] for the §15-4-3 ACTIVATION gate — the yes/no whose
    /// "no" aborts the whole run, which the pending-effect picker may pre-answer.
    pub fn activation_gate_from_revealed(
        &self,
        revealed: &[RevealedCard],
        prompt: &PromptRef,
    ) -> Result<bool, NeedDecision> {
        self.with_revealed(revealed, self.activation_gate(prompt))
    }

    /// Choose the initial processing, honoring an activation already declared in a menu.
    pub fn activate_selection<T>(
        &self,
        prompt: &PromptRef,
        select: impl FnOnce(&Ctx<'_>) -> Result<T, NeedDecision>,
    ) -> Result<Option<T>, NeedDecision> {
        self.activate_selection_with(prompt, (), |ctx, ()| select(ctx))
            .map(SelectionResult::selected)
    }

    pub(in crate::internals) fn activate_selection_with<T, D>(
        &self,
        prompt: &PromptRef,
        input: D,
        select: impl FnOnce(&Ctx<'_>, D) -> Result<T, NeedDecision>,
    ) -> Result<SelectionResult<T, D>, NeedDecision> {
        if self.cursor() == self.used_start {
            match self.gate_preanswer.take() {
                Some(false) => return Ok(SelectionResult::Declined(input)),
                Some(true) => return select(self, input).map(SelectionResult::Selected),
                None => {}
            }
        }
        self.context
            .offer_selection_with(PickIntent::MayActivate, prompt, input, select)
    }

    /// Confirm the initial activation, honoring the pending-effect selection.
    pub fn activation_gate(&self, prompt: &PromptRef) -> Result<bool, NeedDecision> {
        self.context.yesno(Some(prompt.text().clone()), true)
    }
}

pub(in crate::internals) enum SelectionResult<T, D> {
    Declined(D),
    Selected(T),
}

impl<T, D> SelectionResult<T, D> {
    fn selected(self) -> Option<T> {
        match self {
            Self::Declined(_) => None,
            Self::Selected(value) => Some(value),
        }
    }
}

/// What a pile pick sends beside its `options`, each list parallel to them: the face mask, the
/// host each option sits under, and the option's REAL slot in that host's pile. They are built
/// in one walk and read as one row, so they travel as one value.
#[derive(Default)]
struct PileTiles {
    name_keys: Vec<String>,
    untrashable: Vec<usize>,
    hidden: Vec<bool>,
    piles: Vec<Iid>,
    positions: Vec<usize>,
}

struct LinkSelectionCandidate {
    index: usize,
    source: LinkCardSource,
    card: CardId,
    zone: CardZone,
    location: Option<PickLocation>,
}

pub type UnderSelectionRole<'a> = (&'a PromptRef, fn(LiveCard<'_>) -> bool);

impl<'a> Ctx<'a> {
    pub(in crate::internals) fn runtime_board(&self) -> Board<'a> {
        self.game.runtime()
    }
    pub(in crate::internals) fn runtime_actor(&self) -> Option<Iid> {
        self.actor_iid
    }
    pub(in crate::internals) fn instance_key(&self, reference: &InstanceRef) -> Option<Iid> {
        self.runtime_board()
            .resolve_reference::<crate::CardIdentities>(reference)
    }

    pub(in crate::internals) fn lower_outcome(&self, outcome: CardOutcome) -> Outcome {
        match outcome.lower(self.reference_game()) {
            Ok(outcome) => outcome,
            Err(_) => {
                self.reject_foreign_reference();
                Outcome::Nothing
            }
        }
    }

    pub(in crate::internals) fn selected_under(
        &self,
        host: &InstanceRef,
        position: usize,
    ) -> Option<SelectedUnderCardData<crate::CardIdentities>> {
        let host = self.instance_key(host)?;
        Some(crate::internals::reference::exposed(
            SelectedUnderCard::at(self.reference_game(), host, position).map_references(
                &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
            ),
        ))
    }

    pub(in crate::internals) fn wire_locations(
        &self,
        locations: Vec<Option<PickLocationData<crate::CardIdentities>>>,
    ) -> Vec<Option<PickLocation>> {
        locations
            .into_iter()
            .map(|location| {
                location.and_then(|location| {
                    match location.map_references(
                        &mut crate::internals::reference::LowerReferences::new(
                            self.reference_game(),
                        ),
                    ) {
                        Ok(location) => Some(location),
                        Err(_) => {
                            self.reject_foreign_reference();
                            None
                        }
                    }
                })
            })
            .collect()
    }

    pub(in crate::internals) fn reference_game(&self) -> &'a Game {
        self.runtime_board().raw()
    }

    fn resolve_card_references<T>(
        &self,
        result: Result<T, crate::internals::reference::ForeignReference>,
    ) -> Option<T> {
        self.runtime_board().resolve_card_references(result)
    }

    pub(in crate::internals) fn reject_foreign_reference(&self) {
        self.runtime_board().reject_foreign_reference();
    }

    pub(in crate::internals) fn choose_one_per_printed_name(
        &self,
        candidates: &[(usize, CardId)],
        zone: CardZone,
        prompt: &PromptRef,
        group_label: &crate::HeadingRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut groups: Vec<(String, PromptGroup)> = Vec::new();
        for (index, (_, card)) in candidates.iter().enumerate() {
            let Some(def) = self.registry.raw().get(card) else {
                continue;
            };
            let key = crate::card_def::name_identity_key(def.name, crate::in_collision_family(def));
            if let Some((_, group)) = groups.iter_mut().find(|(name, _)| *name == key) {
                group.eligible.push(index);
            } else {
                groups.push((
                    key,
                    PromptGroup {
                        label: GroupLabel::Text(group_label.clone()),
                        eligible: vec![index],
                        min: 1,
                        max: 1,
                    },
                ));
            }
        }
        let options = candidates.iter().map(|(_, card)| card.clone()).collect();
        let groups = groups
            .into_iter()
            .map(|(_, group)| group.render())
            .collect();
        let selected = self.pick_grouped_labeled(
            options,
            groups,
            Some(prompt.text().clone()),
            vec![],
            false,
            vec![zone; candidates.len()],
        )?;
        Ok(selected
            .into_iter()
            .filter_map(|i| candidates.get(i).map(|(slot, _)| *slot))
            .collect())
    }

    /// Q2002/Q2004: an empty or protected replacement pile still takes over the trash.
    pub(in crate::internals) fn runtime_redirect_digivolution_trash_to_self(
        &self,
        prompt: &PromptRef,
    ) -> RuntimeRunResult {
        let ctx = self;
        let Some(me) = ctx.actor_iid else {
            return Ok(Outcome::Nothing);
        };
        let Event::WouldTrashDigivolution { shape, .. } = ctx.engine_event else {
            return Ok(Outcome::Nothing);
        };
        // Reproduce the shape on THIS Digimon's own stack (Q2002–Q2005).
        let redirect = match shape {
            TrashDigivolutionShape::Bottom(n) => Op::TrashBottomDigivolution { iid: me, count: n },
            TrashDigivolutionShape::Top(n) => Op::TrashTopDigivolution { iid: me, count: n },
            TrashDigivolutionShape::Choose(n) => {
                // Q2005: the activating player chooses the cards, from THIS card's whole pile (a
                // face-down slot included — the chooser owns it). The replacement carries the number
                // the original asked for (ruling 92), capped by what exists (Q2007): a pile short of
                // it gives what it has, and an empty one resolves trashing nothing.
                let under = ctx
                    .runtime_board()
                    .instance(me)
                    .map_or(0, |inst| inst.digivolution_len());
                let cap = u8::try_from((n.declared() as usize).min(under)).unwrap_or(u8::MAX);
                if cap == 0 {
                    return Ok(Outcome::replace(Replace::PreventLeave));
                }
                let stack_indices =
                    ctx.runtime_choose_under_slots_prompt(&[me], cap, cap, prompt)?;
                Op::TrashDigivolutionAt {
                    iid: me,
                    stack_indices,
                    count: None,
                }
            }
        };
        Ok(Outcome::Prevent(crate::PendingReplacement {
            cost_sequence: vec![redirect],
            replace: Replace::PreventLeave,
        }))
    }

    #[cfg(test)]
    pub(crate) fn test_activation(self) -> ActivationCtx<'a> {
        ActivationCtx::new(self)
    }

    /// Build a context for one effect run (called by the engine, not by cards). The
    /// private `answers`/`used` cursor is seeded from the action-wide cursor; read it
    /// back with [`Ctx::cursor`] after the run to thread consumption forward.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn new(
        game: &'a Game,
        registry: &'a Registry,
        self_iid: Option<Iid>,
        source: Option<CardId>,
        controller: Pid,
        event: Event,
        when: When,
        printed_on: Option<PrintedOn>,
        security_slot: Option<(Pid, usize)>,
        activating_hand_idx: Option<usize>,
        answers: &'a [Answer],
        used_start: usize,
    ) -> Self {
        use crate::internals::reference::{ExposeReferences, ReferenceMapper, exposed};
        let mut references = ExposeReferences::new(game);
        let actor = self_iid.map(|iid| exposed(references.instance(iid)));
        let projected_event = exposed(event.clone().map_references(&mut references));
        Ctx {
            rules_source: None,
            effect_ref: None,
            view: EffectContextView {
                game: CardBoard::from_runtime(Board::full(game, controller)),
                registry: registry.read_registry(),
                self_iid: actor,
                controller,
                event: projected_event,
            },
            actor_iid: self_iid,
            source,
            engine_event: event,
            when,
            printed_on,
            security_slot,
            activating_hand_idx,
            deletion_source: None,
            gate_preanswer: Cell::new(None),
            decisions: None,
            decision_scope: DecisionScope::default(),
            answers,
            used: Cell::new(used_start),
            taken_reveal_offsets: RefCell::new(Vec::new()),
            used_start,
            selection_offer: None,
            read_root: None,
        }
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn test_new(
        game: &'a Game,
        registry: &'a Registry,
        self_iid: Option<Iid>,
        source: Option<CardId>,
        controller: Pid,
        event: Event,
        when: When,
        printed_on: Option<PrintedOn>,
        security_slot: Option<(Pid, usize)>,
        activating_hand_idx: Option<usize>,
        answers: &'a [Answer],
        used_start: usize,
    ) -> Self {
        Self::new(
            game,
            registry,
            self_iid,
            source,
            controller,
            event,
            when,
            printed_on,
            security_slot,
            activating_hand_idx,
            answers,
            used_start,
        )
    }

    #[cfg(test)]
    pub fn test_expose_op(&self, op: crate::Op) -> crate::OpData<crate::CardIdentities> {
        crate::internals::reference::exposed(op.map_references(
            &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
        ))
    }

    #[cfg(test)]
    pub fn test_expose_outcome(&self, outcome: Outcome) -> CardOutcome {
        outcome.expose(self.reference_game())
    }

    #[cfg(test)]
    pub fn test_expose_applied(
        &self,
        applied: crate::Applied,
    ) -> crate::AppliedData<crate::CardIdentities> {
        crate::internals::reference::exposed(applied.map_references(
            &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
        ))
    }

    pub(in crate::internals) fn with_rules_source(
        mut self,
        source: Option<crate::sim::EffectSource<'a>>,
    ) -> Self {
        self.rules_source = source;
        self
    }

    /// Q7224/Q7225: increase a printed numeric DP-deletion threshold, never a live-DP reference.
    pub fn dp_deletion_cap_bonus(&self) -> i32 {
        let host = self.rules_source.and_then(|source| {
            source
                .card_types(self.runtime_board(), self.registry.raw())
                .contains(EffectType::Digimon)
                .then_some(source.iid)
                .flatten()
        });
        let bonus: i128 = self
            .runtime_board()
            .battle(self.controller)
            .flat_map(|carrier| {
                self.runtime_board()
                    .modifiers(self.registry, carrier.iid())
                    .into_iter()
                    .filter_map(move |modifier| match modifier {
                        Modifier::DpDeletionCapBonus { amount, scope }
                            if scope == DpDeletionCapScope::YourEffects
                                || host == Some(carrier.iid()) =>
                        {
                            Some(amount)
                        }
                        _ => None,
                    })
            })
            .map(i128::from)
            .sum();
        // Clamp once so mixed-sign providers cannot depend on collection order.
        bonus.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
    }

    /// Compare a candidate's names with this resolving source's printed name.
    pub fn matches_source_name(&self, candidate: &impl CardFacts) -> bool {
        self.rules_source
            .and_then(|source| self.registry.raw().get(source.card))
            .is_some_and(|source| crate::card_def::name_is_for(source, candidate, source.name))
    }

    #[cfg(test)]
    pub(crate) fn test_with_rules_source(self, source: &'a str) -> Self {
        self.with_rules_source(Some(crate::sim::EffectSource::effect(
            source,
            crate::sim::BoxIdx::Effect(0),
        )))
    }

    pub(in crate::internals) fn rules_source(&self) -> Option<crate::sim::EffectSource<'a>> {
        self.rules_source
    }

    pub(in crate::internals) fn with_effect_ref(mut self, reference: Option<EffectRef>) -> Self {
        self.effect_ref = reference;
        self
    }

    #[cfg(test)]
    pub(crate) fn test_from_trash(mut self, index: usize) -> Self {
        self.deletion_source = Some(crate::state::ZoneAnchor::Trash {
            owner: self.controller,
            ix: index,
        });
        self
    }

    pub(in crate::internals) fn with_deletion_source(
        mut self,
        source: Option<crate::state::ZoneAnchor>,
    ) -> Self {
        self.deletion_source = source;
        self
    }

    /// Effective identity of this effect's host now, or immediately before its own deletion.
    /// A retimed effect reads the live host without fabricating a deletion or its cause.
    pub(in crate::internals) fn runtime_acting_card_facts(
        &self,
    ) -> Option<crate::state::CardAtEvent> {
        if let Some(iid) = self.actor_iid {
            return crate::state::CardAtEvent::capture_on(
                self.runtime_board(),
                self.registry.raw(),
                iid,
            );
        }
        (self.when == When::OnDeletion)
            .then(|| self.engine_event.deleted_facts().cloned())
            .flatten()
    }

    /// The deleted card's current trash position, retained through this effect's steps.
    /// An anchored card that left cannot be replaced by another copy of the same number.
    pub fn deleted_card_trash_index(&self) -> Option<usize> {
        let crate::state::Deletion { owner, .. } = self.engine_event.single_deletion()?;
        if *owner != self.controller {
            return None;
        }
        match self.deletion_source {
            Some(crate::state::ZoneAnchor::Trash { owner: p, ix }) if p == *owner => Some(ix),
            Some(_) => None,
            None => None,
        }
    }

    /// The actual former digivolution copies still in the trash, never same-number substitutes.
    pub fn deleted_digivolution_trash_indices(
        &self,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        let Some(crate::state::Deletion {
            owner,
            facts: Some(facts),
            ..
        }) = self.engine_event.single_deletion()
        else {
            return Vec::new();
        };
        self.runtime_board()
            .trash_indices_of(*owner, &facts.trashed_under_cards)
            .into_iter()
            .filter(|&index| {
                self.runtime_board()
                    .trash(*owner)
                    .get(index)
                    .and_then(|card| self.registry.raw().get(card))
                    .is_some_and(|card| accept(LiveCard::loose(card)))
            })
            .collect()
    }

    /// This pending effect's original trash source, at its current position.
    /// A moved-away source is never replaced by a same-number copy.
    pub fn source_trash_index(&self) -> Option<usize> {
        match self.deletion_source {
            Some(crate::state::ZoneAnchor::Trash { owner, ix }) if owner == self.controller => {
                Some(ix)
            }
            _ => None,
        }
    }

    pub(in crate::internals) fn with_read_root(mut self, root: Option<usize>) -> Self {
        self.read_root = root;
        self
    }

    pub(in crate::internals) fn with_probe_reads(
        mut self,
        reads: Option<&'a crate::state::ProbeReads>,
    ) -> Self {
        self.view.game = CardBoard::from_runtime(self.runtime_board().with_probe_reads(reads));
        self
    }

    pub(in crate::internals) fn with_read_fault(
        mut self,
        fault: Option<&'a std::cell::Cell<Option<EngineFault>>>,
    ) -> Self {
        self.view.game = CardBoard::from_runtime(self.runtime_board().with_read_fault(fault));
        self
    }

    pub(in crate::internals) fn with_decisions(
        mut self,
        decisions: &'a DecisionState,
        scope: DecisionScope,
    ) -> Self {
        self.decisions = Some(decisions);
        self.decision_scope = scope;
        self
    }

    /// Offer one selection without a separate confirmation. Independent processing follows
    /// in the caller; declining this selection does not decide that processing.
    pub fn optional_selection<T>(
        &self,
        prompt: &PromptRef,
        select: impl FnOnce(&Ctx<'_>) -> Result<T, NeedDecision>,
    ) -> Result<Option<T>, NeedDecision> {
        self.offer_selection_with(PickIntent::OptionalStep, prompt, (), |ctx, ()| select(ctx))
            .map(SelectionResult::selected)
    }

    pub(in crate::internals) fn offer_selection_with<T, D>(
        &self,
        intent: PickIntent,
        prompt: &PromptRef,
        input: D,
        select: impl FnOnce(&Ctx<'_>, D) -> Result<T, NeedDecision>,
    ) -> Result<SelectionResult<T, D>, NeedDecision> {
        if self.offering_selection() {
            return select(self, input).map(SelectionResult::Selected);
        }
        if self
            .read_answer(
                self.controller,
                Some(Answer::Optional(None)),
                None,
                |answer| matches!(answer, Answer::Optional(None)).then_some(()),
            )
            .is_some()
        {
            return Ok(SelectionResult::Declined(input));
        }
        let start = self.cursor();
        let mut offered = self.clone();
        offered.selection_offer = Some(start);
        let result = select(&offered, input);
        self.set_cursor(offered.cursor());
        match result {
            Ok(value) if offered.cursor() != start => Ok(SelectionResult::Selected(value)),
            Ok(value) => {
                if self.read_answer(self.controller, None, None, |answer| {
                    matches!(answer, Answer::Optional(Some(selected)) if **selected == Answer::Bool(true))
                        .then_some(())
                }).is_some() {
                    return Ok(SelectionResult::Selected(value));
                }
                Err(self.need(Decision {
                    chooser: self.controller,
                    kind: DecisionKind::Optional {
                        selection: Box::new(DecisionKind::Confirm),
                    },
                    prompt: self.prompt_with_label(intent, Some(prompt.text().clone())),
                }))
            }
            Err(mut needed) => {
                if offered.cursor() == start {
                    needed.0.kind = DecisionKind::Optional {
                        selection: Box::new(needed.0.kind),
                    };
                    needed.0.prompt.intent = intent;
                    if needed.0.prompt.processing_label.is_none() {
                        needed.0.prompt.processing_label = Some(prompt.text().clone());
                    }
                }
                Err(needed)
            }
        }
    }

    pub(in crate::internals) fn offering_selection(&self) -> bool {
        self.selection_offer == Some(self.cursor())
    }

    fn read_answer<T>(
        &self,
        chooser: Pid,
        decline: Option<Answer>,
        automatic: Option<Answer>,
        mut parse: impl FnMut(&Answer) -> Option<T>,
    ) -> Option<T> {
        let mut cursor = self.used.get();
        let result = crate::decision::gateway::read(
            self.answers,
            &mut cursor,
            self.decisions,
            AnswerPolicy {
                chooser,
                scope: self.decision_scope,
                decline,
                automatic,
            },
            |answer| {
                if self.offering_selection() {
                    match answer {
                        Answer::Optional(Some(selected)) => parse(selected),
                        _ => None,
                    }
                } else {
                    parse(answer)
                }
            },
        );
        self.set_cursor(cursor);
        result
    }

    fn set_cursor(&self, used: usize) {
        self.used.set(used);
        if let Some(reads) = self.runtime_board().probe_reads() {
            reads.cursor.set(used);
        }
    }

    /// Supply the activation answer chosen in the reaction menu.
    pub(in crate::internals) fn with_gate_preanswer(self, pre: Option<bool>) -> Self {
        self.gate_preanswer.set(pre);
        self
    }

    /// How many answers this run consumed so far (the engine threads this back into
    /// the action-wide cursor).
    pub(in crate::internals) fn cursor(&self) -> usize {
        self.used.get()
    }

    /// N9b: when this run is a security-zone responder, the running card's own
    /// `(owner, security index)` — so it can pay "by trashing this card" with
    /// [`Op::TrashThisSecurityCardAt`]. `None` for every other run.
    pub fn security_slot(&self) -> Option<(Pid, usize)> {
        self.security_slot
    }

    /// The source copy can still be addressed after prior operations shift its position.
    pub fn security_effect_card(&self) -> Option<crate::SecurityEffectCard<crate::CardIdentities>> {
        let (owner, index) = self.security_slot?;
        if owner != self.controller {
            return None;
        }
        self.security_card_reference(owner, index)
    }

    fn security_card_reference(
        &self,
        owner: Pid,
        index: usize,
    ) -> Option<crate::SecurityEffectCard<crate::CardIdentities>> {
        let game = self.reference_game();
        let slot = game.player(owner)?.security.get(index)?;
        if let Some(decisions) = self.decisions {
            decisions.authorize_card_use(
                self.read_root,
                ZoneId::Security(owner),
                slot.card.identity,
            );
        }
        Some(crate::SecurityEffectCard {
            owner,
            reference: crate::CardLifetimeRef::new(&game.reference_domain, slot.card.identity),
        })
    }

    #[cfg(test)]
    pub(crate) fn fixture_security_card(
        &self,
        owner: Pid,
        index: usize,
    ) -> Option<crate::SecurityEffectCard<crate::CardIdentities>> {
        self.security_card_reference(owner, index)
    }

    /// M7: when this run is a `[Hand][Main]` activation, the activating card's own index
    /// in the controller's hand — so the `[Hand][Main]` `run` can place THE activating card (the
    /// §15-14 "this card") via [`Op::PlaceHandCardUnderAsDigivolution`]. `None` for every other run.
    pub fn activating_hand_idx(&self) -> Option<usize> {
        self.activating_hand_idx
    }

    /// The actual field sources taking part in this digivolution. Older saved single-source
    /// events did not carry a list, so their subject remains the sole source.
    pub(in crate::internals) fn runtime_digivolving_sources(&self) -> &[Iid] {
        match &self.engine_event {
            Event::WouldDigivolve { iid, sources, .. } if sources.is_empty() => {
                std::slice::from_ref(iid)
            }
            Event::WouldDigivolve { sources, .. } => sources,
            _ => &[],
        }
    }

    /// Sources this declaration reads as Digimon after applying its chosen evolution route.
    pub(in crate::internals) fn runtime_digivolving_digimon_sources(&self) -> &[Iid] {
        match &self.engine_event {
            Event::WouldDigivolve {
                digimon_sources, ..
            } => digimon_sources,
            _ => &[],
        }
    }

    /// The selected effect's temporary level, or the source's current effective level.
    pub(in crate::internals) fn runtime_digivolving_source_level(
        &self,
        iid: Iid,
    ) -> CardNumber<u8> {
        if let Event::WouldDigivolve {
            source_treatments, ..
        } = &self.engine_event
            && let Some(source) = source_treatments.iter().find(|source| source.iid == iid)
        {
            return CardNumber::new(source.level);
        }
        self.runtime_board()
            .live_field_top(self.registry.raw(), iid)
            .map_or(CardNumber::ABSENT, |source| source.effective_level())
    }

    /// Explicit treated-as colours, or the source's current effective colours.
    pub(in crate::internals) fn runtime_digivolving_source_colors(&self, iid: Iid) -> Vec<Color> {
        if let Event::WouldDigivolve {
            source_treatments, ..
        } = &self.engine_event
            && let Some(colors) = source_treatments
                .iter()
                .find(|source| source.iid == iid)
                .and_then(|source| source.colors.as_ref())
        {
            return colors.clone();
        }
        self.runtime_board().effective_colors(self.registry, iid)
    }

    /// Whether a legal target exists now for this effect attack. Reads the actual board;
    /// ordinary Action memory limits are not effect-attack limits (Q1240).
    pub(in crate::internals) fn runtime_can_effect_attack(
        &self,
        iid: Iid,
        scope: OptionalAttackScope,
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .can_effect_attack(iid, scope)
    }

    /// A held box eligible for invocation now; does not run its body or predict its benefit.
    pub(in crate::internals) fn runtime_has_invocable_held_effect(
        &self,
        iid: Iid,
        when: When,
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .has_invocable_held_effect(iid, when)
    }

    /// Native AppFusion initial candidates; Unknown preparation remains available.
    /// Qualification and price use this exact source and link material, not normal Hand lines.
    pub(in crate::internals) fn runtime_app_fusion_payment_allows(
        &self,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
    ) -> bool {
        crate::sim::Sim::effect_app_fusion_allows(
            self.runtime_board(),
            self.registry.raw(),
            source,
            target,
            link_from,
            self.decisions,
        )
    }

    /// S1 (BT21-084 Haru): the §8-4 app-fusion cost if `player` could EFFECT-drive an app
    /// fusion of the in-hand app-fusion card `hand_index` onto the battle Digimon `target`, consuming
    /// the matched link card on `link_from` — or `None` if the §8-4 requirement is unmet. Lets Haru's
    /// `run` enumerate / validate candidate `(hand_index, target, link_from)` triples against the SAME
    /// un-gated matcher the [`Op::AppFusionByEffect`] executor re-checks (single legality source),
    /// instead of re-deriving §8-4 in the card file. NOT phase-gated (the effect's own timing gates it).
    pub(in crate::internals) fn runtime_app_fusion_match(
        &self,
        player: Pid,
        hand_index: usize,
        target: Iid,
        link_from: Iid,
    ) -> Option<i32> {
        // The host relationship is public; reject it before probing the hand.
        if target != link_from {
            return None;
        }
        if hand_index < self.runtime_board().hand_len(player)
            && self
                .runtime_board()
                .probe_reads()
                .is_some_and(|r| r.blocks(ZoneId::Hand(player), player, false))
        {
            return None;
        }
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .app_fusion_match(player, hand_index, target, link_from)
            .map(|(cost, _link_idx)| cost)
    }
}

impl Ctx<'_> {
    /// Raise a pause from this effect, stamping WHOSE question it is.
    ///
    /// Every pick this `Ctx` can raise passes through here, so the cross-seat title is decided by
    /// the one fact that settles it — the answering player is not the effect's controller — rather
    /// than by which `pick_*` primitive happened to be called. A pick primitive's own intent
    /// ("choose a target", "choose a card") is written from the controller's side of the table: put
    /// to the opponent it promises a target they benefit from choosing, while the window is usually
    /// listing THEIR OWN cards to lose (EX10-052: "you may delete 1 of your Digimon or Tamers").
    fn need(&self, decision: Decision) -> NeedDecision {
        let mut decision = decision;
        if decision.chooser != self.controller {
            decision.prompt.intent = PickIntent::AnswerOpponentEffect;
        }
        NeedDecision::new(decision)
    }

    /// Attach material availability only where the caller is selecting a card to play.
    pub fn for_play<T>(
        &self,
        player: Pid,
        from: CardZone,
        selection: Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        self.for_play_where(player, from, selection, |_| true)
    }

    /// Mixed play/use choices retain the same card predicate as their execution branch.
    pub fn for_play_where<T>(
        &self,
        player: Pid,
        from: CardZone,
        selection: Result<T, NeedDecision>,
        accepts: impl Fn(LiveCard<'_>) -> bool,
    ) -> Result<T, NeedDecision> {
        selection.map_err(|mut question| {
            crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
                .describe_play_options(&mut question.0, player, from, None, accepts);
            question
        })
    }

    /// Only the named reveal role selects cards to play; other roles keep their own meaning.
    pub fn for_play_role<T>(
        &self,
        player: Pid,
        from: CardZone,
        role: usize,
        selection: Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        selection.map_err(|mut question| {
            crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
                .describe_play_options(&mut question.0, player, from, Some(role), |_| true);
            question
        })
    }

    /// Build the prompt for a pausing pick: the asking effect's source card + timing (auto, from
    /// this `Ctx`), the pick primitive's own `intent` category, and the pick's card-specific
    /// [`PromptText`] when a `_prompt` variant supplied one (`None` = the generic intent label
    /// suffices). Display-only: never affects legality, the cursor, or replay.
    fn prompt_with_label(&self, intent: PickIntent, label: Option<PromptText>) -> DecisionPrompt {
        let mut prompt = DecisionPrompt::effect(
            self.source.clone(),
            EffectTiming::from_when(EffectTiming::trigger_when(self.when, &self.engine_event)),
            self.actor_iid,
            self.printed_on.clone(),
            intent,
            label,
        );
        prompt.effect_ref = self.effect_ref.clone();
        prompt
    }

    /// Shared tail for [`Self::pick_digimons`] / [`Self::pick_from_iids_prompt`] (and their `_prompt`
    /// variants): given a concrete `options` iid set, force when `<= min`, else replay the recorded
    /// answer or raise [`NeedDecision`] (carrying the optional per-pick [`PromptText`]).
    fn choose_iids(
        &self,
        options: Vec<Iid>,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<Iid>, NeedDecision> {
        self.choose_iids_for(self.controller, options, min, max, label)
    }

    /// M7: [`Self::choose_iids`] with an EXPLICIT `chooser` (the player who answers the
    /// decision) — the iid mirror of [`Self::pick_cards_labeled`]'s `chooser` parameter. Used when
    /// the OPPONENT picks from THEIR own field Digimon mid-effect (BT4-075 Blastmon: the defender
    /// may switch the attack target to one of their unsuspended Digimon, Q1224-27). Replay-safe like
    /// every pick (answers consumed in order regardless of who answered); `Decision.chooser` carries
    /// any [`Pid`] and live-match routes decisions per seat.
    fn choose_iids_for(
        &self,
        chooser: Pid,
        options: Vec<Iid>,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<Iid>, NeedDecision> {
        self.choose_iids_count(chooser, options, (min, max), false, label)
    }

    fn choose_iids_count(
        &self,
        chooser: Pid,
        options: Vec<Iid>,
        bounds: (u8, u8),
        allow_none: bool,
        label: Option<PromptText>,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let (min, max) = bounds;
        let min = if allow_none {
            min.min(options.len().min(255) as u8)
        } else {
            min
        };
        let max = if allow_none {
            max.min(options.len().min(255) as u8)
        } else {
            max
        };
        let allow_none = allow_none && !self.offering_selection();
        if options.is_empty() || max == 0 || (!allow_none && options.len() < min as usize) {
            return Ok(options); // forced: at most `min` available → take them all
        }
        if let Some(value) =
            self.read_answer(chooser, Some(Answer::Iids(Vec::new())), None, |answer| {
                if let Answer::Iids(chosen) = answer
                    && ((allow_none && chosen.is_empty())
                        || valid_subset(chosen, &options, min, max))
                {
                    return Some(chosen.clone());
                }
                None
            })
        {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser,
            kind: DecisionKind::ChooseDigimon {
                options,
                min,
                max,
                allow_none,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, label),
        }))
    }

    /// Pick `min..=max` field Digimon matching `filter` (chooser = the effect's
    /// controller). Auto-resolves ONLY when it can't reach `min` (no real choice and asking
    /// would softlock); when exactly `min` are available it still prompts, so a forced single
    /// target is shown and confirmed. Otherwise consumes the next recorded answer,
    /// or raises [`NeedDecision`] (via `?`) to pause and ask. (§15-10 "X Digimon".)
    #[cfg(test)]
    pub(crate) fn pick_digimons(
        &self,
        filter: Filter,
        min: u8,
        max: u8,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.choose_iids(options, min, max, None)
    }

    /// As [`Self::pick_digimons`] but tags the prompt with a card-specific [`PromptRef`] (4
    /// languages, authored in the card) so the player sees which step of a multi-pick effect this is.
    pub(in crate::internals) fn runtime_pick_digimons_prompt(
        &self,
        filter: Filter,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.runtime_pick_from_iids_prompt(options, min, max, prompt)
    }

    /// Optional fixed-count processing: decline or choose as many as the effect requires.
    pub(in crate::internals) fn runtime_pick_digimons_or_none_prompt(
        &self,
        filter: Filter,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.runtime_pick_from_iids_or_none_prompt(options, count, prompt)
    }

    pub(in crate::internals) fn runtime_pick_from_iids_or_none_prompt(
        &self,
        options: Vec<Iid>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        self.choose_iids_count(
            self.controller,
            options,
            (count, count),
            true,
            Some(prompt.text().clone()),
        )
    }

    /// Pick exactly 1 Digimon — or, if `optional`, 0-or-1 (the player may decline).
    /// Convenience over [`Self::pick_digimons`].
    #[cfg(test)]
    pub(crate) fn pick_digimon(
        &self,
        filter: Filter,
        optional: bool,
    ) -> Result<Option<Iid>, NeedDecision> {
        let min = if optional { 0 } else { 1 };
        Ok(self.pick_digimons(filter, min, 1)?.into_iter().next())
    }

    /// As [`Self::pick_digimon`] but tags the prompt with a card-specific [`PromptRef`].
    pub(in crate::internals) fn runtime_pick_digimon_prompt(
        &self,
        filter: Filter,
        optional: bool,
        prompt: &PromptRef,
    ) -> Result<Option<Iid>, NeedDecision> {
        let min = if optional { 0 } else { 1 };
        Ok(self
            .runtime_pick_digimons_prompt(filter, min, 1, prompt)?
            .into_iter()
            .next())
    }

    /// A1 mass / all-matching: EVERY field instance matching `filter` (no player choice —
    /// "all your opponent's Lv.3 Digimon"). Pair with `.map(Op::…)` for a mass effect.
    pub(in crate::internals) fn runtime_all_digimons(&self, filter: Filter) -> Vec<Iid> {
        self.runtime_board()
            .legal(self.registry.raw(), &filter, self.controller)
    }

    /// Choose field instances with a card-authored question.
    pub(in crate::internals) fn runtime_pick_from_iids_prompt(
        &self,
        options: Vec<Iid>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let order = prompt.field_order(options.iter().copied().map(Some));
        let shown = order
            .into_iter()
            .filter_map(|index| options.get(index).copied())
            .collect();
        self.choose_iids(shown, min, max, Some(prompt.text().clone()))
            .map(|mut selected| {
                if prompt.uses_legacy_field_order() {
                    selected
                        .sort_by_key(|iid| options.iter().position(|candidate| candidate == iid));
                }
                selected
            })
    }

    /// Pick EXACTLY `count` instances from `options` WITH REPETITION — the same instance up to its
    /// parallel `caps` entry (§15-7 "trash N bottom face-down cards from under ANY of your Tamers"
    /// as one window: every stored-holding Tamer is an option, selectable up to its stored count).
    /// Auto-resolves without a question when the choice is forced (a single Tamer → `count` copies
    /// of it; total capacity `== count` → every stored card). The answer is a length-`count`
    /// multiset. Caller guarantees `caps.len() == options.len()` and `total(caps) >= count`.
    pub(in crate::internals) fn runtime_pick_from_iids_multi_prompt(
        &self,
        options: Vec<Iid>,
        caps: Vec<u8>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let cnt = count as usize;
        if cnt == 0 || options.is_empty() {
            return Ok(Vec::new());
        }
        if !self.offering_selection() && options.len() == 1 {
            return Ok(vec![options[0]; cnt]); // the one Tamer, `count` times (cap ≥ count)
        }
        if !self.offering_selection() && caps.iter().map(|&c| c as usize).sum::<usize>() <= cnt {
            // Only one legal multiset — take every stored card from every Tamer, in option order.
            let mut all = Vec::new();
            for (opt, &cap) in options.iter().zip(&caps) {
                all.extend(std::iter::repeat_n(*opt, cap as usize));
            }
            return Ok(all);
        }
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::Iids(Vec::new())),
            None,
            |answer| {
                if let Answer::Iids(chosen) = answer
                    && valid_multiset(chosen, &options, count, &caps)
                {
                    return Some(chosen.clone());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseDigimonMulti {
                options,
                count,
                caps,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, Some(prompt.text().clone())),
        }))
    }

    /// M7 (BT4-075 Blastmon): pick `min..=max` instances from an explicit `options` list,
    /// answered by an EXPLICIT `chooser` (typically the OPPONENT) — the iid counterpart to
    /// [`Self::pick_cards_for`]. The caller builds `options` from the chooser's own field reads
    /// (e.g. their unsuspended Digimon) so the chooser only ever picks among legal targets; the
    /// effect then acts on the result (e.g. `Op::SwitchAttackTarget`). Tags the prompt with a
    /// card-specific [`PromptRef`].
    pub(in crate::internals) fn runtime_pick_from_iids_for_prompt(
        &self,
        chooser: Pid,
        options: Vec<Iid>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        self.choose_iids_for(chooser, options, min, max, Some(prompt.text().clone()))
    }

    /// As [`Self::pick_digimons_sum_capped`] but tags the prompt with a card-specific [`PromptRef`].
    pub(in crate::internals) fn runtime_pick_digimons_sum_capped_prompt(
        &self,
        filter: Filter,
        dp_cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        self.pick_digimons_sum_capped_labeled(
            filter,
            dp_cap,
            SumAxis::Dp,
            Some(prompt.text().clone()),
        )
    }

    /// M6 (BT8-105): pick **any number** of `filter`-matching field cards whose total
    /// PRINTED PLAY COST is `cost_cap` or less — the [`SumAxis::PrintedPlayCost`] cap (BT8-105
    /// "your opponent's Digimon whose play costs add up to 15 or less"). ADR-0012 operation 2:
    /// BT8-105 **Q1785** asks about cost-reducing EFFECTS and answers "only the play cost printed
    /// on the card is counted for this card's effect", so a board debuff does not shrink what a
    /// member spends out of the budget. Requires at least one card (§1-3-6), as on the DP axis.
    /// Tags the prompt with a card-specific [`PromptRef`].
    pub(in crate::internals) fn runtime_pick_sum_capped_play_cost_prompt(
        &self,
        filter: Filter,
        cost_cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.choose_sum_capped(
            options,
            cost_cap,
            SumAxis::PrintedPlayCost,
            Some(prompt.text().clone()),
        )
    }

    /// N4 (BT17-051 Argomon): pick **any number** of `filter`-matching field Digimon whose
    /// total LEVEL is `level_cap` or less — the [`SumAxis::Level`] cap ("delete up to N levels' total
    /// worth"). Q2807: a level-less Digimon has no level and is dropped from the pool (handled in
    /// `choose_sum_capped`), so it can never be chosen. Requires at least one card (§1-3-6).
    /// Tags the prompt with a card-specific [`PromptRef`].
    pub(in crate::internals) fn runtime_pick_sum_capped_level_prompt(
        &self,
        filter: Filter,
        level_cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.choose_sum_capped(
            options,
            level_cap,
            SumAxis::Level,
            Some(prompt.text().clone()),
        )
    }

    /// M6 (BT8-070 BlackWarGreymon): pick **any number** from an EXPLICIT iid pool whose
    /// total PRINTED PLAY COST is `cost_cap` or less (ADR-0012 operation 2, Q1785) — the OR-pool
    /// counterpart to
    /// [`Self::pick_sum_capped_play_cost_prompt`] (the caller built `options` from board reads, e.g.
    /// "your opponent's Digimon ∪ Tamers", Q1752: the COMBINED total is capped). Mirrors
    /// [`Self::pick_from_iids_prompt`] (explicit pool) on the [`SumAxis::PrintedPlayCost`] axis. Tags the
    /// prompt.
    pub(in crate::internals) fn runtime_pick_from_iids_sum_capped_play_cost_prompt(
        &self,
        options: Vec<Iid>,
        cost_cap: impl Into<crate::CardNumber<i32>>,
        prompt: &PromptRef,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let Some(cost_cap) = cost_cap.into().raw() else {
            return Ok(Vec::new());
        };
        self.choose_sum_capped(
            options,
            cost_cap,
            SumAxis::PrintedPlayCost,
            Some(prompt.text().clone()),
        )
    }

    /// `iid`'s value on `axis` for the §-sum cap: effective DP ([`SumAxis::Dp`]) or the PRINTED play
    /// cost ([`SumAxis::PrintedPlayCost`], ADR-0012 operation 2 — [`crate::PlayCostQuestion`] holds
    /// the three yardsticks, and this axis names the one Q1785 gives: "only the play cost printed on
    /// the card is counted for this card's effect", asked of a question that names cost-reducing
    /// effects. A BT16-060-style on-field debuff therefore does NOT shrink a member's share of the
    /// budget — the opposite of what a single-card threshold does (Q5100), which is why the two are
    /// different operations and not one read.
    ///
    /// The single place the axes are evaluated: the pool exclusion, the per-candidate `values` a
    /// [`crate::DecisionKind::ChooseDigimonSumCapped`] ships to the client, and the cap validation
    /// in [`Self::choose_sum_capped`] all come through here — so the number the player sees on a
    /// candidate, the running total the window gates on, and the sum the engine checks the answer
    /// against cannot disagree, whatever the axis.
    ///
    /// `None` = "this card HAS no value on this axis", which on a SUM axis is not a contribution of
    /// 0 but a candidate that cannot be an addend at all (ruling 57 invariant A). The official
    /// reading is the same on all three axes: **Q2807** rules a "Lv.-" card out of a "Lv. totalling
    /// 4 or less" pick outright, **Q856** (ST19-08) refuses a Digi-Egg to a play-cost-bounded play
    /// because "Digi-Egg cards don't have play costs", and §2-5-3 keeps a DP-less card outside DP
    /// arithmetic entirely. `choose_sum_capped` drops the value-less candidates BEFORE the pick, so
    /// one of them can never be offered, chosen, or counted.
    fn sum_axis_value(&self, iid: Iid, axis: SumAxis) -> Option<i32> {
        match axis {
            // §2-5-3 / Q6480: a DP-less Digimon has no DP to spend out of a DP budget — the
            // existence answer is `LiveCard::dp`'s `None`, NOT `effective_dp`'s display 0.
            SumAxis::Dp => self.runtime_dp(iid).raw(),
            SumAxis::PrintedPlayCost => self
                .runtime_board()
                .play_cost(
                    crate::PlayCostQuestion::TotalBudget,
                    self.registry.raw(),
                    iid,
                )
                .raw(),
            // N4: the EFFECTIVE level of `iid`'s top card.
            SumAxis::Level => self.runtime_level(iid).raw(),
        }
    }

    /// N4 / : the EFFECTIVE level of `iid`'s active top card — what an effect
    /// has made it, not what it prints (`None` for a level-less Digimon —
    /// e.g. a card de-digivolved into a Tamer, or an unknown/non-field iid). The single level read
    /// for every level NUMBER question: the `SumAxis::Level` budget (pool exclusion + sum value)
    /// and the highest/lowest-level extremes.
    ///
    /// §2-9-2: no Lv. printed, or "Lv.-", IS "no level". Ruling 57 invariant A (**Q2807**: a
    /// level-less card cannot be picked into a "Lv. totalling 4 or less"; **Q3796**, EX6-058: when
    /// the deleted Digimon has no level, the "trash cards equal to its level" step trashes NOTHING
    /// rather than 0) — so an extreme is `filter_map(|i| ctx.runtime_level(i))` then `min`/`max`, never an
    /// `i32::MAX` sentinel, which ties every level-less Digimon at the extreme when no levelled one
    /// is on the board.
    pub(in crate::internals) fn runtime_level(&self, iid: Iid) -> crate::CardNumber<i32> {
        crate::CardNumber::from_option(
            self.runtime_board()
                .live_top(self.registry.raw(), iid)
                .and_then(|c| c.effective_level().raw())
                .map(|lv| lv as i32),
        )
    }

    fn pick_digimons_sum_capped_labeled(
        &self,
        filter: Filter,
        dp_cap: i32,
        axis: SumAxis,
        label: Option<PromptText>,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let options = self
            .runtime_board()
            .legal(self.registry.raw(), &filter, self.controller);
        self.choose_sum_capped(options, dp_cap, axis, label)
    }

    /// Shared tail for every sum-capped pick (DP or play-cost axis, filter- or explicit-pool): the
    /// pick requires at least one card (§1-3-6), unless no subset fits; otherwise validate the recorded
    /// subset's sum on `axis` ≤ `cap`, or raise [`NeedDecision`] carrying the axis-tagged kind with
    /// each surviving candidate's value on that axis.
    fn choose_sum_capped(
        &self,
        options: Vec<Iid>,
        cap: i32,
        axis: SumAxis,
        label: Option<PromptText>,
    ) -> Result<Vec<Iid>, NeedDecision> {
        // Ruling 57 invariant A (Q2807 / Q856 / §2-5-3): a candidate with NO value on this axis
        // "has no level" / "has no play cost" / has no DP, so it CANNOT be an addend — drop it from
        // the pool BEFORE the pick, on every axis, so it never appears as a target and the recorded
        // subset is always value-bearing. (N4/ did this for the LEVEL axis alone; ruling 57
        // extends the same reading to the play-cost budget, where a cost-less member used to sit in
        // the pool contributing 0, and to the DP budget.)
        // The same read also yields the per-candidate `values` the decision ships: unzipping keeps
        // the two parallel by construction, so the client can only ever see the axis value the
        // validation below will sum.
        let (options, values): (Vec<Iid>, Vec<i32>) = options
            .into_iter()
            .filter_map(|iid| self.sum_axis_value(iid, axis).map(|v| (iid, v)))
            .unzip();
        if find_card_sum_count_selection(&values, i32::MIN, cap, 1, None).is_none() {
            return Ok(Vec::new());
        }
        if let Some(value) = self.read_answer(self.controller, None, None, |answer| {
            if let Answer::Iids(chosen) = answer {
                let selected: Option<Vec<_>> = chosen
                    .iter()
                    .map(|iid| options.iter().position(|option| option == iid))
                    .collect();
                if selected.is_some_and(|selected| {
                    card_sum_count_accepts(&values, &selected, i32::MIN, cap, 1, None)
                }) {
                    return Some(chosen.clone());
                }
            }
            None
        }) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseDigimonSumCapped {
                options,
                values,
                dp_cap: cap,
                axis,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, label),
        }))
    }

    #[cfg(test)]
    /// A2: `iid`'s effective DP (§2-5) — for conditional effects that read current DP. A DP-LESS
    /// Digimon reads 0 here, because a displayed/battled number has to be a number; any site that
    /// COMPARES DP (a threshold, an extreme, a budget) must use [`Self::dp`] instead so that
    /// "has no DP" cannot masquerade as "has 0 DP" (ruling 57 invariant A).
    pub(in crate::internals) fn effective_dp(&self, iid: Iid) -> i32 {
        self.runtime_board().effective_dp(self.registry.raw(), iid)
    }

    /// `iid`'s current DP **with its existence preserved** — `None` = it has no DP at all right now
    /// (§2-5-3), which is NOT the same state as DP 0 (**Q6267**: a DP actually reduced to 0 exists
    /// and is deleted by the §17-1-3-1 rule check; **Q6480**: Link DP does not give a DP-less
    /// Digimon a DP). Ruling 57 invariant A: a card with no DP has no value for "DP N or less",
    /// "the highest/lowest DP", or a DP total — so an extreme is `filter_map(|i| ctx.runtime_dp(i))` then
    /// `min`/`max`, never `map(effective_dp)`, which would tie every DP-less Digimon at 0.
    pub(in crate::internals) fn runtime_dp(&self, iid: Iid) -> crate::CardNumber<i32> {
        crate::CardNumber::from_option(
            self.runtime_board()
                .live_top(self.registry.raw(), iid)
                .and_then(|c| c.dp().raw()),
        )
    }

    /// M1: whether the FIELD instance `iid`'s EFFECTIVE name equals `name` — the printed
    /// top name + `also_named` (A7), OR a `BuffKind::OverrideCardInfo` override that REPLACES it
    /// (BT11-043: a Digimon changed into [Sukamon], Q2080). The instance-aware name read every
    /// `[Sukamon]`-archetype gate should use (so the Sukamon-override feeds "[Sukamon] in name"); the
    /// single source. `false` for a non-field/unknown iid.
    pub(in crate::internals) fn runtime_matches_name(
        &self,
        iid: Iid,
        query: &crate::NameRef,
    ) -> bool {
        self.runtime_board()
            .live_top(self.registry.raw(), iid)
            .is_some_and(|card| query.matches(&card))
    }

    #[cfg(test)]
    pub(in crate::internals) fn name_is(&self, iid: Iid, name: &str) -> bool {
        self.runtime_board().name_is(self.registry.raw(), iid, name)
    }

    #[cfg(test)]
    /// M1: whether the FIELD instance `iid`'s EFFECTIVE name CONTAINS `needle` (the
    /// contains-mirror of [`Self::name_is`], honouring a card-info override). `false` for a
    /// non-field/unknown iid.
    pub(in crate::internals) fn name_contains(&self, iid: Iid, needle: &str) -> bool {
        self.runtime_board()
            .name_contains(self.registry.raw(), iid, needle)
    }

    /// Only test fixtures inspect the narrower printed-line predicate.
    #[cfg(test)]
    pub(crate) fn digivolve_line_accepts(&self, source_iid: Iid, hand_card: &str) -> bool {
        crate::sim::digivolve_line_accepts(
            self.runtime_board(),
            self.registry.raw(),
            source_iid,
            hand_card,
        )
    }

    #[cfg(test)]
    pub(crate) fn digivolve_line_cost(&self, source_iid: Iid, into_card: &str) -> Option<i32> {
        crate::sim::digivolve_line_cost(
            self.runtime_board(),
            self.registry.raw(),
            source_iid,
            into_card,
        )
    }

    pub(in crate::internals) fn runtime_under_tamer_digivolution_candidates(
        &self,
        target: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(Iid, usize)> {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .under_tamer_digivolution_candidates(self.controller, target, accept)
    }

    pub fn revealed_option_usable_free(&self, player: Pid, card: &RevealedCard) -> bool {
        self.option_usable_free(player, card.card())
    }

    pub(in crate::internals) fn runtime_revealed_digivolution_available(
        &self,
        target: Iid,
        card: &RevealedCard,
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .public_card_digivolution_qualified(
                self.controller,
                target,
                card.card(),
                crate::sim::DigivolveOrigin::Revealed,
            )
    }

    pub(in crate::internals) fn runtime_face_up_security_digivolution_candidates(
        &self,
        target: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(usize, CardId)> {
        let reader = crate::sim::Reader::on(self.runtime_board(), self.registry.raw());
        self.runtime_board()
            .security_face_up(self.controller)
            .filter(|(_, card)| {
                self.registry
                    .raw()
                    .get(card)
                    .is_some_and(|card| accept(LiveCard::loose(card)))
                    && reader.public_card_digivolution_qualified(
                        self.controller,
                        target,
                        card,
                        crate::sim::DigivolveOrigin::Security,
                    )
            })
            .map(|(index, card)| (index, card.clone()))
            .collect()
    }

    /// Which cards in the controller's hand (or trash) this effect could digivolve `host` into
    /// right now — the SAME enumeration the op runs, with the same requirement mode, line scope
    /// and cost cap. A card file asks this instead of re-deriving §8-1-2-1 for itself, so its
    /// candidate list and its op can never disagree; `accept` is the restriction the card's own
    /// face prints (a name, a trait, a level bound).
    ///
    /// Use it to build the list a pick shows and to decide whether there is anything to ask about
    /// at all: §15-8-4-4-1 — an activated effect with a processing condition cannot be declared
    /// unless it can be carried out — so a `[Main]` whose candidate list is empty offers nothing.
    pub(in crate::internals) fn runtime_effect_digivolve_candidates(
        &self,
        host: Iid,
        zone: CardZone,
        requirements: &RequirementMode,
        lines: LineScope,
        line_cost_cap: Option<u8>,
        accept: &dyn Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .effect_digivolve_candidates(
                self.controller,
                host,
                zone,
                requirements,
                lines,
                line_cost_cap,
                // Both effect-digivolution faces name a Tamer source, so the destination's printed
                // Tamer row is one of the lines on offer.
                true,
                accept,
            )
    }

    /// Which cards in `zone` a ＜Blast Digivolve＞ ([`Op::BlastDigivolve`]) could take `host` into
    /// right now. Its handler validates with the printed requirement lines and nothing else, so
    /// this is [`Self::effect_digivolve_candidates`] on those axes — the same matcher, named for
    /// the op it belongs to so the two entry points cannot drift.
    ///
    /// The op consumes a HAND card, so [`CardZone::Hand`] is the only zone with an executor
    /// behind it; any other zone lists nothing.
    pub(in crate::internals) fn runtime_blast_digivolve_candidates(
        &self,
        host: Iid,
        zone: CardZone,
        accept: &dyn Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        if !matches!(zone, CardZone::Hand) {
            return Vec::new();
        }
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .effect_digivolve_candidates(
                self.controller,
                host,
                zone,
                &RequirementMode::RESPECT,
                LineScope::PrintedRequirements,
                None,
                // §16-26 reads "One of your **Digimon** may digivolve…", and BT18-102 **Q3056** is
                // explicit that a ＜Blast Digivolve＞ cannot use the ten-＜Hybrid＞ Tamer requirement —
                // which is what `Op::BlastDigivolve` validates with, so the list must ask the same.
                false,
                accept,
            )
    }

    /// Retain this effect's count until the digivolution payment is actually priced.
    pub(in crate::internals) fn runtime_live_digivolve_payment(
        &self,
        read: fn(&DigivolveDiscountCtx<'_>) -> u32,
    ) -> DigivolvePayment {
        Payment::PrintedCostLive {
            discount: LiveDigivolveDiscount::new(self, read),
        }
    }

    /// Qualified own-hand effect candidates whose actual preparation has a payable path.
    /// Unknown hidden/opponent paths remain candidates; this is not a payment receipt.
    pub(in crate::internals) fn runtime_hand_digivolution_payment_allows(
        &self,
        target: Iid,
        hand_index: usize,
        payment: DigivolvePayment,
    ) -> bool {
        crate::sim::Sim::effect_hand_digivolution_allows(
            self.runtime_board(),
            self.registry.raw(),
            hand_index,
            target,
            payment,
            self.decisions,
        )
    }

    /// Initial Hand slot for a printed-source executor, preserving its exact requirements.
    /// Unknown preparation paths remain candidates; this is not a payment receipt.
    pub(in crate::internals) fn runtime_printed_hand_digivolution_payment_allows(
        &self,
        target: Iid,
        hand_index: usize,
        payment: DigivolvePayment,
    ) -> bool {
        crate::sim::Sim::effect_printed_hand_digivolution_allows(
            self.runtime_board(),
            self.registry.raw(),
            hand_index,
            target,
            payment,
            self.decisions,
        )
    }

    /// Printed trash-source candidates use their own executor's requirements and payment.
    /// Unknown paths remain candidates; this does not spend or reserve the card.
    pub(in crate::internals) fn runtime_trash_digivolution_payment_allows(
        &self,
        target: Iid,
        trash_index: usize,
        payment: DigivolvePayment,
    ) -> bool {
        crate::sim::Sim::effect_trash_digivolution_allows(
            self.runtime_board(),
            self.registry.raw(),
            trash_index,
            target,
            payment,
            self.decisions,
        )
    }

    /// A2 (ST15-14): the memory marker FROM `player`'s point of view — positive = on `player`'s
    /// side. The internal `game.memory` is p0-signed (`+` = p0), so `player`'s view is
    /// `memory * (if p0 { 1 } else { -1 })`. Lets a "if you have N or fewer memory" gate read
    /// cleanly for either player. `player >= 2` defensively reads 0.
    pub fn memory_for(&self, player: Pid) -> i32 {
        crate::memory_from(self.runtime_board().raw(), player)
    }

    /// A2: whether `iid` currently has keyword/property `kw` (printed or granted).
    pub(in crate::internals) fn runtime_has_keyword(&self, iid: Iid, kw: Property) -> bool {
        self.runtime_board()
            .has_keyword(self.registry.raw(), iid, kw)
    }

    /// (BT1-007 Tanemon): whether a digivolution has happened this turn ("if you've
    /// digivolved this turn"). Only the turn player digivolves on their turn, so this needs no
    /// per-player split (the mirror of the per-turn attack flag).
    pub fn digivolved_this_turn(&self) -> bool {
        self.runtime_board().raw().digivolved_this_turn
    }

    /// N8: whether `iid` currently can't take action `r` (an active [`Modifier::Restrict`],
    /// §15-1-3). The card-side mirror of the engine's `restricted` gate — per-card "by
    /// suspending X" costs MUST consult `Restriction::Suspend` here so an unpayable cost is
    /// never offered (§15-7-2 fail-closed; see `common::adventure_play_discount`).
    pub(in crate::internals) fn runtime_restricted(&self, iid: Iid, r: Restriction) -> bool {
        self.runtime_board().restricted(self.registry.raw(), iid, r)
    }

    /// A3 §16-26 (ST15-12 ＜Blast Digivolve＞): the CONTROLLER's battle-area Digimon eligible as a
    /// Blast-Digivolve source for the hand card `into` — their top card satisfies one of `into`'s
    /// printed `digivolve` requirement lines (§16-26 waives only the cost, not the requirements).
    /// Lets the `{Hand}[Counter]` `run` offer the source pick. Empty if no source qualifies.
    pub(in crate::internals) fn runtime_blast_digivolve_sources(&self, into: &str) -> Vec<Iid> {
        crate::sim::blast_digivolve_sources(
            self.runtime_board(),
            self.registry.raw(),
            self.controller,
            into,
        )
    }

    /// N3: whether `player` could USE `card` as an Option **without paying the
    /// cost** right now — usable as an Option (an Option-type card or a DUAL card's Option
    /// side) AND the §4-22 colour requirement met or waived by the card's own `color_waiver`
    /// ("without paying the cost" waives ONLY the cost). The candidate filter for effects that
    /// emit [`Op::UseOptionFree`]; the op handler re-validates the same predicate fail-closed,
    /// so the two can't drift (one `Reader::option_color_ok`).
    pub fn option_usable_free(&self, player: Pid, card: &str) -> bool {
        self.registry
            .get(card)
            .is_some_and(|card| self.option_card_usable_free(player, card))
    }

    pub fn option_card_usable_free(&self, player: Pid, card: LiveCard<'_>) -> bool {
        card.is_option_card()
            && crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
                .option_color_ok(player, card.definition())
    }

    pub fn option_use_cost(
        &self,
        owner: Pid,
        zone: CardZone,
        card: &impl CardFacts,
    ) -> CardNumber<i32> {
        self.runtime_board()
            .option_use_cost(self.registry, owner, zone, card)
    }

    /// Pick `min..=max` cards from `owner`'s non-field `zone` (§3-1). Returns the
    /// chosen **positions** in that zone. Auto-resolves when forced. (e.g. "trash 1
    /// card from your hand", "return 1 card from your trash".)
    #[cfg(test)]
    pub(crate) fn pick_cards(
        &self,
        owner: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_cards_labeled(self.controller, owner, zone, min, max, None)
    }

    /// As [`Self::pick_cards`] but tags the prompt with a card-specific [`PromptRef`].
    pub fn pick_cards_prompt(
        &self,
        owner: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_cards_labeled(
            self.controller,
            owner,
            zone,
            min,
            max,
            Some(prompt.text().clone()),
        )
    }

    /// N10 (ST22-14): as [`Self::pick_cards`] but with an EXPLICIT `chooser` — the player who
    /// answers the decision — instead of the effect's controller. The first mid-effect
    /// opponent decision ("your opponent trashes cards from their hand so that …"): the
    /// chooser picks from `owner`'s zone (for ST22-14, their own hand — `chooser == owner`,
    /// so the presented options are cards that player already sees; the resulting trash is
    /// public). Replay-safe like every pick (answers are consumed in order regardless of who
    /// answered them). `Decision.chooser` carries any [`Pid`] and live-match already routes
    /// decisions per seat.
    #[cfg(test)]
    pub(crate) fn pick_cards_for(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_cards_labeled(chooser, owner, zone, min, max, None)
    }

    /// As [`Self::pick_cards_for`] but tags the prompt with a card-specific [`PromptRef`].
    pub fn pick_cards_for_prompt(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_cards_labeled(chooser, owner, zone, min, max, Some(prompt.text().clone()))
    }

    /// Search the opponent's hand when the effect explicitly instructs the controller to do so.
    pub fn search_opponent_hand_prompt(
        &self,
        prompt: &PromptRef,
        intent: PickIntent,
    ) -> Result<Option<usize>, NeedDecision> {
        let Some(owner) = 1_usize.checked_sub(self.controller) else {
            return Ok(None);
        };
        let cards = self.disclose_zone_choice(self.controller, owner, CardZone::Hand);
        self.pick_indices_in(
            cards,
            self.controller,
            1,
            1,
            Some(prompt.text().clone()),
            None,
        )
        .map(|choices| choices.into_iter().next())
        .map_err(|mut decision| {
            decision.0.prompt.intent = intent;
            decision
        })
    }

    /// Let a player choose from their own hand and verify the chosen card's eligible type.
    pub fn optional_hand_trash_pick(
        &self,
        owner: Pid,
        accepted: &[CardType],
        prompt: &PromptRef,
    ) -> Result<Option<usize>, NeedDecision> {
        let chosen = self.picked_cards_for_prompt(owner, CardZone::Hand, 0, 1, prompt)?;
        Ok(chosen.into_iter().find_map(|card| {
            let definition = self.registry.get(&card.card)?;
            accepted
                .iter()
                .any(|kind| match kind {
                    CardType::Option => definition.is_option_card(),
                    CardType::Tamer => definition.is_tamer_card(),
                    _ => definition.printed_card_type() == *kind,
                })
                .then_some(card.index)
        }))
    }

    fn picked_cards_for_prompt(
        &self,
        chooser: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<PickedCard>, NeedDecision> {
        let options = self.inspect_zone_cards(chooser, chooser, zone);
        let picks = self.pick_indices_in(
            options.clone(),
            chooser,
            min,
            max,
            Some(prompt.text().clone()),
            (zone == CardZone::Security).then_some(zone),
        )?;
        Ok(picks
            .into_iter()
            .filter_map(|index| {
                options.get(index).map(|card| PickedCard {
                    index,
                    card: card.clone(),
                })
            })
            .collect())
    }

    fn pick_cards_labeled(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<usize>, NeedDecision> {
        let options = self.inspect_zone_cards(chooser, owner, zone);
        self.pick_indices_in(
            options,
            chooser,
            min,
            max,
            label,
            (zone == CardZone::Security).then_some(zone),
        )
    }

    /// The one answer/replay body behind [`Self::pick_cards_labeled`] and
    /// [`Self::picked_cards_for_prompt`], over an already-collected zone listing.
    fn pick_indices_in(
        &self,
        options: Vec<CardId>,
        chooser: Pid,
        min: u8,
        max: u8,
        label: Option<PromptText>,
        private_zone: Option<CardZone>,
    ) -> Result<Vec<usize>, NeedDecision> {
        if options.is_empty() {
            return Ok(Vec::new());
        }
        if private_zone.is_none() && options.len() < min as usize {
            return Ok((0..options.len()).collect());
        }
        let min = (min as usize).min(options.len()) as u8;
        let max = (max as usize).min(options.len()) as u8;
        if let Some(value) = self.read_answer(
            chooser,
            private_zone.is_none().then(|| Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer
                    && valid_indices(ix, options.len(), min, max)
                {
                    return Some(ix.clone());
                }
                None
            },
        ) {
            return Ok(value);
        }
        let mut prompt = self.prompt_with_label(PickIntent::Choose, label);
        if let Some(zone) = private_zone {
            let positions: Vec<usize> = (0..options.len()).collect();
            prompt = prompt.with_inspection(zone, &options, Some(&positions));
        }
        Err(self.need(Decision {
            chooser,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options,
                min,
                max,
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            },
            prompt,
        }))
    }

    /// Choose under-card slots, masking an opponent's face-down cards.
    pub(in crate::internals) fn runtime_choose_under_slots_prompt(
        &self,
        hosts: &[Iid],
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.choose_under_slots_count(hosts, (min, max), false, false, prompt)
    }

    /// Choose specified under-card slots, preserving the visibility of face-down cards.
    pub(in crate::internals) fn runtime_choose_under_slot_locations_prompt(
        &self,
        locations: &[(Iid, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_slot_locations_count(locations, bounds, false, false, prompt)
    }

    pub(in crate::internals) fn runtime_choose_under_locations_or_none_prompt(
        &self,
        locations: &[(Iid, usize)],
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_slot_locations_count(
            locations,
            (count, count),
            true,
            false,
            prompt,
        )
    }

    pub(in crate::internals) fn runtime_choose_under_trash_locations_prompt(
        &self,
        locations: &[(Iid, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_slot_locations_count(locations, bounds, false, true, prompt)
    }

    pub(in crate::internals) fn runtime_choose_under_cards_exact_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.choose_under_cards_from_hosts(&[host], accept, (count, count), prompt, false)
    }

    pub(in crate::internals) fn runtime_choose_under_card_from_hosts_prompt(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Option<SelectedUnderCard>, NeedDecision> {
        Ok(self
            .choose_under_cards_from_hosts(hosts, accept, (1, 1), prompt, false)?
            .first()
            .copied())
    }

    pub(in crate::internals) fn runtime_choose_under_slot_locations_count(
        &self,
        locations: &[(Iid, usize)],
        bounds: (u8, u8),
        allow_none: bool,
        trash_cost: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let game = self.runtime_board().raw();
        let mut cards = Vec::new();
        let mut options = Vec::new();
        let mut tiles = PileTiles::default();
        for &(host, position) in locations {
            let card = SelectedUnderCard::at(self.runtime_board().raw(), host, position);
            if cards.contains(&card) {
                continue;
            }
            let Some((owner, zone, ix)) = crate::state::find_field_instance(game, host) else {
                continue;
            };
            let Some(player) = game.players.get(owner) else {
                continue;
            };
            let inst = match zone {
                crate::state::FieldZone::Battle => player.battle.get(ix),
                crate::state::FieldZone::Breeding => player.breeding.get(ix),
            };
            let Some(inst) = inst else {
                continue;
            };
            let Some(slot) = inst
                .stack
                .get(position)
                .filter(|_| position < inst.under_len())
            else {
                continue;
            };
            let hidden = slot.face_down && owner != self.controller;
            options.push(if hidden {
                crate::decision::HIDDEN_OPTION.to_owned()
            } else {
                slot.card.number().clone()
            });
            tiles.hidden.push(hidden);
            tiles.piles.push(host);
            tiles.positions.push(position);
            if trash_cost
                && !crate::card_def::under_card_can_pay_trash_cost(
                    self,
                    &self.game.expose(host),
                    position,
                )
            {
                tiles.untrashable.push(cards.len());
            }
            cards.push(card);
        }
        if !tiles.hidden.iter().any(|&hidden| hidden) {
            tiles.hidden.clear();
        }
        Ok(self
            .pick_indices_masked_count(options, tiles, bounds, allow_none, prompt)?
            .into_iter()
            .filter_map(|index| cards.get(index).copied())
            .collect())
    }

    /// Choose an action by selecting a target from its labeled group.
    pub(in crate::internals) fn runtime_pick_field_groups_prompt(
        &self,
        groups: &[(&PromptRef, &[Iid])],
        prompt: &PromptRef,
    ) -> Result<Option<Iid>, NeedDecision> {
        let mut targets = Vec::new();
        let mut options = Vec::new();
        let groups = groups
            .iter()
            .map(|(label, candidates)| {
                let start = options.len();
                for &iid in *candidates {
                    if let Some(card) = self.runtime_iid_top_card(iid) {
                        targets.push(iid);
                        options.push(card);
                    }
                }
                PromptGroup::selection(label, (start..options.len()).collect(), (0, 1))
            })
            .collect();
        let chosen = self
            .pick_grouped_combinations_prompt(
                options,
                groups,
                vec![CardZone::Battle; targets.len()],
                (0..targets.len()).map(|i| vec![i]).collect(),
                prompt,
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped { locations, .. } = &mut needed.0.kind {
                    *locations = targets
                        .iter()
                        .map(|&iid| {
                            Some(PickLocation {
                                iid,
                                position: None,
                            })
                        })
                        .collect();
                }
                needed
            })?;
        Ok(chosen
            .first()
            .and_then(|&index| targets.get(index))
            .copied())
    }

    /// Select a compatible card and field host together, keeping field identities inside the engine.
    pub(in crate::internals) fn runtime_pick_field_pairs_prompt(
        &self,
        pairs: &[(Iid, Option<Iid>)],
        first_prompt: &PromptRef,
        second_prompt: &PromptRef,
    ) -> Result<Option<(Iid, Option<Iid>)>, NeedDecision> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        for &(a, b) in pairs {
            if !first.contains(&a) {
                first.push(a);
            }
            if let Some(b) = b
                && !second.contains(&b)
            {
                second.push(b);
            }
        }
        let ids: Vec<_> = first.iter().chain(&second).copied().collect();
        let Some(options): Option<Vec<_>> = ids
            .iter()
            .map(|&iid| self.runtime_iid_top_card(iid))
            .collect()
        else {
            return Ok(None);
        };
        let offset = first.len();
        let combinations = pairs
            .iter()
            .filter_map(|(a, b)| {
                let mut selection = vec![first.iter().position(|iid| iid == a)?];
                if let Some(b) = b {
                    selection.push(offset + second.iter().position(|iid| iid == b)?);
                }
                Some(selection)
            })
            .collect();
        let selected = self
            .pick_grouped_combinations_prompt(
                options,
                vec![
                    PromptGroup::selection(first_prompt, (0..offset).collect(), (1, 1)),
                    PromptGroup::selection(second_prompt, (offset..ids.len()).collect(), (0, 1)),
                ],
                vec![CardZone::Battle; ids.len()],
                combinations,
                first_prompt,
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped { locations, .. } = &mut needed.0.kind {
                    *locations = ids
                        .iter()
                        .map(|&iid| {
                            Some(PickLocation {
                                iid,
                                position: None,
                            })
                        })
                        .collect();
                }
                needed
            })?;
        Ok(selected
            .iter()
            .find_map(|&index| first.get(index))
            .copied()
            .map(|first| {
                (
                    first,
                    selected
                        .iter()
                        .find_map(|index| {
                            index
                                .checked_sub(offset)
                                .and_then(|index| second.get(index))
                        })
                        .copied(),
                )
            }))
    }

    pub fn pick_action_cards_prompt(
        &self,
        cards: &[CardId],
        zone: CardZone,
        actions: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<Option<(usize, usize)>, NeedDecision> {
        if cards.is_empty() || actions.is_empty() {
            return Ok(None);
        }
        let count = cards.len();
        let options: Vec<_> = actions.iter().flat_map(|_| cards.iter().cloned()).collect();
        let groups = actions
            .iter()
            .enumerate()
            .map(|(action, label)| {
                PromptGroup::selection(
                    label,
                    (action * count..(action + 1) * count).collect(),
                    (0, 1),
                )
            })
            .collect();
        let combinations = (0..options.len()).map(|i| vec![i]).collect();
        let zones = vec![zone; options.len()];
        Ok(self
            .pick_grouped_combinations_prompt(options, groups, zones, combinations, prompt)?
            .first()
            .map(|index| (index % count, index / count)))
    }

    /// Select up to two distinct source cards, assigning an action to each in answer order.
    pub fn pick_up_to_two_card_actions_prompt(
        &self,
        cards: &[CardId],
        zones: &[CardZone],
        actions: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<Vec<(usize, usize)>, NeedDecision> {
        if cards.is_empty() || actions.is_empty() {
            return Ok(Vec::new());
        }
        let count = cards.len();
        let options: Vec<_> = actions.iter().flat_map(|_| cards.iter().cloned()).collect();
        let groups = actions
            .iter()
            .enumerate()
            .map(|(action, label)| {
                PromptGroup::selection(
                    label,
                    (action * count..(action + 1) * count).collect(),
                    (0, 2),
                )
            })
            .collect();
        let mut combinations = vec![Vec::new()];
        for first in 0..options.len() {
            combinations.push(vec![first]);
            for second in first + 1..options.len() {
                if first % count != second % count {
                    combinations.push(vec![first, second]);
                }
            }
        }
        let zones = actions.iter().flat_map(|_| zones.iter().copied()).collect();
        Ok(self
            .pick_grouped_combinations_prompt(options, groups, zones, combinations, prompt)?
            .into_iter()
            .map(|index| (index % count, index / count))
            .collect())
    }

    pub(in crate::internals) fn runtime_choose_under_action_prompt(
        &self,
        locations: &[(Iid, usize)],
        actions: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<Option<(SelectedUnderCard, usize)>, NeedDecision> {
        let mut hosts: Vec<_> = locations.iter().map(|&(host, _)| host).collect();
        hosts.sort_unstable();
        hosts.dedup();
        let available = self.under_card_candidates(&hosts, |_| true);
        let cards: Vec<_> = locations
            .iter()
            .filter_map(|&(host, position)| {
                available
                    .iter()
                    .find(|(card, _)| card.host() == host && card.position() == position)
                    .cloned()
            })
            .collect();
        let options: Vec<_> = cards.iter().map(|(_, card)| card.clone()).collect();
        let selected = self
            .pick_action_cards_prompt(&options, CardZone::Under, actions, prompt)
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped { locations, .. } = &mut needed.0.kind {
                    *locations = actions
                        .iter()
                        .flat_map(|_| {
                            cards.iter().map(|(card, _)| {
                                Some(PickLocation {
                                    iid: card.host(),
                                    position: Some(card.position()),
                                })
                            })
                        })
                        .collect();
                }
                needed
            })?;
        Ok(selected.and_then(|(index, action)| cards.get(index).map(|(card, _)| (*card, action))))
    }

    pub(in crate::internals) fn runtime_pick_card_host_pair_prompt(
        &self,
        cards: Vec<CardId>,
        zone: CardZone,
        pairs: &[(usize, Iid)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, Iid)>, NeedDecision> {
        let zones = vec![zone; cards.len()];
        self.runtime_pick_card_host_pair_zones_prompt(cards, zones, pairs, card_prompt, host_prompt)
    }

    pub(in crate::internals) fn runtime_pick_card_host_pair_from_zones_prompt(
        &self,
        cards: Vec<(CardId, CardZone)>,
        pairs: &[(usize, Iid)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, Iid)>, NeedDecision> {
        let (cards, zones) = cards.into_iter().unzip();
        self.runtime_pick_card_host_pair_zones_prompt(cards, zones, pairs, card_prompt, host_prompt)
    }

    pub(in crate::internals) fn runtime_pick_card_host_pair_zones_prompt(
        &self,
        mut cards: Vec<CardId>,
        mut zones: Vec<CardZone>,
        pairs: &[(usize, Iid)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, Iid)>, NeedDecision> {
        debug_assert_eq!(cards.len(), zones.len());
        let offset = cards.len();
        let mut hosts = Vec::new();
        for &(_, iid) in pairs {
            if !hosts.contains(&iid)
                && let Some(card) = self.runtime_iid_top_card(iid)
            {
                hosts.push(iid);
                cards.push(card);
            }
        }
        let combos: Vec<_> = pairs
            .iter()
            .filter_map(|&(card, iid)| {
                (card < offset)
                    .then(|| {
                        hosts
                            .iter()
                            .position(|&host| host == iid)
                            .map(|index| vec![card, offset + index])
                    })
                    .flatten()
            })
            .collect();
        let eligible = (0..offset)
            .filter(|index| combos.iter().any(|set| set.contains(index)))
            .collect();
        let groups = vec![
            PromptGroup::selection(card_prompt, eligible, (1, 1)),
            PromptGroup::selection(host_prompt, (offset..cards.len()).collect(), (1, 1)),
        ];
        zones.extend(std::iter::repeat_n(CardZone::Battle, hosts.len()));
        let chosen = self
            .pick_grouped_combinations_prompt(cards, groups, zones, combos, card_prompt)
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped { locations, .. } = &mut needed.0.kind {
                    locations.resize(offset, None);
                    locations.extend(hosts.iter().map(|&iid| {
                        Some(PickLocation {
                            iid,
                            position: None,
                        })
                    }));
                }
                needed
            })?;
        let card = chosen.iter().copied().find(|&index| index < offset);
        let host = chosen
            .iter()
            .find_map(|&index| index.checked_sub(offset).and_then(|index| hosts.get(index)))
            .copied();
        Ok(card.zip(host))
    }

    /// Select an actual hand/trash slot and its compatible field host in one window.
    pub(in crate::internals) fn runtime_pick_zone_card_host_pair_prompt(
        &self,
        zone: CardZone,
        pairs: &[(usize, Iid)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, Iid)>, NeedDecision> {
        let pool = match zone {
            CardZone::Hand => self.runtime_board().own_hand(),
            CardZone::Trash => self.runtime_board().trash(self.controller),
            _ => return Ok(None),
        };
        let mut slots: Vec<_> = pairs
            .iter()
            .map(|(index, _)| *index)
            .filter(|&index| pool.get(index).is_some())
            .collect();
        slots.sort_unstable();
        slots.dedup();
        let cards = slots
            .iter()
            .filter_map(|&index| pool.get(index).cloned())
            .collect();
        let choices: Vec<_> = pairs
            .iter()
            .filter_map(|&(index, host)| {
                slots
                    .binary_search(&index)
                    .ok()
                    .map(|position| (position, host))
            })
            .collect();
        Ok(self
            .runtime_pick_card_host_pair_prompt(cards, zone, &choices, card_prompt, host_prompt)?
            .and_then(|(position, host)| slots.get(position).map(|&index| (index, host))))
    }

    /// Choose cards and their destination from the same board, before moving either.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn runtime_choose_faces_and_host(
        &self,
        faces: Vec<(PickFace, CardZone)>,
        bounds: (u8, u8),
        destinations: &[Iid],
        allow_none: bool,
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(Vec<usize>, Iid)>, NeedDecision> {
        let order = card_prompt.field_order(faces.iter().map(|(face, _)| match face {
            PickFace::FieldTop(iid) => Some(*iid),
            PickFace::Card(_) => None,
        }));
        let mut cards = Vec::with_capacity(faces.len());
        let mut zones = Vec::with_capacity(faces.len());
        let mut locations = Vec::with_capacity(faces.len());
        for (face, zone) in order.iter().filter_map(|&index| faces.get(index).cloned()) {
            let (card, location) = match face {
                PickFace::Card(card) => (card, None),
                PickFace::FieldTop(iid) => {
                    let Some(card) = self.runtime_iid_top_card(iid) else {
                        return Ok(None);
                    };
                    (
                        card,
                        Some(PickLocation {
                            iid,
                            position: None,
                        }),
                    )
                }
            };
            cards.push(card);
            zones.push(zone);
            locations.push(location);
        }
        self.runtime_choose_cards_and_host(
            cards,
            zones,
            bounds,
            destinations,
            allow_none,
            card_prompt,
            host_prompt,
        )
        .map(|selected| {
            selected.map(|(indices, host)| {
                let mut indices: Vec<_> = indices
                    .into_iter()
                    .filter_map(|index| order.get(index).copied())
                    .collect();
                if card_prompt.uses_legacy_field_order() {
                    indices.sort_unstable();
                }
                (indices, host)
            })
        })
        .map_err(|mut needed| {
            if let DecisionKind::ChooseGrouped {
                locations: shown, ..
            } = &mut needed.0.kind
            {
                for (shown, location) in shown.iter_mut().zip(locations) {
                    *shown = location;
                }
            }
            needed
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn runtime_choose_cards_and_host(
        &self,
        mut cards: Vec<CardId>,
        mut zones: Vec<CardZone>,
        bounds: (u8, u8),
        destinations: &[Iid],
        allow_none: bool,
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(Vec<usize>, Iid)>, NeedDecision> {
        let hosts: Vec<_> = destinations
            .iter()
            .copied()
            .filter_map(|iid| self.runtime_iid_top_card(iid).map(|card| (iid, card)))
            .collect();
        if cards.len() < usize::from(bounds.0) || hosts.is_empty() {
            return Ok(None);
        }
        let offset = cards.len();
        debug_assert_eq!(zones.len(), offset);
        zones.extend(hosts.iter().map(|_| CardZone::Battle));
        cards.extend(hosts.iter().map(|(_, card)| card.clone()));
        let groups = vec![
            PickGroup {
                label: GroupLabel::Text(card_prompt.text().clone()),
                eligible: (0..offset).collect(),
                min: bounds.0,
                max: bounds.1,
            },
            PickGroup {
                label: GroupLabel::Text(host_prompt.text().clone()),
                eligible: (offset..cards.len()).collect(),
                min: 1,
                max: 1,
            },
        ];
        let selected = self
            .pick_grouped_labeled(
                cards,
                groups,
                Some(card_prompt.text().clone()),
                Vec::new(),
                allow_none,
                zones,
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped {
                    locations,
                    headings_always,
                    ..
                } = &mut needed.0.kind
                {
                    locations.resize(offset, None);
                    locations.extend(hosts.iter().map(|(iid, _)| {
                        Some(PickLocation {
                            iid: *iid,
                            position: None,
                        })
                    }));
                    *headings_always = true;
                }
                needed
            })?;
        let host = selected.iter().find_map(|&index| {
            index
                .checked_sub(offset)
                .and_then(|index| hosts.get(index))
                .map(|(iid, _)| *iid)
        });
        Ok(host.map(|host| {
            (
                selected
                    .into_iter()
                    .filter(|&index| index < offset)
                    .collect(),
                host,
            )
        }))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn runtime_pick_materials_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<PickLocation>>,
        requirements: Vec<GroupLabel>,
        constraints: MaterialConstraints,
        min: usize,
        optional: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        if constraints.complete_selection(&[], min).is_none() {
            return Ok(Vec::new());
        }
        if let Some(indices) = self.read_answer(
            self.controller,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| match answer {
                Answer::Indices(indices)
                    if (optional && indices.is_empty())
                        || constraints.selection_complete(indices, min) =>
                {
                    Some(indices.clone())
                }
                _ => None,
            },
        ) {
            return Ok(indices);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseMaterials {
                options,
                zones,
                locations,
                requirements,
                constraints,
                min,
                optional,
                preview: None,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, Some(prompt.text().clone())),
        }))
    }

    /// Select the source cards and their destination before any placement occurs.
    pub(in crate::internals) fn runtime_choose_under_transfer_prompt(
        &self,
        locations: &[(Iid, usize)],
        bounds: (u8, u8),
        allow_none: bool,
        destinations: &[Iid],
        source_prompt: &PromptRef,
        destination_prompt: &PromptRef,
    ) -> Result<Option<(Vec<SelectedUnderCard>, Iid)>, NeedDecision> {
        let game = self.runtime_board().raw();
        let sources: Vec<_> = locations
            .iter()
            .filter_map(|&(host, position)| {
                let (owner, zone, index) = crate::state::find_field_instance(game, host)?;
                let player = game.players.get(owner)?;
                let inst = match zone {
                    crate::state::FieldZone::Battle => player.battle.get(index),
                    crate::state::FieldZone::Breeding => player.breeding.get(index),
                }?;
                let slot = inst
                    .stack
                    .get(position)
                    .filter(|_| position < inst.under_len())?;
                let number = if slot.face_down && owner != self.controller {
                    String::new()
                } else {
                    slot.card.number().clone()
                };
                Some((SelectedUnderCard::at(game, host, position), number))
            })
            .collect();
        let targets: Vec<_> = destinations
            .iter()
            .copied()
            .filter_map(|iid| self.runtime_iid_top_card(iid).map(|card| (iid, card)))
            .collect();
        if sources.len() < usize::from(bounds.0)
            || targets.is_empty()
            || bounds.0 == 0
            || bounds.0 > bounds.1
        {
            return Ok(None);
        }
        let options: Vec<_> = sources
            .iter()
            .map(|(_, card)| card.clone())
            .chain(targets.iter().map(|(_, card)| card.clone()))
            .collect();
        let source_len = sources.len();
        let constraints = MaterialConstraints {
            eligible: (0..options.len())
                .map(|index| vec![usize::from(index >= sources.len())])
                .collect(),
            capacities: vec![usize::from(bounds.1), 1],
            wildcards: Vec::new(),
            limits: vec![MaterialLimit {
                min: 1,
                indices: (source_len..options.len()).collect(),
                max: 1,
            }],
            conflicts: sources
                .iter()
                .enumerate()
                .flat_map(|(i, (card, _))| {
                    targets
                        .iter()
                        .enumerate()
                        .filter(move |(_, (host, _))| *host == card.host())
                        .map(move |(j, _)| [i, source_len + j])
                })
                .collect(),
        };
        let min = usize::from(bounds.0) + 1;
        let selected = self.runtime_pick_materials_prompt(
            options,
            sources
                .iter()
                .map(|_| CardZone::Under)
                .chain(targets.iter().map(|_| CardZone::Battle))
                .collect(),
            sources
                .iter()
                .map(|(card, _)| {
                    Some(PickLocation {
                        iid: card.host(),
                        position: Some(card.position()),
                    })
                })
                .chain(targets.iter().map(|&(iid, _)| {
                    Some(PickLocation {
                        iid,
                        position: None,
                    })
                }))
                .collect(),
            vec![
                GroupLabel::Text(source_prompt.text().clone()),
                GroupLabel::Text(destination_prompt.text().clone()),
            ],
            constraints,
            min,
            allow_none,
            source_prompt,
        )?;
        let cards = selected
            .iter()
            .filter_map(|&index| sources.get(index).map(|(card, _)| *card))
            .collect();
        let destination = selected.into_iter().find_map(|index| {
            index
                .checked_sub(sources.len())
                .and_then(|index| targets.get(index))
                .map(|&(iid, _)| iid)
        });
        Ok(destination.map(|destination| (cards, destination)))
    }

    /// Pick one available source per role; a physical card can fill only one role.
    pub(in crate::internals) fn runtime_choose_under_groups_prompt(
        &self,
        host: Iid,
        roles: &[UnderSelectionRole<'_>],
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let cards = self.under_card_candidates(&[host], |card| {
            roles.iter().any(|(_, accepts)| accepts(card))
        });
        let groups = roles
            .iter()
            .map(|(label, accepts)| PickGroup {
                label: GroupLabel::Text(label.text().clone()),
                eligible: cards
                    .iter()
                    .enumerate()
                    .filter_map(|(index, (_, card))| {
                        self.registry
                            .get(card)
                            .is_some_and(accepts)
                            .then_some(index)
                    })
                    .collect(),
                min: 1,
                max: 1,
            })
            .collect();
        let selected = self
            .pick_grouped_labeled(
                cards.iter().map(|(_, card)| card.clone()).collect(),
                groups,
                Some(prompt.text().clone()),
                Vec::new(),
                false,
                vec![CardZone::Under; cards.len()],
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped {
                    locations,
                    headings_always,
                    ..
                } = &mut needed.0.kind
                {
                    *locations = cards
                        .iter()
                        .map(|(card, _)| {
                            Some(PickLocation {
                                iid: card.host(),
                                position: Some(card.position()),
                            })
                        })
                        .collect();
                    *headings_always = true;
                }
                needed
            })?;
        Ok(selected
            .into_iter()
            .filter_map(|index| cards.get(index).map(|(card, _)| *card))
            .collect())
    }

    /// A single unrestricted under-card choice includes face-down cards, with normal visibility.
    pub(in crate::internals) fn runtime_choose_under_slot_prompt(
        &self,
        hosts: &[Iid],
        prompt: &PromptRef,
    ) -> Result<Option<SelectedUnderCard>, NeedDecision> {
        if let [host] = hosts
            && !self.offering_selection()
            && self
                .runtime_board()
                .instance(*host)
                .is_some_and(|inst| inst.digivolution_len() == 1)
        {
            return Ok(Some(SelectedUnderCard::at(
                self.runtime_board().raw(),
                *host,
                0,
            )));
        }
        Ok(self
            .runtime_choose_under_slots_prompt(hosts, 1, 1, prompt)?
            .first()
            .copied())
    }

    /// §15-7-4: a chosen source cost cannot select a protected card.
    pub(in crate::internals) fn runtime_choose_under_trash_cost_prompt(
        &self,
        host: Iid,
        count: u8,
        allow_none: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        if self
            .runtime_board()
            .digivolution_trash_positions(self.registry.raw(), host, true)
            .open
            .len()
            < usize::from(count)
        {
            return Ok(Vec::new());
        }
        if !self.offering_selection()
            && !allow_none
            && self
                .runtime_board()
                .instance(host)
                .is_some_and(|i| i.stack_len().saturating_sub(1) == usize::from(count))
        {
            return Ok((0..usize::from(count))
                .map(|position| SelectedUnderCard::at(self.runtime_board().raw(), host, position))
                .collect());
        }
        self.choose_under_slots_count(&[host], (count, count), allow_none, true, prompt)
    }

    fn choose_under_slots_count(
        &self,
        hosts: &[Iid],
        bounds: (u8, u8),
        allow_none: bool,
        trash_cost: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let locations: Vec<_> = hosts
            .iter()
            .flat_map(|&host| {
                let len = self
                    .runtime_board()
                    .instance(host)
                    .map_or(0, |inst| inst.digivolution_len());
                (0..len).map(move |position| (host, position))
            })
            .collect();
        self.runtime_choose_under_slot_locations_count(
            &locations, bounds, allow_none, trash_cost, prompt,
        )
    }

    /// The digivolution cards of `host` that `accept` admits, as the REAL slot indices. FACE-UP
    /// only — a face-down slot has no card information (§4-7-9), so it can never qualify. Each
    /// option carries `host` as its pile, so the UI can say which pile a candidate sits in and how
    /// deep: two copies of one card at different depths are otherwise the same tile, and depth is
    /// what §4-4-2 top/bottom reads are about. Fewer than `min` are taken whole without a question.
    pub(in crate::internals) fn runtime_choose_under_cards_where_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_cards_from_hosts_prompt(&[host], accept, (min, max), prompt)
    }

    /// A mandatory single-card selection needs no confirmation when only one card qualifies.
    pub(in crate::internals) fn runtime_choose_under_card_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Option<SelectedUnderCard>, NeedDecision> {
        Ok(self
            .choose_under_cards_from_hosts(&[host], accept, (1, 1), prompt, false)?
            .first()
            .copied())
    }

    pub(in crate::internals) fn runtime_choose_under_cards_from_hosts_prompt(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.choose_under_cards_from_hosts(hosts, accept, bounds, prompt, true)
    }

    fn choose_under_cards_from_hosts(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        prompt: &PromptRef,
        confirm_forced: bool,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let (cards, options): (Vec<_>, Vec<_>) = self
            .under_card_candidates(hosts, accept)
            .into_iter()
            .unzip();
        if !self.offering_selection() && !confirm_forced && cards.len() <= usize::from(bounds.0) {
            return Ok(cards);
        }
        let picks = self.pick_indices_masked(
            options,
            PileTiles {
                piles: cards.iter().map(|c| c.host).collect(),
                positions: cards.iter().map(|c| c.position()).collect(),
                ..Default::default()
            },
            bounds.0,
            bounds.1,
            prompt,
        )?;
        Ok(picks
            .into_iter()
            .filter_map(|i| cards.get(i).copied())
            .collect())
    }

    fn under_card_candidates(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(SelectedUnderCard, CardId)> {
        let game = self.runtime_board().raw();
        let mut cards = Vec::new();
        for &host in hosts {
            let Some((owner, zone, index)) = crate::state::find_field_instance(game, host) else {
                continue;
            };
            let instance = match zone {
                crate::state::FieldZone::Battle => game.players[owner].battle.get(index),
                crate::state::FieldZone::Breeding => game.players[owner].breeding.get(index),
            };
            let Some(instance) = instance else { continue };
            for (position, slot) in instance.stack.iter().take(instance.under_len()).enumerate() {
                let Some(card) = slot.face_up() else { continue };
                if self
                    .registry
                    .raw()
                    .get(card)
                    .is_none_or(|def| !accept(LiveCard::loose(def)))
                {
                    continue;
                }
                let selected = SelectedUnderCard::at(self.runtime_board().raw(), host, position);
                if cards.iter().any(|(card, _)| *card == selected) {
                    continue;
                }
                cards.push((selected, card.clone()));
            }
        }
        cards
    }

    /// Play one physical copy of each distinct printed name; identical copies need no question.
    pub(in crate::internals) fn runtime_choose_distinct_named_under_cards_prompt(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let candidates = self.under_card_candidates(hosts, accept);
        let mut groups: Vec<(String, Vec<(SelectedUnderCard, CardId)>)> = Vec::new();
        for (card, id) in candidates {
            let Some(def) = self.registry.raw().get(&id) else {
                continue;
            };
            let name =
                crate::card_def::name_identity_key(def.name, crate::in_collision_family(def));
            if let Some((_, group)) = groups.iter_mut().find(|(key, _)| *key == name) {
                group.push((card, id));
            } else {
                groups.push((name, vec![(card, id)]));
            }
        }
        let mut selected = Vec::new();
        for (_, group) in groups {
            let Some((first, id)) = group.first() else {
                continue;
            };
            if group.iter().all(|(_, other)| other == id) {
                selected.push(*first);
                continue;
            }
            let locations: Vec<_> = group
                .iter()
                .map(|(card, _)| (card.host, card.position()))
                .collect();
            selected.extend(self.runtime_choose_under_locations_prompt(
                &locations,
                (1, 1),
                prompt,
            )?);
        }
        Ok(selected)
    }

    pub(in crate::internals) fn runtime_choose_under_card_group_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        label: &crate::HeadingRef,
        prompt: &PromptRef,
    ) -> Result<Option<SelectedUnderCard>, NeedDecision> {
        let candidates = self.under_card_candidates(&[host], accept);
        Ok(self
            .pick_grouped_prompt(
                candidates.iter().map(|(_, id)| id.clone()).collect(),
                vec![PromptGroup {
                    label: GroupLabel::Text(label.clone()),
                    eligible: (0..candidates.len()).collect(),
                    min: 1,
                    max: 1,
                }],
                prompt,
            )?
            .first()
            .and_then(|&index| candidates.get(index).map(|(card, _)| *card)))
    }

    pub(in crate::internals) fn runtime_choose_under_cards_distinct_names_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_cards_distinct_names_count_prompt(
            host,
            accept,
            (count, count),
            prompt,
        )
    }

    pub(in crate::internals) fn runtime_choose_under_cards_distinct_names_count_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let candidates = self.under_card_candidates(&[host], accept);
        let keys: Vec<_> = candidates
            .iter()
            .filter_map(|(_, id)| self.registry.raw().get(id))
            .map(|card| {
                crate::card_def::name_identity_key(card.name, crate::in_collision_family(card))
            })
            .collect();
        if keys.iter().collect::<std::collections::HashSet<_>>().len() < usize::from(bounds.0) {
            return Ok(Vec::new());
        }
        if !self.offering_selection()
            && bounds.0 == bounds.1
            && candidates.len() == usize::from(bounds.0)
            && no_dups(&keys)
        {
            return Ok(candidates.into_iter().map(|(card, _)| card).collect());
        }
        let picks = self.pick_indices_masked_count(
            candidates.iter().map(|(_, id)| id.clone()).collect(),
            PileTiles {
                name_keys: keys,
                piles: vec![host; candidates.len()],
                positions: candidates.iter().map(|(card, _)| card.position()).collect(),
                ..Default::default()
            },
            bounds,
            false,
            prompt,
        )?;
        Ok(picks
            .into_iter()
            .filter_map(|index| candidates.get(index).map(|(card, _)| *card))
            .collect())
    }

    pub(in crate::internals) fn runtime_choose_under_cards_from_one_host_count_prompt(
        &self,
        hosts: &[Iid],
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        distinct_names: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let cards = self.under_card_candidates(hosts, accept);
        let keys: Vec<_> = cards
            .iter()
            .map(|(_, id)| {
                self.registry.raw().get(id).map(|card| {
                    crate::card_def::name_identity_key(card.name, crate::in_collision_family(card))
                })
            })
            .collect();
        if hosts.len() == 1 {
            let selected = self.pick_indices_masked_count(
                cards.iter().map(|(_, id)| id.clone()).collect(),
                PileTiles {
                    name_keys: if distinct_names {
                        keys.iter().flatten().cloned().collect()
                    } else {
                        Vec::new()
                    },
                    piles: cards.iter().map(|(card, _)| card.host()).collect(),
                    positions: cards.iter().map(|(card, _)| card.position()).collect(),
                    ..Default::default()
                },
                bounds,
                false,
                prompt,
            )?;
            return Ok(selected
                .into_iter()
                .filter_map(|index| cards.get(index).map(|(card, _)| *card))
                .collect());
        }
        let conflicts =
            cards
                .iter()
                .enumerate()
                .flat_map(|(first, (card, _))| {
                    let keys = &keys;
                    cards.iter().enumerate().skip(first + 1).filter_map(
                        move |(second, (other, _))| {
                            (card.host() != other.host()
                                || (distinct_names && keys.get(first) == keys.get(second)))
                            .then_some([first, second])
                        },
                    )
                })
                .collect();
        let selected = self.runtime_pick_materials_prompt(
            cards.iter().map(|(_, id)| id.clone()).collect(),
            vec![CardZone::Under; cards.len()],
            cards
                .iter()
                .map(|(card, _)| {
                    Some(PickLocation {
                        iid: card.host(),
                        position: Some(card.position()),
                    })
                })
                .collect(),
            vec![GroupLabel::Text(prompt.text().clone())],
            MaterialConstraints {
                eligible: vec![vec![0]; cards.len()],
                capacities: vec![usize::from(bounds.1)],
                wildcards: Vec::new(),
                conflicts,
                limits: Vec::new(),
            },
            usize::from(bounds.0),
            false,
            prompt,
        )?;
        Ok(selected
            .into_iter()
            .filter_map(|index| cards.get(index).map(|(card, _)| *card))
            .collect())
    }

    /// The selected source order also supplies the placement order; destination tiles are excluded.
    pub fn for_ordered_placement<T>(
        &self,
        selection: Result<T, NeedDecision>,
        excluded_zones: &[CardZone],
    ) -> Result<T, NeedDecision> {
        selection.map_err(|mut needed| {
            let (options, zones) = match needed.0.kind.selection_kind() {
                DecisionKind::ChooseCards { options, zones, .. }
                | DecisionKind::ChooseGrouped { options, zones, .. }
                | DecisionKind::ChooseMaterials { options, zones, .. }
                | DecisionKind::ChooseCardsSumCapped { options, zones, .. } => (options, zones),
                _ => return needed,
            };
            needed.0.prompt.selection_order = (0..options.len())
                .filter(|&index| {
                    zones
                        .get(index)
                        .is_none_or(|zone| !excluded_zones.contains(zone))
                })
                .collect();
            needed
        })
    }

    /// Choose one copy of every available name together, or decline the entire set.
    pub(in crate::internals) fn runtime_choose_under_cards_one_each_name_or_none_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        label: &crate::HeadingRef,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let candidates = self.under_card_candidates(&[host], accept);
        let mut groups: Vec<(String, PromptGroup)> = Vec::new();
        for (index, (_, id)) in candidates.iter().enumerate() {
            let Some(def) = self.registry.raw().get(id) else {
                continue;
            };
            let key = crate::card_def::name_identity_key(def.name, crate::in_collision_family(def));
            if let Some((_, group)) = groups.iter_mut().find(|(name, _)| *name == key) {
                group.eligible.push(index);
            } else {
                groups.push((
                    key,
                    PromptGroup {
                        label: GroupLabel::Text(label.clone()),
                        eligible: vec![index],
                        min: 1,
                        max: 1,
                    },
                ));
            }
        }
        let picked = self.pick_grouped_or_none_prompt(
            candidates.iter().map(|(_, id)| id.clone()).collect(),
            groups.into_iter().map(|(_, group)| group).collect(),
            vec![CardZone::Under; candidates.len()],
            prompt,
        )?;
        Ok(picked
            .into_iter()
            .filter_map(|i| candidates.get(i).map(|(card, _)| *card))
            .collect())
    }

    /// [`Self::pick_indices_in`] over the cards under field instances: `hidden[i]` marks an
    /// option whose identity the chooser may not see, `piles[i]` the instance it sits under.
    /// Fewer options than `min` are taken whole without a question.
    fn pick_indices_masked(
        &self,
        options: Vec<CardId>,
        tiles: PileTiles,
        min: u8,
        max: u8,
        label: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_indices_masked_count(options, tiles, (min, max), false, label)
    }

    fn pick_indices_masked_count(
        &self,
        options: Vec<CardId>,
        tiles: PileTiles,
        bounds: (u8, u8),
        allow_none: bool,
        label: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let (min, max) = bounds;
        if options.is_empty() {
            return Ok(Vec::new());
        }
        if !allow_none && options.len() < min as usize {
            return Ok((0..options.len()).collect());
        }
        let min = (min as usize).min(options.len()) as u8;
        let max = (max as usize).min(options.len()) as u8;
        let allow_none = allow_none && !self.offering_selection();
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer
                    && ((allow_none && ix.is_empty())
                        || (valid_indices(ix, options.len(), min, max)
                            && ix.iter().filter(|i| !tiles.untrashable.contains(i)).count()
                                >= usize::from(min)
                            && (tiles.name_keys.is_empty()
                                || no_dups(
                                    &ix.iter()
                                        .filter_map(|&i| tiles.name_keys.get(i))
                                        .collect::<Vec<_>>(),
                                ))))
                {
                    return Some(ix.clone());
                }
                None
            },
        ) {
            return Ok(value);
        }
        let mut prompt = self.prompt_with_label(PickIntent::Choose, Some(label.text().clone()));
        // Ordinary up-to processing may include protected cards; typed costs supply only payable candidates.
        if min == max {
            prompt.untrashable_options = tiles.untrashable;
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseCards {
                locations: tiles
                    .piles
                    .iter()
                    .zip(&tiles.positions)
                    .map(|(&iid, &position)| {
                        Some(PickLocation {
                            iid,
                            position: Some(position),
                        })
                    })
                    .collect(),
                min,
                max,
                zones: if tiles.piles.len() == options.len() {
                    vec![CardZone::Under; options.len()]
                } else {
                    vec![]
                },
                name_keys: tiles.name_keys,
                hidden: tiles.hidden,
                piles: tiles.piles,
                positions: tiles.positions,
                options,
                allow_none,
            },
            prompt,
        }))
    }

    /// As [`Self::pick_from_cards`] but tags the prompt with a card-specific [`PromptRef`].
    pub fn pick_from_cards_prompt(
        &self,
        options: Vec<CardId>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_labeled(options, min, max, Vec::new(), Some(prompt.text().clone()))
    }

    /// As [`Self::pick_from_cards_prompt`], but an option may name a FIELD INSTANCE instead of a
    /// card: the engine substitutes the face that instance currently shows (§3-1-2 — what stands
    /// on the field is public). An effect can therefore offer "this Digimon's own top card"
    /// beside hand cards without ever holding that top's printed id — the read `top_card_def`
    /// closed. Answers are still positions in `options`. An instance with no top contributes an
    /// empty face rather than shifting the positions.
    pub(in crate::internals) fn runtime_pick_from_faces_prompt(
        &self,
        options: &[PickFace],
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.runtime_pick_from_faces_zoned_prompt(options, Vec::new(), min, max, prompt)
    }

    /// Mixed-source display without exposing a field card's printed identity to the effect.
    pub(in crate::internals) fn runtime_pick_from_faces_zoned_prompt(
        &self,
        options: &[PickFace],
        zones: Vec<CardZone>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let order = prompt.field_order(options.iter().map(|face| match face {
            PickFace::FieldTop(iid) => Some(*iid),
            PickFace::Card(_) => None,
        }));
        let zones = order
            .iter()
            .filter_map(|&index| zones.get(index).copied())
            .collect();
        let locations: Vec<_> = order
            .iter()
            .filter_map(|&index| options.get(index))
            .map(|face| match face {
                PickFace::FieldTop(iid) => Some(PickLocation {
                    iid: *iid,
                    position: None,
                }),
                PickFace::Card(_) => None,
            })
            .collect();
        let faces: Vec<CardId> = order
            .iter()
            .filter_map(|&index| options.get(index))
            .map(|o| match o {
                PickFace::Card(c) => c.clone(),
                PickFace::FieldTop(iid) => {
                    crate::sim::field_top_display_id(self.runtime_board().raw(), *iid)
                        .unwrap_or_default()
                }
            })
            .collect();
        self.pick_from_cards_labeled(faces, min, max, zones, Some(prompt.text().clone()))
            .map_err(|mut needed| {
                if locations.iter().any(Option::is_some)
                    && let DecisionKind::ChooseCards {
                        locations: shown, ..
                    } = &mut needed.0.kind
                {
                    *shown = locations;
                }
                needed
            })
            .map(|indices| {
                let mut indices: Vec<_> = indices
                    .into_iter()
                    .filter_map(|index| order.get(index).copied())
                    .collect();
                if prompt.uses_legacy_field_order() {
                    indices.sort_unstable();
                }
                indices
            })
    }

    /// As [`Self::pick_from_cards_prompt`] but carries a per-option source `zones` list (parallel to
    /// `options`) so the UI can tag each candidate by zone — for a pick that spans SEVERAL zones at
    /// once (ST23-15 "play 1 … from your hand or trash"). Display only; the answer is still indices.
    pub fn pick_from_cards_zoned_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_labeled(options, min, max, zones, Some(prompt.text().clone()))
    }

    /// Whether the source can fill either exact-name slot of this card's Blast DNA keyword.
    pub(in crate::internals) fn runtime_blast_dna_material_available(
        &self,
        source: DnaSource,
        into: &CardDef,
    ) -> bool {
        let reader = crate::sim::Reader::on(self.runtime_board(), self.registry.raw());
        into.blast_dna.is_some_and(|names| {
            names
                .iter()
                .any(|name| reader.dna_material_named(self.controller, source, into, name))
        })
    }

    /// The shared DNA qualification query for a target and mixed-zone sources.
    pub(in crate::internals) fn runtime_mixed_dna_from_hand_available(
        &self,
        target_index: usize,
        sources: [DnaSource; 2],
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .mixed_dna_from_hand_available(self.controller, target_index, sources)
    }

    /// Whether a complete Blast-DNA selection satisfies both specified names and its DNA line.
    pub(in crate::internals) fn runtime_blast_dna_set_available(
        &self,
        target_index: usize,
        field: &DnaSourceCand,
        hand: &DnaSourceCand,
    ) -> bool {
        let &DnaSourceCand::Field(iid) = field else {
            return false;
        };
        let &DnaSourceCand::Zone {
            zone: CardZone::Hand,
            index,
            ..
        } = hand
        else {
            return false;
        };
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .blast_dna_from_hand_available(
                self.controller,
                target_index,
                [DnaSource::Field(iid), DnaSource::Hand(index)],
            )
    }

    pub(in crate::internals) fn runtime_effect_dna_from_hand_available(
        &self,
        hand_index: usize,
        sources: [Iid; 2],
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .dna_cost_core(self.controller, hand_index, sources)
            .is_some()
    }

    pub(in crate::internals) fn runtime_link_condition_ok(
        &self,
        card: &CardId,
        player: Pid,
        target: Iid,
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .link_condition_ok(card, player, target)
    }

    pub(in crate::internals) fn runtime_link_condition_ok_top(
        &self,
        iid: Iid,
        player: Pid,
        target: Iid,
    ) -> bool {
        crate::sim::Reader::on(self.runtime_board(), self.registry.raw())
            .link_condition_ok_top(iid, player, target)
    }

    /// Return each original candidate index together with its engine-issued source.
    pub(in crate::internals) fn runtime_choose_link_sources_prompt(
        &self,
        own_host: Option<Iid>,
        candidates: &[LinkCandidate],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<(usize, LinkCardSource)>, NeedDecision> {
        let resolved = self.link_selection_candidates(own_host, candidates);
        let picked = self.runtime_pick_from_located_cards_prompt(
            resolved.iter().map(|v| v.card.clone()).collect(),
            resolved.iter().map(|v| v.zone).collect(),
            resolved.iter().map(|v| v.location.clone()).collect(),
            bounds,
            prompt,
        )?;
        Ok(picked
            .into_iter()
            .filter_map(|index| resolved.get(index).map(|v| (v.index, v.source)))
            .collect())
    }

    fn link_selection_candidates(
        &self,
        own_host: Option<Iid>,
        candidates: &[LinkCandidate],
    ) -> Vec<LinkSelectionCandidate> {
        let mut resolved: Vec<LinkSelectionCandidate> = Vec::new();
        for (index, candidate) in candidates.iter().enumerate() {
            let (source, id, zone, location) = match *candidate {
                LinkCandidate::Hand(slot) => {
                    let Some(id) = self.runtime_board().own_hand().get(slot) else {
                        continue;
                    };
                    (LinkCardSource::Hand(slot), id.clone(), CardZone::Hand, None)
                }
                LinkCandidate::Trash(slot) => {
                    let Some(id) = self.runtime_board().trash(self.controller).get(slot) else {
                        continue;
                    };
                    (
                        LinkCardSource::Trash(slot),
                        id.clone(),
                        CardZone::Trash,
                        None,
                    )
                }
                LinkCandidate::OwnStack(_) | LinkCandidate::SourceStack { .. } => {
                    let (host, position, own) = match *candidate {
                        LinkCandidate::OwnStack(position) => {
                            let Some(host) = own_host else { continue };
                            (host, position, true)
                        }
                        LinkCandidate::SourceStack { src, stack_idx } => (src, stack_idx, false),
                        _ => continue,
                    };
                    let card = SelectedUnderCard::at(self.runtime_board().raw(), host, position);
                    let Some((_, id)) = self
                        .under_card_candidates(&[host], |_| true)
                        .into_iter()
                        .find(|(value, _)| *value == card)
                    else {
                        continue;
                    };
                    let source = if own {
                        LinkCardSource::OwnStack(card)
                    } else {
                        LinkCardSource::SourceStack { card }
                    };
                    (
                        source,
                        id,
                        CardZone::Under,
                        Some(PickLocation {
                            iid: host,
                            position: Some(position),
                        }),
                    )
                }
                LinkCandidate::Battle { iid } => {
                    let game = self.runtime_board().raw();
                    let Some(id) = crate::state::find_instance(game, iid)
                        .and_then(|(p, i)| game.players[p].battle[i].stack.last())
                        .and_then(StackCard::face_up)
                    else {
                        continue;
                    };
                    (
                        LinkCardSource::Battle { iid },
                        id.clone(),
                        CardZone::Battle,
                        Some(PickLocation {
                            iid,
                            position: None,
                        }),
                    )
                }
            };
            if resolved.iter().any(|existing| existing.source == source) {
                continue;
            }
            resolved.push(LinkSelectionCandidate {
                index,
                source,
                card: id,
                zone,
                location,
            });
        }
        resolved
    }

    pub(in crate::internals) fn runtime_choose_link_pair_prompt(
        &self,
        own_host: Option<Iid>,
        candidates: &[LinkCandidate],
        pairs: &[(usize, Iid)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(LinkCardSource, Iid)>, NeedDecision> {
        let sources = self.link_selection_candidates(own_host, candidates);
        let valid: Vec<_> = pairs
            .iter()
            .filter_map(|&(index, host)| {
                sources
                    .iter()
                    .position(|source| source.index == index)
                    .map(|position| (position, host))
            })
            .collect();
        let selected = self
            .runtime_pick_card_host_pair_prompt(
                sources.iter().map(|source| source.card.clone()).collect(),
                CardZone::Hand,
                &valid,
                card_prompt,
                host_prompt,
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped {
                    locations, zones, ..
                } = &mut needed.0.kind
                {
                    for (index, source) in sources.iter().enumerate() {
                        if let Some(zone) = zones.get_mut(index) {
                            *zone = source.zone;
                        }
                        if let Some(location) = locations.get_mut(index) {
                            *location = source.location.clone();
                        }
                    }
                }
                needed
            })?;
        Ok(selected
            .and_then(|(index, host)| sources.get(index).map(|source| (source.source, host))))
    }

    /// Choose a complete source set; each index refers to the supplied physical location.
    pub(in crate::internals) fn runtime_choose_under_sets_prompt(
        &self,
        locations: &[(Iid, usize)],
        combinations: Vec<Vec<usize>>,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        let mut hosts: Vec<_> = locations.iter().map(|&(host, _)| host).collect();
        hosts.sort_unstable();
        hosts.dedup();
        let available = self.under_card_candidates(&hosts, |_| true);
        let Some(cards): Option<Vec<_>> = locations
            .iter()
            .map(|&(host, position)| {
                available
                    .iter()
                    .find(|(card, _)| card.host() == host && card.position() == position)
                    .cloned()
            })
            .collect()
        else {
            return Ok(Vec::new());
        };
        let groups = vec![PromptGroup::selection(
            prompt,
            (0..cards.len()).collect(),
            (0, u8::MAX),
        )];
        let picked = self
            .pick_grouped_combinations_prompt(
                cards.iter().map(|(_, card)| card.clone()).collect(),
                groups,
                vec![CardZone::Under; cards.len()],
                combinations,
                prompt,
            )
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped {
                    locations: shown, ..
                } = &mut needed.0.kind
                {
                    *shown = cards
                        .iter()
                        .map(|(card, _)| {
                            Some(PickLocation {
                                iid: card.host(),
                                position: Some(card.position()),
                            })
                        })
                        .collect();
                }
                needed
            })?;
        Ok(picked
            .into_iter()
            .filter_map(|index| cards.get(index).map(|(card, _)| *card))
            .collect())
    }

    pub(in crate::internals) fn runtime_choose_under_locations_prompt(
        &self,
        locations: &[(Iid, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        self.runtime_choose_under_slot_locations_count(locations, bounds, false, false, prompt)
    }

    /// Choose physical sources; labels and locations come from those sources, not caller text.
    pub(in crate::internals) fn runtime_choose_card_sources_prompt(
        &self,
        sources: &[SelectionSource],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedSource>, NeedDecision> {
        self.choose_card_sources(sources, bounds, false, prompt)
    }

    fn choose_card_sources(
        &self,
        sources: &[SelectionSource],
        bounds: (u8, u8),
        trash_cost: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedSource>, NeedDecision> {
        let mut choices = Vec::new();
        let mut options = Vec::new();
        let mut zones = Vec::new();
        let mut locations = Vec::new();
        for source in sources {
            let (chosen, card, zone, location) = match *source {
                SelectionSource::Link { host, position } => {
                    let Some(inst) = self.runtime_board().instance(host) else {
                        continue;
                    };
                    let Some((_, def)) = inst
                        .link_cards(self.registry.raw())
                        .find(|(index, _)| *index == position)
                    else {
                        continue;
                    };
                    (
                        SelectedSource::Link { host, position },
                        def.definition().number.to_owned(),
                        CardZone::Battle,
                        None,
                    )
                }
                SelectionSource::Hand(index) => {
                    let Some(card) = self.runtime_board().own_hand().get(index).cloned() else {
                        continue;
                    };
                    (SelectedSource::Hand(index), card, CardZone::Hand, None)
                }
                SelectionSource::Trash(index) => {
                    let Some(card) = self
                        .runtime_board()
                        .trash(self.controller)
                        .get(index)
                        .cloned()
                    else {
                        continue;
                    };
                    (SelectedSource::Trash(index), card, CardZone::Trash, None)
                }
                SelectionSource::Under { host, position } => {
                    let game = self.runtime_board().raw();
                    let Some((owner, zone, index)) = crate::state::find_field_instance(game, host)
                    else {
                        continue;
                    };
                    let instance = match zone {
                        crate::state::FieldZone::Battle => game.players[owner].battle.get(index),
                        crate::state::FieldZone::Breeding => {
                            game.players[owner].breeding.get(index)
                        }
                    };
                    let Some(instance) = instance else { continue };
                    if position >= instance.under_len() {
                        continue;
                    }
                    let Some(card) = instance.stack.get(position).and_then(|slot| slot.face_up())
                    else {
                        continue;
                    };
                    let selected =
                        SelectedUnderCard::at(self.runtime_board().raw(), host, position);
                    let zone = if instance
                        .stack
                        .last()
                        .and_then(|slot| slot.face_up())
                        .and_then(|card| self.registry.raw().get(card))
                        .is_some_and(|d| d.card_type == CardType::Tamer)
                    {
                        CardZone::UnderTamer
                    } else {
                        CardZone::Under
                    };
                    (
                        SelectedSource::Under(selected),
                        card.clone(),
                        zone,
                        Some(PickLocation {
                            iid: host,
                            position: Some(position),
                        }),
                    )
                }
            };
            if choices.contains(&chosen) {
                continue;
            }
            choices.push(chosen);
            options.push(card);
            zones.push(zone);
            locations.push(location);
        }
        let picks = if trash_cost {
            self.runtime_pick_from_located_trash_cost_prompt(
                options, zones, locations, bounds, prompt,
            )?
        } else {
            self.runtime_pick_from_located_cards_prompt(options, zones, locations, bounds, prompt)?
        };
        Ok(picks
            .into_iter()
            .filter_map(|i| choices.get(i).copied())
            .collect())
    }

    fn trash_source_op(&self, source: SelectedSource) -> Option<Op> {
        match source {
            SelectedSource::Hand(index) => Some(Op::TrashFromHand {
                player: self.controller,
                indices: vec![index],
            }),
            SelectedSource::Under(card) => Some(Op::TrashDigivolutionAt {
                iid: card.host,
                stack_indices: vec![card],
                count: None,
            }),
            SelectedSource::Link { host, position } => Some(Op::TrashLinkAt {
                iid: host,
                index: position,
            }),
            SelectedSource::Trash(_) => None,
        }
    }

    /// Preserve the visible source of each candidate without changing answer identity.
    pub(in crate::internals) fn runtime_pick_from_located_cards_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<PickLocation>>,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_zoned_prompt(options, zones, bounds.0, bounds.1, prompt)
            .map_err(|mut need| {
                if let DecisionKind::ChooseCards {
                    locations: target,
                    options,
                    ..
                } = &mut need.0.kind
                    && locations.len() == options.len()
                {
                    *target = locations;
                }
                need
            })
    }

    /// A mixed-zone trash payment keeps protected source cards visible but cannot select them.
    pub(in crate::internals) fn runtime_pick_from_located_trash_cost_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<PickLocation>>,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        if (!zones.is_empty() && zones.len() != options.len()) || locations.len() != options.len() {
            return Ok(Vec::new());
        }
        let mut open_by_host = std::collections::BTreeMap::new();
        let untrashable: Vec<usize> = locations
            .iter()
            .enumerate()
            .filter_map(|(index, location)| {
                let Some(PickLocation {
                    iid,
                    position: Some(position),
                }) = location
                else {
                    return None;
                };
                let open = open_by_host.entry(*iid).or_insert_with(|| {
                    self.runtime_board()
                        .digivolution_trash_positions(self.registry.raw(), *iid, true)
                        .open
                });
                (!open.contains(position)).then_some(index)
            })
            .collect();
        if options.len().saturating_sub(untrashable.len()) < usize::from(bounds.0) {
            return Ok(Vec::new());
        }
        self.pick_indices_masked_count(
            options,
            PileTiles {
                untrashable,
                ..PileTiles::default()
            },
            bounds,
            false,
            prompt,
        )
        .map_err(|mut need| {
            if let DecisionKind::ChooseCards {
                zones: target_zones,
                locations: target_locations,
                ..
            } = &mut need.0.kind
            {
                *target_zones = zones;
                *target_locations = locations;
            }
            need
        })
    }

    pub fn inspected_egg_card(
        &self,
        egg: &crate::InspectedEgg<crate::CardIdentities>,
    ) -> Option<LiveCard<'static>> {
        let game = self.reference_game();
        let egg = self.resolve_card_references(
            egg.clone()
                .map_references(&mut crate::internals::reference::LowerReferences::new(game)),
        )?;
        if !self
            .decisions?
            .can_use_card(self.read_root, ZoneId::EggDeck(egg.owner), egg.reference)
        {
            return None;
        }
        let card = egg.current_top(game, self.controller)?;
        if self.runtime_board().probe_reads().is_some_and(|reads| {
            reads.blocks_known_identity(KnownIdentity::private(egg.owner), self.controller)
        }) {
            return None;
        }
        self.registry.get(card.number())
    }

    /// Printed type of this engine-issued public Security card, never a hidden-zone lookup.
    pub fn revealed_security_card_type(
        &self,
        receipt: &crate::RevealedCardReceiptData<crate::CardIdentities>,
    ) -> Option<CardType> {
        let card = self.resolve_card_references(receipt.clone().map_references(
            &mut crate::internals::reference::LowerReferences::new(self.reference_game()),
        ))?;
        let board = self.runtime_board();
        let held = board.raw().owned_public_security(card.0)?;
        if held.root.is_none() || held.root != self.read_root {
            return None;
        }
        let physical = held.slots.first()?.as_ref()?;
        self.registry
            .raw()
            .get(physical.number())
            .map(|def| def.card_type)
    }

    /// Public cards already revealed by a completed op; this never reads the source zone.
    pub(in crate::internals) fn runtime_revealed(&self, batch: RevealBatch) -> Vec<RevealedCard> {
        crate::revealed::owned_revealed_cards(
            self.runtime_board().raw(),
            self.registry.raw(),
            batch,
        )
    }

    /// As [`Self::pick_from_cards_prompt`], but the pick is over a REVEAL: `revealed` is every
    /// card the reveal turned face up (index 0 = deck top), while `options` holds only those that
    /// qualify. The player has to see all of them — otherwise "choose from the revealed cards"
    /// shows a list with no way to tell what was passed over. §3-1-2 makes revealed cards public,
    /// so carrying them leaks nothing. `eligible` marks which POSITIONS in `revealed` the pick may
    /// take, so the UI never has to infer that from card numbers (two copies of the same card in
    /// one reveal are not interchangeable once an earlier pick has taken one). Display only; the
    /// answer is still indices into `options`.
    pub(crate) fn pick_from_revealed_prompt(
        &self,
        revealed: &[RevealedCard],
        eligible: &[RevealPosition],
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_revealed_counted(revealed, eligible, 1, 1, prompt)
    }

    /// [`Self::pick_from_revealed_prompt`] with the count opened up: "you MAY play 1" (0..=1),
    /// "any number" (0..=n) and the mandatory single pick are the same question asked with
    /// different bounds, and every one of them owes the player the same reveal row.
    ///
    /// The options are DERIVED from `eligible` rather than passed in. They used to be a separate
    /// argument, and six card files had paired them with a different candidate list than the one
    /// `eligible` came from — the second pick of a two-step reveal typically, where the pool
    /// narrows between the steps. Nothing detects that: the answer still resolves through the
    /// caller's own list, so only the row is wrong, and only for the reveals where the two lists
    /// differ. Deriving them makes the mismatch unrepresentable.
    pub(crate) fn pick_from_revealed_counted(
        &self,
        revealed: &[RevealedCard],
        eligible: &[RevealPosition],
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let options: Vec<CardId> = eligible
            .iter()
            .filter_map(|i| revealed.get(i.0))
            .map(|r| r.card().clone())
            .collect();
        match self.pick_from_cards_labeled(
            options,
            min,
            max,
            Vec::new(),
            Some(prompt.text().clone()),
        ) {
            Err(mut e) => {
                // `eligible` IS the filter's output here — the options were built from it — so the
                // positions it omits are the ones that were tested and rejected.
                e.0.prompt.revealed = self.revealed_view(revealed, eligible, Some(eligible));
                Err(e)
            }
            Ok(chosen) => {
                // Remember what this pick consumed, so a LATER pause in the same run can say "you
                // took that one" rather than the untrue "does not qualify". `chosen` indexes the
                // options, `eligible[k]` is the position that produced option k, and the card
                // there knows its own deck offset. Recorded on the resolved path only — a pick
                // that is still asking has taken nothing.
                let mut taken = self.taken_reveal_offsets.borrow_mut();
                for &k in &chosen {
                    if let Some(r) = eligible.get(k).and_then(|i| revealed.get(i.0)) {
                        taken.push(r.offset);
                    }
                }
                drop(taken);
                Ok(chosen)
            }
        }
    }

    /// Attach a reveal to a question that did NOT test it — the reveal is context, not the answer.
    ///
    /// Some cards reveal cards and then ask about something else entirely: BT16-060 turns up three
    /// and the number of matches sets a cost reduction, then asks which Digimon to reduce. The pick
    /// is over the board, so nothing in the reveal is selectable, but the three cards are the whole
    /// reason the number is what it is, and the player has no other way to see them.
    ///
    /// The name is the contract: no filter ran, so no tile may be labelled "doesn't qualify"
    /// because no eligibility test was applied. This is why
    /// this one takes no position list at all rather than an empty one. An empty list would have
    /// had to mean both "nothing was tested" and "everything was tested and nothing passed", and
    /// those two want opposite labels on every tile.
    pub fn with_revealed<T>(
        &self,
        revealed: &[RevealedCard],
        r: Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        match r {
            Err(mut e) => {
                e.0.prompt.revealed = self.revealed_view(revealed, &[], None);
                Err(e)
            }
            ok => ok,
        }
    }

    /// A yes/no about a REVEAL, carrying the reveal row. "Do you want to use this?" asked before
    /// the player can see what was turned up is a blind decision — and the gate is the point where
    /// the effect is spent, so it is the answer that matters most.
    ///
    /// The gate is asked over the whole reveal; optional selections use the card picker.
    pub fn pick_yesno_from_revealed_prompt(
        &self,
        revealed: &[RevealedCard],
        prompt: &PromptRef,
    ) -> Result<bool, NeedDecision> {
        self.with_revealed(revealed, self.pick_yesno_prompt(prompt))
    }

    pub(in crate::internals) fn runtime_pick_revealed_and_hosts_prompt(
        &self,
        revealed: &[&RevealedCard],
        hosts: &[(Iid, CardId)],
        groups: Vec<PromptGroup>,
        combinations: Vec<Vec<usize>>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let options: Vec<_> = revealed
            .iter()
            .map(|card| card.card().clone())
            .chain(hosts.iter().map(|(_, card)| card.clone()))
            .collect();
        let zones = (0..options.len())
            .map(|i| {
                if i < revealed.len() {
                    CardZone::Deck
                } else {
                    CardZone::Battle
                }
            })
            .collect();
        self.pick_grouped_combinations_prompt(options, groups, zones, combinations, prompt)
            .map_err(|mut needed| {
                if let DecisionKind::ChooseGrouped {
                    locations,
                    headings_always,
                    ..
                } = &mut needed.0.kind
                {
                    locations.resize(revealed.len(), None);
                    locations.extend(hosts.iter().map(|(iid, _)| {
                        Some(PickLocation {
                            iid: *iid,
                            position: None,
                        })
                    }));
                    *headings_always = true;
                }
                needed
            })
    }

    /// A grouped pick whose options ARE the reveal: every revealed card is a tile and the groups
    /// say which requirement each one satisfies, so the ones matching nothing are already on
    /// screen as unselectable leftovers. What was missing is everything the entries carry —
    /// the ordinals that tell two identical copies apart, and the reveal-scoped identity clauses
    /// that explain why a card printed Lv.5 sits in a Lv.6 group.
    pub fn pick_grouped_from_revealed_prompt(
        &self,
        revealed: &[RevealedCard],
        groups: Vec<RevealGroup>,
        prompt: &PromptRef,
    ) -> Result<Vec<DeckOffset>, NeedDecision> {
        self.pick_grouped_from_revealed_inner(revealed, groups, prompt, false)
    }

    /// As [`Self::pick_grouped_from_revealed_prompt`] but the chosen cards must have
    /// "different colors" (§4-25 / Q6099, BT12-086): a pair is illegal ONLY when both cards
    /// are mono-colour of the same colour — a multi-colour card's colours may be referenced
    /// as differing combinations, so it pairs with anything. The window ships the per-option
    /// PRINTED colour sets ([`DecisionKind::ChooseGrouped`]'s `color_sets`) so the UI greys
    /// clashing options live, and the engine re-validates the answer against the same
    /// registry-resolved sets on resume — a same-colour answer is dropped and the window
    /// re-asked, like every other invalid answer.
    pub fn pick_grouped_from_revealed_distinct_colors_prompt(
        &self,
        revealed: &[RevealedCard],
        groups: Vec<RevealGroup>,
        prompt: &PromptRef,
    ) -> Result<Vec<DeckOffset>, NeedDecision> {
        self.pick_grouped_from_revealed_inner(revealed, groups, prompt, true)
    }

    fn pick_grouped_from_revealed_inner(
        &self,
        revealed: &[RevealedCard],
        groups: Vec<RevealGroup>,
        prompt: &PromptRef,
        distinct_colors: bool,
    ) -> Result<Vec<DeckOffset>, NeedDecision> {
        let options: Vec<CardId> = revealed.iter().map(|r| r.card().clone()).collect();
        let all: Vec<RevealPosition> = (0..revealed.len()).map(RevealPosition).collect();
        // The one place the two numberings meet. Card files address the deck; the wire type and the
        // front end address the option list. Converting here, once each way, is what keeps a card
        // from ever holding the other number.
        let groups: Vec<PickGroup> = groups
            .into_iter()
            .map(|g| PickGroup {
                label: g.label.render(),
                eligible: g
                    .eligible
                    .iter()
                    .filter_map(|o| revealed.iter().position(|r| r.offset == *o))
                    .collect(),
                min: g.min,
                max: g.max,
            })
            .collect();
        // Every revealed card is a TILE, so every position has an option slot — but the filtering
        // lives one level down, in the groups. A card in no group passed no requirement, and that
        // is the fact the row has to be able to state; `all` cannot express it.
        let passed: Vec<RevealPosition> = {
            let mut v: Vec<RevealPosition> = groups
                .iter()
                .flat_map(|g| g.eligible.iter().copied())
                .map(RevealPosition)
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        // The reveal already resolved each card's printed definition from the registry —
        // the same read the resume-time validator uses (never the wire field).
        let color_sets: Vec<Vec<Color>> = if distinct_colors {
            revealed
                .iter()
                .map(|r| r.printed_colors().to_vec())
                .collect()
        } else {
            Vec::new()
        };
        match self.pick_grouped_labeled(
            options,
            groups,
            Some(prompt.text().clone()),
            color_sets,
            false,
            Vec::new(),
        ) {
            Err(mut e) => {
                e.0.prompt.revealed = self.revealed_view(revealed, &all, Some(&passed));
                Err(e)
            }
            // Same bookkeeping as `pick_from_revealed_counted`: record what this pick consumed so a
            // LATER pause in the same run can say "you took that one" instead of leaving the card
            // greyed out and unexplained. 68 of the 72 two-question reveals exclude the first
            // answer from the second, and none of them could say why until this line existed.
            // `chosen` indexes the options, which here are the positions themselves.
            Ok(chosen) => {
                let mut taken = self.taken_reveal_offsets.borrow_mut();
                let picked: Vec<DeckOffset> = chosen
                    .iter()
                    .filter_map(|&k| revealed.get(k))
                    .map(|r| r.offset)
                    .collect();
                taken.extend(picked.iter().copied());
                drop(taken);
                Ok(picked)
            }
        }
    }

    /// ONE window for a whole "one reveal, several roles" effect — the merged form of
    /// calling [`Self::pick_grouped_from_revealed_prompt`] serially over the same reveal. Each
    /// [`RevealRoleSpec`] is one of the old questions (its own label, its own groups, addressed
    /// by deck offset); the answer comes back as one offset set per role, parallel to `roles`.
    ///
    /// MERGES THE ASKING, NOT THE RULES: each role's candidates, bounds and the cross-role
    /// exclusion are exactly what the serial questions enforced. The validator ([`valid_roles`])
    /// replays the serial rules in role order — a later role's eligible sets drop what earlier
    /// roles took, which both enforces "one card, one role" (unconditional, C2 §4) and
    /// re-creates the do-what-you-can cap a drained later question used to get from its
    /// recomputed candidates. An answer that violates any of it is not consumed — the engine
    /// drops it and re-raises this same window (the standard invalid-answer path), never panics.
    ///
    /// Auto-resolves without a pause only when NO role has an eligible candidate (every serial
    /// question would have auto-skipped); a partially-empty window still asks, and its empty
    /// roles accept only the empty set.
    pub fn pick_roles_from_revealed_prompt(
        &self,
        revealed: &[RevealedCard],
        roles: Vec<RevealRoleSpec>,
        prompt: &PromptRef,
    ) -> Result<Vec<Vec<DeckOffset>>, NeedDecision> {
        self.pick_revealed_roles(revealed, roles, prompt, false)
    }

    /// Decline the whole printed processing, or meet every role's available count.
    pub fn pick_optional_roles_from_revealed_prompt(
        &self,
        revealed: &[RevealedCard],
        roles: Vec<RevealRoleSpec>,
        prompt: &PromptRef,
    ) -> Result<Vec<Vec<DeckOffset>>, NeedDecision> {
        self.pick_revealed_roles(revealed, roles, prompt, true)
    }

    fn pick_revealed_roles(
        &self,
        revealed: &[RevealedCard],
        roles: Vec<RevealRoleSpec>,
        prompt: &PromptRef,
        optional: bool,
    ) -> Result<Vec<Vec<DeckOffset>>, NeedDecision> {
        let optional = optional && !self.offering_selection();
        if roles.is_empty() {
            return Ok(Vec::new());
        }
        let options: Vec<CardId> = revealed.iter().map(|r| r.card().clone()).collect();
        let all: Vec<RevealPosition> = (0..revealed.len()).map(RevealPosition).collect();
        // The one place the two numberings meet, same as the single-question grouped entry:
        // card files address the deck, the wire type and the front end address the option list.
        let wire_roles: Vec<RevealRole> = roles
            .iter()
            .map(|role| RevealRole {
                label: role.label.text().clone(),
                groups: role
                    .groups
                    .iter()
                    .map(|g| PickGroup {
                        label: g.label.render(),
                        eligible: g
                            .eligible
                            .iter()
                            .filter_map(|o| revealed.iter().position(|r| r.offset == *o))
                            .collect(),
                        min: g.min,
                        max: g.max,
                    })
                    .collect(),
            })
            .collect();
        if wire_roles
            .iter()
            .all(|role| role.groups.iter().all(|g| g.eligible.is_empty()))
        {
            // Nothing for any role — every serial question would have skipped unasked.
            return Ok(vec![Vec::new(); roles.len()]);
        }
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::RoleIndices(vec![Vec::new(); roles.len()])),
            None,
            |answer| {
                if let Answer::RoleIndices(sets) = answer
                    && (valid_roles(sets, &wire_roles, options.len())
                        || (optional
                            && sets.len() == wire_roles.len()
                            && sets.iter().all(Vec::is_empty)))
                {
                    // Positions → offsets per role, and the same taken-bookkeeping every reveal
                    // pick does, so a LATER pause in this run (a follow-up hand trash, a host
                    // pick) can say "you took that one".
                    let picked: Vec<Vec<DeckOffset>> = sets
                        .iter()
                        .map(|set| {
                            set.iter()
                                .filter_map(|&k| revealed.get(k))
                                .map(|r| r.offset)
                                .collect()
                        })
                        .collect();
                    let mut taken = self.taken_reveal_offsets.borrow_mut();
                    taken.extend(picked.iter().flatten().copied());
                    drop(taken);
                    return Some(picked);
                }
                None
            },
        ) {
            return Ok(value);
        }
        // Every revealed card is a tile; a card in NO role's groups passed no requirement —
        // the same tested/passed split as the single-question grouped entry.
        let passed: Vec<RevealPosition> = {
            let mut v: Vec<RevealPosition> = wire_roles
                .iter()
                .flat_map(|role| role.groups.iter())
                .flat_map(|g| g.eligible.iter().copied())
                .map(RevealPosition)
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let mut e = self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseRevealedRoles {
                options,
                optional,
                roles: wire_roles,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, Some(prompt.text().clone())),
        });
        e.0.prompt.revealed = self.revealed_view(revealed, &all, Some(&passed));
        Err(e)
    }

    /// Describe a reveal for the dialog: one entry per card turned face up, each saying whether
    /// the pick is offering it (and as which option), whether an earlier pick in this same run
    /// already took it, and what the reveal-scoped identity clauses claim about it.
    ///
    /// Two position lists, because the dialog asks two different questions about each tile and
    /// they have different answers:
    ///
    /// - `options` — which positions this pick lined up as choices; the k-th of them is option k,
    ///   so the ordinals on the reveal row and on the picker below always agree. It used to be a
    ///   convention each caller honoured silently by passing a parallel `options`, and six of them
    ///   passed a different candidate list than the one it came from.
    /// - `tested` — which positions passed a filter this question ran. `None` = no filter ran at
    ///   all, so nothing may be labelled as having failed one. `Some(&)` = a filter
    ///   ran and nothing passed. Those two need opposite labels on every tile, which is why this
    ///   is an `Option` and not an empty slice, and why the public entry points above are split by
    ///   name rather than leaving each caller to encode the difference in an argument value.
    ///
    /// A grouped pick is the case that forces them apart: it offers every revealed card as a tile
    /// (`options` = all positions) while the filtering happens one level down in the groups.
    fn revealed_view(
        &self,
        revealed: &[RevealedCard],
        options: &[RevealPosition],
        tested: Option<&[RevealPosition]>,
    ) -> Vec<RevealedView> {
        revealed
            .iter()
            .enumerate()
            .map(|(i, r)| RevealedView {
                ordinal: Some(r.offset.0 + 1),
                card: r.card().clone(),
                option_index: options.iter().position(|&e| e == RevealPosition(i)),
                unavailable: tested.is_some_and(|t| !t.contains(&RevealPosition(i))),
                taken: self.taken_reveal_offsets.borrow().contains(&r.offset),
                also_level: r.revealed_also_level(),
                also_named: r
                    .revealed_also_named()
                    .iter()
                    .map(|n| n.to_string())
                    .collect(),
            })
            .collect()
    }

    /// Select an unordered set. The caller must not give the answer order meaning.
    /// Uses the same public question and parser; only this explicit contract permits
    /// payment exploration to merge permutations of one selection.
    pub fn pick_card_set_prompt(
        &self,
        options: Vec<CardId>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        match self.pick_from_cards_prompt(options, min, max, prompt) {
            Ok(mut selected) => {
                selected.sort_unstable();
                Ok(selected)
            }
            Err(question) => {
                if let Some(decisions) = self.decisions {
                    decisions.mark_unordered(self.used.get());
                }
                Err(question)
            }
        }
    }

    /// The presented-card counterpart of optional fixed-count field selection.
    pub fn pick_from_cards_or_none_prompt(
        &self,
        options: Vec<CardId>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_count(
            options,
            (count, count),
            true,
            Vec::new(),
            Some(prompt.text().clone()),
        )
    }

    fn pick_from_cards_labeled(
        &self,
        options: Vec<CardId>,
        min: u8,
        max: u8,
        zones: Vec<CardZone>,
        label: Option<PromptText>,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_count(options, (min, max), false, zones, label)
    }

    pub(in crate::internals) fn pick_from_cards_count(
        &self,
        options: Vec<CardId>,
        bounds: (u8, u8),
        allow_none: bool,
        zones: Vec<CardZone>,
        label: Option<PromptText>,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_from_cards_keyed_count(options, bounds, allow_none, zones, label, Vec::new())
    }

    pub(in crate::internals) fn pick_from_cards_keyed_count(
        &self,
        options: Vec<CardId>,
        bounds: (u8, u8),
        allow_none: bool,
        zones: Vec<CardZone>,
        label: Option<PromptText>,
        name_keys: Vec<String>,
    ) -> Result<Vec<usize>, NeedDecision> {
        let (min, max) = bounds;
        let min = if allow_none {
            min.min(options.len().min(255) as u8)
        } else {
            min
        };
        let max = if allow_none {
            max.min(options.len().min(255) as u8)
        } else {
            max
        };
        let allow_none = allow_none && !self.offering_selection();
        if options.is_empty() || max == 0 || (!allow_none && options.len() < min as usize) {
            return Ok((0..options.len()).collect()); // forced
        }
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer
                    && ((allow_none && ix.is_empty())
                        || (valid_indices(ix, options.len(), min, max)
                            && (name_keys.is_empty()
                                || no_dups(
                                    &ix.iter().map(|&i| &name_keys[i]).collect::<Vec<_>>(),
                                ))))
                {
                    return Some(ix.clone());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options,
                min,
                max,
                zones,
                name_keys,
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, label),
        }))
    }

    /// As [`Self::pick_grouped`] but tags the prompt with a card-specific [`PromptRef`].
    pub fn pick_grouped_prompt(
        &self,
        options: Vec<CardId>,
        groups: Vec<PromptGroup>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_grouped_labeled(
            options,
            groups.into_iter().map(PromptGroup::render).collect(),
            Some(prompt.text().clone()),
            Vec::new(),
            false,
            Vec::new(),
        )
    }

    /// Choose cards with different printed colors in the same window.
    pub fn pick_cards_distinct_colors_prompt(
        &self,
        options: Vec<CardId>,
        bounds: (u8, u8),
        zone: CardZone,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let colors = options
            .iter()
            .map(|card| {
                self.registry
                    .get(card)
                    .map_or_else(Vec::new, |def| def.printed_colors().to_vec())
            })
            .collect();
        let groups = vec![PickGroup {
            label: GroupLabel::Text(prompt.text().clone()),
            eligible: (0..options.len()).collect(),
            min: bounds.0,
            max: bounds.1,
        }];
        let zones = vec![zone; options.len()];
        self.pick_grouped_labeled(
            options,
            groups,
            Some(prompt.text().clone()),
            colors,
            false,
            zones,
        )
    }

    pub fn pick_grouped_or_none_prompt(
        &self,
        options: Vec<CardId>,
        groups: Vec<PromptGroup>,
        zones: Vec<CardZone>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_grouped_labeled(
            options,
            groups.into_iter().map(PromptGroup::render).collect(),
            Some(prompt.text().clone()),
            Vec::new(),
            true,
            zones,
        )
    }

    /// Present complete legal combinations from the current board in one window.
    pub fn pick_grouped_combinations_prompt(
        &self,
        options: Vec<CardId>,
        groups: Vec<PromptGroup>,
        zones: Vec<CardZone>,
        combinations: Vec<Vec<usize>>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        if combinations.is_empty() {
            return Ok(Vec::new());
        }
        self.pick_grouped_with_combos(
            options,
            groups.into_iter().map(PromptGroup::render).collect(),
            Some(prompt.text().clone()),
            Vec::new(),
            false,
            zones,
            combinations,
            0,
            Vec::new(),
        )
    }

    /// Independent source groups share one minimum selected-card count.
    pub fn pick_grouped_total_prompt(
        &self,
        options: Vec<CardId>,
        groups: Vec<PromptGroup>,
        zones: Vec<CardZone>,
        minimum: u8,
        zone_limits: Vec<PickZoneLimit>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_grouped_with_combos(
            options,
            groups.into_iter().map(PromptGroup::render).collect(),
            Some(prompt.text().clone()),
            Vec::new(),
            false,
            zones,
            Vec::new(),
            minimum,
            zone_limits,
        )
    }

    /// `color_sets`: per-option printed colour sets — non-empty ⇒ the chosen
    /// cards' sets must be pairwise disjoint ("different colors"); see
    /// [`DecisionKind::ChooseGrouped`].
    fn pick_grouped_labeled(
        &self,
        options: Vec<CardId>,
        groups: Vec<PickGroup>,
        label: Option<PromptText>,
        color_sets: Vec<Vec<Color>>,
        allow_none: bool,
        zones: Vec<CardZone>,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_grouped_with_combos(
            options,
            groups,
            label,
            color_sets,
            allow_none,
            zones,
            Vec::new(),
            0,
            Vec::new(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_grouped_with_combos(
        &self,
        options: Vec<CardId>,
        groups: Vec<PickGroup>,
        label: Option<PromptText>,
        color_sets: Vec<Vec<Color>>,
        allow_none: bool,
        zones: Vec<CardZone>,
        combos: Vec<Vec<usize>>,
        min_total: u8,
        zone_limits: Vec<PickZoneLimit>,
    ) -> Result<Vec<usize>, NeedDecision> {
        let allow_none = allow_none && !self.offering_selection();
        if groups.iter().all(|g| g.eligible.is_empty()) {
            return Ok(Vec::new()); // nothing to add → no prompt
        }
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer
                    && ((allow_none && ix.is_empty())
                        || valid_grouped(
                            ix,
                            &groups,
                            options.len(),
                            min_total,
                            &combos,
                            &color_sets,
                        ) && zone_limits.iter().all(|limit| limit.accepts(ix, &zones)))
                {
                    return Some(ix.clone());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseGrouped {
                locations: Vec::new(),
                zone_limits,
                options,
                groups,
                zones,
                min_total,
                combos,
                color_sets,
                headings_always: false,
                allow_none,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, label),
        }))
    }

    fn runtime_dna_set_available(
        &self,
        target: &DnaTargetSlot,
        position: usize,
        first: &DnaSourceCand,
        second: &DnaSourceCand,
    ) -> bool {
        let Some(&(index, _)) = target.candidates.get(position) else {
            return false;
        };
        let source = |candidate: &DnaSourceCand| match candidate {
            DnaSourceCand::Field(iid) => Some(DnaSource::Field(*iid)),
            DnaSourceCand::Zone {
                zone: CardZone::Hand,
                index,
                ..
            } => Some(DnaSource::Hand(*index)),
            DnaSourceCand::Zone {
                zone: CardZone::Trash,
                index,
                ..
            } => Some(DnaSource::Trash(*index)),
            _ => None,
        };
        let (Some(first), Some(second)) = (source(first), source(second)) else {
            return false;
        };
        let reader = crate::sim::Reader::on(self.runtime_board(), self.registry.raw());
        match (target.zone, first, second) {
            (CardZone::Hand, DnaSource::Field(a), DnaSource::Field(b)) => reader
                .dna_cost_core(self.controller, index, [a, b])
                .is_some(),
            (CardZone::Trash, DnaSource::Field(a), DnaSource::Field(b)) => reader
                .dna_cost_from_trash(self.controller, index, [a, b])
                .is_some(),
            (CardZone::Hand, a, b) => {
                reader.mixed_dna_from_hand_available(self.controller, index, [a, b])
            }
            _ => false,
        }
    }

    /// Select a DNA target and both materials using the executor's qualification queries.
    /// `valid` adds card-specific constraints, receiving the target CANDIDATE POSITION;
    /// pooled checks must be order-insensitive. Only complete legal sets reach `combos`.
    ///
    /// Returns `Ok(None)` without prompting when nothing is offerable (no target candidate /
    /// an empty required slot / no legal combo), and `Ok(None)` when a
    /// [`DnaSourceSlots::SlotsMin0`] window is confirmed with no materials (the decline
    /// route). Always prompts otherwise — a fully forced set is still shown for confirmation
    /// with the UI preselecting sole-option groups.
    pub(in crate::internals) fn runtime_pick_dna_set_prompt(
        &self,
        target: DnaTargetSlot,
        sources: DnaSourceSlots,
        valid: Option<DnaSetCheck>,
        prompt: &PromptRef,
    ) -> Result<Option<DnaSetChoice>, NeedDecision> {
        let t_len = target.candidates.len();
        if t_len == 0 {
            return Ok(None);
        }
        // Normalize every shape to two candidate slots + per-slot (min, max) + the pool flag.
        // Pool keeps ONE combined group (any 2 of N); Slots keep two ordered groups, headed
        // the way the card names the halves.
        let (slot_a, slot_b, pooled, optional, halves) = match &sources {
            DnaSourceSlots::Pool(cands) | DnaSourceSlots::PoolMin0(cands) => {
                let mut seen: Vec<DnaSourceCand> = Vec::new();
                for c in cands {
                    if !seen.contains(c) {
                        seen.push(c.clone());
                    }
                }
                if seen.len() < 2 {
                    return Ok(None);
                }
                (
                    seen,
                    Vec::new(),
                    true,
                    matches!(sources, DnaSourceSlots::PoolMin0(_)),
                    None,
                )
            }
            DnaSourceSlots::Slots {
                slots: [a, b],
                headings,
            }
            | DnaSourceSlots::SlotsMin0 {
                slots: [a, b],
                headings,
            } => {
                if a.is_empty() || b.is_empty() {
                    return Ok(None);
                }
                (
                    a.clone(),
                    b.clone(),
                    false,
                    matches!(sources, DnaSourceSlots::SlotsMin0 { .. }),
                    Some(headings.clone()),
                )
            }
        };
        let overlap = |x: &DnaSourceCand, y: &DnaSourceCand| x == y;
        let cand_is_target = |c: &DnaSourceCand, t_pos: usize| match c {
            DnaSourceCand::Field(_) | DnaSourceCand::FieldFuture { .. } => false,
            DnaSourceCand::Zone { zone, index, .. } => {
                *zone == target.zone
                    && target
                        .candidates
                        .get(t_pos)
                        .is_some_and(|(i, _)| i == index)
            }
        };
        // Enumerate legal sets at CANDIDATE-position level: (t_pos, a_pos, b_pos), where for a
        // pooled slot both positions index `slot_a` (a < b, unordered). `None` positions = the
        // SlotsMin0 decline set (target only).
        let mut sets: Vec<(usize, Option<(usize, usize)>)> = Vec::new();
        for t in 0..t_len {
            if pooled {
                for i in 0..slot_a.len() {
                    for j in (i + 1)..slot_a.len() {
                        let (a, b) = (&slot_a[i], &slot_a[j]);
                        if !cand_is_target(a, t)
                            && !cand_is_target(b, t)
                            && self.runtime_dna_set_available(&target, t, a, b)
                            && valid.is_none_or(|f| f(t, a, b))
                        {
                            sets.push((t, Some((i, j))));
                        }
                    }
                }
            } else {
                for (i, a) in slot_a.iter().enumerate() {
                    for (j, b) in slot_b.iter().enumerate() {
                        if !overlap(a, b)
                            && !cand_is_target(a, t)
                            && !cand_is_target(b, t)
                            && self.runtime_dna_set_available(&target, t, a, b)
                            && valid.is_none_or(|f| f(t, a, b))
                        {
                            sets.push((t, Some((i, j))));
                        }
                    }
                }
            }
        }
        if !sets.iter().any(|(_, s)| s.is_some()) {
            return Ok(None); // no legal material set anywhere → nothing to offer
        }
        // Prune candidates that belong to no legal set.
        type SetPos<'a> = &'a dyn Fn(&(usize, Option<(usize, usize)>)) -> Option<usize>;
        let keep = |f: SetPos| {
            let mut v: Vec<usize> = sets.iter().filter_map(f).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let keep_t = keep(&|(t, _)| Some(*t));
        let mut keep_a = keep(&|(_, s)| s.map(|(a, _)| a));
        if pooled {
            // Pooled pairs are stored as (i, j) with i < j — the options list must carry
            // BOTH positions, not just the pair's first element.
            let mut second = keep(&|(_, s)| s.map(|(_, b)| b));
            keep_a.append(&mut second);
            keep_a.sort_unstable();
            keep_a.dedup();
        }
        let keep_a = keep_a;
        let keep_b = if pooled {
            Vec::new() // pooled: both positions live in slot_a
        } else {
            keep(&|(_, s)| s.map(|(_, b)| b))
        };
        if keep_t.is_empty() || keep_a.is_empty() || (!pooled && keep_b.is_empty()) {
            return Ok(None);
        }
        // Build the wire lists: options (+ zone tags) in [targets, slot A, slot B] order.
        let mut options: Vec<CardId> = Vec::new();
        let mut zones: Vec<CardZone> = Vec::new();
        let mut locations = Vec::new();
        let source_location = |candidate: &DnaSourceCand| match candidate {
            DnaSourceCand::Field(iid) | DnaSourceCand::FieldFuture { iid, .. } => {
                Some(PickLocation {
                    iid: *iid,
                    position: None,
                })
            }
            DnaSourceCand::Zone { .. } => None,
        };
        let cand_card = |c: &DnaSourceCand| -> Option<(CardId, CardZone)> {
            match c {
                DnaSourceCand::Field(iid) => self
                    .runtime_iid_top_card(*iid)
                    .map(|card| (card, CardZone::Battle)),
                DnaSourceCand::FieldFuture { card, .. } => Some((card.clone(), CardZone::Battle)),
                DnaSourceCand::Zone { zone, card, .. } => Some((card.clone(), *zone)),
            }
        };
        for &t in &keep_t {
            let Some((_, card)) = target.candidates.get(t) else {
                return Ok(None);
            };
            options.push(card.clone());
            zones.push(target.zone);
            locations.push(None);
        }
        for &i in &keep_a {
            let Some((card, zone)) = slot_a.get(i).and_then(cand_card) else {
                return Ok(None);
            };
            options.push(card);
            zones.push(zone);
            locations.push(slot_a.get(i).and_then(source_location));
        }
        for &j in &keep_b {
            let Some((card, zone)) = slot_b.get(j).and_then(cand_card) else {
                return Ok(None);
            };
            options.push(card);
            zones.push(zone);
            locations.push(slot_b.get(j).and_then(source_location));
        }
        // Option-index geometry + candidate-position → option-index remaps.
        let a_base = keep_t.len();
        let b_base = a_base + keep_a.len();
        let opt_of_t = |t: usize| keep_t.iter().position(|&x| x == t);
        let opt_of_a = |a: usize| keep_a.iter().position(|&x| x == a).map(|p| a_base + p);
        let opt_of_b = |b: usize| {
            if pooled {
                keep_a.iter().position(|&x| x == b).map(|p| a_base + p)
            } else {
                keep_b.iter().position(|&x| x == b).map(|p| b_base + p)
            }
        };
        let combos: Vec<Vec<usize>> = {
            let mut cs: Vec<Vec<usize>> = Vec::new();
            for (t, s) in &sets {
                let Some(ti) = opt_of_t(*t) else { continue };
                let combo = match s {
                    None => vec![ti],
                    Some((a, b)) => {
                        let (Some(ai), Some(bi)) = (opt_of_a(*a), opt_of_b(*b)) else {
                            continue;
                        };
                        vec![ti, ai, bi]
                    }
                };
                if !cs.contains(&combo) {
                    cs.push(combo);
                }
            }
            if optional {
                cs.push(Vec::new());
            }
            cs
        };
        let (src_min, src_max) = if optional { (0, 1) } else { (1, 1) };
        let mut groups: Vec<PickGroup> = vec![PickGroup {
            label: GroupLabel::Key(crate::GroupKey::DnaTarget),
            eligible: (0..keep_t.len()).collect(),
            min: u8::from(!optional),
            max: 1,
        }];
        if pooled {
            groups.push(PickGroup {
                label: GroupLabel::Key(crate::GroupKey::DnaMaterials),
                eligible: (a_base..b_base).collect(),
                min: if optional { 0 } else { 2 },
                max: 2,
            });
        } else {
            // Two ordered slots are always headed by the card; `halves` is `None` only for a pool.
            let Some([heading_a, heading_b]) = halves else {
                return Ok(None);
            };
            groups.push(PickGroup {
                label: GroupLabel::Text(heading_a.text().clone()),
                eligible: (a_base..b_base).collect(),
                min: src_min,
                max: src_max,
            });
            groups.push(PickGroup {
                label: GroupLabel::Text(heading_b.text().clone()),
                eligible: (b_base..options.len()).collect(),
                min: src_min,
                max: src_max,
            });
        }
        // Replay: a recorded grouped answer for THIS window; otherwise pause on it.
        if let Some(value) = self.read_answer(
            self.controller,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer
                    && valid_grouped(ix, &groups, options.len(), 0, &combos, &[])
                {
                    // Decode the answer back into the chosen target + source pair.
                    let Some(&t_opt) = ix.iter().find(|&&x| x < a_base) else {
                        return Some(None);
                    };
                    let Some(&(target_idx, _)) =
                        keep_t.get(t_opt).and_then(|&t| target.candidates.get(t))
                    else {
                        return Some(None);
                    };
                    let picked = |c: &DnaSourceCand| match c {
                        DnaSourceCand::Field(iid) | DnaSourceCand::FieldFuture { iid, .. } => {
                            DnaPickedSource::Field(*iid)
                        }
                        DnaSourceCand::Zone { zone, index, .. } => DnaPickedSource::Zone {
                            zone: *zone,
                            index: *index,
                        },
                    };
                    if pooled {
                        // Answer order is the player's pick order — preserved into the pair.
                        let chosen: Vec<&DnaSourceCand> = ix
                            .iter()
                            .filter(|&&x| x >= a_base && x < b_base)
                            .filter_map(|&x| keep_a.get(x - a_base).and_then(|&p| slot_a.get(p)))
                            .collect();
                        let (Some(&a), Some(&b)) = (chosen.first(), chosen.get(1)) else {
                            return Some(None);
                        };
                        return Some(Some(DnaSetChoice {
                            target_idx,
                            sources: [picked(a), picked(b)],
                        }));
                    }
                    let a = ix
                        .iter()
                        .find(|&&x| x >= a_base && x < b_base)
                        .and_then(|&x| keep_a.get(x - a_base).and_then(|&p| slot_a.get(p)));
                    let b = ix
                        .iter()
                        .find(|&&x| x >= b_base)
                        .and_then(|&x| keep_b.get(x - b_base).and_then(|&p| slot_b.get(p)));
                    return match (a, b) {
                        (Some(a), Some(b)) => Some(Some(DnaSetChoice {
                            target_idx,
                            sources: [picked(a), picked(b)],
                        })),
                        // SlotsMin0 confirmed with no materials = the decline route.
                        _ => Some(None),
                    };
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseGrouped {
                locations,
                zone_limits: Vec::new(),
                options,
                groups,
                zones,
                min_total: 0,
                combos,
                color_sets: Vec::new(),
                headings_always: false,
                allow_none: false,
            },
            prompt: self.prompt_with_label(PickIntent::Choose, Some(prompt.text().clone())),
        }))
    }

    /// [`Self::pick_dna_set_prompt`] for the all-FIELD-sources shape (the common "target card
    /// + 2 of your Digimon" window): the chosen target's zone position + the two source iids.
    pub(in crate::internals) fn runtime_pick_dna_field_set_prompt(
        &self,
        target: DnaTargetSlot,
        sources: DnaSourceSlots,
        valid: Option<DnaSetCheck>,
        prompt: &PromptRef,
    ) -> Result<Option<(usize, [Iid; 2])>, NeedDecision> {
        let Some(choice) = self.runtime_pick_dna_set_prompt(target, sources, valid, prompt)? else {
            return Ok(None);
        };
        let [DnaPickedSource::Field(a), DnaPickedSource::Field(b)] = choice.sources else {
            return Ok(None);
        };
        Ok(Some((choice.target_idx, [a, b])))
    }

    /// The current visible top face of a battle or breeding instance.
    pub(in crate::internals) fn runtime_iid_top_card(&self, iid: Iid) -> Option<CardId> {
        crate::sim::field_top_display_id(self.runtime_board().raw(), iid)
    }

    /// Declare a number in `[min, max]` (`<De-Digivolve x>`, "reduce cost by up to X").
    /// Forced when `min == max`. `sense` states which end of the range serves the
    /// declarer — it is an argument, not a default, so no call site can inherit someone else's
    /// answer.
    #[cfg(test)]
    pub(crate) fn pick_number(
        &self,
        min: i32,
        max: i32,
        sense: NumberSense,
    ) -> Result<i32, NeedDecision> {
        self.pick_number_labeled(min, max, sense, None)
    }

    /// As [`Self::pick_number`] but tags the prompt with a card-specific [`PromptRef`] so the UI can
    /// say WHAT the number is for (e.g. BT7-040's ＜Digi-Burst up to 4＞ "how many digivolution cards
    /// to trash"). Mirrors the other `_prompt` variants.
    pub fn pick_number_prompt(
        &self,
        min: i32,
        max: i32,
        sense: NumberSense,
        prompt: &PromptRef,
    ) -> Result<i32, NeedDecision> {
        self.pick_number_labeled(min, max, sense, Some(prompt.text().clone()))
    }

    fn pick_number_labeled(
        &self,
        min: i32,
        max: i32,
        sense: NumberSense,
        label: Option<PromptText>,
    ) -> Result<i32, NeedDecision> {
        if min >= max {
            return Ok(min);
        }
        if let Some(value) = self.read_answer(self.controller, None, None, |answer| {
            if let Answer::Number(n) = answer
                && *n >= min
                && *n <= max
            {
                return Some(*n);
            }
            None
        }) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseNumber { min, max, sense },
            prompt: self.prompt_with_label(PickIntent::DeclareNumber, label),
        }))
    }

    /// Choose one of these modes ("Choose one — …"); `labels` describe each mode in order,
    /// card-authored in all four languages (— a mode option is player-facing text
    /// like any other prompt). Returns the chosen index. `labels.len() <= 1` auto-resolves to 0.
    #[cfg(test)]
    pub(crate) fn pick_mode(&self, labels: &[&PromptRef]) -> Result<usize, NeedDecision> {
        self.pick_mode_labeled(labels, None, None)
    }

    /// As [`Self::pick_mode`] but tags the prompt with a card-specific [`PromptRef`] header (the
    /// per-mode `labels` describe each choice; the prompt says what the whole choice is for).
    pub fn pick_mode_prompt(
        &self,
        labels: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<usize, NeedDecision> {
        self.pick_mode_labeled(labels, Some(prompt.text().clone()), None)
    }

    pub fn pick_optional_mode_prompt(
        &self,
        labels: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<Option<usize>, NeedDecision> {
        if labels.is_empty() {
            return Ok(None);
        }
        if self.offering_selection() {
            return self.pick_mode_prompt(labels, prompt).map(Some);
        }
        let decline = PromptRef::engine(PromptText::uniform("decline"));
        let mut choices = labels.to_vec();
        choices.push(&decline);
        self.pick_mode_labeled(&choices, Some(prompt.text().clone()), Some(labels.len()))
            .map(|choice| (choice < labels.len()).then_some(choice))
    }

    fn pick_mode_labeled(
        &self,
        labels: &[&PromptRef],
        label: Option<PromptText>,
        decline: Option<usize>,
    ) -> Result<usize, NeedDecision> {
        let count = labels.len();
        if count == 0 || (!self.offering_selection() && count == 1) {
            return Ok(0);
        }
        if let Some(value) = self.read_answer(
            self.controller,
            decline.map(|i| Answer::Number(i as i32)),
            None,
            |answer| {
                if let Answer::Number(n) = answer
                    && (0..count as i32).contains(n)
                {
                    return Some(*n as usize);
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseMode {
                labels: labels.iter().map(|&l| l.text().clone()).collect(),
                target_iids: Vec::new(),
                decline,
            },
            prompt: self.prompt_with_label(PickIntent::ModeChoice, label),
        }))
    }

    /// Ask the controller a yes/no (§15-7 optional "by X, …" cost, §15-9 "you may").
    #[cfg(test)]
    pub(crate) fn pick_yesno(&self) -> Result<bool, NeedDecision> {
        self.yesno(None, false)
    }

    /// As [`Self::pick_yesno`] but tags the prompt with a card-specific [`PromptRef`] so the UI can
    /// say WHAT the yes/no confirms ("Unsuspend this Digimon?") instead of a bare yes/no.
    ///
    /// Always carries [`PickIntent::OptionalStep`], the run's first question included — the effect
    /// is activated and stays activated whichever way this is answered (§15-1-6, §15-4-1-1/-1-2),
    /// so "no" skips this processing alone.
    pub fn pick_yesno_prompt(&self, prompt: &PromptRef) -> Result<bool, NeedDecision> {
        self.yesno(Some(prompt.text().clone()), false)
    }

    /// The cross-seat yes/no: ask `chooser` — not necessarily the controller — to decide.
    ///
    /// "Your opponent may trash the top card of their security stack" is a DECISION, not a card
    /// pick. §3-7-2 makes the security stack a private area and §3-1-2-2-1 lets NEITHER player look
    /// at its content or order, so a 0-or-1 pick over that zone would show its owner the very
    /// listing the rule withholds — and the card names the card it acts on anyway. A pending-effect
    /// pre-answer belongs to the controller's own activation decision and never reaches here.
    pub fn pick_yesno_for_prompt(
        &self,
        chooser: Pid,
        prompt: &PromptRef,
    ) -> Result<bool, NeedDecision> {
        self.yesno_for(chooser, Some(prompt.text().clone()), false)
    }

    /// A required binary routing choice: neither answer declines processing.
    pub fn choose_yesno_prompt(&self, prompt: &PromptRef) -> Result<bool, NeedDecision> {
        if let Some(value) = self.read_answer(self.controller, None, None, |answer| {
            if let Answer::Bool(value) = answer {
                Some(*value)
            } else {
                None
            }
        }) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::YesNo,
            prompt: self.prompt_with_label(PickIntent::ModeChoice, Some(prompt.text().clone())),
        }))
    }

    fn yesno(&self, label: Option<PromptText>, is_activation: bool) -> Result<bool, NeedDecision> {
        self.yesno_for(self.controller, label, is_activation)
    }

    fn yesno_for(
        &self,
        chooser: Pid,
        label: Option<PromptText>,
        is_activation: bool,
    ) -> Result<bool, NeedDecision> {
        let preanswer =
            if is_activation && chooser == self.controller && self.used.get() == self.used_start {
                self.gate_preanswer.take()
            } else {
                None
            };
        if let Some(value) = self.read_answer(
            chooser,
            Some(Answer::Bool(false)),
            preanswer.map(Answer::Bool),
            |answer| {
                if let Answer::Bool(b) = answer {
                    return Some(*b);
                }
                None
            },
        ) {
            return Ok(value);
        }
        // Only an `activation_gate` is a switch on the EFFECT: answering it no means the effect
        // never activates. Every other yes/no decides one processing of an effect that is already
        // activated (§15-1-6: selecting the processing to execute activates it; §15-4-1-1/-1-2 and
        // Q2620: it stays activated whatever the answer), so "activate this effect?" would name a
        // switch the answer lacks. Which primitive was called settles this — NOT where the cursor
        // sits: a mandatory `[On Play]` whose FIRST question is a `pick_yesno` skips one step on
        // "no", not the effect. `Self::need` still retags a cross-seat window (the effect resolves
        // either way; the chooser only picks which half lands on them).
        let intent = if is_activation {
            PickIntent::MayActivate
        } else {
            PickIntent::OptionalStep
        };
        Err(self.need(Decision {
            chooser,
            kind: DecisionKind::YesNo,
            prompt: self.prompt_with_label(intent, label),
        }))
    }

    /// Search `owner`'s `zone` for cards matching `filter` and pick `min..=max` of
    /// them — the tutor primitive ("add 1 [Tamer] from your deck/trash to the hand").
    /// Returns the chosen **positions in the zone** (so an [`Op::MoveToHand`] can move
    /// them). Auto-resolves when forced; presents only the matching cards as options.
    #[cfg(test)]
    pub(crate) fn pick_zone_cards(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_zone_cards_labeled(owner, zone, filter, min, max, None)
    }

    /// As [`Self::pick_zone_cards`] but tags the prompt with a card-specific [`PromptRef`].
    pub fn pick_zone_cards_prompt(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_zone_cards_labeled(owner, zone, filter, min, max, Some(prompt.text().clone()))
    }

    /// M6 (BT6-083 Eosmon): [`Self::pick_zone_cards`] with an EXPLICIT `chooser` (the
    /// player who answers the decision) — the zone-pick mirror of [`Self::choose_iids_for`]'s
    /// `chooser` parameter. Used when the OPPONENT picks from THEIR OWN (private) zone mid-effect
    /// ("your opponent may play 1 Tamer card from their hand"): here `chooser == owner == opponent`,
    /// so the opponent picks their own hand with NO info leak (the chooser owns the zone, and
    /// live-match routes the `Decision` to that seat by its `chooser` field — the BT4 M7
    /// `pick_from_iids_for` cross-seat precedent). `options` are built over `owner`'s `zone` with
    /// `filter`. Replay-safe like every pick (answers consumed in order regardless of who answered).
    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(crate) fn pick_zone_cards_for(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_zone_cards_for_labeled(chooser, owner, zone, filter, min, max, None)
    }

    /// As [`Self::pick_zone_cards_for`] but tags the prompt with a card-specific [`PromptRef`].
    #[allow(clippy::too_many_arguments)]
    pub fn pick_zone_cards_for_prompt(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_zone_cards_for_labeled(
            chooser,
            owner,
            zone,
            filter,
            min,
            max,
            Some(prompt.text().clone()),
        )
    }

    /// As [`Self::pick_zone_cards_prompt`], but the answer comes back NAMING the cards it chose
    /// beside their zone positions.
    ///
    /// The zone mirror of [`Self::picked_cards_for_prompt`], and the way an effect reads the card
    /// it just had the player pick out of a security stack ("reveal 1 card in it … if it's a yellow
    /// card, ＜Recovery +1＞"): the chooser named it, so the effect reads the ANSWER rather than
    /// looking the position back up in a zone §3-1-2-2-1 does not open. The zone searched is the
    /// CONTROLLER's own — the §1-3-1 authorisation that opens a private zone is printed on the card
    /// doing the looking, so there is no seat to pass.
    pub fn picked_zone_cards_prompt(
        &self,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<PickedCard>, NeedDecision> {
        self.picked_zone_cards_labeled(
            self.controller,
            self.controller,
            zone,
            filter,
            min,
            max,
            Some(prompt.text().clone()),
        )
    }

    /// Pick exactly one (`key`, zone position) pair among the cards in `owner`'s `zone` that match
    /// `filter` AND that `accepts` admits — the pick for the questions a [`CardFilter`]'s field
    /// comparisons cannot ask.
    ///
    /// `accepts` is written in the card file but RUN HERE, against a [`ZoneCandidate`] that answers
    /// questions and never hands the card over: that is what lets "search your security stack for a
    /// card you can digivolve into" (§1-3-1 over §3-1-2-2-1) be expressed without the card file
    /// holding a face-down card's identity.
    ///
    /// `sources` is the OTHER half of each pair — the effect's own field Digimon, for "1 of your
    /// Digimon may digivolve into 1 card in your security stack". The ZONE CARD is asked for
    /// first: the card text authorises the look before it names the Digimon ("Search your security
    /// stack. 1 of your Digimon may digivolve into 1 … among them"), and §15-1-2 resolves a single
    /// effect in written order. Asking the source first would make the player commit to a Digimon
    /// while the stack is still face down (§3-1-2-2-1) and the pick that follows has a minimum of
    /// one — no way back once the candidates turn out to be the wrong ones.
    ///
    /// The source is then asked only when more than one can reach the card just named: a
    /// `ChooseCards` option is drawn as a card face, so two sources reaching one security card
    /// would put two identical tiles in front of a player who has to tell them apart by the stack
    /// each sits on. On the board they are distinguishable. With one such source there is nothing
    /// to ask and the prompt sequence is the security card alone.
    ///
    /// `gate` is the "you may" yes/no, asked only once at least one option qualifies (§15-9: an
    /// offer with nothing to offer is not a choice) — the `play_one_card_from_zones_gated` shape.
    /// `Ok(None)` when nothing qualifies (no prompt at all) or the gate is declined.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn runtime_pick_zone_card_where_gated(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        sources: &[Iid],
        accepts: impl Fn(Iid, ZoneCandidate<'_>) -> bool,
        gate: &PromptRef,
        source_prompt: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<(Iid, usize)>, NeedDecision> {
        let cards = self.inspect_zone_cards(self.controller, owner, zone);
        self.pick_inspected_card_pair(
            zone,
            &cards,
            filter,
            sources,
            accepts,
            gate,
            source_prompt,
            prompt,
        )
    }

    /// Select from this player's held inspection without making its cards selectable in Security.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals) fn runtime_pick_inspected_security_where_gated(
        &self,
        batch: RevealBatch,
        filter: CardFilter,
        sources: &[Iid],
        accepts: impl Fn(Iid, ZoneCandidate<'_>) -> bool,
        gate: &PromptRef,
        source_prompt: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<(Iid, usize)>, NeedDecision> {
        let Some((offsets, cards)) = self.inspected_security_cards(batch) else {
            return Ok(None);
        };
        Ok(self
            .pick_inspected_card_pair(
                CardZone::Security,
                &cards,
                filter,
                sources,
                accepts,
                gate,
                source_prompt,
                prompt,
            )?
            .and_then(|(source, index)| offsets.get(index).map(|&offset| (source, offset))))
    }

    fn inspected_security_cards(&self, batch: RevealBatch) -> Option<(Vec<usize>, Vec<CardId>)> {
        let held = self
            .runtime_board()
            .raw()
            .owned_reveal(batch.0)
            .filter(|held| {
                held.security.as_ref().is_some_and(|inspection| {
                    inspection.viewer == self.controller
                        && inspection.kind == crate::state::SecurityRevealKind::PrivateInspection
                })
            })?;
        let (offsets, cards): (Vec<_>, Vec<_>) = held
            .slots
            .iter()
            .enumerate()
            .filter_map(|(offset, card)| card.as_ref().map(|card| (offset, card.number().clone())))
            .unzip();
        Some((offsets, cards))
    }

    /// Mandatory one-card choice from the controller's held inspection, retaining its original slot.
    /// Even a singleton requires acknowledgement; neither a skip nor No can decline the choice.
    pub(in crate::internals) fn runtime_picked_inspected_security_card_prompt(
        &self,
        batch: RevealBatch,
        prompt: &PromptRef,
    ) -> Result<Option<PickedCard>, NeedDecision> {
        let Some((offsets, cards)) = self.inspected_security_cards(batch) else {
            return Ok(None);
        };
        if cards.is_empty() {
            return Ok(None);
        }
        if let Some(index) = self.read_answer(self.controller, None, None, |answer| {
            if let Answer::Indices(indices) = answer
                && valid_indices(indices, cards.len(), 1, 1)
            {
                indices.first().copied()
            } else {
                None
            }
        }) {
            return Ok(offsets
                .get(index)
                .zip(cards.get(index))
                .map(|(&index, card)| PickedCard {
                    index,
                    card: card.clone(),
                }));
        }
        let eligible: Vec<_> = (0..cards.len()).collect();
        Err(self.need(Decision {
            chooser: self.controller,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: cards.clone(),
                min: 1,
                max: 1,
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            },
            prompt: self
                .prompt_with_label(
                    PickIntent::Search(CardZone::Security),
                    Some(prompt.text().clone()),
                )
                .with_inspection(CardZone::Security, &cards, Some(&eligible)),
        }))
    }

    /// Inspect even an ineligible stack, then optionally choose one held card without a fake host.
    pub(in crate::internals) fn runtime_pick_inspected_security_card_gated(
        &self,
        batch: RevealBatch,
        filter: CardFilter,
        gate: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<usize>, NeedDecision> {
        let Some((offsets, cards)) = self.inspected_security_cards(batch) else {
            return Ok(None);
        };
        let slots: Vec<_> = cards
            .iter()
            .enumerate()
            .filter(|(_, card)| filter.matches(self.registry.get(card)))
            .map(|(i, _)| i)
            .collect();
        Ok(self
            .pick_inspected_slot_gated(CardZone::Security, &cards, &slots, gate, prompt)?
            .and_then(|index| offsets.get(index).copied()))
    }

    fn pick_inspected_slot_gated(
        &self,
        zone: CardZone,
        cards: &[CardId],
        slots: &[usize],
        gate: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<usize>, NeedDecision> {
        if slots.is_empty() {
            if zone == CardZone::Security {
                self.inspection_ack(self.controller, zone, cards, Some(prompt.text().clone()))?;
            }
            return Ok(None);
        }
        let attach_inspection = |mut need: NeedDecision, eligible: Option<&[usize]>| {
            if zone == CardZone::Security {
                need.0.prompt = need.0.prompt.with_inspection(zone, cards, eligible);
            }
            need
        };
        if !self
            .pick_yesno_prompt(gate)
            .map_err(|need| attach_inspection(need, None))?
        {
            return Ok(None);
        }
        let options = slots
            .iter()
            .filter_map(|&i| cards.get(i).cloned())
            .collect();
        let picked = self
            .pick_from_cards_labeled(options, 1, 1, Vec::new(), Some(prompt.text().clone()))
            .map_err(|need| attach_inspection(need, Some(slots)))?;
        Ok(picked.first().and_then(|&j| slots.get(j)).copied())
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_inspected_card_pair(
        &self,
        zone: CardZone,
        cards: &[CardId],
        filter: CardFilter,
        sources: &[Iid],
        accepts: impl Fn(Iid, ZoneCandidate<'_>) -> bool,
        gate: &PromptRef,
        source_prompt: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<(Iid, usize)>, NeedDecision> {
        let mut pairs: Vec<(Iid, usize)> = Vec::new();
        for (i, card) in cards.iter().enumerate() {
            if !filter.matches(self.registry.get(card)) {
                continue;
            }
            for &src in sources {
                let candidate = ZoneCandidate {
                    zone,
                    game: self.runtime_board(),
                    registry: self.registry.raw(),
                    card,
                    controller: self.controller,
                };
                if accepts(src, candidate) {
                    pairs.push((src, i));
                }
            }
        }
        let mut slots = Vec::new();
        for &(_, i) in &pairs {
            if !slots.contains(&i) {
                slots.push(i);
            }
        }
        let Some(slot) = self.pick_inspected_slot_gated(zone, cards, &slots, gate, prompt)? else {
            return Ok(None);
        };
        let mut reaching: Vec<Iid> = Vec::new();
        for &(src, i) in &pairs {
            if i == slot && !reaching.contains(&src) {
                reaching.push(src);
            }
        }
        let src = match reaching.split_first() {
            Some((&only, [])) => only,
            _ => match self
                .runtime_pick_from_iids_prompt(reaching, 1, 1, source_prompt)
                .map_err(|mut need| {
                    if zone == CardZone::Security {
                        need.0.prompt = need.0.prompt.with_inspection(zone, cards, None);
                    }
                    need
                })?
                .first()
            {
                Some(&s) => s,
                None => return Ok(None),
            },
        };
        Ok(Some((src, slot)))
    }

    /// M14 (BT24-078): pick **any number** of `filter`-matching cards in `owner`'s
    /// `zone` whose **total PRINTED play cost** is `cap` or less ("play up to 4 play cost's total
    /// worth of … cards from your trash", §15-9-2 — the empty set is always legal, so this never
    /// auto-resolves except over an empty candidate pool). A zone card has no field instance, so
    /// the value axis is the printed cost (`Modifier::PlayCost` debuffs only ride instances —
    /// unlike the [`Self::pick_sum_capped_play_cost_prompt`] FIELD mirror). Returns ZONE positions
    /// (like [`Self::pick_zone_cards`]); the answer is re-validated here (subset / no dups / sum).
    pub fn pick_cards_sum_capped_play_cost_prompt(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        if zone == CardZone::Trash || zone == CardZone::Hand && owner == self.controller {
            let source = if zone == CardZone::Hand {
                BudgetSource::Hand
            } else {
                BudgetSource::Trash(owner)
            };
            return Ok(self
                .runtime_pick_budget_cards_prompt(
                    &[(source, filter)],
                    CardBudget::printed_play_cost(cap),
                    prompt,
                )?
                .into_iter()
                .map(|card| card.position())
                .collect());
        }
        let cards = self.inspect_zone_cards(self.controller, owner, zone);
        // Ruling 57 invariant A (Q856, ST19-08): a card with NO printed play cost has no value to
        // put into a play-cost budget, so it is not a candidate at all — the zone mirror of the
        // `choose_sum_capped` pool filter.
        let matching: Vec<usize> = (cards.iter().enumerate())
            .filter(|(_, c)| {
                filter.matches(self.registry.get(c))
                    && self
                        .registry
                        .get(c)
                        .is_some_and(|d| !d.is_option_card() && d.printed_play_cost().exists())
            })
            .map(|(i, _)| i)
            .collect();
        if matching.is_empty() {
            if zone == CardZone::Security {
                self.inspection_ack(self.controller, zone, &cards, Some(prompt.text().clone()))?;
            }
            return Ok(Vec::new());
        }
        let options = matching.iter().map(|&i| cards[i].clone()).collect();
        let picks = self
            .pick_cards_cost_total(options, zone, cap, prompt)
            .map_err(|mut need| {
                if zone == CardZone::Security {
                    need.0.prompt = need.0.prompt.with_inspection(zone, &cards, Some(&matching));
                }
                need
            })?;
        Ok(picks
            .into_iter()
            .filter_map(|i| matching.get(i).copied())
            .collect())
    }

    /// Merge sources into one selection; printed values and copy identity are engine-owned.
    pub(in crate::internals) fn runtime_pick_budget_cards_prompt(
        &self,
        sources: &[(BudgetSource, CardFilter)],
        budget: CardBudget,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedBudgetCard>, NeedDecision> {
        self.pick_budget_cards_where(sources, budget, prompt, |_| true)
    }

    fn pick_budget_cards_where(
        &self,
        sources: &[(BudgetSource, CardFilter)],
        budget: CardBudget,
        prompt: &PromptRef,
        accepts: impl Fn(LiveCard<'_>) -> bool,
    ) -> Result<Vec<SelectedBudgetCard>, NeedDecision> {
        budget_selection::pick(self, sources, budget, prompt, accepts)
    }

    /// Printed-cost budget over face-up matching digivolution cards; returns selected physical cards.
    pub(in crate::internals) fn runtime_choose_under_cards_sum_capped_play_cost_prompt(
        &self,
        host: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
        cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
        Ok(self
            .pick_budget_cards_where(
                &[(BudgetSource::Under(host), CardFilter::any())],
                CardBudget::printed_play_cost(cap),
                prompt,
                accept,
            )?
            .into_iter()
            .map(|card| SelectedUnderCard::at(self.runtime_board().raw(), host, card.position()))
            .collect())
    }

    fn pick_cards_cost_total(
        &self,
        options: Vec<CardId>,
        zone: CardZone,
        cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        if options.is_empty() {
            return Ok(Vec::new());
        }
        let values: Vec<_> = options
            .iter()
            .filter_map(|c| self.registry.raw().get(c).and_then(|d| d.play_cost.raw()))
            .collect();
        self.pick_card_sum(
            DecisionKind::ChooseCardsSumCapped {
                zones: vec![zone; options.len()],
                options,
                values,
                cap,
                min_total: 0,
                min_count: 0,
                max_count: None,
                owners: Vec::new(),
                locations: Vec::new(),
                axis: SumAxis::PrintedPlayCost,
                piles: Vec::new(),
                positions: Vec::new(),
            },
            prompt,
        )
    }

    /// Choose a complete payment whose printed levels total exactly `total`.
    /// An impossible payment returns no selection without presenting a dead-end question.
    pub fn pick_from_cards_exact_sum_prompt(
        &self,
        options: Vec<CardId>,
        values: Vec<i32>,
        total: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        self.pick_card_sum(
            DecisionKind::ChooseCardsSumCapped {
                options,
                values,
                cap: total,
                min_total: total,
                min_count: 0,
                max_count: None,
                owners: Vec::new(),
                locations: Vec::new(),
                axis: SumAxis::Level,
                piles: Vec::new(),
                positions: Vec::new(),
                zones: Vec::new(),
            },
            prompt,
        )
    }

    fn pick_card_sum(
        &self,
        kind: DecisionKind,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let DecisionKind::ChooseCardsSumCapped {
            ref options,
            ref values,
            min_total,
            cap,
            min_count,
            max_count,
            ..
        } = kind
        else {
            return Ok(Vec::new());
        };
        if options.len() != values.len()
            || options.is_empty()
            || find_card_sum_count_selection(values, min_total, cap, min_count, max_count).is_none()
        {
            return Ok(Vec::new());
        }
        let decline = card_sum_count_accepts(values, &[], min_total, cap, min_count, max_count)
            .then(|| Answer::Indices(Vec::new()));
        if let Some(value) = self.read_answer(self.controller, decline, None, |answer| {
            let Answer::Indices(ix) = answer else {
                return None;
            };
            card_sum_count_accepts(values, ix, min_total, cap, min_count, max_count)
                .then(|| ix.clone())
        }) {
            return Ok(value);
        }
        Err(self.need(Decision {
            chooser: self.controller,
            kind,
            prompt: self.prompt_with_label(PickIntent::Choose, Some(prompt.text().clone())),
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_zone_cards_labeled(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<usize>, NeedDecision> {
        // The default chooser is the effect's controller (the common single-seat case).
        self.pick_zone_cards_for_labeled(self.controller, owner, zone, filter, min, max, label)
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_zone_cards_for_labeled(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<usize>, NeedDecision> {
        Ok(self
            .picked_zone_cards_labeled(chooser, owner, zone, filter, min, max, label)?
            .into_iter()
            .map(|p| p.index)
            .collect())
    }

    /// The one body behind [`Self::pick_zone_cards_prompt`] and
    /// [`Self::picked_zone_cards_prompt`]: the positions it returns are ZONE positions, and each
    /// carries the card that sat there when the option list was built.
    #[allow(clippy::too_many_arguments)]
    fn picked_zone_cards_labeled(
        &self,
        chooser: Pid,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        label: Option<PromptText>,
    ) -> Result<Vec<PickedCard>, NeedDecision> {
        let cards = self.inspect_zone_cards(chooser, owner, zone);
        let matching: Vec<usize> = (cards.iter().enumerate())
            .filter(|(_, c)| filter.matches(self.registry.get(c)))
            .map(|(i, _)| i)
            .collect();
        let named = |ix: &[usize]| -> Vec<PickedCard> {
            ix.iter()
                .filter_map(|&i| {
                    cards.get(i).map(|card| PickedCard {
                        index: i,
                        card: card.clone(),
                    })
                })
                .collect()
        };
        if matching.is_empty() {
            if zone == CardZone::Security {
                self.inspection_ack(chooser, zone, &cards, label)?;
            }
            return Ok(Vec::new());
        }
        if zone != CardZone::Security && matching.len() < min as usize {
            return Ok(named(&matching));
        }
        let min = (min as usize).min(matching.len()) as u8;
        let max = (max as usize).min(matching.len()) as u8;
        let options: Vec<CardId> = matching.iter().map(|&i| cards[i].clone()).collect();
        if let Some(value) = self.read_answer(
            chooser,
            (zone != CardZone::Security).then(|| Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer {
                    // answer indexes into the MATCHING list; map back to zone positions.
                    if valid_indices(ix, options.len(), min, max) {
                        let picked: Vec<usize> = ix
                            .iter()
                            .filter_map(|&j| matching.get(j).copied())
                            .collect();
                        return Some(named(&picked));
                    }
                }
                None
            },
        ) {
            return Ok(value);
        }
        let mut prompt = self.prompt_with_label(PickIntent::Search(zone), label);
        if zone == CardZone::Security {
            prompt = prompt.with_inspection(zone, &cards, Some(&matching));
        }
        Err(self.need(Decision {
            chooser,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options,
                min,
                max,
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            },
            prompt,
        }))
    }

    /// Lawful picker capability, distinct from the raw zone accessor used by probes/tests.
    fn inspect_zone_cards(&self, chooser: Pid, owner: Pid, zone: CardZone) -> Vec<CardId> {
        if chooser != owner && matches!(zone, CardZone::Hand | CardZone::Security) {
            return Vec::new();
        }
        self.disclose_zone_choice(chooser, owner, zone)
    }

    fn disclose_zone_choice(&self, chooser: Pid, owner: Pid, zone: CardZone) -> Vec<CardId> {
        let cards = self.zone_cards(owner, zone);
        if !cards.is_empty()
            && let Some(state) = self.decisions
        {
            let source = match zone {
                CardZone::Hand => Some(ZoneId::Hand(owner)),
                CardZone::Security => Some(ZoneId::Security(owner)),
                _ => None,
            };
            if let Some(source) = source {
                let indices: Vec<usize> = (0..cards.len()).collect();
                if zone == CardZone::Security {
                    state.record_inspection(PrivateEvent::Inspection {
                        viewer: chooser,
                        player: owner,
                        zone: InspectionZone::Security,
                        cards: cards.clone(),
                    });
                }
                state.disclose(
                    self.runtime_board().raw(),
                    source,
                    &indices,
                    Recipients::Private(chooser),
                );
            }
        }
        cards
    }

    fn inspection_ack(
        &self,
        chooser: Pid,
        zone: CardZone,
        cards: &[CardId],
        label: Option<PromptText>,
    ) -> Result<(), NeedDecision> {
        if cards.is_empty() {
            return Ok(());
        }
        if self
            .read_answer(chooser, None, None, |answer| match answer {
                Answer::Indices(indices) if indices.is_empty() => Some(()),
                _ => None,
            })
            .is_some()
        {
            return Ok(());
        }
        Err(self.need(Decision {
            chooser,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: Vec::new(),
                min: 0,
                max: 0,
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            },
            prompt: self
                .prompt_with_label(PickIntent::Search(zone), label)
                .with_inspection(zone, cards, Some(&[])),
        }))
    }

    fn zone_cards(&self, owner: Pid, zone: CardZone) -> Vec<CardId> {
        // B1: an out-of-range owner (a card-author slip) reads as an empty zone — the
        // pick then auto-resolves to "nothing eligible" instead of an index panic.
        let Some(p) = self.runtime_board().raw().player(owner) else {
            return Vec::new();
        };
        if let Some(reads) = self.runtime_board().probe_reads() {
            let blocked = match zone {
                CardZone::Hand => {
                    !p.hand.is_empty() && reads.blocks(ZoneId::Hand(owner), owner, false)
                }
                CardZone::Security => p
                    .security
                    .iter()
                    .any(|s| reads.blocks(ZoneId::Security(owner), owner, s.faceup)),
                _ => false,
            };
            if blocked {
                return Vec::new();
            }
        }
        match zone {
            CardZone::Hand => card_numbers(&p.hand),
            CardZone::Trash => card_numbers(&p.trash),
            CardZone::Security => p.security.iter().map(|s| s.card.number().clone()).collect(),
            // §3-1-2-2-1: no unrestricted deck view. Printed top-card looks and reveals use
            // their explicit disclosure ops; a generic zone picker cannot expose the deck.
            CardZone::Deck | CardZone::EggDeck => Vec::new(),
            // Display-only tags for field-side pick candidates (DigiXros materials) —
            // not readable zone collections; a pick can't draw from them here.
            CardZone::Resolving
            | CardZone::Battle
            | CardZone::UnderTamer
            | CardZone::Under
            | CardZone::Link => Vec::new(),
        }
    }
}

/// One card a chooser named, as [`Ctx::picked_cards_for_prompt`] hands it back: the position in
/// the zone the pick listed, plus the card that sat there when it was listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickedCard {
    /// The position in the picked zone or owned batch — what the matching move op takes.
    pub index: usize,
    /// The card at that position, as the pick presented it to the chooser.
    pub card: CardId,
}

/// One candidate card in a non-field zone, as [`Ctx::pick_zone_card_where_gated`] shows it to the
/// card-supplied predicate. It ANSWERS questions about that card and never hands it over, so a
/// predicate over a security stack runs on the engine's side of §3-1-2-2-1.
pub struct ZoneCandidate<'a> {
    zone: CardZone,
    controller: Pid,
    game: Board<'a>,
    registry: &'a Registry,
    card: &'a CardId,
}

impl ZoneCandidate<'_> {
    pub fn security_digivolution_available(&self, source: &InstanceRef) -> bool {
        let Some(source) = self.game.resolve_reference::<crate::CardIdentities>(source) else {
            return false;
        };
        if self.zone != CardZone::Security {
            return false;
        }
        crate::sim::Reader::on(self.game, self.registry).public_card_digivolution_qualified(
            self.controller,
            source,
            self.card,
            crate::sim::DigivolveOrigin::Security,
        )
    }
}

/// Candidate locations in the controller's hand/trash or a field instance's face-up sources.
#[derive(Clone, Debug)]
pub enum SelectionSourceData<I: crate::IdentityFamily> {
    Link { host: I::Instance, position: usize },
    Hand(usize),
    Trash(usize),
    Under { host: I::Instance, position: usize },
}

pub type SelectionSource = SelectionSourceData<crate::RuntimeIdentities>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectedSourceData<I: crate::IdentityFamily> {
    Link { host: I::Instance, position: usize },
    Hand(usize),
    Trash(usize),
    Under(SelectedUnderCardData<I>),
}

pub type SelectedSource = SelectedSourceData<crate::RuntimeIdentities>;

/// One selected physical source, valid only in its selected host and rules lifetime.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct SelectedUnderCardData<I: crate::IdentityFamily> {
    pub(in crate::internals) host: I::Instance,
    selected_position: usize,
    reference: Option<I::Card>,
    #[cfg(test)]
    fixture: bool,
}

pub type SelectedUnderCard = SelectedUnderCardData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> SelectedUnderCardData<I> {
    #[cfg(test)]
    pub(crate) fn test_selected(host: I::Instance, position: usize) -> Self {
        Self {
            host,
            selected_position: position,
            reference: None,
            fixture: true,
        }
    }

    pub fn host(&self) -> I::Instance {
        self.host.clone()
    }

    /// Its position when selected, for the original choice's display and ordering.
    pub fn position(&self) -> usize {
        self.selected_position
    }
}

impl SelectedUnderCard {
    pub(in crate::internals) fn deserialize_runtime<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Wire {
            host: Iid,
            selected_position: usize,
            reference: Option<crate::CardRefId>,
        }
        let wire = <Wire as serde::Deserialize>::deserialize(deserializer)?;
        Ok(Self {
            host: wire.host,
            selected_position: wire.selected_position,
            reference: wire.reference,
            #[cfg(test)]
            fixture: false,
        })
    }

    pub(in crate::internals) fn at(game: &Game, host: Iid, position: usize) -> Self {
        let reference = crate::state::field_instance(game, host)
            .filter(|inst| position < inst.under_len())
            .and_then(|inst| inst.stack.get(position))
            .map(|slot| slot.card.identity);
        #[cfg(test)]
        if reference.is_some_and(|r| r.cid.0 == 0) {
            return Self::test_selected(host, position);
        }
        Self {
            host,
            selected_position: position,
            reference,
            #[cfg(test)]
            fixture: false,
        }
    }

    pub(in crate::internals) fn resolve(self, game: &Game) -> Option<usize> {
        let inst = crate::state::field_instance(game, self.host)?;
        #[cfg(test)]
        if self.fixture {
            return (self.selected_position < inst.under_len()).then_some(self.selected_position);
        }
        let reference = self.reference?;
        inst.stack
            .iter()
            .take(inst.under_len())
            .position(|slot| slot.card.identity == reference)
    }
}

/// A card-supplied cross-group pre-check for one candidate DNA set — called with
/// the TARGET CANDIDATE POSITION and the two source candidates (see
/// [`Ctx::pick_dna_set_prompt`]).
pub type DnaSetCheckData<'a, I> =
    &'a dyn Fn(usize, &DnaSourceCandData<I>, &DnaSourceCandData<I>) -> bool;
pub type DnaSetCheck<'a> = DnaSetCheckData<'a, crate::RuntimeIdentities>;

/// The TARGET slot of an effect-driven DNA digivolution — the card the two sources
/// digivolve INTO, offered from a non-field `zone` (hand, or the trash for the BT17-101
/// family) as `(zone position, card)` candidates. A FIXED target ("this card") is a
/// single-candidate slot — rendered as a preselected sole-option group, so the player still
/// sees the whole set in one window.
pub struct DnaTargetSlot {
    pub zone: CardZone,
    pub candidates: Vec<(usize, CardId)>,
}

/// One candidate for a DNA SOURCE slot — a battle-area Digimon (by iid), a
/// PREDICTED battle-area Digimon (an effect plays a card earlier in the same op list, so the
/// iid is minted but not on the board yet — the known card face rides along for display), or
/// a non-field card material (the 碼型-4/5 hand/trash sources of `Op::DnaDigivolveMixedZone` /
/// `Op::BlastDnaDigivolve`), by zone position (`card` rides along for display).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DnaSourceCandData<I: crate::IdentityFamily> {
    Field(I::Instance),
    FieldFuture {
        iid: I::Instance,
        card: CardId,
    },
    Zone {
        zone: CardZone,
        index: usize,
        card: CardId,
    },
}

pub type DnaSourceCand = DnaSourceCandData<crate::RuntimeIdentities>;

/// The source half of the single DNA window (see [`Ctx::pick_dna_set_prompt`]).
pub enum DnaSourceSlotsData<I: crate::IdentityFamily> {
    /// "2 of your Digimon" — one pooled group, pick exactly two. The DNA executor resolves
    /// their legal stacking order after selection (§8-2-2-2).
    Pool(Vec<DnaSourceCandData<I>>),
    /// A pooled pair that also permits declining with an empty answer.
    PoolMin0(Vec<DnaSourceCandData<I>>),
    /// Two selection roles; stacking order follows the DNA requirement, not these roles. A fixed
    /// source (the leaver / the host) is a single-candidate slot. `headings` name the two
    /// halves the way the card's own faces name them (BT18-015 「自分の「ムゲンドラモン」1体」 /
    /// 「トラッシュの「キメラモン」1枚」; a ＜Blast DNA Digivolve＞ window the keyword's
    /// 「指定の自分のデジモン1体」 / 「手札の指定のカード1枚」) — the window's group headings.
    Slots {
        slots: [Vec<DnaSourceCandData<I>>; 2],
        headings: [crate::HeadingRef; 2],
    },
    /// [`Self::Slots`] with an all-or-none DECLINE route (the ＜Blast DNA Digivolve＞ min-0
    /// shape): both groups are min 0, and the combos force "target only" (= decline, the
    /// primitive returns `Ok(None)`) or a full legal set.
    SlotsMin0 {
        slots: [Vec<DnaSourceCandData<I>>; 2],
        headings: [crate::HeadingRef; 2],
    },
}

pub type DnaSourceSlots = DnaSourceSlotsData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> DnaSourceSlotsData<I> {
    /// A [`Self::Pool`] of plain battle-area Digimon.
    pub fn pool(iids: Vec<I::Instance>) -> Self {
        Self::Pool(iids.into_iter().map(DnaSourceCandData::Field).collect())
    }

    /// A pooled field pair with a decline route in the same window.
    pub fn optional_pool(iids: Vec<I::Instance>) -> Self {
        Self::PoolMin0(iids.into_iter().map(DnaSourceCandData::Field).collect())
    }
}

/// One chosen DNA source, decoded from the window's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DnaPickedSourceData<I: crate::IdentityFamily> {
    Field(I::Instance),
    Zone { zone: CardZone, index: usize },
}

pub type DnaPickedSource = DnaPickedSourceData<crate::RuntimeIdentities>;

/// What the player assembled in the single DNA window — the chosen target's ZONE
/// position (`target_idx` back in the caller's zone, e.g. the hand index for
/// `Op::DnaDigivolve`) plus the two sources (slot-ordered for [`DnaSourceSlots::Slots`],
/// pick-ordered for [`DnaSourceSlots::Pool`]).
pub struct DnaSetChoiceData<I: crate::IdentityFamily> {
    pub target_idx: usize,
    pub sources: [DnaPickedSourceData<I>; 2],
}

pub type DnaSetChoice = DnaSetChoiceData<crate::RuntimeIdentities>;

fn valid_subset(chosen: &[Iid], options: &[Iid], min: u8, max: u8) -> bool {
    // compare as usize (widen min/max) — never truncate the chosen count to u8.
    chosen.len() >= min as usize
        && chosen.len() <= max as usize
        && chosen.iter().all(|x| options.contains(x))
        && no_dups(chosen)
}
/// Validate a [`DecisionKind::ChooseDigimonMulti`] answer: EXACTLY `count` picks, every one an
/// option, and no option chosen more than its parallel `caps` entry (repetition IS allowed up to
/// the cap — the multiset counterpart of [`valid_subset`]).
fn valid_multiset(chosen: &[Iid], options: &[Iid], count: u8, caps: &[u8]) -> bool {
    chosen.len() == count as usize
        && chosen.iter().all(|x| options.contains(x))
        && options
            .iter()
            .zip(caps)
            .all(|(opt, &cap)| chosen.iter().filter(|&c| c == opt).count() <= cap as usize)
}
pub(crate) fn valid_indices(ix: &[usize], len: usize, min: u8, max: u8) -> bool {
    ix.len() >= min as usize
        && ix.len() <= max as usize
        && ix.iter().all(|&i| i < len)
        && no_dups(ix)
}
/// Validate a [`DecisionKind::ChooseGrouped`] answer: in range, no dups, every chosen index belongs
/// to some group, and each group's chosen count is within its `min..=max` — capped at how many of
/// that group actually exist (so a group can never be FORCED to pick more than its `eligible.len()`,
/// e.g. "add 1 green Tamer" when none were revealed adds 0). Groups are assumed disjoint.
/// `min_total` additionally requires at least that many picks OVERALL (0 = legacy
/// unconstrained) — capped at the total eligible so an under-populated pool can't dead-lock.
/// A non-empty `combos` additionally requires the answer to be EXACTLY one of the
/// listed index sets (order-insensitive) — the cross-group dependency check.
/// A non-empty `color_sets` (per-option printed colour sets, parallel to the
/// options) additionally requires every chosen pair to be able to HAVE "different colors"
/// (§4-25 / Q6099, BT12-086): a pair is illegal ONLY when both cards are mono-colour of the
/// same colour — a multi-colour card's colours may be referenced as differing combinations,
/// so it pairs with anything (two red/blue duals included). An option index past
/// `color_sets` reads as colourless (pairs with everything) rather than panicking.
pub(crate) fn valid_grouped(
    ix: &[usize],
    groups: &[PickGroup],
    len: usize,
    min_total: u8,
    combos: &[Vec<usize>],
    color_sets: &[Vec<Color>],
) -> bool {
    if !no_dups(ix) || !ix.iter().all(|&i| i < len) {
        return false;
    }
    if !color_sets.is_empty() {
        const NO_COLORS: &[Color] = &[];
        let colors_at = |i: usize| color_sets.get(i).map_or(NO_COLORS, |v| v.as_slice());
        // §4-25 / Q6099 (the AD1-020 `pair_colors_can_differ` shape): the pair "has different
        // colors" iff SOME per-card colour assignment differs — illegal ONLY when both cards
        // are mono-colour of the same colour.
        let can_differ = |a: usize, b: usize| match (colors_at(a), colors_at(b)) {
            ([x], [y]) => x != y,
            _ => true,
        };
        if !(0..ix.len()).all(|a| (a + 1..ix.len()).all(|b| can_differ(ix[a], ix[b]))) {
            return false;
        }
    }
    if !combos.is_empty() {
        let mut sorted: Vec<usize> = ix.to_vec();
        sorted.sort_unstable();
        if !combos.iter().any(|c| {
            let mut cs = c.clone();
            cs.sort_unstable();
            cs == sorted
        }) {
            return false;
        }
    }
    let eligible_total: std::collections::BTreeSet<usize> = groups
        .iter()
        .flat_map(|g| g.eligible.iter().copied())
        .collect();
    if ix.len() < (min_total as usize).min(eligible_total.len()) {
        return false;
    }
    if !ix
        .iter()
        .all(|&i| groups.iter().any(|g| g.eligible.contains(&i)))
    {
        return false; // a chosen index outside every group is illegal
    }
    // Overlapping eligible sets need ASSIGNMENT semantics (each chosen card fills exactly one
    // group, Q1798/Q2992/Q3409: "add as many as possible" = the bipartite max matching) — the
    // per-group count below would let one shared index satisfy two mandatory groups at once
    // (an under-add) while rejecting the two-card answer the rules demand (n_g counts the
    // shared card into BOTH groups, busting a max). A non-empty `combos` list keeps the
    // legacy read: those sets are engine-enumerated legal answers already, and
    // second-guessing them here would reject what the window itself offered.
    let overlapping = groups.iter().enumerate().any(|(i, a)| {
        groups
            .iter()
            .skip(i + 1)
            .any(|b| a.eligible.iter().any(|x| b.eligible.contains(x)))
    });
    if combos.is_empty() && overlapping {
        return grouped_assignment_valid(ix, groups, &eligible_total);
    }
    // Disjoint groups: the assignment is forced (每卡恰屬一組), so the per-group count IS the
    // assignment count and this legacy read is exactly equivalent to the assignment check.
    groups.iter().all(|g| {
        let n = ix.iter().filter(|&&i| g.eligible.contains(&i)).count();
        let lo = (g.min as usize).min(g.eligible.len());
        let hi = (g.max as usize).min(g.eligible.len());
        n >= lo && n <= hi
    })
}

/// Assignment-semantics validation of a grouped answer whose groups OVERLAP: valid iff
/// (a) every chosen index can be assigned to exactly one group that lists it, no group
/// receiving more than its `max` (totality), and (b) among such assignments the requirement
/// fill `Σ_g min(count_g, min_g)` reaches the maximum the WHOLE eligible pool supports —
/// §1-3-2 do-what-you-can as the Q1798-family reads it: the mandatory adds form a bipartite
/// max matching, so an answer that fills fewer requirement slots than the reveal could is an
/// under-add, and one that can't be assigned within the maxes is an over-add. An answer made
/// of exactly the pool-matching's cards always exists, so this can never dead-lock a window.
fn grouped_assignment_valid(
    ix: &[usize],
    groups: &[PickGroup],
    pool: &std::collections::BTreeSet<usize>,
) -> bool {
    // R*: the max requirement fill the pool supports — max flow with ONLY the min_g slots.
    let pool_cards: Vec<usize> = pool.iter().copied().collect();
    let r_star = match grouped_flow(&pool_cards, groups, false) {
        Some((fill, _)) => fill,
        None => return false,
    };
    // The answer: all cards must be placeable within the max_g caps, filling min_g slots first.
    match grouped_flow(ix, groups, true) {
        Some((fill, placed)) => placed == ix.len() && fill == r_star,
        None => false,
    }
}

/// Min-cost max-flow over the tiny card→group bipartite graph. One of the crate's small
/// augmenting-matching family — `cards/common.rs::colors_can_all_differ` (cards→colours),
/// match-ai's `try_place` (its answer construction must reach the fill this validator
/// demands) and the web `GroupedPick`'s `maxRequirementFill` mirror the same algorithm in
/// their own layers; converging them on one shared primitive is a recorded backlog item.
/// `cards` feed unit-supply
/// nodes; each group offers `min` requirement slots at cost 0 and, when `with_extras`,
/// `max − min` overflow slots at cost 1 — so the successive-shortest-path flow places as
/// many cards as possible while PREFERRING requirement slots. Returns
/// `(requirement_fill, cards_placed)`; `None` only on an internal iteration-guard trip
/// (structurally unreachable — sizes are window-sized), which the caller treats as invalid.
#[allow(clippy::needless_range_loop)]
fn grouped_flow(
    cards: &[usize],
    groups: &[PickGroup],
    with_extras: bool,
) -> Option<(usize, usize)> {
    // Node layout: 0 = source, 1..=n cards, n+1..=n+m groups, n+m+1 = sink.
    let n = cards.len();
    let m = groups.len();
    let sink = n + m + 1;
    struct E {
        to: usize,
        cap: i32,
        cost: i32,
    }
    let mut edges: Vec<E> = Vec::new();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n + m + 2];
    let push =
        |edges: &mut Vec<E>, adj: &mut Vec<Vec<usize>>, a: usize, b: usize, cap: i32, cost: i32| {
            if let Some(v) = adj.get_mut(a) {
                v.push(edges.len());
            }
            edges.push(E { to: b, cap, cost });
            if let Some(v) = adj.get_mut(b) {
                v.push(edges.len());
            }
            edges.push(E {
                to: a,
                cap: 0,
                cost: -cost,
            });
        };
    for (ci, &card) in cards.iter().enumerate() {
        push(&mut edges, &mut adj, 0, 1 + ci, 1, 0);
        for (gi, g) in groups.iter().enumerate() {
            if g.eligible.contains(&card) {
                push(&mut edges, &mut adj, 1 + ci, 1 + n + gi, 1, 0);
            }
        }
    }
    let mut req_arcs: Vec<usize> = Vec::new();
    for (gi, g) in groups.iter().enumerate() {
        let req = (g.min as usize).min(g.max as usize).min(n) as i32;
        req_arcs.push(edges.len());
        push(&mut edges, &mut adj, 1 + n + gi, sink, req, 0);
        if with_extras {
            let extra = ((g.max as usize).min(n) as i32 - req).max(0);
            push(&mut edges, &mut adj, 1 + n + gi, sink, extra, 1);
        }
    }
    // Successive shortest augmenting paths (SPFA over the residual graph; costs are 0/±1).
    let mut placed = 0usize;
    let mut guard = 0usize;
    // Generous polynomial bound: per-augmentation SPFA is O(V·E) pops in the worst case and
    // there are at most n+1 augmentations — sized so it can only trip on a logic bug, never
    // on a legitimate window (tripping rejects the answer, which would re-ask the player).
    let guard_cap = 4 * (n + m + 2) * (edges.len() + 1) * (n + 2);
    loop {
        let mut dist = vec![i32::MAX; n + m + 2];
        let mut prev: Vec<Option<usize>> = vec![None; n + m + 2];
        let mut inq = vec![false; n + m + 2];
        let mut queue = std::collections::VecDeque::new();
        if let Some(d0) = dist.get_mut(0) {
            *d0 = 0;
        }
        queue.push_back(0usize);
        while let Some(u) = queue.pop_front() {
            guard += 1;
            if guard > guard_cap {
                return None;
            }
            if let Some(f) = inq.get_mut(u) {
                *f = false;
            }
            let du = *dist.get(u)?;
            for &ei in adj.get(u)?.iter() {
                let e = edges.get(ei)?;
                if e.cap <= 0 {
                    continue;
                }
                let (to, cost) = (e.to, e.cost);
                let nd = du.saturating_add(cost);
                if dist.get(to).is_some_and(|&dv| nd < dv) {
                    if let Some(dv) = dist.get_mut(to) {
                        *dv = nd;
                    }
                    if let Some(pv) = prev.get_mut(to) {
                        *pv = Some(ei);
                    }
                    if let Some(f) = inq.get_mut(to)
                        && !*f
                    {
                        *f = true;
                        queue.push_back(to);
                    }
                }
            }
        }
        if dist.get(sink).copied().unwrap_or(i32::MAX) == i32::MAX {
            break; // no augmenting path left
        }
        // Unit augmentation along the recorded path.
        let mut v = sink;
        while v != 0 {
            guard += 1;
            if guard > guard_cap {
                return None;
            }
            let ei = (*prev.get(v)?)?;
            edges.get_mut(ei)?.cap -= 1;
            edges.get_mut(ei ^ 1)?.cap += 1;
            let back = edges.get(ei ^ 1)?.to;
            v = back;
        }
        placed += 1;
    }
    let fill: usize = req_arcs
        .iter()
        .filter_map(|&ei| {
            // Flow pushed through the requirement arc = the residual built up on its back arc.
            let bwd = edges.get(ei ^ 1)?;
            Some(bwd.cap.max(0) as usize)
        })
        .sum();
    Some((fill, placed))
}
/// Validate a [`DecisionKind::ChooseRevealedRoles`] answer: one index set per role (parallel to
/// `roles`), each validated by the SAME per-question rules the serial form used
/// ([`valid_grouped`]), in role order, with every later role's eligible sets dropping what
/// earlier roles took. That filter IS the unconditional cross-role exclusivity (one card, one
/// role: a repeated index falls outside every remaining group and fails) — and it re-creates the
/// serial do-what-you-can cap, because a group drained by an earlier role caps its `min` at its
/// now-empty eligible pool, exactly as the drained second question used to when its candidates
/// were recomputed after the first answer.
pub(crate) fn valid_roles(sets: &[Vec<usize>], roles: &[RevealRole], len: usize) -> bool {
    if sets.len() != roles.len() {
        return false;
    }
    let mut taken: Vec<usize> = Vec::new();
    for (set, role) in sets.iter().zip(roles) {
        let remaining: Vec<PickGroup> = role
            .groups
            .iter()
            .map(|g| PickGroup {
                label: g.label.clone(),
                eligible: g
                    .eligible
                    .iter()
                    .copied()
                    .filter(|i| !taken.contains(i))
                    .collect(),
                min: g.min,
                max: g.max,
            })
            .collect();
        if !valid_grouped(set, &remaining, len, 0, &[], &[]) {
            return false;
        }
        taken.extend(set.iter().copied());
    }
    true
}
fn no_dups<T: PartialEq>(xs: &[T]) -> bool {
    (0..xs.len()).all(|i| !xs[i + 1..].contains(&xs[i]))
}

impl<I: crate::IdentityFamily> PickFaceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<PickFaceData<J>, M::Error> {
        Ok(match self {
            Self::Card(field0) => PickFaceData::Card(field0),
            Self::FieldTop(field0) => PickFaceData::FieldTop(mapper.instance(field0)?),
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for LinkCandidateData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> LinkCandidateData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<LinkCandidateData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => LinkCandidateData::Hand(field0),
            Self::Trash(field0) => LinkCandidateData::Trash(field0),
            Self::OwnStack(field0) => LinkCandidateData::OwnStack(field0),
            Self::SourceStack { src, stack_idx } => LinkCandidateData::SourceStack {
                src: mapper.instance(src)?,
                stack_idx,
            },
            Self::Battle { iid } => LinkCandidateData::Battle {
                iid: mapper.instance(iid)?,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for SelectionSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> SelectionSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SelectionSourceData<J>, M::Error> {
        Ok(match self {
            Self::Link { host, position } => SelectionSourceData::Link {
                host: mapper.instance(host)?,
                position,
            },
            Self::Hand(field0) => SelectionSourceData::Hand(field0),
            Self::Trash(field0) => SelectionSourceData::Trash(field0),
            Self::Under { host, position } => SelectionSourceData::Under {
                host: mapper.instance(host)?,
                position,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for SelectedSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> SelectedSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SelectedSourceData<J>, M::Error> {
        Ok(match self {
            Self::Link { host, position } => SelectedSourceData::Link {
                host: mapper.instance(host)?,
                position,
            },
            Self::Hand(field0) => SelectedSourceData::Hand(field0),
            Self::Trash(field0) => SelectedSourceData::Trash(field0),
            Self::Under(field0) => SelectedSourceData::Under((field0).map_references(mapper)?),
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for SelectedUnderCardData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> SelectedUnderCardData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SelectedUnderCardData<J>, M::Error> {
        let Self {
            host,
            selected_position,
            reference,
            #[cfg(test)]
            fixture,
        } = self;
        Ok(SelectedUnderCardData::<J> {
            selected_position: mapper.selected_position(&host, &reference, selected_position)?,
            host: mapper.instance(host)?,
            reference: (reference).map(|value| mapper.card(value)).transpose()?,
            #[cfg(test)]
            fixture,
        })
    }
}

impl<I: crate::IdentityFamily> DnaSourceCandData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DnaSourceCandData<J>, M::Error> {
        Ok(match self {
            Self::Field(field0) => DnaSourceCandData::Field(mapper.instance(field0)?),
            Self::FieldFuture { iid, card } => DnaSourceCandData::FieldFuture {
                iid: mapper.instance(iid)?,
                card,
            },
            Self::Zone { zone, index, card } => DnaSourceCandData::Zone { zone, index, card },
        })
    }
}

impl<I: crate::IdentityFamily> DnaSourceSlotsData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DnaSourceSlotsData<J>, M::Error> {
        Ok(match self {
            Self::Pool(field0) => DnaSourceSlotsData::Pool(
                (field0)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            ),
            Self::PoolMin0(field0) => DnaSourceSlotsData::PoolMin0(
                (field0)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
            ),
            Self::Slots { slots, headings } => DnaSourceSlotsData::Slots {
                slots: {
                    let [part0, part1] = slots;
                    [
                        (part0)
                            .into_iter()
                            .map(|value| value.map_references(mapper))
                            .collect::<Result<Vec<_>, M::Error>>()?,
                        (part1)
                            .into_iter()
                            .map(|value| value.map_references(mapper))
                            .collect::<Result<Vec<_>, M::Error>>()?,
                    ]
                },
                headings,
            },
            Self::SlotsMin0 { slots, headings } => DnaSourceSlotsData::SlotsMin0 {
                slots: {
                    let [part0, part1] = slots;
                    [
                        (part0)
                            .into_iter()
                            .map(|value| value.map_references(mapper))
                            .collect::<Result<Vec<_>, M::Error>>()?,
                        (part1)
                            .into_iter()
                            .map(|value| value.map_references(mapper))
                            .collect::<Result<Vec<_>, M::Error>>()?,
                    ]
                },
                headings,
            },
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for DnaPickedSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> DnaPickedSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DnaPickedSourceData<J>, M::Error> {
        Ok(match self {
            Self::Field(field0) => DnaPickedSourceData::Field(mapper.instance(field0)?),
            Self::Zone { zone, index } => DnaPickedSourceData::Zone { zone, index },
        })
    }
}

impl<I: crate::IdentityFamily> DnaSetChoiceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DnaSetChoiceData<J>, M::Error> {
        let Self {
            target_idx,
            sources,
        } = self;
        Ok(DnaSetChoiceData::<J> {
            target_idx,
            sources: {
                let [part0, part1] = sources;
                [
                    (part0).map_references(mapper)?,
                    (part1).map_references(mapper)?,
                ]
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_card_sum_requires_complete_payment_in_one_optional_answer() {
        let game = Game::new();
        let registry = Registry::new(vec![]);
        let options: Vec<CardId> = ["A", "B", "C"].into_iter().map(Into::into).collect();
        for (answer, expected) in [
            (Answer::Optional(None), Some(None)),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![1, 2])))),
                Some(Some(vec![1, 2])),
            ),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![])))),
                None,
            ),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                None,
            ),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                None,
            ),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![2, 2, 2])))),
                None,
            ),
            (
                Answer::Optional(Some(Box::new(Answer::Indices(vec![3])))),
                None,
            ),
        ] {
            let answers = [answer];
            let ctx = Ctx::new(
                &game,
                &registry,
                None,
                None,
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &answers,
                0,
            );
            let result = ctx.optional_selection(&DECLINE_PROBE, |ctx| {
                ctx.pick_from_cards_exact_sum_prompt(
                    options.clone(),
                    vec![8, 6, 3],
                    9,
                    &DECLINE_PROBE,
                )
            });
            if let Some(expected) = expected {
                assert_eq!(result.unwrap(), expected);
                assert_eq!(ctx.cursor(), 1);
            } else {
                let needed = result.unwrap_err();
                assert!(matches!(
                    needed.0.kind.selection_kind(),
                    DecisionKind::ChooseCardsSumCapped {
                        min_total: 9,
                        cap: 9,
                        axis: SumAxis::Level,
                        ..
                    }
                ));
                assert_eq!(ctx.cursor(), 0);
            }
        }
        let ctx = Ctx::new(
            &game,
            &registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            ctx.pick_from_cards_exact_sum_prompt(
                vec!["A".into(), "B".into()],
                vec![8, 6],
                9,
                &DECLINE_PROBE
            )
            .unwrap()
            .is_empty()
        );
        assert_eq!(ctx.cursor(), 0);
    }

    #[test]
    fn source_name_uses_rules_source_and_preserves_alias_collision_identity() {
        static SOURCE: CardDef = CardDef {
            number: "T-SOURCE-NAME",
            name: "ハックモン",
            traits: &[TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        static ALIAS: CardDef = CardDef {
            number: "T-SOURCE-ALIAS",
            name: "別名",
            also_named: &["ハックモン"],
            traits: &[TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        static OTHER_FAMILY: CardDef = CardDef {
            number: "T-OTHER-FAMILY",
            name: "ハックモン",
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &ALIAS, &OTHER_FAMILY]);
        let game = Game::new();
        let ctx = Ctx::new(
            &game,
            &registry,
            None,
            Some(OTHER_FAMILY.number.into()),
            0,
            crate::LiveEvent::WouldBeUsed {
                player: 0,
                card: SOURCE.number.into(),
            },
            When::WouldBeUsed,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(!ctx.matches_source_name(&ALIAS));
        let ctx = ctx.test_with_rules_source(SOURCE.number);
        assert!(ctx.matches_source_name(&SOURCE));
        assert!(ctx.matches_source_name(&ALIAS));
        assert!(!ctx.matches_source_name(&OTHER_FAMILY));
    }

    #[test]
    fn distinct_under_choice_rejects_a_second_copy_and_keeps_the_chosen_physical_card() {
        static A: CardDef = CardDef {
            number: "A",
            name: "アルファ",
            ..CardDef::EMPTY
        };
        static B: CardDef = CardDef {
            number: "B",
            name: "ベータ",
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&A, &B]);
        let mut original = Game::new();
        original.players[0].battle.push(Instance::new(
            10,
            vec!["A".into(), "A".into(), "B".into(), "TOP".into()],
        ));
        let restored: Game =
            serde_json::from_value(serde_json::to_value(&original).unwrap()).unwrap();
        for game in [&original, &restored] {
            let choose = |answers: &[Answer], count| {
                Ctx::new(
                    game,
                    &registry,
                    None,
                    None,
                    0,
                    crate::LiveEvent::TurnEnded,
                    When::Main,
                    None,
                    None,
                    None,
                    answers,
                    0,
                )
                .runtime_choose_under_cards_distinct_names_prompt(
                    10,
                    |_| true,
                    count,
                    &DIGIBURST_TRASH_PICK,
                )
            };
            let need = choose(&[], 2).unwrap_err();
            let DecisionKind::ChooseCards {
                name_keys,
                positions,
                ..
            } = need.0.kind
            else {
                panic!("expected physical choices");
            };
            assert_eq!(name_keys[0], name_keys[1]);
            assert_ne!(name_keys[0], name_keys[2]);
            assert_eq!(positions, vec![0, 1, 2]);
            assert!(choose(&[Answer::Indices(vec![0, 1])], 2).is_err());
            assert_eq!(
                choose(&[Answer::Indices(vec![1, 2])], 2).unwrap(),
                vec![
                    crate::SelectedUnderCardData::test_selected(10, 1),
                    crate::SelectedUnderCardData::test_selected(10, 2)
                ]
            );
            assert!(choose(&[], 3).unwrap().is_empty());
        }
    }

    #[test]
    fn selected_under_cards_keep_the_host_and_duplicate_copy_after_restore() {
        static TAMER: CardDef = CardDef {
            number: "T-CHOSEN-UNDER",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER]);
        let mut original = Game::new();
        original.players[0].battle.push(Instance::new(
            10,
            vec![TAMER.number.into(), TAMER.number.into(), "TOP".into()],
        ));
        original.players[0]
            .battle
            .push(Instance::new(20, vec![TAMER.number.into(), "TOP".into()]));
        original.ensure_card_ids();
        let restored: Game =
            serde_json::from_value(serde_json::to_value(&original).unwrap()).unwrap();
        for game in [&original, &restored] {
            fn context<'a>(
                game: &'a Game,
                registry: &'a Registry,
                answers: &'a [Answer],
            ) -> Ctx<'a> {
                Ctx::new(
                    game,
                    registry,
                    None,
                    None,
                    0,
                    crate::LiveEvent::TurnEnded,
                    When::Main,
                    None,
                    None,
                    None,
                    answers,
                    0,
                )
            }
            let ctx = context(game, &registry, &[]);
            let need = ctx
                .runtime_choose_under_cards_from_hosts_prompt(
                    &[10, 20, 10, 999],
                    |d| d.printed_card_type() == CardType::Tamer,
                    (1, 1),
                    &DIGIBURST_TRASH_PICK,
                )
                .unwrap_err();
            let DecisionKind::ChooseCards {
                options,
                piles,
                positions,
                ..
            } = need.0.kind
            else {
                panic!("expected a choice between physical copies");
            };
            assert_eq!(options, vec![TAMER.number; 3]);
            assert_eq!(piles, vec![10, 10, 20]);
            assert_eq!(positions, vec![0, 1, 0]);
            for (answer, host, position) in [(1, 10, 1), (2, 20, 0)] {
                let answers = [Answer::Indices(vec![answer])];
                let chosen = context(game, &registry, &answers)
                    .runtime_choose_under_cards_from_hosts_prompt(
                        &[10, 20, 10, 999],
                        |d| d.printed_card_type() == CardType::Tamer,
                        (1, 1),
                        &DIGIBURST_TRASH_PICK,
                    )
                    .unwrap();
                assert_eq!(chosen.len(), 1);
                assert_eq!((chosen[0].host(), chosen[0].position()), (host, position));
                assert_eq!(chosen[0].resolve(&restored), Some(position));
                let mut changed = restored.clone();
                let inst = changed.players[0]
                    .battle
                    .iter_mut()
                    .find(|i| i.iid == host)
                    .unwrap();
                inst.stack[position].card.renew();
                assert_eq!(chosen[0].resolve(&changed), None);
            }
            assert!(
                ctx.runtime_choose_under_cards_where_prompt(
                    999,
                    |d| d.printed_card_type() == CardType::Tamer,
                    1,
                    1,
                    &DIGIBURST_TRASH_PICK,
                )
                .unwrap()
                .is_empty()
            );
        }
    }

    // A zone read with an out-of-range owner (a card-author slip) reads as an
    // empty zone — the pick then auto-resolves instead of index-panicking into `[Player; 2]`.
    #[test]
    fn zone_cards_out_of_range_owner_reads_empty() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].hand = vec!["A".into()];
        g.players[1].trash = vec!["B".into()];
        g.players[0].egg_deck = vec!["B".into()];
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        for zone in [
            CardZone::Hand,
            CardZone::Trash,
            CardZone::Security,
            CardZone::Deck,
            CardZone::EggDeck,
        ] {
            assert!(ctx.zone_cards(2, zone).is_empty());
            assert!(ctx.zone_cards(usize::MAX, zone).is_empty());
        }
        // Sanity: an in-range owner still reads its zone.
        assert_eq!(ctx.zone_cards(0, CardZone::Hand), vec!["A".to_string()]);
        assert!(ctx.zone_cards(0, CardZone::EggDeck).is_empty());
    }

    // The four literals are held to the shared-prompt name gate like any other
    // (`cards::guard::a_shared_prompt_names_only_what_some_card_prints`, widened
    // to walk the whole engine tree): a bare Latin token in a ja / zh literal must be one some
    // card actually prints, and no card prints "may". Delimiter-free and Latin-free here.
    static DECLINE_PROBE: PromptRef = PromptRef::new("may?", "よい？", "可以？", "可以？");

    /// Builds the two-seat board the cross-seat pick test asks over: `controller = 0`, and every
    /// candidate the picks offer belongs to seat 1.
    fn cross_seat_board() -> Game {
        let mut g = Game::new();
        g.players[0].hand = vec!["A".into(), "B".into()];
        g.players[1].hand = vec!["C".into(), "D".into()];
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["C".into()]));
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["D".into()]));
        g
    }

    fn paused<T>(r: Result<T, NeedDecision>) -> (Pid, PickIntent) {
        let e = r
            .err()
            .expect("the pick had a real choice, so it must pause");
        (e.0.chooser, e.0.prompt.intent)
    }

    // A pick's own title is written from the CONTROLLER's side of the table. Put to the other
    // seat, "choose a target" promises someone who benefits from being chosen, while the window
    // is listing the answering player's own cards to lose (EX10-052: "you may delete 1 of your
    // Digimon or Tamers"). So the title follows the one fact that settles it — who answers —
    // rather than which pick primitive asked; the yes/no is not a special case.
    #[test]
    fn every_cross_seat_pick_says_whose_effect_is_asking() {
        let reg = Registry::new(vec![]);
        let g = cross_seat_board();
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            Some("A".to_string()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        let opp = 1;
        for (what, got) in [
            (
                "field targets",
                paused(ctx.runtime_pick_from_iids_for_prompt(
                    opp,
                    vec![10, 11],
                    0,
                    1,
                    &DECLINE_PROBE,
                )),
            ),
            (
                "cards in a zone",
                paused(ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 0, 1, &DECLINE_PROBE)),
            ),
            (
                "named cards in their own zone",
                paused(ctx.picked_cards_for_prompt(opp, CardZone::Hand, 0, 1, &DECLINE_PROBE)),
            ),
            (
                "a search",
                paused(ctx.pick_zone_cards_for_prompt(
                    opp,
                    opp,
                    CardZone::Hand,
                    CardFilter::any(),
                    0,
                    1,
                    &DECLINE_PROBE,
                )),
            ),
            (
                "a yes/no",
                paused(ctx.pick_yesno_for_prompt(opp, &DECLINE_PROBE)),
            ),
        ] {
            assert_eq!(
                got,
                (opp, PickIntent::AnswerOpponentEffect),
                "cross-seat pick ({what}) must name the effect's owner"
            );
        }
    }

    // The other half: a pick the controller answers keeps its own title, whichever seat the
    // CANDIDATES come from (reading the opponent's field is not a cross-seat question).
    #[test]
    fn a_same_seat_pick_keeps_its_own_title() {
        let reg = Registry::new(vec![]);
        let g = cross_seat_board();
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            Some("A".to_string()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert_eq!(
            paused(ctx.runtime_pick_from_iids_prompt(vec![10, 11], 0, 1, &DECLINE_PROBE)),
            (0, PickIntent::Choose),
            "the controller choosing among the OPPONENT's Digimon is still their own choice"
        );
        assert_eq!(
            paused(ctx.pick_cards(0, CardZone::Hand, 0, 1)),
            (0, PickIntent::Choose)
        );
        assert_eq!(
            paused(ctx.pick_zone_cards(0, CardZone::Hand, CardFilter::any(), 0, 1)),
            (0, PickIntent::Search(CardZone::Hand))
        );
        assert!(ctx.pick_cards(1, CardZone::Hand, 0, 1).unwrap().is_empty());
        assert_eq!(
            paused(ctx.pick_number_prompt(0, 3, NumberSense::AgainstOpponent, &DECLINE_PROBE)),
            (0, PickIntent::DeclareNumber)
        );
        assert_eq!(
            paused(ctx.pick_mode_prompt(&[&DECLINE_PROBE, &DECLINE_PROBE], &DECLINE_PROBE)),
            (0, PickIntent::ModeChoice)
        );
        // Not `MayActivate` even though nothing has consumed an answer yet: only an
        // `activation_gate` is a switch on the effect (§15-1-6 / §15-4-1-1).
        assert_eq!(
            paused(ctx.pick_yesno_prompt(&DECLINE_PROBE)),
            (0, PickIntent::OptionalStep)
        );
        assert_eq!(
            paused(ActivationCtx::new(ctx).activation_gate(&DECLINE_PROBE)),
            (0, PickIntent::MayActivate)
        );
    }

    // Round-6 review SF-2: the skip's decline is PERSISTENT since round 5 (it must
    // answer the SECOND independent "you may" of a row the player skipped — BT17-028/Q2776),
    // which makes the `used == used_start` window the ONLY thing keeping it out of a
    // MID-EFFECT yes/no that follows a real pick. That window was pinned for the
    // click-to-activate `Some(true)` path alone
    // (`effect_order_picker_tests::preanswer_does_not_apply_after_an_earlier_consuming_pick`): freeing
    // just the `Some(false)` arm from it left all 16,033 tests green. This is that arm.
    #[test]
    fn batch_decline_survives_required_answer_until_new_information() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].hand = vec!["A".into(), "B".into()];
        let answers = [Answer::Indices(vec![0])];
        let decisions = DecisionState::default();
        decisions.cover(0, &[11]);
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            Some("A".to_string()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        )
        .with_decisions(&decisions, DecisionScope::pending(0, 11));
        // Two LEADING yes/nos: both declined, neither consuming an answer.
        assert!(matches!(ctx.pick_yesno_prompt(&DECLINE_PROBE), Ok(false)));
        assert!(matches!(ctx.pick_yesno_prompt(&DECLINE_PROBE), Ok(false)));
        assert_eq!(ctx.cursor(), 0, "a pre-answered decline consumes no answer");
        // A REAL pick (two candidates, so it asks) consumes the recorded answer …
        assert!(matches!(ctx.pick_cards(0, CardZone::Hand, 1, 1), Ok(v) if v == vec![0]));
        assert_eq!(ctx.cursor(), 1);
        assert!(
            matches!(ctx.pick_yesno_prompt(&DECLINE_PROBE), Ok(false)),
            "a required answer does not revoke decline"
        );
        decisions.acquired(0);
        assert!(
            ctx.pick_yesno_prompt(&DECLINE_PROBE).is_err(),
            "new information restores the optional choice"
        );
    }

    // ── N10 (ST22-14): an explicit-chooser pick routes the Decision to the OPPONENT ──

    // p0's `[Main]`: "your opponent trashes 1 card from their hand" — the OPPONENT picks
    // which (they see their own hand; the resulting trash is public).
    static OPPD: CardDef = CardDef {
        number: "T-OPPD",
        name: "Discardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    let indices = ctx.pick_cards_for(opp, opp, CardZone::Hand, 1, 1)?;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: opp,
                            indices,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // N10: the Decision's `chooser` is the opponent, its options are the opponent's own
    // hand, and the answer applies (replay-safe — answers consume in order regardless of
    // who answered). Revert `pick_cards_for`'s explicit chooser (hardcode the controller)
    // and the chooser assertion fails.
    #[test]
    fn opponent_chooser_pick_routes_decision_to_opponent() {
        let reg = Registry::new(vec![&OPPD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-OPPD".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        g.players[1].hand = vec!["T-X".into(), "T-Y".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("paused");
        assert_eq!(d.chooser, 1, "the OPPONENT answers this pick");
        match d.kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, min, max, ..
            } => {
                assert_eq!(options, &vec!["T-X".to_string(), "T-Y".to_string()]);
                assert_eq!((*min, *max), (1, 1));
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].hand, vec!["T-X".to_string()]);
        assert_eq!(c.players[1].trash, vec!["T-Y".to_string()]);
    }

    // ---- valid_grouped assignment semantics over OVERLAPPING groups (Q1798/Q2992/Q3409:
    // "add as many as possible" = the bipartite max matching; one card fills one slot). ----
    mod grouped_overlap {
        use super::super::valid_grouped;
        use crate::{GroupLabel, PickGroup};

        fn grp(eligible: &[usize], min: u8, max: u8) -> PickGroup {
            PickGroup {
                label: GroupLabel::Text(crate::PromptText::uniform("")),
                eligible: eligible.to_vec(),
                min,
                max,
            }
        }

        // Shared card 0 + A-only card 1: the max matching (1→A, 0→B) is the ONLY legal
        // outcome — the two-card answer must pass, the one-card under-add must not.
        #[test]
        fn shared_plus_a_only_forces_both() {
            let groups = [grp(&[0, 1], 1, 1), grp(&[0], 1, 1)];
            assert!(valid_grouped(&[0, 1], &groups, 3, 0, &[], &[]));
            assert!(!valid_grouped(&[0], &groups, 3, 0, &[], &[]));
            assert!(!valid_grouped(&[1], &groups, 3, 0, &[], &[]));
        }

        // Two copies of the shared card: one fills each slot (Q1798 with copies).
        #[test]
        fn two_shared_copies_force_both() {
            let groups = [grp(&[0, 1], 1, 1), grp(&[0, 1], 1, 1)];
            assert!(valid_grouped(&[0, 1], &groups, 2, 0, &[], &[]));
            assert!(!valid_grouped(&[0], &groups, 2, 0, &[], &[]));
        }

        // A single shared card can only be added once — the tie-break shape stays legal.
        #[test]
        fn single_shared_card_adds_one() {
            let groups = [grp(&[0], 1, 1), grp(&[0], 1, 1)];
            assert!(valid_grouped(&[0], &groups, 1, 0, &[], &[]));
            assert!(!valid_grouped(&[], &groups, 1, 0, &[], &[]));
        }

        // Optional overlapping groups (min 0): picking the shared card for A and a B-only
        // card for B is a legal "up to 1 each" combination — the shared card must not
        // double-count B over its max.
        #[test]
        fn optional_overlap_allows_shared_plus_b_only() {
            let groups = [grp(&[0], 0, 1), grp(&[0, 1], 0, 1)];
            assert!(valid_grouped(&[0, 1], &groups, 2, 0, &[], &[]));
            assert!(valid_grouped(&[0], &groups, 2, 0, &[], &[]));
            assert!(valid_grouped(&[], &groups, 2, 0, &[], &[]));
        }

        // An extra pick beyond the required fill is legal while some group still has max
        // room for it — optional-room choice is preserved under assignment semantics.
        #[test]
        fn extras_within_max_room_stay_legal() {
            // A(min1,max1)={0,1}, B(min0,max1)={0}: required fill R*=1; {1} fills it,
            // {1,0} adds the optional B pick on top, {0,1} is the same set.
            let groups = [grp(&[0, 1], 1, 1), grp(&[0], 0, 1)];
            assert!(valid_grouped(&[1], &groups, 2, 0, &[], &[]));
            assert!(valid_grouped(&[0, 1], &groups, 2, 0, &[], &[]));
            // Both cards cannot sit in A alone: totality must respect max caps.
            let tight = [grp(&[0, 1], 1, 1)];
            assert!(!valid_grouped(&[0, 1], &tight, 2, 0, &[], &[]));
        }

        // Under-add is caught even when the shared card COULD have covered a slot that a
        // second pick would free up: A={0,1} B={0}, answer {0} alone leaves A's slot
        // fillable by 1 — the pool matching is 2, so a 1-card answer is invalid.
        #[test]
        fn pool_matching_sets_the_bar_not_the_answer() {
            let groups = [grp(&[0, 1], 1, 1), grp(&[0], 1, 1)];
            // Both single-card answers reject: the pool supports filling BOTH slots.
            assert!(!valid_grouped(&[0], &groups, 2, 0, &[], &[]));
            assert!(!valid_grouped(&[1], &groups, 2, 0, &[], &[]));
        }

        // Disjoint groups keep the exact legacy semantics (the fast path).
        #[test]
        fn disjoint_groups_unchanged() {
            let groups = [grp(&[0], 1, 1), grp(&[1, 2], 1, 2)];
            assert!(valid_grouped(&[0, 1], &groups, 3, 0, &[], &[]));
            assert!(valid_grouped(&[0, 1, 2], &groups, 3, 0, &[], &[]));
            assert!(!valid_grouped(&[0], &groups, 3, 0, &[], &[]));
            assert!(!valid_grouped(&[1, 2], &groups, 3, 0, &[], &[]));
            // Empty-eligible group is legally skipped (the do-what-you-can clamp).
            let half = [grp(&[], 1, 1), grp(&[1], 1, 1)];
            assert!(valid_grouped(&[1], &half, 3, 0, &[], &[]));
        }

        // A chosen index outside every group stays illegal on the overlap path too.
        #[test]
        fn index_outside_groups_rejected() {
            let groups = [grp(&[0, 1], 1, 1), grp(&[0], 1, 1)];
            assert!(!valid_grouped(&[0, 1, 2], &groups, 3, 0, &[], &[]));
            assert!(!valid_grouped(&[0, 9], &groups, 3, 0, &[], &[]));
        }

        // A non-empty combo list keeps the contract: the answer must equal a listed
        // set — the assignment path must not second-guess engine-enumerated DNA sets.
        #[test]
        fn combos_bypass_assignment_semantics() {
            let groups = [grp(&[0, 1], 1, 1), grp(&[0], 1, 1)];
            let combos = vec![vec![0]];
            assert!(valid_grouped(&[0], &groups, 3, 0, &combos, &[]));
            assert!(!valid_grouped(&[0, 1], &groups, 3, 0, &combos, &[]));
        }
    }

    // ───────── a sum-capped window ships each candidate's AXIS value, read by the one function
    //           that validates the answer ─────────

    static SUM_C3: CardDef = CardDef {
        number: "T-SUM-C3",
        name: "Cost3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUM_C12: CardDef = CardDef {
        number: "T-SUM-C12",
        name: "Cost12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Tamer: a play cost, but neither DP nor level.
    static SUM_TAMER: CardDef = CardDef {
        number: "T-SUM-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A level-less Digimon (Q2807: no level ⇒ never a level-budget addend).
    static SUM_NO_LEVEL: CardDef = CardDef {
        number: "T-SUM-NOLV",
        name: "Nolevelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The §4-22 colour fodder for using a black/red Option.
    static SUM_BLK_RED: CardDef = CardDef {
        number: "T-SUM-BLK",
        name: "BlackRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    /// Seat 1 fields a cost-3/Lv.3 Digimon, a cost-12/Lv.6 Digimon, a Tamer and a level-less
    /// Digimon — so each axis keeps a different pool and none of the values is a DP.
    fn sum_capped_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 13;
        g.next_iid = 30;
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-SUM-C3".into()]));
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["T-SUM-C12".into()]));
        g.players[1]
            .battle
            .push(Instance::new(12, vec!["T-SUM-TAM".into()]));
        g.players[1]
            .battle
            .push(Instance::new(13, vec!["T-SUM-NOLV".into()]));
        g
    }

    fn ctx_over<'a>(g: &'a Game, reg: &'a Registry) -> Ctx<'a> {
        Ctx::new(
            g,
            reg,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        )
    }

    #[test]
    fn public_evolution_queries_share_source_locks_and_keep_physical_positions() {
        static SOURCE: CardDef = CardDef {
            number: "T-EVOLVE-SOURCE",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-EVOLVE-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-EVOLVE-TAMER",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &INTO, &TAMER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![SOURCE.number.into()]));
        game.players[0].battle.push(Instance::new(
            2,
            vec![INTO.number.into(), INTO.number.into(), TAMER.number.into()],
        ));
        game.players[1]
            .battle
            .push(Instance::new(3, vec![SOURCE.number.into()]));
        game.players[0].security = vec![
            SecCard {
                card: INTO.number.into(),
                faceup: false,
            },
            SecCard {
                card: INTO.number.into(),
                faceup: true,
            },
        ];
        for restricted in [false, true] {
            if restricted {
                game.players[0].battle[0].buffs.push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::Permanent,
                ));
            }
            let ctx = ctx_over(&game, &registry);
            assert_eq!(
                ctx.runtime_under_tamer_digivolution_candidates(1, |_| true),
                if restricted {
                    vec![]
                } else {
                    vec![(2, 0), (2, 1)]
                }
            );
            assert_eq!(
                ctx.runtime_face_up_security_digivolution_candidates(1, |_| true),
                if restricted {
                    vec![]
                } else {
                    vec![(1, INTO.number.to_owned())]
                }
            );
            assert!(
                ctx.runtime_under_tamer_digivolution_candidates(3, |_| true)
                    .is_empty()
            );
            let number = INTO.number.to_owned();
            let candidate = ZoneCandidate {
                game: ctx.runtime_board(),
                registry: &registry,
                card: &number,
                controller: 0,
                zone: CardZone::Security,
            };
            assert_eq!(
                candidate.security_digivolution_available(&ctx.game.test_reference(1)),
                !restricted
            );
        }
    }

    #[test]
    fn optional_fixed_counts_keep_decline_and_reject_partial_or_duplicate_answers() {
        let game = Game::new();
        let reg = Registry::new(vec![]);
        let prompt = PromptText::new("Choose", "選ぶ", "選擇", "选择");
        for options in [vec![1], vec![1, 2], vec![1, 2, 3]] {
            let ctx = ctx_over(&game, &reg);
            let question = ctx
                .runtime_pick_from_iids_or_none_prompt(
                    options.clone(),
                    2,
                    &PromptRef::fixture((prompt).clone()),
                )
                .unwrap_err();
            let count = options.len().min(2) as u8;
            assert!(
                matches!(question.0.kind, DecisionKind::ChooseDigimon { min, max, allow_none: true, .. } if min == count && max == count)
            );
        }
        for (answer, accepted) in [
            (Answer::Iids(vec![]), true),
            (Answer::Iids(vec![1, 2]), true),
            (Answer::Iids(vec![1]), false),
            (Answer::Iids(vec![1, 1]), false),
            (Answer::Iids(vec![1, 9]), false),
            (Answer::Iids(vec![1, 2, 3]), false),
        ] {
            let answers = [answer];
            let ctx = Ctx::new(
                &game,
                &reg,
                None,
                None,
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &answers,
                0,
            );
            assert_eq!(
                ctx.runtime_pick_from_iids_or_none_prompt(
                    vec![1, 2, 3],
                    2,
                    &PromptRef::fixture((prompt).clone())
                )
                .is_ok(),
                accepted
            );
        }
        for (indices, accepted) in [
            (vec![], true),
            (vec![0, 1], true),
            (vec![0], false),
            (vec![0, 0], false),
            (vec![0, 9], false),
        ] {
            let answers = [Answer::Indices(indices)];
            let ctx = Ctx::new(
                &game,
                &reg,
                None,
                None,
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &answers,
                0,
            );
            assert_eq!(
                ctx.pick_from_cards_or_none_prompt(
                    vec!["A".into(), "B".into()],
                    2,
                    &PromptRef::fixture((prompt).clone())
                )
                .is_ok(),
                accepted
            );
        }
        let ctx = ctx_over(&game, &reg);
        assert_eq!(
            ctx.runtime_pick_from_iids_or_none_prompt(
                vec![],
                2,
                &PromptRef::fixture((prompt).clone())
            )
            .unwrap(),
            Vec::<Iid>::new()
        );
    }

    /// A sum-capped window's `(options, values, axis)`.
    fn shipped(kind: DecisionKind) -> (Vec<Iid>, Vec<i32>, SumAxis) {
        match kind {
            DecisionKind::ChooseDigimonSumCapped {
                options,
                values,
                axis,
                ..
            } => (options, values, axis),
            other => panic!("expected ChooseDigimonSumCapped, got {other:?}"),
        }
    }

    /// The private axis read, one per option — what the shipped `values` must equal.
    fn axis_reads(ctx: &Ctx, options: &[Iid], axis: SumAxis) -> Vec<i32> {
        options
            .iter()
            .filter_map(|&iid| ctx.sum_axis_value(iid, axis))
            .collect()
    }

    // Every axis: `values` is parallel to `options` and equals the axis read of each option —
    // printed play costs and levels on those axes, never the candidates' DP.
    #[test]
    fn sum_capped_window_ships_the_axis_value_of_every_option() {
        let reg = Registry::new(vec![&SUM_C3, &SUM_C12, &SUM_TAMER, &SUM_NO_LEVEL]);
        let g = sum_capped_board();
        let ctx = ctx_over(&g, &reg);
        let pool = vec![10, 11, 12, 13];
        for (axis, want_options, want_values) in [
            (
                SumAxis::PrintedPlayCost,
                vec![10, 11, 12, 13],
                vec![3, 12, 2, 4],
            ),
            (SumAxis::Level, vec![10, 11], vec![3, 6]),
            (SumAxis::Dp, vec![10, 11, 13], vec![3000, 12000, 4000]),
        ] {
            let cap = if axis == SumAxis::Dp { 15000 } else { 15 };
            let paused = ctx
                .choose_sum_capped(pool.clone(), cap, axis, Some(DECLINE_PROBE.text().clone()))
                .expect_err("a real choice pauses");
            let (options, values, got_axis) = shipped(paused.0.kind);
            assert_eq!(got_axis, axis);
            assert_eq!(options, want_options, "{axis:?}: the value-bearing pool");
            assert_eq!(values, want_values, "{axis:?}: each option's axis value");
            assert_eq!(
                values,
                axis_reads(&ctx, &options, axis),
                "{axis:?}: the wire values are the engine's own axis read"
            );
        }
    }

    // BT8-105 ("play costs add up to 15 or less"): the window ships printed play costs 3 and 12,
    // not the candidates' 3000 / 12000 DP.
    #[test]
    fn bt8_105_window_ships_printed_play_costs() {
        let card = crate::cards::card("BT8-105").expect("BT8-105 is registered");
        let reg = Registry::new(vec![card, &SUM_BLK_RED, &SUM_C3, &SUM_C12]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-SUM-BLK".into()]));
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-SUM-C3".into()]));
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["T-SUM-C12".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let (options, values, axis) =
            shipped(e.decision().expect("paused").kind.selection_kind().clone());
        assert_eq!(axis, SumAxis::PrintedPlayCost);
        assert_eq!(options, vec![10, 11]);
        assert_eq!(values, vec![3, 12], "printed play costs, not DP");
        let ctx = ctx_over(e.committed(), &reg);
        assert_eq!(values, axis_reads(&ctx, &options, axis));
    }

    // BT17-051 ("delete up to 4 levels' total worth"): the window ships levels 3 and 6, not DP;
    // the Tamer (not a Digimon) and the level-less Digimon (Q2807) are not offered at all.
    #[test]
    fn bt17_051_window_ships_levels() {
        let card = crate::cards::card("BT17-051").expect("BT17-051 is registered");
        let reg = Registry::new(vec![card, &SUM_C3, &SUM_C12, &SUM_TAMER, &SUM_NO_LEVEL]);
        let mut g = sum_capped_board();
        g.players[0].hand = vec!["BT17-051".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("paused").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    window = Some(shipped(kind));
                    break;
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let (options, values, axis) = window.expect("the level-capped delete window");
        assert_eq!(axis, SumAxis::Level);
        assert_eq!(options, vec![10, 11]);
        assert_eq!(values, vec![3, 6], "levels, not DP");
        let ctx = ctx_over(e.committed(), &reg);
        assert_eq!(values, axis_reads(&ctx, &options, axis));
    }
}

impl PartialOrd for SelectedUnderCard {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SelectedUnderCard {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let order = self
            .host
            .cmp(&other.host)
            .then_with(|| self.selected_position.cmp(&other.selected_position))
            .then_with(|| self.reference.cmp(&other.reference));
        #[cfg(test)]
        let order = order.then_with(|| self.fixture.cmp(&other.fixture));
        order
    }
}

use crate::internals::reference::ReferenceMapper as _;
impl<'a> Ctx<'a> {
    pub fn redirect_digivolution_trash_to_self(&self, prompt: &PromptRef) -> crate::CardRunResult {
        let result = self.runtime_redirect_digivolution_trash_to_self(prompt);
        crate::internals::reference::exposed(Ok(
            result.map(|outcome| outcome.expose(self.reference_game()))
        ))
    }

    pub fn acting_card_facts(&self) -> Option<crate::CardAtEventData<crate::CardIdentities>> {
        let result = self.runtime_acting_card_facts();
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .map(|entry1| entry1.map_references(&mut mapper))
                .transpose(),
        )
    }

    pub fn digivolving_sources(&self) -> Vec<crate::InstanceRef> {
        let result = self.runtime_digivolving_sources();
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .iter()
                .map(|entry2| mapper.instance(Clone::clone(entry2)))
                .collect::<Result<Vec<_>, _>>(),
        )
    }

    pub fn digivolving_digimon_sources(&self) -> Vec<crate::InstanceRef> {
        let result = self.runtime_digivolving_digimon_sources();
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .iter()
                .map(|entry3| mapper.instance(Clone::clone(entry3)))
                .collect::<Result<Vec<_>, _>>(),
        )
    }

    pub fn digivolving_source_level(&self, iid: &crate::InstanceRef) -> CardNumber<u8> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return crate::CardNumber::ABSENT;
        };
        self.runtime_digivolving_source_level(iid)
    }

    pub fn digivolving_source_colors(&self, iid: &crate::InstanceRef) -> Vec<Color> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return Vec::new();
        };
        self.runtime_digivolving_source_colors(iid)
    }

    pub fn can_effect_attack(&self, iid: &crate::InstanceRef, scope: OptionalAttackScope) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        self.runtime_can_effect_attack(iid, scope)
    }

    pub fn has_invocable_held_effect(&self, iid: &crate::InstanceRef, when: When) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        self.runtime_has_invocable_held_effect(iid, when)
    }

    pub fn app_fusion_payment_allows(
        &self,
        source: AppFuseSource,
        target: &crate::InstanceRef,
        link_from: &crate::InstanceRef,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        let Some(link_from) =
            self.resolve_card_references(mapper.instance(Clone::clone(link_from)))
        else {
            return false;
        };
        self.runtime_app_fusion_payment_allows(source, target, link_from)
    }

    pub fn app_fusion_match(
        &self,
        player: Pid,
        hand_index: usize,
        target: &crate::InstanceRef,
        link_from: &crate::InstanceRef,
    ) -> Option<i32> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let target = self.resolve_card_references(mapper.instance(Clone::clone(target)))?;
        let link_from = self.resolve_card_references(mapper.instance(Clone::clone(link_from)))?;
        self.runtime_app_fusion_match(player, hand_index, target, link_from)
    }

    pub fn pick_digimons_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_digimons_prompt(filter, min, max, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value4| {
            crate::internals::reference::exposed(
                value4
                    .into_iter()
                    .map(|entry5| mapper.instance(entry5))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_digimons_or_none_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_digimons_or_none_prompt(filter, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value6| {
            crate::internals::reference::exposed(
                value6
                    .into_iter()
                    .map(|entry7| mapper.instance(entry7))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_from_iids_or_none_prompt(
        &self,
        options: Vec<crate::InstanceRef>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .into_iter()
                .map(|entry8| mapper.instance(entry8))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_from_iids_or_none_prompt(options, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value9| {
            crate::internals::reference::exposed(
                value9
                    .into_iter()
                    .map(|entry10| mapper.instance(entry10))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_digimon_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        optional: bool,
        prompt: &PromptRef,
    ) -> Result<Option<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(None);
        };
        let result = self.runtime_pick_digimon_prompt(filter, optional, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value11| {
            crate::internals::reference::exposed(
                value11.map(|entry12| mapper.instance(entry12)).transpose(),
            )
        })))
    }

    pub fn all_digimons(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
    ) -> Vec<crate::InstanceRef> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Vec::new();
        };
        let result = self.runtime_all_digimons(filter);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .into_iter()
                .map(|entry13| mapper.instance(entry13))
                .collect::<Result<Vec<_>, _>>(),
        )
    }

    pub fn pick_from_iids_prompt(
        &self,
        options: Vec<crate::InstanceRef>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .into_iter()
                .map(|entry14| mapper.instance(entry14))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_from_iids_prompt(options, min, max, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value15| {
            crate::internals::reference::exposed(
                value15
                    .into_iter()
                    .map(|entry16| mapper.instance(entry16))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_from_iids_multi_prompt(
        &self,
        options: Vec<crate::InstanceRef>,
        caps: Vec<u8>,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .into_iter()
                .map(|entry17| mapper.instance(entry17))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_from_iids_multi_prompt(options, caps, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value18| {
            crate::internals::reference::exposed(
                value18
                    .into_iter()
                    .map(|entry19| mapper.instance(entry19))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_from_iids_for_prompt(
        &self,
        chooser: Pid,
        options: Vec<crate::InstanceRef>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .into_iter()
                .map(|entry20| mapper.instance(entry20))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_from_iids_for_prompt(chooser, options, min, max, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value21| {
            crate::internals::reference::exposed(
                value21
                    .into_iter()
                    .map(|entry22| mapper.instance(entry22))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_digimons_sum_capped_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        dp_cap: impl Into<crate::CardNumber<i32>>,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let Some(dp_cap) = dp_cap.into().raw() else {
            return Ok(Vec::new());
        };
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_digimons_sum_capped_prompt(filter, dp_cap, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value23| {
            crate::internals::reference::exposed(
                value23
                    .into_iter()
                    .map(|entry24| mapper.instance(entry24))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_sum_capped_play_cost_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        cost_cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_sum_capped_play_cost_prompt(filter, cost_cap, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value25| {
            crate::internals::reference::exposed(
                value25
                    .into_iter()
                    .map(|entry26| mapper.instance(entry26))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_sum_capped_level_prompt(
        &self,
        filter: crate::FilterData<crate::CardIdentities>,
        level_cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(filter) = self.resolve_card_references(filter.map_references(&mut mapper)) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_sum_capped_level_prompt(filter, level_cap, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value27| {
            crate::internals::reference::exposed(
                value27
                    .into_iter()
                    .map(|entry28| mapper.instance(entry28))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_from_iids_sum_capped_play_cost_prompt(
        &self,
        options: Vec<crate::InstanceRef>,
        cost_cap: impl Into<crate::CardNumber<i32>>,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .into_iter()
                .map(|entry29| mapper.instance(entry29))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result =
            self.runtime_pick_from_iids_sum_capped_play_cost_prompt(options, cost_cap, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value30| {
            crate::internals::reference::exposed(
                value30
                    .into_iter()
                    .map(|entry31| mapper.instance(entry31))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn level(&self, iid: &crate::InstanceRef) -> crate::CardNumber<i32> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return crate::CardNumber::ABSENT;
        };
        self.runtime_level(iid)
    }

    pub fn dp(&self, iid: &crate::InstanceRef) -> crate::CardNumber<i32> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return crate::CardNumber::ABSENT;
        };
        self.runtime_dp(iid)
    }

    pub fn matches_name(&self, iid: &crate::InstanceRef, query: &crate::NameRef) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        self.runtime_matches_name(iid, query)
    }

    pub fn under_tamer_digivolution_candidates(
        &self,
        target: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(crate::InstanceRef, usize)> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return Vec::new();
        };
        let result = self.runtime_under_tamer_digivolution_candidates(target, accept);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .into_iter()
                .map(|entry32| {
                    let (part33_0, part33_1) = entry32;
                    Ok(((mapper.instance(part33_0))?, part33_1))
                })
                .collect::<Result<Vec<_>, _>>(),
        )
    }

    pub fn revealed_digivolution_available(
        &self,
        target: &crate::InstanceRef,
        card: &RevealedCard,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        self.runtime_revealed_digivolution_available(target, card)
    }

    pub fn face_up_security_digivolution_candidates(
        &self,
        target: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(usize, CardId)> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return Vec::new();
        };
        self.runtime_face_up_security_digivolution_candidates(target, accept)
    }

    pub fn effect_digivolve_candidates(
        &self,
        host: &crate::InstanceRef,
        zone: CardZone,
        requirements: &RequirementMode,
        lines: LineScope,
        line_cost_cap: Option<u8>,
        accept: &dyn Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Vec::new();
        };
        self.runtime_effect_digivolve_candidates(
            host,
            zone,
            requirements,
            lines,
            line_cost_cap,
            accept,
        )
    }

    pub fn blast_digivolve_candidates(
        &self,
        host: &crate::InstanceRef,
        zone: CardZone,
        accept: &dyn Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Vec::new();
        };
        self.runtime_blast_digivolve_candidates(host, zone, accept)
    }

    pub fn live_digivolve_payment(
        &self,
        read: fn(&DigivolveDiscountCtx<'_>) -> u32,
    ) -> crate::DigivolvePaymentData<crate::CardIdentities> {
        let result = self.runtime_live_digivolve_payment(read);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(result.map_references(&mut mapper))
    }

    pub fn hand_digivolution_payment_allows(
        &self,
        target: &crate::InstanceRef,
        hand_index: usize,
        payment: &crate::DigivolvePaymentData<crate::CardIdentities>,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        let Some(payment) =
            self.resolve_card_references(payment.clone().map_references(&mut mapper))
        else {
            return false;
        };
        self.runtime_hand_digivolution_payment_allows(target, hand_index, payment)
    }

    pub fn printed_hand_digivolution_payment_allows(
        &self,
        target: &crate::InstanceRef,
        hand_index: usize,
        payment: &crate::DigivolvePaymentData<crate::CardIdentities>,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        let Some(payment) =
            self.resolve_card_references(payment.clone().map_references(&mut mapper))
        else {
            return false;
        };
        self.runtime_printed_hand_digivolution_payment_allows(target, hand_index, payment)
    }

    pub fn trash_digivolution_payment_allows(
        &self,
        target: &crate::InstanceRef,
        trash_index: usize,
        payment: &crate::DigivolvePaymentData<crate::CardIdentities>,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        let Some(payment) =
            self.resolve_card_references(payment.clone().map_references(&mut mapper))
        else {
            return false;
        };
        self.runtime_trash_digivolution_payment_allows(target, trash_index, payment)
    }

    pub fn has_keyword(&self, iid: &crate::InstanceRef, kw: Property) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        self.runtime_has_keyword(iid, kw)
    }

    pub fn restricted(&self, iid: &crate::InstanceRef, r: Restriction) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        self.runtime_restricted(iid, r)
    }

    pub fn blast_digivolve_sources(&self, into: &str) -> Vec<crate::InstanceRef> {
        let result = self.runtime_blast_digivolve_sources(into);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(
            result
                .into_iter()
                .map(|entry34| mapper.instance(entry34))
                .collect::<Result<Vec<_>, _>>(),
        )
    }

    pub fn choose_under_slots_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry35| mapper.instance(Clone::clone(entry35)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_slots_prompt(&hosts, min, max, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value36| {
            crate::internals::reference::exposed(
                value36
                    .into_iter()
                    .map(|entry37| entry37.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_slot_locations_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry38| {
                    let (part39_0, part39_1) = entry38;
                    Ok((
                        (mapper.instance(Clone::clone(part39_0)))?,
                        (Ok(Clone::clone(part39_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_slot_locations_prompt(&locations, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value40| {
            crate::internals::reference::exposed(
                value40
                    .into_iter()
                    .map(|entry41| entry41.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_locations_or_none_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry42| {
                    let (part43_0, part43_1) = entry42;
                    Ok((
                        (mapper.instance(Clone::clone(part43_0)))?,
                        (Ok(Clone::clone(part43_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_locations_or_none_prompt(&locations, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value44| {
            crate::internals::reference::exposed(
                value44
                    .into_iter()
                    .map(|entry45| entry45.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_trash_locations_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry46| {
                    let (part47_0, part47_1) = entry46;
                    Ok((
                        (mapper.instance(Clone::clone(part47_0)))?,
                        (Ok(Clone::clone(part47_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_trash_locations_prompt(&locations, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value48| {
            crate::internals::reference::exposed(
                value48
                    .into_iter()
                    .map(|entry49| entry49.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_cards_exact_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_cards_exact_prompt(host, accept, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value50| {
            crate::internals::reference::exposed(
                value50
                    .into_iter()
                    .map(|entry51| entry51.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_card_from_hosts_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Option<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry52| mapper.instance(Clone::clone(entry52)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_card_from_hosts_prompt(&hosts, accept, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value53| {
            crate::internals::reference::exposed(
                value53
                    .map(|entry54| entry54.map_references(&mut mapper))
                    .transpose(),
            )
        })))
    }

    pub fn pick_field_groups_prompt(
        &self,
        groups: &[(&PromptRef, &[crate::InstanceRef])],
        prompt: &PromptRef,
    ) -> Result<Option<crate::InstanceRef>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(groups) = self.resolve_card_references(
            groups
                .iter()
                .map(|entry55| {
                    let (part56_0, part56_1) = entry55;
                    Ok((
                        (Ok(Clone::clone(part56_0)))?,
                        (part56_1
                            .iter()
                            .map(|entry57| mapper.instance(Clone::clone(entry57)))
                            .collect::<Result<Vec<_>, _>>())?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let groups: Vec<_> = groups
            .iter()
            .map(|(prompt, ids)| (*prompt, ids.as_slice()))
            .collect();
        let result = self.runtime_pick_field_groups_prompt(&groups, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value58| {
            crate::internals::reference::exposed(
                value58.map(|entry59| mapper.instance(entry59)).transpose(),
            )
        })))
    }

    pub fn pick_field_pairs_prompt(
        &self,
        pairs: &[(crate::InstanceRef, Option<crate::InstanceRef>)],
        first_prompt: &PromptRef,
        second_prompt: &PromptRef,
    ) -> Result<Option<(crate::InstanceRef, Option<crate::InstanceRef>)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry60| {
                    let (part61_0, part61_1) = entry60;
                    Ok((
                        (mapper.instance(Clone::clone(part61_0)))?,
                        (part61_1
                            .as_ref()
                            .map(|entry62| mapper.instance(Clone::clone(entry62)))
                            .transpose())?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_pick_field_pairs_prompt(&pairs, first_prompt, second_prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value63| {
            crate::internals::reference::exposed(
                value63
                    .map(|entry64| {
                        let (part65_0, part65_1) = entry64;
                        Ok((
                            (mapper.instance(part65_0))?,
                            (part65_1.map(|entry66| mapper.instance(entry66)).transpose())?,
                        ))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_action_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        actions: &[&PromptRef],
        prompt: &PromptRef,
    ) -> Result<Option<(crate::SelectedUnderCardData<crate::CardIdentities>, usize)>, NeedDecision>
    {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry67| {
                    let (part68_0, part68_1) = entry67;
                    Ok((
                        (mapper.instance(Clone::clone(part68_0)))?,
                        (Ok(Clone::clone(part68_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_action_prompt(&locations, actions, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value69| {
            crate::internals::reference::exposed(
                value69
                    .map(|entry70| {
                        let (part71_0, part71_1) = entry70;
                        Ok(((part71_0.map_references(&mut mapper))?, part71_1))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn pick_card_host_pair_prompt(
        &self,
        cards: Vec<CardId>,
        zone: CardZone,
        pairs: &[(usize, crate::InstanceRef)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry72| {
                    let (part73_0, part73_1) = entry72;
                    Ok((
                        (Ok(Clone::clone(part73_0)))?,
                        (mapper.instance(Clone::clone(part73_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result =
            self.runtime_pick_card_host_pair_prompt(cards, zone, &pairs, card_prompt, host_prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value74| {
            crate::internals::reference::exposed(
                value74
                    .map(|entry75| {
                        let (part76_0, part76_1) = entry75;
                        Ok((part76_0, (mapper.instance(part76_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn pick_card_host_pair_from_zones_prompt(
        &self,
        cards: Vec<(CardId, CardZone)>,
        pairs: &[(usize, crate::InstanceRef)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry77| {
                    let (part78_0, part78_1) = entry77;
                    Ok((
                        (Ok(Clone::clone(part78_0)))?,
                        (mapper.instance(Clone::clone(part78_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_pick_card_host_pair_from_zones_prompt(
            cards,
            &pairs,
            card_prompt,
            host_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value79| {
            crate::internals::reference::exposed(
                value79
                    .map(|entry80| {
                        let (part81_0, part81_1) = entry80;
                        Ok((part81_0, (mapper.instance(part81_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn pick_zone_card_host_pair_prompt(
        &self,
        zone: CardZone,
        pairs: &[(usize, crate::InstanceRef)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry82| {
                    let (part83_0, part83_1) = entry82;
                    Ok((
                        (Ok(Clone::clone(part83_0)))?,
                        (mapper.instance(Clone::clone(part83_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result =
            self.runtime_pick_zone_card_host_pair_prompt(zone, &pairs, card_prompt, host_prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value84| {
            crate::internals::reference::exposed(
                value84
                    .map(|entry85| {
                        let (part86_0, part86_1) = entry85;
                        Ok((part86_0, (mapper.instance(part86_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn choose_faces_and_host(
        &self,
        faces: Vec<(crate::PickFaceData<crate::CardIdentities>, CardZone)>,
        bounds: (u8, u8),
        destinations: &[crate::InstanceRef],
        allow_none: bool,
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(Vec<usize>, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(faces) = self.resolve_card_references(
            faces
                .into_iter()
                .map(|entry87| {
                    let (part88_0, part88_1) = entry87;
                    Ok(((part88_0.map_references(&mut mapper))?, part88_1))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let Some(destinations) = self.resolve_card_references(
            destinations
                .iter()
                .map(|entry89| mapper.instance(Clone::clone(entry89)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_faces_and_host(
            faces,
            bounds,
            &destinations,
            allow_none,
            card_prompt,
            host_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value90| {
            crate::internals::reference::exposed(
                value90
                    .map(|entry91| {
                        let (part92_0, part92_1) = entry91;
                        Ok((part92_0, (mapper.instance(part92_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    #[allow(clippy::type_complexity)]
    pub fn choose_under_transfer_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        bounds: (u8, u8),
        allow_none: bool,
        destinations: &[crate::InstanceRef],
        source_prompt: &PromptRef,
        destination_prompt: &PromptRef,
    ) -> Result<
        Option<(
            Vec<crate::SelectedUnderCardData<crate::CardIdentities>>,
            crate::InstanceRef,
        )>,
        NeedDecision,
    > {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry93| {
                    let (part94_0, part94_1) = entry93;
                    Ok((
                        (mapper.instance(Clone::clone(part94_0)))?,
                        (Ok(Clone::clone(part94_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let Some(destinations) = self.resolve_card_references(
            destinations
                .iter()
                .map(|entry95| mapper.instance(Clone::clone(entry95)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_transfer_prompt(
            &locations,
            bounds,
            allow_none,
            &destinations,
            source_prompt,
            destination_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value96| {
            crate::internals::reference::exposed(
                value96
                    .map(|entry97| {
                        let (part98_0, part98_1) = entry97;
                        Ok((
                            (part98_0
                                .into_iter()
                                .map(|entry99| entry99.map_references(&mut mapper))
                                .collect::<Result<Vec<_>, _>>())?,
                            (mapper.instance(part98_1))?,
                        ))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_groups_prompt(
        &self,
        host: &crate::InstanceRef,
        roles: &[UnderSelectionRole<'_>],
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_groups_prompt(host, roles, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value100| {
            crate::internals::reference::exposed(
                value100
                    .into_iter()
                    .map(|entry101| entry101.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_slot_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        prompt: &PromptRef,
    ) -> Result<Option<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry102| mapper.instance(Clone::clone(entry102)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_slot_prompt(&hosts, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value103| {
            crate::internals::reference::exposed(
                value103
                    .map(|entry104| entry104.map_references(&mut mapper))
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_trash_cost_prompt(
        &self,
        host: &crate::InstanceRef,
        count: u8,
        allow_none: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_trash_cost_prompt(host, count, allow_none, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value105| {
            crate::internals::reference::exposed(
                value105
                    .into_iter()
                    .map(|entry106| entry106.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_cards_where_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_cards_where_prompt(host, accept, min, max, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value107| {
            crate::internals::reference::exposed(
                value107
                    .into_iter()
                    .map(|entry108| entry108.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_card_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Option<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_card_prompt(host, accept, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value109| {
            crate::internals::reference::exposed(
                value109
                    .map(|entry110| entry110.map_references(&mut mapper))
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_cards_from_hosts_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry111| mapper.instance(Clone::clone(entry111)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result =
            self.runtime_choose_under_cards_from_hosts_prompt(&hosts, accept, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value112| {
            crate::internals::reference::exposed(
                value112
                    .into_iter()
                    .map(|entry113| entry113.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_distinct_named_under_cards_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        accept: impl Fn(LiveCard<'_>) -> bool,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry114| mapper.instance(Clone::clone(entry114)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_distinct_named_under_cards_prompt(&hosts, accept, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value115| {
            crate::internals::reference::exposed(
                value115
                    .into_iter()
                    .map(|entry116| entry116.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_card_group_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        label: &crate::HeadingRef,
        prompt: &PromptRef,
    ) -> Result<Option<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(None);
        };
        let result = self.runtime_choose_under_card_group_prompt(host, accept, label, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value117| {
            crate::internals::reference::exposed(
                value117
                    .map(|entry118| entry118.map_references(&mut mapper))
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_cards_distinct_names_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result =
            self.runtime_choose_under_cards_distinct_names_prompt(host, accept, count, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value119| {
            crate::internals::reference::exposed(
                value119
                    .into_iter()
                    .map(|entry120| entry120.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_cards_distinct_names_count_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self
            .runtime_choose_under_cards_distinct_names_count_prompt(host, accept, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value119| {
            crate::internals::reference::exposed(
                value119
                    .into_iter()
                    .map(|entry120| entry120.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_cards_one_each_name_or_none_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        label: &crate::HeadingRef,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result = self
            .runtime_choose_under_cards_one_each_name_or_none_prompt(host, accept, label, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value121| {
            crate::internals::reference::exposed(
                value121
                    .into_iter()
                    .map(|entry122| entry122.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn pick_from_faces_prompt(
        &self,
        options: &[crate::PickFaceData<crate::CardIdentities>],
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .iter()
                .map(|entry123| Clone::clone(entry123).map_references(&mut mapper))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_from_faces_prompt(&options, min, max, prompt)
    }

    pub fn pick_from_faces_zoned_prompt(
        &self,
        options: &[crate::PickFaceData<crate::CardIdentities>],
        zones: Vec<CardZone>,
        min: u8,
        max: u8,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(options) = self.resolve_card_references(
            options
                .iter()
                .map(|entry124| Clone::clone(entry124).map_references(&mut mapper))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_from_faces_zoned_prompt(&options, zones, min, max, prompt)
    }

    pub fn blast_dna_material_available(
        &self,
        source: crate::DnaSourceData<crate::CardIdentities>,
        into: &CardDef,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(source) = self.resolve_card_references(source.map_references(&mut mapper)) else {
            return false;
        };
        self.runtime_blast_dna_material_available(source, into)
    }

    pub fn mixed_dna_from_hand_available(
        &self,
        target_index: usize,
        sources: [crate::DnaSourceData<crate::CardIdentities>; 2],
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(
            (|| -> Result<_, crate::internals::reference::ForeignReference> {
                {
                    let [part125_0, part125_1] = sources;
                    Ok([
                        (part125_0.map_references(&mut mapper))?,
                        (part125_1.map_references(&mut mapper))?,
                    ])
                }
            })(),
        ) else {
            return false;
        };
        self.runtime_mixed_dna_from_hand_available(target_index, sources)
    }

    pub fn blast_dna_set_available(
        &self,
        target_index: usize,
        field: &crate::DnaSourceCandData<crate::CardIdentities>,
        hand: &crate::DnaSourceCandData<crate::CardIdentities>,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(field) =
            self.resolve_card_references(Clone::clone(field).map_references(&mut mapper))
        else {
            return false;
        };
        let Some(hand) =
            self.resolve_card_references(Clone::clone(hand).map_references(&mut mapper))
        else {
            return false;
        };
        self.runtime_blast_dna_set_available(target_index, &field, &hand)
    }

    pub fn effect_dna_from_hand_available(
        &self,
        hand_index: usize,
        sources: [crate::InstanceRef; 2],
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(
            (|| -> Result<_, crate::internals::reference::ForeignReference> {
                {
                    let [part126_0, part126_1] = sources;
                    Ok([(mapper.instance(part126_0))?, (mapper.instance(part126_1))?])
                }
            })(),
        ) else {
            return false;
        };
        self.runtime_effect_dna_from_hand_available(hand_index, sources)
    }

    pub fn link_condition_ok(
        &self,
        card: &CardId,
        player: Pid,
        target: &crate::InstanceRef,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        self.runtime_link_condition_ok(card, player, target)
    }

    pub fn link_card_condition_ok(
        &self,
        card: LiveCard<'_>,
        player: Pid,
        target: &crate::InstanceRef,
    ) -> bool {
        let number = crate::card_def::identity::CardIdentity::number(&card).to_owned();
        self.link_condition_ok(&number, player, target)
    }

    pub fn link_condition_ok_top(
        &self,
        iid: &crate::InstanceRef,
        player: Pid,
        target: &crate::InstanceRef,
    ) -> bool {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(iid) = self.resolve_card_references(mapper.instance(Clone::clone(iid))) else {
            return false;
        };
        let Some(target) = self.resolve_card_references(mapper.instance(Clone::clone(target)))
        else {
            return false;
        };
        self.runtime_link_condition_ok_top(iid, player, target)
    }

    pub fn choose_link_sources_prompt(
        &self,
        own_host: Option<crate::InstanceRef>,
        candidates: &[crate::LinkCandidateData<crate::CardIdentities>],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<(usize, crate::LinkCardSourceData<crate::CardIdentities>)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(own_host) = self.resolve_card_references(
            own_host
                .map(|entry127| mapper.instance(entry127))
                .transpose(),
        ) else {
            return Ok(Vec::new());
        };
        let Some(candidates) = self.resolve_card_references(
            candidates
                .iter()
                .map(|entry128| Clone::clone(entry128).map_references(&mut mapper))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_link_sources_prompt(own_host, &candidates, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value129| {
            crate::internals::reference::exposed(
                value129
                    .into_iter()
                    .map(|entry130| {
                        let (part131_0, part131_1) = entry130;
                        Ok((part131_0, (part131_1.map_references(&mut mapper))?))
                    })
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_link_pair_prompt(
        &self,
        own_host: Option<crate::InstanceRef>,
        candidates: &[crate::LinkCandidateData<crate::CardIdentities>],
        pairs: &[(usize, crate::InstanceRef)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<
        Option<(
            crate::LinkCardSourceData<crate::CardIdentities>,
            crate::InstanceRef,
        )>,
        NeedDecision,
    > {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(own_host) = self.resolve_card_references(
            own_host
                .map(|entry132| mapper.instance(entry132))
                .transpose(),
        ) else {
            return Ok(None);
        };
        let Some(candidates) = self.resolve_card_references(
            candidates
                .iter()
                .map(|entry133| Clone::clone(entry133).map_references(&mut mapper))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry134| {
                    let (part135_0, part135_1) = entry134;
                    Ok((
                        (Ok(Clone::clone(part135_0)))?,
                        (mapper.instance(Clone::clone(part135_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_link_pair_prompt(
            own_host,
            &candidates,
            &pairs,
            card_prompt,
            host_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value136| {
            crate::internals::reference::exposed(
                value136
                    .map(|entry137| {
                        let (part138_0, part138_1) = entry137;
                        Ok((
                            (part138_0.map_references(&mut mapper))?,
                            (mapper.instance(part138_1))?,
                        ))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn choose_under_locations_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry139| {
                    let (part140_0, part140_1) = entry139;
                    Ok((
                        (mapper.instance(Clone::clone(part140_0)))?,
                        (Ok(Clone::clone(part140_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_locations_prompt(&locations, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value141| {
            crate::internals::reference::exposed(
                value141
                    .into_iter()
                    .map(|entry142| entry142.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_card_sources_prompt(
        &self,
        sources: &[crate::SelectionSourceData<crate::CardIdentities>],
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedSourceData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(
            sources
                .iter()
                .map(|entry143| Clone::clone(entry143).map_references(&mut mapper))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_card_sources_prompt(&sources, bounds, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value144| {
            crate::internals::reference::exposed(
                value144
                    .into_iter()
                    .map(|entry145| entry145.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub(in crate::internals) fn choose_card_trash_op(
        &self,
        candidates: &[crate::SelectionSourceData<crate::CardIdentities>],
        prompt: &PromptRef,
    ) -> Result<Vec<crate::OpData<crate::CardIdentities>>, NeedDecision> {
        use crate::internals::reference::{ExposeReferences, LowerReferences, exposed};
        let game = self.reference_game();
        let mut lower = LowerReferences::new(game);
        let Some(candidates) = self.resolve_card_references(
            candidates
                .iter()
                .cloned()
                .map(|candidate| candidate.map_references(&mut lower))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let selected = self.choose_card_sources(&candidates, (1, 1), true, prompt)?;
        let mut expose = ExposeReferences::new(game);
        Ok(selected
            .into_iter()
            .filter_map(|selected| self.trash_source_op(selected))
            .map(|op| exposed(op.map_references(&mut expose)))
            .collect())
    }

    pub fn pick_from_located_cards_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<crate::PickLocationData<crate::CardIdentities>>>,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .into_iter()
                .map(|entry150| {
                    entry150
                        .map(|entry151| entry151.map_references(&mut mapper))
                        .transpose()
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_from_located_cards_prompt(options, zones, locations, bounds, prompt)
    }

    pub fn pick_from_located_trash_cost_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<crate::PickLocationData<crate::CardIdentities>>>,
        bounds: (u8, u8),
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .into_iter()
                .map(|entry152| {
                    entry152
                        .map(|entry153| entry153.map_references(&mut mapper))
                        .transpose()
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_from_located_trash_cost_prompt(options, zones, locations, bounds, prompt)
    }

    pub fn revealed(
        &self,
        batch: &crate::RevealBatchData<crate::CardIdentities>,
    ) -> Vec<RevealedCard> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(batch) = self.resolve_card_references(batch.clone().map_references(&mut mapper))
        else {
            return Vec::new();
        };
        self.runtime_revealed(batch)
    }

    pub fn pick_revealed_and_hosts_prompt(
        &self,
        revealed: &[&RevealedCard],
        hosts: &[(crate::InstanceRef, CardId)],
        groups: Vec<PromptGroup>,
        combinations: Vec<Vec<usize>>,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry154| {
                    let (part155_0, part155_1) = entry154;
                    Ok((
                        (mapper.instance(Clone::clone(part155_0)))?,
                        (Ok(Clone::clone(part155_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_revealed_and_hosts_prompt(revealed, &hosts, groups, combinations, prompt)
    }

    pub fn pick_dna_set_prompt(
        &self,
        target: DnaTargetSlot,
        sources: crate::DnaSourceSlotsData<crate::CardIdentities>,
        valid: Option<crate::DnaSetCheckData<'_, crate::CardIdentities>>,
        prompt: &PromptRef,
    ) -> Result<Option<crate::DnaSetChoiceData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(sources.map_references(&mut mapper))
        else {
            return Ok(None);
        };
        let valid_adapter = valid.map(|check| {
            move |target, first: &DnaSourceCand, second: &DnaSourceCand| {
                let first = crate::internals::reference::exposed(first.clone().map_references(
                    &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
                ));
                let second = crate::internals::reference::exposed(second.clone().map_references(
                    &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
                ));
                check(target, &first, &second)
            }
        });
        let result = self.runtime_pick_dna_set_prompt(
            target,
            sources,
            valid_adapter.as_ref().map(|check| check as DnaSetCheck),
            prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value156| {
            crate::internals::reference::exposed(
                value156
                    .map(|entry157| entry157.map_references(&mut mapper))
                    .transpose(),
            )
        })))
    }

    pub fn pick_dna_field_set_prompt(
        &self,
        target: DnaTargetSlot,
        sources: crate::DnaSourceSlotsData<crate::CardIdentities>,
        valid: Option<crate::DnaSetCheckData<'_, crate::CardIdentities>>,
        prompt: &PromptRef,
    ) -> Result<Option<(usize, [crate::InstanceRef; 2])>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(sources.map_references(&mut mapper))
        else {
            return Ok(None);
        };
        let valid_adapter = valid.map(|check| {
            move |target, first: &DnaSourceCand, second: &DnaSourceCand| {
                let first = crate::internals::reference::exposed(first.clone().map_references(
                    &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
                ));
                let second = crate::internals::reference::exposed(second.clone().map_references(
                    &mut crate::internals::reference::ExposeReferences::new(self.reference_game()),
                ));
                check(target, &first, &second)
            }
        });
        let result = self.runtime_pick_dna_field_set_prompt(
            target,
            sources,
            valid_adapter.as_ref().map(|check| check as DnaSetCheck),
            prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value158| {
            crate::internals::reference::exposed(
                value158
                    .map(|entry159| {
                        let (part160_0, part160_1) = entry159;
                        Ok((
                            part160_0,
                            ({
                                let [part161_0, part161_1] = part160_1;
                                Ok::<_, std::convert::Infallible>([
                                    (mapper.instance(part161_0))?,
                                    (mapper.instance(part161_1))?,
                                ])
                            })?,
                        ))
                    })
                    .transpose(),
            )
        })))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pick_zone_card_where_gated(
        &self,
        owner: Pid,
        zone: CardZone,
        filter: CardFilter,
        sources: &[crate::InstanceRef],
        accepts: impl Fn(crate::InstanceRef, ZoneCandidate<'_>) -> bool,
        gate: &PromptRef,
        source_prompt: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<(crate::InstanceRef, usize)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(
            sources
                .iter()
                .map(|entry162| mapper.instance(Clone::clone(entry162)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let accepts_adapter = |source, card: ZoneCandidate<'_>| {
            accepts(
                crate::internals::reference::exposed(
                    crate::internals::reference::ExposeReferences::new(self.reference_game())
                        .instance(source),
                ),
                card,
            )
        };
        let result = self.runtime_pick_zone_card_where_gated(
            owner,
            zone,
            filter,
            &sources,
            accepts_adapter,
            gate,
            source_prompt,
            prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value163| {
            crate::internals::reference::exposed(
                value163
                    .map(|entry164| {
                        let (part165_0, part165_1) = entry164;
                        Ok(((mapper.instance(part165_0))?, part165_1))
                    })
                    .transpose(),
            )
        })))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pick_inspected_security_where_gated(
        &self,
        batch: crate::RevealBatchData<crate::CardIdentities>,
        filter: CardFilter,
        sources: &[crate::InstanceRef],
        accepts: impl Fn(crate::InstanceRef, ZoneCandidate<'_>) -> bool,
        gate: &PromptRef,
        source_prompt: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<(crate::InstanceRef, usize)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(batch) = self.resolve_card_references(batch.map_references(&mut mapper)) else {
            return Ok(None);
        };
        let Some(sources) = self.resolve_card_references(
            sources
                .iter()
                .map(|entry166| mapper.instance(Clone::clone(entry166)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let accepts_adapter = |source, card: ZoneCandidate<'_>| {
            accepts(
                crate::internals::reference::exposed(
                    crate::internals::reference::ExposeReferences::new(self.reference_game())
                        .instance(source),
                ),
                card,
            )
        };
        let result = self.runtime_pick_inspected_security_where_gated(
            batch,
            filter,
            &sources,
            accepts_adapter,
            gate,
            source_prompt,
            prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value167| {
            crate::internals::reference::exposed(
                value167
                    .map(|entry168| {
                        let (part169_0, part169_1) = entry168;
                        Ok(((mapper.instance(part169_0))?, part169_1))
                    })
                    .transpose(),
            )
        })))
    }

    pub fn picked_inspected_security_card_prompt(
        &self,
        batch: crate::RevealBatchData<crate::CardIdentities>,
        prompt: &PromptRef,
    ) -> Result<Option<PickedCard>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(batch) = self.resolve_card_references(batch.map_references(&mut mapper)) else {
            return Ok(None);
        };
        self.runtime_picked_inspected_security_card_prompt(batch, prompt)
    }

    pub fn pick_inspected_security_card_gated(
        &self,
        batch: crate::RevealBatchData<crate::CardIdentities>,
        filter: CardFilter,
        gate: &PromptRef,
        prompt: &PromptRef,
    ) -> Result<Option<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(batch) = self.resolve_card_references(batch.map_references(&mut mapper)) else {
            return Ok(None);
        };
        self.runtime_pick_inspected_security_card_gated(batch, filter, gate, prompt)
    }

    pub fn pick_budget_cards_prompt(
        &self,
        sources: &[(crate::BudgetSourceData<crate::CardIdentities>, CardFilter)],
        budget: CardBudget,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedBudgetCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(sources) = self.resolve_card_references(
            sources
                .iter()
                .map(|entry170| {
                    let (part171_0, part171_1) = entry170;
                    Ok((
                        (Clone::clone(part171_0).map_references(&mut mapper))?,
                        (Ok(Clone::clone(part171_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_pick_budget_cards_prompt(&sources, budget, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value172| {
            crate::internals::reference::exposed(
                value172
                    .into_iter()
                    .map(|entry173| entry173.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub fn choose_under_cards_sum_capped_play_cost_prompt(
        &self,
        host: &crate::InstanceRef,
        accept: impl Fn(LiveCard<'_>) -> bool,
        cap: i32,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(host) = self.resolve_card_references(mapper.instance(Clone::clone(host))) else {
            return Ok(Vec::new());
        };
        let result =
            self.runtime_choose_under_cards_sum_capped_play_cost_prompt(host, accept, cap, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value174| {
            crate::internals::reference::exposed(
                value174
                    .into_iter()
                    .map(|entry175| entry175.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }
}

impl<'a> Ctx<'a> {
    pub(in crate::internals) fn choose_under_slot_locations_count(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        bounds: (u8, u8),
        allow_none: bool,
        trash_cost: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry1| {
                    let (part2_0, part2_1) = entry1;
                    Ok((
                        (mapper.instance(Clone::clone(part2_0)))?,
                        (Ok(Clone::clone(part2_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_slot_locations_count(
            &locations, bounds, allow_none, trash_cost, prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value3| {
            crate::internals::reference::exposed(
                value3
                    .into_iter()
                    .map(|entry4| entry4.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub(in crate::internals) fn pick_card_host_pair_zones_prompt(
        &self,
        cards: Vec<CardId>,
        zones: Vec<CardZone>,
        pairs: &[(usize, crate::InstanceRef)],
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(usize, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(pairs) = self.resolve_card_references(
            pairs
                .iter()
                .map(|entry5| {
                    let (part6_0, part6_1) = entry5;
                    Ok((
                        (Ok(Clone::clone(part6_0)))?,
                        (mapper.instance(Clone::clone(part6_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_pick_card_host_pair_zones_prompt(
            cards,
            zones,
            &pairs,
            card_prompt,
            host_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value7| {
            crate::internals::reference::exposed(
                value7
                    .map(|entry8| {
                        let (part9_0, part9_1) = entry8;
                        Ok((part9_0, (mapper.instance(part9_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn choose_cards_and_host(
        &self,
        cards: Vec<CardId>,
        zones: Vec<CardZone>,
        bounds: (u8, u8),
        destinations: &[crate::InstanceRef],
        allow_none: bool,
        card_prompt: &PromptRef,
        host_prompt: &PromptRef,
    ) -> Result<Option<(Vec<usize>, crate::InstanceRef)>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(destinations) = self.resolve_card_references(
            destinations
                .iter()
                .map(|entry10| mapper.instance(Clone::clone(entry10)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(None);
        };
        let result = self.runtime_choose_cards_and_host(
            cards,
            zones,
            bounds,
            &destinations,
            allow_none,
            card_prompt,
            host_prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value11| {
            crate::internals::reference::exposed(
                value11
                    .map(|entry12| {
                        let (part13_0, part13_1) = entry12;
                        Ok((part13_0, (mapper.instance(part13_1))?))
                    })
                    .transpose(),
            )
        })))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pick_materials_prompt(
        &self,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        locations: Vec<Option<crate::PickLocationData<crate::CardIdentities>>>,
        requirements: Vec<GroupLabel>,
        constraints: MaterialConstraints,
        min: usize,
        optional: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<usize>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .into_iter()
                .map(|entry14| {
                    entry14
                        .map(|entry15| entry15.map_references(&mut mapper))
                        .transpose()
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        self.runtime_pick_materials_prompt(
            options,
            zones,
            locations,
            requirements,
            constraints,
            min,
            optional,
            prompt,
        )
    }

    pub(in crate::internals) fn choose_under_cards_from_one_host_count_prompt(
        &self,
        hosts: &[crate::InstanceRef],
        accept: impl Fn(LiveCard<'_>) -> bool,
        bounds: (u8, u8),
        distinct_names: bool,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(hosts) = self.resolve_card_references(
            hosts
                .iter()
                .map(|entry18| mapper.instance(Clone::clone(entry18)))
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_cards_from_one_host_count_prompt(
            &hosts,
            accept,
            bounds,
            distinct_names,
            prompt,
        );
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value19| {
            crate::internals::reference::exposed(
                value19
                    .into_iter()
                    .map(|entry20| entry20.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub(in crate::internals) fn choose_under_sets_prompt(
        &self,
        locations: &[(crate::InstanceRef, usize)],
        combinations: Vec<Vec<usize>>,
        prompt: &PromptRef,
    ) -> Result<Vec<crate::SelectedUnderCardData<crate::CardIdentities>>, NeedDecision> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let Some(locations) = self.resolve_card_references(
            locations
                .iter()
                .map(|entry21| {
                    let (part22_0, part22_1) = entry21;
                    Ok((
                        (mapper.instance(Clone::clone(part22_0)))?,
                        (Ok(Clone::clone(part22_1)))?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>(),
        ) else {
            return Ok(Vec::new());
        };
        let result = self.runtime_choose_under_sets_prompt(&locations, combinations, prompt);
        let mut mapper = crate::internals::reference::ExposeReferences::new(self.reference_game());
        crate::internals::reference::exposed(Ok(result.map(|value23| {
            crate::internals::reference::exposed(
                value23
                    .into_iter()
                    .map(|entry24| entry24.map_references(&mut mapper))
                    .collect::<Result<Vec<_>, _>>(),
            )
        })))
    }

    pub(crate) fn iid_top_card(&self, iid: &crate::InstanceRef) -> Option<CardId> {
        let mut mapper = crate::internals::reference::LowerReferences::new(self.reference_game());
        let iid = self.resolve_card_references(mapper.instance(Clone::clone(iid)))?;
        self.runtime_iid_top_card(iid)
    }
}

#[cfg(test)]
mod opaque_context_tests {
    use super::*;
    use crate::decision::prompt::catalog::{bt25_075, ex2_007, ex2_048};

    #[test]
    fn foreign_zone_candidate_query_faults_in_its_existing_read_session() {
        let game = board();
        let other = Game::new();
        let registry = Registry::new(vec![]);
        let fault = Cell::new(None);
        let card = "T-CANDIDATE".into();
        let candidate = ZoneCandidate {
            zone: CardZone::Security,
            controller: 0,
            game: Board::full(&game, 0).with_read_fault(Some(&fault)),
            registry: &registry,
            card: &card,
        };
        let foreign = InstanceRef::new(&other.reference_domain, 42);
        assert!(!candidate.security_digivolution_available(&foreign));
        assert_eq!(fault.get(), Some(EngineFault::InvalidCardIdentity));
        let earlier = EngineFault::PersistentReadDidNotSettle { iid: 42 };
        fault.set(Some(earlier));
        assert!(!candidate.security_digivolution_available(&foreign));
        assert_eq!(fault.get(), Some(earlier));
    }

    fn board() -> Game {
        let mut game = Game::new();
        for (iid, card) in [(42, "A"), (7, "B"), (99, "HOST")] {
            game.players[0]
                .battle
                .push(Instance::new(iid, vec![card.into()]));
        }
        game
    }

    fn context<'a>(game: &'a Game, registry: &'a Registry, answers: &'a [Answer]) -> Ctx<'a> {
        Ctx::new(
            game,
            registry,
            Some(42),
            None,
            0,
            Event::InvokedSecurity { iid: 42 },
            When::Main,
            None,
            None,
            None,
            answers,
            0,
        )
    }

    fn faces(ctx: &Ctx) -> Vec<PickFaceData<crate::CardIdentities>> {
        vec![
            PickFaceData::FieldTop(ctx.game.test_reference(42)),
            PickFaceData::FieldTop(ctx.game.test_reference(7)),
            PickFaceData::Card("HAND".into()),
        ]
    }

    #[test]
    fn legacy_face_answers_keep_their_target_after_serialization() {
        let game = board();
        let registry = Registry::new(vec![]);
        let ctx = context(&game, &registry, &[]);
        let need = ctx
            .pick_from_faces_prompt(&faces(&ctx), 1, 1, &ex2_007::MAIN_PLACE_PROMPT)
            .unwrap_err();
        let DecisionKind::ChooseCards { options, .. } = need.0.kind else {
            panic!("card selection");
        };
        assert_eq!(options, vec!["B", "A", "HAND"]);
        assert_eq!(ctx.cursor(), 0);
        for (shown, original) in [(0, 1), (1, 0), (2, 2)] {
            let saved = serde_json::to_string(&vec![Answer::Indices(vec![shown])]).unwrap();
            let answers: Vec<Answer> = serde_json::from_str(&saved).unwrap();
            let ctx = context(&game, &registry, &answers);
            assert_eq!(
                ctx.pick_from_faces_prompt(&faces(&ctx), 1, 1, &ex2_007::MAIN_PLACE_PROMPT)
                    .unwrap(),
                vec![original]
            );
            assert_eq!(ctx.cursor(), 1);
        }
    }

    #[test]
    fn grouped_legacy_faces_keep_locations_and_return_original_indices() {
        let game = board();
        let registry = Registry::new(vec![]);
        let ctx = context(&game, &registry, &[]);
        let options: Vec<_> = faces(&ctx)
            .into_iter()
            .zip([CardZone::Battle, CardZone::Battle, CardZone::Hand])
            .collect();
        let host = ctx.game.test_reference(99);
        let need = ctx
            .choose_faces_and_host(
                options.clone(),
                (1, 1),
                std::slice::from_ref(&host),
                false,
                &ex2_048::SOURCE_PROMPT,
                &ex2_048::HOST_PROMPT,
            )
            .unwrap_err();
        let DecisionKind::ChooseGrouped {
            options: shown,
            locations,
            ..
        } = need.0.kind
        else {
            panic!("grouped selection");
        };
        assert_eq!(shown, vec!["B", "A", "HAND", "HOST"]);
        assert_eq!(
            locations
                .iter()
                .map(|entry| entry.as_ref().map(|location| location.iid))
                .collect::<Vec<_>>(),
            vec![Some(7), Some(42), None, Some(99)]
        );
        let answers = [Answer::Indices(vec![0, 3])];
        let ctx = context(&game, &registry, &answers);
        let selected = ctx
            .choose_faces_and_host(
                options,
                (1, 1),
                std::slice::from_ref(&host),
                false,
                &ex2_048::SOURCE_PROMPT,
                &ex2_048::HOST_PROMPT,
            )
            .unwrap();
        assert_eq!(selected, Some((vec![1], host)));
        assert_eq!(ctx.cursor(), 1);
    }

    #[test]
    fn forced_selections_do_not_reveal_numeric_identity_order() {
        let game = board();
        let registry = Registry::new(vec![]);
        let ctx = context(&game, &registry, &[]);
        let input = vec![ctx.game.test_reference(42), ctx.game.test_reference(7)];
        assert_eq!(
            ctx.pick_from_iids_prompt(input.clone(), 3, 3, &bt25_075::ATTACK_PICK)
                .unwrap(),
            input
        );
        assert_eq!(
            ctx.pick_from_faces_prompt(&faces(&ctx), 4, 4, &ex2_007::MAIN_PLACE_PROMPT)
                .unwrap(),
            vec![0, 1, 2]
        );
        assert_eq!(ctx.cursor(), 0);
        let answers = [Answer::Iids(vec![7, 42]), Answer::Indices(vec![0, 1, 2])];
        let ctx = context(&game, &registry, &answers);
        assert_eq!(
            ctx.pick_from_iids_prompt(input.clone(), 2, 2, &bt25_075::ATTACK_PICK)
                .unwrap(),
            input
        );
        assert_eq!(
            ctx.pick_from_faces_prompt(&faces(&ctx), 3, 3, &ex2_007::MAIN_PLACE_PROMPT)
                .unwrap(),
            vec![0, 1, 2]
        );
        assert_eq!(ctx.cursor(), 2);
    }

    #[test]
    fn opaque_picker_and_event_share_domain_without_duplicating_answer_cursor() {
        let game = board();
        let cloned = game.clone();
        let registry = Registry::new(vec![]);
        let other = context(&cloned, &registry, &[]);
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Iids(vec![7])))),
            Answer::Bool(true),
        ];
        let ctx = context(&game, &registry, &answers);
        assert_eq!(ctx.self_iid.clone(), Some(other.game.test_reference(42)));
        assert!(
            matches!(&ctx.event, crate::LiveEvent::InvokedSecurity { iid } if Some(iid) == ctx.self_iid.as_ref())
        );
        let selected = ctx
            .optional_selection(&bt25_075::ATTACK_GATE, |selection| {
                selection.pick_from_iids_prompt(
                    vec![other.game.test_reference(42), other.game.test_reference(7)],
                    1,
                    1,
                    &bt25_075::ATTACK_PICK,
                )
            })
            .unwrap();
        assert_eq!(selected, Some(vec![ctx.game.test_reference(7)]));
        assert_eq!(ctx.cursor(), 1);
        assert!(ctx.pick_yesno_prompt(&bt25_075::ATTACK_GATE).unwrap());
        assert_eq!(ctx.cursor(), 2);
    }

    #[test]
    fn foreign_picker_reference_faults_without_consuming_an_answer() {
        let game = board();
        let foreign: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
        let registry = Registry::new(vec![]);
        let other = context(&foreign, &registry, &[]);
        let fault = Cell::new(None);
        let answers = [Answer::Iids(vec![42])];
        let ctx = context(&game, &registry, &answers).with_read_fault(Some(&fault));
        assert_ne!(ctx.self_iid.clone(), other.self_iid);
        assert!(
            ctx.pick_from_iids_prompt(
                vec![other.game.test_reference(42)],
                1,
                1,
                &bt25_075::ATTACK_PICK
            )
            .unwrap()
            .is_empty()
        );
        assert_eq!(fault.get(), Some(EngineFault::InvalidCardIdentity));
        assert_eq!(ctx.cursor(), 0);
    }
}
