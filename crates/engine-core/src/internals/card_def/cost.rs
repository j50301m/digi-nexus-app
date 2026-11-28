mod alternatives;
mod choice;
mod hand;
mod joint;
mod mixed;
use super::*;
use crate::cards::prelude::{
    Applied, DigiEggReturnSource, DigivolutionTrash, DigivolvePayment, Filter, Iid, LinkCandidate,
    Op, Outcome, PaidContinuation, PendingReplacement, PickLocation, PlayStageSource, Replace,
    SelectedSource, SelectedUnderCard, SelectionSource, Simultaneous, UnderCardPlacement,
    UnderCardSet,
};
pub use alternatives::{AlternativeCost, StoredAlternativeCount};
pub use choice::{ProcessingSelection, SelectionAlternative, SelectionPayment};
pub use joint::{CostStep, IndependentAfter, IndependentCosts, SuspendMaterial};

/// Only the edges which separate ordinary processing from a printed By clause.
/// Ordinary processing still uses the replay executor's Outcome interface.
pub enum EffectStage<S: 'static = ()> {
    Process(fn(&Ctx, &StageInput<S>) -> RunResult),
    Choose {
        choose: fn(&Ctx, &StageInput<S>) -> Result<usize, NeedDecision>,
        branches: &'static [&'static EffectStage<S>],
    },
    SelectionAlternative(SelectionAlternative<S>),
    Optional {
        prompt: &'static PromptRef,
        then: &'static EffectStage<S>,
    },
    If {
        condition: fn(&Ctx, &StageInput<S>) -> bool,
        then: &'static EffectStage<S>,
    },
    Replace(fn(&Ctx, &StageInput<S>) -> Replace),
    Then {
        run: fn(&Ctx, &StageInput<S>) -> Result<Vec<Op>, NeedDecision>,
        next: &'static EffectStage<S>,
    },
    By(CostClause<S>),
    NextDigivolution(&'static NextDigivolutionCost),
    Instead {
        clause: CostClause<S>,
        otherwise: &'static EffectStage<S>,
    },
    Capture(CaptureEdge<S>),
}

/// Read-only facts delivered by the executor across printed steps.
pub type StageInput<S = ()> = StageInputData<S, crate::CardIdentities>;
pub type CardStageInput<S = ()> = StageInputData<S, crate::CardIdentities>;
pub type Paid = PaidData<crate::CardIdentities>;
pub type CardPaid = PaidData<crate::CardIdentities>;

pub struct StageInputData<S, I: crate::IdentityFamily> {
    captured: S,
    previous: Option<AppliedData<I>>,
    paid: Option<PaidData<I>>,
}

impl<S, I: crate::IdentityFamily> StageInputData<S, I> {
    pub fn captured(&self) -> &S {
        &self.captured
    }

    fn capture<T>(self, captured: T) -> StageInputData<T, I> {
        StageInputData {
            previous: self.previous,
            paid: self.paid,
            captured,
        }
    }

    pub fn previous(&self) -> Option<&AppliedData<I>> {
        self.previous.as_ref()
    }
    pub fn paid(&self) -> Option<&PaidData<I>> {
        self.paid.as_ref()
    }

    fn record_payment(&mut self, ops: Vec<OpData<I>>, applied: &AppliedData<I>) {
        match self.paid.as_mut() {
            Some(paid) => {
                paid.ops.extend(ops);
                paid.applied.extend(applied.clone());
            }
            None => {
                self.paid = Some(PaidData {
                    ops,
                    applied: applied.clone(),
                })
            }
        }
    }
}

/// Constructed only after the required payment succeeded, with the exact selected subjects.
pub struct PaidData<I: crate::IdentityFamily> {
    ops: Vec<OpData<I>>,
    applied: AppliedData<I>,
}

impl<I: crate::IdentityFamily> PaidData<I> {
    /// The printed cards actually trashed from hand by this paid clause.
    pub fn trashed_hand_cards<'a>(
        &self,
        registry: impl RegistryRead<'a>,
    ) -> impl Iterator<Item = LiveCard<'static>> {
        let registry = registry.read_registry();
        self.applied
            .trashed_hand_cards()
            .filter_map(move |card| registry.get(card))
    }

    pub fn applied(&self) -> &AppliedData<I> {
        &self.applied
    }

    pub fn field_target(&self, operation: usize) -> Option<I::Instance> {
        match self.ops.get(operation) {
            Some(OpData::EffectDigivolveFromHand { target: iid, .. })
            | Some(OpData::EffectDigivolveFromTrash { target: iid, .. })
            | Some(OpData::TrashBottomFacedownDigivolution { iid })
            | Some(OpData::Suspend { iid })
            | Some(OpData::FieldToSecurity { iid, .. })
            | Some(OpData::ReturnToHand { iid })
            | Some(OpData::ReturnToDeckBottom { iid, .. })
            | Some(OpData::Delete { iid })
            | Some(OpData::DeleteWithFacts { iid, .. }) => Some(iid.clone()),
            Some(OpData::PlaceUnderAsDigivolution { source, .. }) => Some(source.clone()),
            Some(OpData::PlayUnderCardAsDigimon { card, .. })
            | Some(OpData::PlayUnderTamerCardAsDigimon { card }) => Some(card.host()),
            Some(OpData::Simultaneous(SimultaneousData::TrashDigivolution(
                DigivolutionTrashData::Chosen { cards, .. },
            ))) => cards.first().map(|card| card.host()),
            _ => None,
        }
    }

    pub fn placement_hosts(&self) -> impl Iterator<Item = I::Instance> + '_ {
        (0..self.ops.len()).filter_map(|operation| self.placement_host(operation))
    }

    pub fn placement_host(&self, operation: usize) -> Option<I::Instance> {
        match self.ops.get(operation) {
            Some(OpData::PlaceHandCardUnderAsDigivolution { host, .. })
            | Some(OpData::PlaceUnderAsDigivolution { host, .. })
            | Some(OpData::PlaceFacedownAsDigivolution { host, .. })
            | Some(OpData::PlaceTrashCardsUnder { host, .. })
            | Some(OpData::Simultaneous(SimultaneousData::PlaceCardsUnder { host, .. })) => {
                Some(host.clone())
            }
            Some(OpData::PlaceUnderTamerStackCardUnderDigimon { dest_host, .. }) => {
                Some(dest_host.clone())
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct StagedProgram {
    pub turn: super::TurnScope,
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
    pub stages: &'static EffectStage,
}

#[derive(Clone, Copy)]
pub struct StagedEffectBox {
    pub turn: super::TurnScope,
    pub active_at: EffectLocation,
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
    pub stages: &'static EffectStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum CostClauseId {
    By(u8),
    IfYouDo(u8),
    DigiBurst,
    Training,
    Delay,
}

/// Refers to the registration's existing printed effect box.
pub struct CostClause<S: 'static = ()> {
    pub clause: CostClauseId,
    pub offer: CostOffer,
    pub payment: CostPlan,
    pub benefit: &'static EffectStage<S>,
}

/// Borrows the actual execution node, including across typed captures.
pub enum CostClauseRef {
    Payment {
        clause: CostClauseId,
        offer: &'static CostOffer,
        payment: &'static CostPlan,
    },
    UnderTamerPlay(&'static UnderTamerStage),
    NextDigivolution(&'static NextDigivolutionCost),
}

impl CostClauseRef {
    pub fn clause(&self) -> CostClauseId {
        match self {
            Self::Payment { clause, .. } => *clause,
            Self::UnderTamerPlay(stage) => stage.clause,
            Self::NextDigivolution(stage) => stage.clause,
        }
    }
}

/// Retain a specific pre-payment fact without changing payment receipts.
pub struct Capture<S: 'static, T: 'static> {
    read: fn(&Ctx, &StageInput<S>) -> Result<Option<T>, NeedDecision>,
    next: &'static EffectStage<T>,
}

impl<S: 'static, T: 'static> Capture<S, T> {
    pub const fn new(
        read: fn(&Ctx, &StageInput<S>) -> Result<Option<T>, NeedDecision>,
        next: &'static EffectStage<T>,
    ) -> Self {
        Self { read, next }
    }

    pub const fn stage(&'static self) -> EffectStage<S> {
        EffectStage::Capture(CaptureEdge { inner: self })
    }
}

pub struct CaptureEdge<S: 'static> {
    inner: &'static dyn CaptureDispatch<S>,
}

trait CaptureDispatch<S>: Sync {
    fn enter(
        &'static self,
        ctx: &Ctx,
        activation: Option<&ActivationCtx>,
        input: StageInput<S>,
    ) -> RunResult;
    fn declaration_available(&'static self, ctx: &Ctx, input: StageInput<S>) -> bool;
    fn visit_costs(&'static self, visitor: &mut CostVisitor);
}

impl<S: 'static, T: 'static> CaptureDispatch<S> for Capture<S, T> {
    fn enter(
        &'static self,
        ctx: &Ctx,
        activation: Option<&ActivationCtx>,
        input: StageInput<S>,
    ) -> RunResult {
        match (self.read)(ctx, &input)? {
            Some(captured) => self.next.enter(ctx, activation, input.capture(captured)),
            None => Ok(Outcome::Nothing),
        }
    }

    fn declaration_available(&'static self, ctx: &Ctx, input: StageInput<S>) -> bool {
        match (self.read)(ctx, &input) {
            Ok(Some(captured)) => self
                .next
                .declaration_available(ctx, input.capture(captured)),
            Ok(None) => false,
            Err(_) => true,
        }
    }

    fn visit_costs(&'static self, visitor: &mut CostVisitor) {
        self.next.visit_costs(visitor);
    }
}

#[derive(Default)]
struct CostVisitor {
    clauses: Vec<CostClauseRef>,
    visited: Vec<*const ()>,
}

pub enum CostOffer {
    Required,
    Optional(&'static PromptRef),
}

/// Each component keeps its own required quantity; unrelated costs cannot compensate for it.
#[derive(Clone, Default)]
pub(in crate::internals) struct PaymentRequirements(Vec<(std::ops::Range<usize>, Option<usize>)>);

impl PaymentRequirements {
    pub(super) fn at_least(minimum: usize) -> Self {
        Self(vec![(0..1, Some(minimum))])
    }
    fn push(&mut self, range: std::ops::Range<usize>) {
        self.0.push((range, None));
    }

    pub(in crate::internals) fn met<I: crate::IdentityFamily>(
        &self,
        applied: &AppliedData<I>,
    ) -> bool {
        if self.0.is_empty() {
            return applied.cost_paid();
        }
        self.0.iter().all(|(range, minimum)| {
            !range.is_empty()
                && match minimum {
                    Some(minimum) => {
                        range
                            .clone()
                            .map(|index| applied.count(index))
                            .sum::<usize>()
                            >= *minimum
                    }
                    None => range.clone().all(|index| applied.took_effect(index)),
                }
        })
    }
}

pub enum CostPlan {
    Either {
        first: (&'static PromptRef, AlternativeCost),
        second: (&'static PromptRef, AlternativeCost),
        prompt: &'static PromptRef,
    },
    One(CostPart),
    /// Select every component before executing the existing ordered operation batch.
    Prepared(IndependentCosts),
    /// Later selectors read the board after all earlier components were paid.
    InOrder(IndependentCosts),
}

/// A selector supplies candidates; the engine owns the operation and payment quantity.
pub enum CostPart {
    PlaceDistinctColorFieldUnder {
        host: CostPlacementHost,
        candidates: fn(&Ctx) -> Vec<Iid>,
        max: u8,
        prompt: &'static PromptRef,
    },
    StageDistinctFieldOrTrash {
        accept: fn(&LiveCard<'_>) -> bool,
        max: u8,
        prompt: &'static PromptRef,
    },
    StageDistinctFaceUpSecurity {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        group: &'static crate::HeadingRef,
    },
    TrashUnderSlots {
        candidates: fn(&Ctx) -> Vec<(Iid, usize)>,
        count: u8,
        prompt: &'static PromptRef,
    },
    TrashThisSecurity,
    StagePlayFieldUnder {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    PlaceFieldUnderField {
        source: CostPlacementHost,
        destination: CostPlacementHost,
    },
    PlaceLinkUnderThis,
    PlayUnderTamerFree {
        candidates: fn(&Ctx) -> Vec<(Iid, usize)>,
        prompt: &'static PromptRef,
    },
    TrashOwnSecurityBottom,
    TrashBottomDigivolution {
        host: CostPlacementHost,
        minimum: u8,
        prompt: &'static PromptRef,
    },
    MoveThisBreedingToBattle,
    DeleteBreeding {
        host: CostPlacementHost,
    },
    TrashSameLevelPair {
        host: CostPlacementHost,
        level_prompt: &'static PromptRef,
        pair_prompt: &'static PromptRef,
    },
    Digivolve {
        host: CostPlacementHost,
        card: CostEvolutionCard,
        payment: &'static DigivolvePayment,
    },
    LinkHandOrSelfDigivolutionFree {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    ReturnOpponentTrashByLevels {
        levels: CostTrashLevels,
        prompt: &'static PromptRef,
        bottom: bool,
    },
    PlayUnderDigimonFree {
        candidates: fn(&Ctx) -> Vec<(Iid, usize)>,
        prompt: &'static PromptRef,
    },
    PlayOwnTrashToBreedingFree(CostTrashCard),
    PlayHandFree {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    MoveOwnBreedingToBattle,
    DeleteTogether {
        candidates: fn(&Ctx) -> Vec<Iid>,
        count: u8,
        prompt: &'static PromptRef,
    },
    PlaceDigivolutionOnSecurity {
        count: CostCardCount,
        host: CostPlacementHost,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        bottom: bool,
    },
    RevealHandToDeckBottom {
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        prompt: &'static PromptRef,
    },
    AttackWithSelf,
    SuspendCards {
        candidates: fn(&Ctx) -> Vec<Iid>,
        count: CostCardCount,
        prompt: &'static PromptRef,
    },
    PayMemoryUpTo {
        max: u8,
        prompt: &'static PromptRef,
    },
    ReturnTopToHand {
        host: CostPlacementHost,
    },
    TrashFieldTop {
        host: CostPlacementHost,
    },
    TrashMostSecurityTop {
        may_decline: bool,
        prompt: &'static PromptRef,
        own_label: &'static PromptRef,
        opponent_label: &'static PromptRef,
    },
    ReturnDigiEggs {
        include_digivolution: bool,
        accept: fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &'static PromptRef,
    },
    TrashOwnSecurityToLimit {
        keep: u8,
        prompt: &'static PromptRef,
    },
    PlaceOwnCardOnSecurity {
        sources: CostCardSources,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        top: bool,
        face_up: bool,
    },
    FlipOwnSecurityFaceDown,
    ReturnDigivolutionToDeck {
        host: CostPlacementHost,
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        distinct_names: bool,
        auto_all: bool,
        prompt: &'static PromptRef,
    },
    RevealHand {
        accept: fn(&Ctx, LiveCard<'_>) -> bool,
        then: CostRevealAction,
        prompt: &'static PromptRef,
    },
    ReturnOpponentHandToLimit {
        keep: u8,
    },
    TrashBreeding {
        host: CostPlacementHost,
    },
    ReturnOwnHandOrTrashToDeckTop {
        accept: fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &'static PromptRef,
    },
    ReturnCardSetToDeck {
        sources: CostCardSources,
        cards: &'static [CostCardRole],
        bottom: bool,
    },
    TrashOwnCard {
        sources: CostTrashSources,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    TrashMatchingDigivolution {
        hosts: fn(&Ctx) -> Vec<Iid>,
        accept: Option<fn(LiveCard<'_>) -> bool>,
        count: CostCardCount,
        prompt: &'static PromptRef,
        auto_all: bool,
    },
    FieldTopToSecurity {
        host: CostPlacementHost,
        bottom: bool,
    },
    ReturnOwnSecurityTopToDeckBottom,
    ReturnTrashesToDeckBottom {
        count: u8,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    PlaceBattleLinkTrashUnder {
        count: u8,
        accept: fn(LiveCard<'_>) -> bool,
        host: CostPlacementHost,
        prompt: &'static PromptRef,
    },
    FieldToSecurity {
        host: CostPlacementHost,
        top: bool,
        face_up: bool,
    },
    PlaceOwnTrashPairUnder {
        first: CostTrashCard,
        second: CostTrashCard,
        host: CostPlacementHost,
        host_first: bool,
        include_self: bool,
    },
    CycleTopToBottom {
        host: CostPlacementHost,
    },
    AddOwnSecurityTopToHand,
    AddOwnSecurityEndToHand {
        prompt: &'static PromptRef,
        top_label: &'static PromptRef,
        bottom_label: &'static PromptRef,
    },
    TrashOwnTamerStored {
        count: u8,
    },
    PlaceOwnCardsUnder {
        distinct_numbers: bool,
        sources: CostPlacementSources,
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        pick: CostMixedCardPick,
        host: CostPlacementHost,
        position: CostPlacementPosition,
    },
    DeleteField {
        may_decline: bool,
        candidates: fn(&Ctx) -> Vec<Iid>,
        read: Option<DeletedFactKind>,
        prompt: &'static PromptRef,
    },
    TrashHand {
        accept: fn(&Ctx, LiveCard<'_>) -> bool,
        count: CostCardCount,
        auto_single: bool,
        prompt: &'static PromptRef,
    },
    PayMemory {
        amount: u8,
    },
    PlaceOwnHandFacedownUnder {
        host: CostPlacementHost,
        prompt: &'static PromptRef,
    },
    PlaceOwnTrashFacedownUnderSelf {
        accept: fn(LiveCard<'_>) -> bool,
        count: u8,
        prompt: &'static PromptRef,
    },
    PlaceOwnSecurityTopFacedownUnderTamer {
        host: CostPlacementHost,
    },
    PlaceOwnCardUnderTamer {
        accept: Option<fn(LiveCard<'_>) -> bool>,
        card_prompt: &'static PromptRef,
        host: CostPlacementHost,
        cards: CostTamerCards,
    },
    PlaceThisFacedownUnderTamer {
        host: CostPlacementHost,
    },
    PlaceOwnDeckTopFacedownUnderSelf,
    PlaceOwnHandUnderSelf {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        bottom: bool,
    },
    PlaceThisHandUnder {
        auto_single: bool,
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
        bottom: bool,
    },
    UnsuspendTogether {
        subjects: &'static [CostPlacementHost],
    },
    TrashOwnSecurityEnd {
        may_decline: bool,
        prompt: &'static PromptRef,
        top_label: &'static PromptRef,
        bottom_label: &'static PromptRef,
    },
    /// A fixed number of the controller's hidden deck cards.
    TrashOwnDeckTop {
        count: u8,
    },
    TrashSecurityTop {
        opponent: bool,
        count: u8,
    },
    ReturnTrashToDeck {
        auto_all: bool,
        opponent: bool,
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        prompt: &'static PromptRef,
        position: CostPlacementPosition,
    },
    PlaceOwnTrashUnder {
        host: CostPlacementHost,
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        auto_all: bool,
        prompt: &'static PromptRef,
        below_top: bool,
    },
    PlaceThisTrashUnder {
        host: CostPlacementHost,
    },
    ReturnThisTrashToDeck {
        bottom: bool,
    },
    DeleteSelf,
    SuspendSelf,
    UnsuspendSelf,
    SuspendField {
        may_decline: bool,
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    ReturnFieldToHand {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    ReturnFieldToDeckBottom {
        may_decline: bool,
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    ReturnSelfToHand,
    ReturnSelfToDeckBottom,
    TrashSelfOption,
    PlaceUnderTamerCard {
        destination: CostPlacementHost,
        accept: Option<fn(LiveCard<'_>) -> bool>,
        auto_single: bool,
        prompt: &'static PromptRef,
        bottom: bool,
    },
    PlaceSelfDigivolutionUnderTamer {
        count: u8,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        host_prompt: &'static PromptRef,
    },
    PlaceAllSelfDigivolutionUnderTamer {
        prompt: &'static PromptRef,
    },
    PlaceHandOptionInBattle {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    PlaceOptionInBattle {
        sources: CostCardSources,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    TrashBattleOptions {
        count: u8,
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    PlaceSelfUnderDigimon {
        accept: fn(&crate::FieldCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    PlaceFieldUnderSelf {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    ReturnDigivolution {
        host: CostPlacementHost,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
        to_deck_bottom: bool,
    },
    TrashLinks {
        host: CostPlacementHost,
        count: u8,
    },
    TrashBottomFacedown {
        host: CostPlacementHost,
        count: u8,
    },
    TrashSelfDigivolution {
        count: u8,
        prompt: &'static PromptRef,
    },
    DigiBurst {
        count: u8,
        may_decline: bool,
    },
    DigiBurstUpTo {
        count: u8,
        prompt: &'static PromptRef,
    },
}

pub enum CostCardCount {
    Exact(u8),
    OptionalExact(u8),
    UpTo(u8),
}

impl CostCardCount {
    fn maximum(&self) -> u8 {
        match *self {
            Self::Exact(n) | Self::OptionalExact(n) | Self::UpTo(n) => n,
        }
    }
    fn bounds(&self) -> (u8, u8) {
        (
            if matches!(self, Self::UpTo(_)) {
                0
            } else {
                self.minimum()
            },
            self.maximum(),
        )
    }

    fn minimum(&self) -> u8 {
        match *self {
            Self::Exact(n) | Self::OptionalExact(n) => n,
            Self::UpTo(n) => n.min(1),
        }
    }
    fn select(
        &self,
        ctx: &Ctx,
        options: Vec<CardId>,
        zones: Vec<CardZone>,
        prompt: &PromptRef,
        auto_all: bool,
    ) -> Result<Vec<usize>, NeedDecision> {
        if !ctx.offering_selection()
            && auto_all
            && matches!(self, Self::Exact(n) if options.len() == usize::from(*n))
        {
            return Ok((0..options.len()).collect());
        }
        let (bounds, allow_none) = match *self {
            Self::Exact(n) => ((n, n), false),
            Self::OptionalExact(n) => ((n, n), true),
            Self::UpTo(n) => ((0, n.min(options.len().min(255) as u8)), false),
        };
        ctx.pick_from_cards_count(
            options,
            bounds,
            allow_none,
            zones,
            Some(prompt.text().clone()),
        )
    }
}

pub enum CostEvolutionCard {
    ThisTrash,
    Trash(CostTrashCard),
    Hand {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
    HandOrTrash {
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
}

impl CostEvolutionCard {
    fn zones(&self) -> &[CardZone] {
        match self {
            Self::Hand { .. } => &[CardZone::Hand],
            Self::ThisTrash | Self::Trash(_) => &[CardZone::Trash],
            Self::HandOrTrash { .. } => &[CardZone::Hand, CardZone::Trash],
        }
    }

    fn prompt(&self) -> Option<&'static PromptRef> {
        match self {
            Self::ThisTrash => None,
            Self::Trash(card) => Some(card.prompt),
            Self::Hand { prompt, .. } | Self::HandOrTrash { prompt, .. } => Some(prompt),
        }
    }

    fn pool(&self, ctx: &Ctx) -> Vec<(CardZone, usize, CardId)> {
        self.zones()
            .iter()
            .flat_map(|&zone| {
                let cards = match zone {
                    CardZone::Hand => ctx.game.own_hand(),
                    _ => ctx.game.trash(ctx.controller),
                };
                cards
                    .iter()
                    .enumerate()
                    .map(move |(index, card)| (zone, index, card.clone()))
            })
            .collect()
    }

    fn candidates(
        &self,
        ctx: &Ctx,
        host: Iid,
        payment: DigivolvePayment,
    ) -> Vec<(CardZone, usize)> {
        self.zones()
            .iter()
            .flat_map(|&zone| {
                let host = &host;
                let payment = &payment;
                ctx.effect_digivolve_candidates(
                    host,
                    zone,
                    &RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                    None,
                    &|d| match self {
                        Self::ThisTrash => true,
                        Self::Trash(card) => (card.accept)(d),
                        Self::Hand { accept, .. } | Self::HandOrTrash { accept, .. } => accept(d),
                    },
                )
                .into_iter()
                .filter(move |&index| {
                    let payable = match zone {
                        CardZone::Hand => {
                            ctx.printed_hand_digivolution_payment_allows(host, index, payment)
                        }
                        _ => ctx.trash_digivolution_payment_allows(host, index, payment),
                    };
                    payable
                        && (!matches!(self, Self::ThisTrash)
                            || ctx.source_trash_index() == Some(index))
                })
                .map(move |index| (zone, index))
            })
            .collect()
    }

    fn select(
        &self,
        ctx: &Ctx,
        host: Iid,
        payment: DigivolvePayment,
    ) -> Result<Option<(CardZone, usize)>, NeedDecision> {
        let candidates = self.candidates(ctx, host, payment);
        let Some(prompt) = self.prompt() else {
            return Ok(candidates.first().copied());
        };
        let pool = self.pool(ctx);
        let options = candidates
            .iter()
            .filter_map(|&(zone, index)| {
                pool.iter()
                    .find(|(z, i, _)| *z == zone && *i == index)
                    .map(|(_, _, card)| card.clone())
            })
            .collect();
        let auto_single = matches!(self, Self::Trash(card) if card.auto_single);
        Ok(CostCardCount::Exact(1)
            .select(
                ctx,
                options,
                candidates.iter().map(|(zone, _)| *zone).collect(),
                prompt,
                auto_single,
            )?
            .first()
            .and_then(|&position| candidates.get(position))
            .copied())
    }
}

pub struct CostTrashCard {
    pub accept: fn(LiveCard<'_>) -> bool,
    pub prompt: &'static PromptRef,
    pub auto_single: bool,
}

impl CostTrashCard {
    fn play_candidates(&self, ctx: &Ctx) -> Vec<usize> {
        let reader = crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw());
        self.candidates(ctx)
            .into_iter()
            .filter(|&index| {
                let card = &ctx.game.trash(ctx.controller)[index];
                ctx.registry
                    .raw()
                    .get(card)
                    .is_some_and(|d| d.card_type == CardType::Digimon)
                    && !reader.cant_effect_play_card(ctx.controller, card, Zone::Trash)
            })
            .collect()
    }

    fn candidates(&self, ctx: &Ctx) -> Vec<usize> {
        ctx.game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                ctx.registry
                    .raw()
                    .get(id)
                    .is_some_and(|card| (self.accept)(LiveCard::loose(card)))
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn select(&self, ctx: &Ctx, candidates: &[usize]) -> Result<Option<usize>, NeedDecision> {
        let options = candidates
            .iter()
            .filter_map(|&index| ctx.game.trash(ctx.controller).get(index).cloned())
            .collect();
        Ok(CostCardCount::Exact(1)
            .select(ctx, options, Vec::new(), self.prompt, self.auto_single)?
            .first()
            .and_then(|&position| candidates.get(position))
            .copied())
    }
}

/// One mandatory role in a simultaneous card-set payment.
pub struct CostCardRole {
    pub accept: fn(LiveCard<'_>) -> bool,
    pub prompt: &'static PromptRef,
}

pub enum CostCardSources {
    Hand,
    Trash,
    HandOrTrash,
}
impl CostCardSources {
    fn cards<'a>(&self, ctx: &'a Ctx) -> impl Iterator<Item = (CardZone, usize, &'a CardId)> {
        [
            (CardZone::Hand, ctx.game.own_hand()),
            (CardZone::Trash, ctx.game.trash(ctx.controller)),
        ]
        .into_iter()
        .filter(|(zone, _)| match self {
            Self::Hand => *zone == CardZone::Hand,
            Self::Trash => *zone == CardZone::Trash,
            Self::HandOrTrash => true,
        })
        .flat_map(|(zone, cards)| {
            cards
                .iter()
                .enumerate()
                .map(move |(index, card)| (zone, index, card))
        })
    }
}
/// Source classes supported by the simultaneous under-card placement payment.
pub enum CostPlacementSources {
    Zones(CostCardSources),
    TrashOrTamerUnder,
}

pub enum CostTamerCards {
    FaceUp(CostCardSources),
    HandFaceDown,
}
impl CostTamerCards {
    fn sources(&self) -> &CostCardSources {
        match self {
            Self::FaceUp(sources) => sources,
            Self::HandFaceDown => &CostCardSources::Hand,
        }
    }
}

pub enum CostTrashLevels {
    Each,
    Total(u8),
}

impl CostTrashLevels {
    fn cards(ctx: &Ctx) -> Vec<(usize, CardId, u8)> {
        ctx.game
            .trash(1 - ctx.controller)
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                let d = ctx.registry.raw().get(id)?;
                let level = d.level.raw()?;
                (d.card_type == CardType::Digimon).then(|| (index, id.clone(), level))
            })
            .collect()
    }
    fn available(&self, ctx: &Ctx) -> bool {
        let cards = Self::cards(ctx);
        match self {
            Self::Each => !cards.is_empty(),
            Self::Total(total) => {
                let total = i32::from(*total);
                total > 0
                    && crate::decision::find_card_sum_selection(
                        &cards
                            .iter()
                            .map(|(_, _, level)| i32::from(*level))
                            .collect::<Vec<_>>(),
                        total,
                        total,
                    )
                    .is_some()
            }
        }
    }
    fn select(&self, ctx: &Ctx, prompt: &PromptRef) -> Result<Vec<usize>, NeedDecision> {
        let cards = Self::cards(ctx);
        match self {
            Self::Each => {
                let mut levels = std::collections::BTreeMap::<u8, Vec<usize>>::new();
                for (index, _, level) in cards {
                    levels.entry(level).or_default().push(index);
                }
                let groups = levels
                    .into_iter()
                    .map(|(level, eligible)| PromptGroup {
                        label: GroupLabel::Text(crate::HeadingRef::engine(PromptText::owned(
                            format!("level {level}"),
                            format!("Lv.{level}"),
                            format!("Lv.{level}"),
                            format!("Lv.{level}"),
                        ))),
                        eligible,
                        min: 1,
                        max: 1,
                    })
                    .collect();
                ctx.pick_grouped_prompt(ctx.game.trash(1 - ctx.controller).to_vec(), groups, prompt)
            }
            Self::Total(total) => {
                let selected = ctx.pick_from_cards_exact_sum_prompt(
                    cards.iter().map(|(_, id, _)| id.clone()).collect(),
                    cards
                        .iter()
                        .map(|(_, _, level)| i32::from(*level))
                        .collect(),
                    i32::from(*total),
                    prompt,
                )?;
                Ok(selected
                    .into_iter()
                    .filter_map(|index| cards.get(index).map(|(index, _, _)| *index))
                    .collect())
            }
        }
    }
}

pub enum CostMixedCardPick {
    Together(&'static PromptRef),
    ChooseZone {
        prompt: &'static PromptRef,
        hand_label: &'static PromptRef,
        trash_label: &'static PromptRef,
        hand_pick: &'static PromptRef,
        trash_pick: &'static PromptRef,
    },
}

pub enum CostRevealAction {
    Hold,
    ReturnToDeckTop,
}

pub enum CostTrashSources {
    HandOrDigivolution,
    HandOrThisDigivolution,
    DigivolutionOrLink,
}

impl CostTrashSources {
    fn candidates(&self, ctx: &Ctx, accept: fn(LiveCard<'_>) -> bool) -> Vec<SelectionSource> {
        let mut sources = Vec::new();
        if matches!(
            self,
            Self::HandOrDigivolution | Self::HandOrThisDigivolution
        ) {
            sources.extend(
                ctx.game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| {
                        ctx.registry
                            .raw()
                            .get(card)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .map(|(index, _)| SelectionSource::Hand(index)),
            );
        }
        for host in ctx.all_digimons(Filter::your_digimon()) {
            if matches!(self, Self::HandOrThisDigivolution)
                && Some(host.clone()) != ctx.self_iid.clone()
            {
                continue;
            }
            let Some(inst) = ctx.game.instance(&host) else {
                continue;
            };
            sources.extend(
                inst.under_cards(ctx.registry.raw())
                    .filter(|(_, card)| accept(*card))
                    .map(|(position, _)| SelectionSource::Under {
                        host: host.clone(),
                        position,
                    }),
            );
            if matches!(self, Self::DigivolutionOrLink) {
                sources.extend(
                    inst.link_cards(ctx.registry.raw())
                        .filter(|(_, card)| accept(*card))
                        .map(|(position, _)| SelectionSource::Link {
                            host: host.clone(),
                            position,
                        }),
                );
            }
        }
        sources
    }
}

pub enum CostPlacementHost {
    OptionalField {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
    This,
    OwnDigimon(&'static PromptRef),
    OwnTamer(&'static PromptRef),
    Field {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
        auto_single: bool,
    },
}

impl CostPlacementHost {
    fn prompt(&self) -> Option<&'static PromptRef> {
        match self {
            Self::This => None,
            Self::OwnDigimon(prompt)
            | Self::OwnTamer(prompt)
            | Self::Field { prompt, .. }
            | Self::OptionalField { prompt, .. } => Some(prompt),
        }
    }

    fn candidates(&self, ctx: &Ctx) -> Vec<Iid> {
        self.field_candidates(ctx)
            .into_iter()
            .filter(|iid| CostPart::affected(ctx, iid))
            .collect()
    }

    // Link cards are independent subjects; their host's immunity does not protect them.
    fn field_candidates(&self, ctx: &Ctx) -> Vec<Iid> {
        match self {
            Self::This => ctx.self_iid.clone().into_iter().collect(),
            Self::OwnDigimon(_) => ctx.all_digimons(Filter::your_digimon()),
            Self::OwnTamer(_) => ctx
                .game
                .battle(ctx.controller)
                .filter(|inst| {
                    ctx.game
                        .live_top(ctx.registry.raw(), &inst.iid())
                        .is_some_and(|d| d.is_tamer())
                })
                .map(|inst| inst.iid())
                .collect(),
            Self::Field { candidates, .. } | Self::OptionalField { candidates, .. } => {
                candidates(ctx)
            }
        }
        .into_iter()
        .filter(|iid| crate::state::find_field_instance(ctx.game, iid).is_some())
        .collect()
    }

    fn select(&self, ctx: &Ctx) -> Result<Option<Iid>, NeedDecision> {
        self.select_from(ctx, self.candidates(ctx))
    }

    fn select_from(&self, ctx: &Ctx, candidates: Vec<Iid>) -> Result<Option<Iid>, NeedDecision> {
        let prompt = match self {
            Self::This => return Ok(candidates.first().cloned()),
            Self::OwnDigimon(prompt) => prompt,
            Self::OwnTamer(_) if !ctx.offering_selection() && candidates.len() == 1 => {
                return Ok(candidates.first().cloned());
            }
            Self::OwnTamer(prompt) => prompt,
            Self::Field {
                auto_single: true, ..
            } if !ctx.offering_selection() && candidates.len() == 1 => {
                return Ok(candidates.first().cloned());
            }
            Self::Field { prompt, .. } | Self::OptionalField { prompt, .. } => prompt,
        };
        Ok(ctx
            .pick_from_iids_prompt(
                candidates,
                u8::from(!matches!(self, Self::OptionalField { .. })),
                1,
                prompt,
            )?
            .first()
            .cloned())
    }
}

pub enum CostPlacementPosition {
    Bottom,
    Top,
    Choose {
        prompt: &'static PromptRef,
        top: &'static PromptRef,
        bottom: &'static PromptRef,
    },
}

impl EffectStage {
    pub(in crate::internals) fn initial_cost_available(&'static self, ctx: &Ctx) -> bool {
        self.declaration_available(
            ctx,
            StageInput {
                captured: (),
                previous: None,
                paid: None,
            },
        )
    }

    pub(in crate::internals) fn activate(&'static self, ctx: &ActivationCtx) -> RunResult {
        self.enter(
            ctx,
            Some(ctx),
            StageInput {
                captured: (),
                previous: None,
                paid: None,
            },
        )
    }
}

impl<S: 'static> EffectStage<S> {
    fn declaration_available(&'static self, ctx: &Ctx, input: StageInput<S>) -> bool {
        match self {
            Self::By(clause) => clause.available(ctx),
            Self::Instead { clause, otherwise } => {
                clause.available(ctx) || otherwise.declaration_available(ctx, input)
            }
            Self::Optional { then, .. } => then.declaration_available(ctx, input),
            Self::If { condition, then } => {
                condition(ctx, &input) && then.declaration_available(ctx, input)
            }
            Self::Capture(edge) => edge.inner.declaration_available(ctx, input),
            Self::Choose { choose, branches } => match choose(ctx, &input) {
                Ok(choice) => branches
                    .get(choice)
                    .is_some_and(|next| next.declaration_available(ctx, input)),
                Err(_) => true,
            },
            // Later costs must be evaluated after the preceding processing changes the board.
            Self::Then { .. }
            | Self::Process(_)
            | Self::Replace(_)
            | Self::NextDigivolution(_)
            | Self::SelectionAlternative(_) => true,
        }
    }

    fn enter(
        &'static self,
        ctx: &Ctx,
        activation: Option<&ActivationCtx>,
        mut input: StageInput<S>,
    ) -> RunResult {
        match self {
            Self::Process(run) => run(ctx, &input),
            Self::SelectionAlternative(choice) => choice.enter(ctx, activation, input),
            Self::NextDigivolution(declaration) => Ok(declaration.install()),
            Self::Capture(edge) => edge.inner.enter(ctx, activation, input),
            Self::Choose { choose, branches } => match branches.get(choose(ctx, &input)?) {
                Some(branch) => branch.enter(ctx, activation, input),
                None => Ok(Outcome::Nothing),
            },
            Self::Optional { prompt, then } => {
                let select = |selection: &Ctx<'_>, input| then.enter(selection, None, input);
                let result = match activation {
                    Some(ctx) => ctx.activate_selection_with(prompt, input, select)?,
                    None => {
                        ctx.offer_selection_with(PickIntent::OptionalStep, prompt, input, select)?
                    }
                };
                Ok(match result {
                    crate::ctx::SelectionResult::Selected(outcome) => outcome,
                    crate::ctx::SelectionResult::Declined(_) => Outcome::Nothing,
                })
            }
            Self::If { condition, then } => {
                if condition(ctx, &input) {
                    then.enter(ctx, activation, input)
                } else {
                    Ok(Outcome::Nothing)
                }
            }
            Self::Replace(replace) => Ok(Outcome::Prevent(PendingReplacement {
                cost_sequence: vec![],
                replace: replace(ctx, &input),
            })),
            Self::Then { run, next } => {
                let ops = run(ctx, &input)?;
                if ops.is_empty() {
                    input.previous = Some(Applied::from_reports(vec![]));
                    next.enter(ctx, None, input)
                } else {
                    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
                        input.previous = Some(applied.clone());
                        next.enter(ctx, None, input)
                    }))
                }
            }
            Self::By(clause) => clause.enter(ctx, activation, input, None),
            Self::Instead { clause, otherwise } => {
                clause.enter(ctx, activation, input, Some(otherwise))
            }
        }
    }

    /// Walk the same edges the executor uses, including unreached continuations.
    pub fn cost_clauses(&'static self) -> Vec<CostClauseRef> {
        let mut visitor = CostVisitor::default();
        self.visit_costs(&mut visitor);
        visitor.clauses
    }

    fn visit_costs(&'static self, visitor: &mut CostVisitor) {
        let address = std::ptr::from_ref(self).cast::<()>();
        if visitor.visited.contains(&address) {
            return;
        }
        visitor.visited.push(address);
        match self {
            Self::Process(_) | Self::Replace(_) => {}
            Self::SelectionAlternative(choice) => choice.visit_costs(visitor),
            Self::NextDigivolution(declaration) => visitor
                .clauses
                .push(CostClauseRef::NextDigivolution(declaration)),
            Self::Capture(edge) => edge.inner.visit_costs(visitor),
            Self::Choose { branches, .. } => {
                for branch in *branches {
                    branch.visit_costs(visitor);
                }
            }
            Self::Optional { then, .. } | Self::If { then, .. } => then.visit_costs(visitor),
            Self::Then { next, .. } => next.visit_costs(visitor),
            Self::By(clause) | Self::Instead { clause, .. } => {
                if let Self::Instead { otherwise, .. } = self {
                    otherwise.visit_costs(visitor);
                }
                visitor.clauses.push(CostClauseRef::Payment {
                    clause: clause.clause,
                    offer: &clause.offer,
                    payment: &clause.payment,
                });
                clause.benefit.visit_costs(visitor);
            }
        }
    }
}

impl<S: 'static> CostClause<S> {
    fn available(&self, ctx: &Ctx) -> bool {
        // §16-17-3 applies to triggered Delay clauses as well as [Main] activations.
        (self.clause != CostClauseId::Delay
            || ctx.self_iid.clone().is_some_and(|me| {
                ctx.game
                    .battle(ctx.controller)
                    .any(|inst| inst.iid() == me && inst.entered_turn() != ctx.game.turn_count())
            }))
            && self.payment.available(ctx)
    }

    fn enter(
        &'static self,
        ctx: &Ctx,
        activation: Option<&ActivationCtx>,
        mut input: StageInput<S>,
        otherwise: Option<&'static EffectStage<S>>,
    ) -> RunResult {
        if !self.available(ctx) {
            return CostPlan::unpaid(ctx, input, otherwise);
        }
        if let CostOffer::Optional(prompt) = &self.offer {
            let select = |selection: &Ctx<'_>, mut input: StageInput<S>| {
                input.paid = None;
                self.payment.pay(selection, self.benefit, input, otherwise)
            };
            let result = match activation.filter(|_| otherwise.is_none()) {
                Some(ctx) => ctx.activate_selection_with(prompt, input, select)?,
                None => {
                    ctx.offer_selection_with(PickIntent::OptionalStep, prompt, input, select)?
                }
            };
            return match result {
                crate::ctx::SelectionResult::Selected(outcome) => Ok(outcome),
                crate::ctx::SelectionResult::Declined(input) => {
                    CostPlan::unpaid(ctx, input, otherwise)
                }
            };
        }
        input.paid = None;
        self.payment.pay(ctx, self.benefit, input, otherwise)
    }
}

use crate::decision::prompt::catalog::engine_card_def_cost::TRASH_STORED_TAMER_PICK_PROMPT;

impl CostPart {
    fn link_candidates(&self, ctx: &Ctx) -> Vec<LinkCandidate> {
        let Self::LinkHandOrSelfDigivolutionFree { accept, .. } = self else {
            return vec![];
        };
        let Some(host) = ctx.self_iid.clone() else {
            return vec![];
        };
        if !Self::affected(ctx, &host) {
            return vec![];
        }
        let reader = crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw());
        let accepts = |d: &CardDef| {
            d.card_type == CardType::Digimon
                && accept(LiveCard::loose(d))
                && ctx.instance_key(&host).is_some_and(|host| {
                    reader.link_condition_ok(&d.number.to_string(), ctx.controller, host)
                })
        };
        let mut candidates: Vec<_> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, id)| ctx.registry.raw().get(id).is_some_and(&accepts))
            .map(|(index, _)| LinkCandidate::Hand(index))
            .collect();
        if let Some(inst) = ctx.game.instance(&host) {
            candidates.extend(
                inst.under_cards(ctx.registry.raw())
                    .filter(|(_, d)| accepts(d.definition()))
                    .map(|(position, _)| LinkCandidate::OwnStack(position)),
            );
        }
        candidates
    }

    fn hand_option_candidates(&self, ctx: &Ctx) -> Vec<usize> {
        let Self::PlaceHandOptionInBattle { accept, .. } = self else {
            return vec![];
        };
        ctx.game
            .own_hand()
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                ctx.registry
                    .raw()
                    .get(id)
                    .filter(|d| d.card_type == CardType::Option && accept(LiveCard::loose(d)))
                    .map(|_| index)
            })
            .collect()
    }

    fn option_placement_candidates(&self, ctx: &Ctx) -> Vec<(CardZone, usize, CardId)> {
        let Self::PlaceOptionInBattle {
            sources, accept, ..
        } = self
        else {
            return Vec::new();
        };
        sources
            .cards(ctx)
            .filter_map(|(zone, index, card)| {
                ctx.registry
                    .raw()
                    .get(card)
                    .filter(|def| def.card_type == CardType::Option && accept(LiveCard::loose(def)))
                    .map(|_| (zone, index, card.clone()))
            })
            .collect()
    }

    fn self_digivolution_tamer_sources(&self, ctx: &Ctx) -> Vec<(Iid, usize)> {
        let Self::PlaceSelfDigivolutionUnderTamer { accept, .. } = self else {
            return Vec::new();
        };
        let Some(from) = ctx.self_iid.clone().filter(|iid| Self::affected(ctx, iid)) else {
            return Vec::new();
        };
        let Some(instance) = ctx.game.instance(&from) else {
            return Vec::new();
        };
        instance
            .under_cards(ctx.registry.raw())
            .filter(|(_, card)| accept(*card))
            .map(|(position, _)| (from.clone(), position))
            .collect()
    }

    fn under_tamer_locations(&self, ctx: &Ctx) -> Vec<(Iid, usize)> {
        let Self::PlaceUnderTamerCard {
            destination,
            accept,
            ..
        } = self
        else {
            return vec![];
        };
        let hosts = destination.candidates(ctx);
        let mut locations = Vec::new();
        for inst in ctx.game.battle(ctx.controller) {
            if !Self::affected(ctx, &inst.iid())
                || !hosts.iter().any(|host| *host != inst.iid())
                || !ctx
                    .game
                    .live_top(ctx.registry.raw(), &inst.iid())
                    .is_some_and(|d| d.is_tamer())
            {
                continue;
            }
            for position in 0..inst.digivolution_len() {
                if accept.is_none_or(|accept| {
                    inst.under(ctx.registry.raw(), position).is_some_and(accept)
                }) {
                    locations.push((inst.iid(), position));
                }
            }
        }
        locations
    }

    fn under_play_locations(&self, ctx: &Ctx) -> Vec<(Iid, usize)> {
        let (candidates, card_type) = match self {
            Self::PlayUnderDigimonFree { candidates, .. } => (candidates, CardType::Digimon),
            Self::PlayUnderTamerFree { candidates, .. } => (candidates, CardType::Tamer),
            _ => return vec![],
        };
        let reader = crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw());
        candidates(ctx)
            .into_iter()
            .filter(|&(ref host, position)| {
                if !Self::affected(ctx, host) {
                    return false;
                }
                let Some((owner, _)) = crate::state::find_instance(ctx.game, host) else {
                    return false;
                };
                ctx.game
                    .instance(host)
                    .and_then(|inst| inst.under(ctx.registry.raw(), position))
                    .is_some_and(|d| {
                        d.printed_card_type() == card_type
                            && !reader.cant_effect_play_card(
                                owner as Pid,
                                d.definition().number,
                                Zone::BattleArea,
                            )
                    })
            })
            .collect()
    }

    fn egg_return_candidates(&self, ctx: &Ctx) -> Vec<SelectionSource> {
        let Self::ReturnDigiEggs {
            include_digivolution,
            accept,
            ..
        } = self
        else {
            return Vec::new();
        };
        let valid = |d: &CardDef| d.card_type == CardType::DigiEgg && accept(LiveCard::loose(d));
        let mut cards: Vec<_> = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, id)| ctx.registry.raw().get(id).is_some_and(valid))
            .map(|(index, _)| SelectionSource::Trash(index))
            .collect();
        if *include_digivolution {
            for host in ctx.all_digimons(Filter::your_digimon()) {
                if !Self::stack_returnable(ctx, &host) {
                    continue;
                }
                if let Some(inst) = ctx.game.instance(&host) {
                    cards.extend(
                        inst.under_cards(ctx.registry.raw())
                            .filter(|(_, d)| valid(d.definition()))
                            .map(|(position, _)| SelectionSource::Under {
                                host: host.clone(),
                                position,
                            }),
                    );
                }
            }
        }
        cards
    }

    fn under_trash_candidates(&self, ctx: &Ctx) -> Vec<(Iid, usize)> {
        let Self::TrashMatchingDigivolution {
            hosts,
            accept,
            count,
            ..
        } = self
        else {
            return vec![];
        };
        let mut cards = Vec::new();
        for host in hosts(ctx) {
            let Some(inst) = ctx.game.instance(&host) else {
                continue;
            };
            let positions: Vec<usize> = match accept {
                Some(accept) => inst
                    .under_cards(ctx.registry.raw())
                    .filter(|(_, card)| accept(*card))
                    .map(|(position, _)| position)
                    .collect(),
                None => (0..inst.digivolution_len()).collect(),
            };
            for position in positions {
                // Up-to costs select their quantity here; fixed costs keep disabled tiles for explanation.
                if (!matches!(count, CostCardCount::UpTo(_))
                    || Self::under_cost_open(ctx, host.clone(), position))
                    && !cards.contains(&(host.clone(), position))
                {
                    cards.push((host.clone(), position));
                }
            }
        }
        cards
    }
    fn under_cost_open(ctx: &Ctx, host: Iid, position: usize) -> bool {
        under_card_can_pay_trash_cost(ctx, &host, position)
    }

    fn stored_tamers(ctx: &Ctx) -> Vec<(Iid, usize)> {
        ctx.game
            .battle(ctx.controller)
            .filter(|i| i.face_down_under_count() > 0 && Self::affected(ctx, &i.iid()))
            .filter(|i| {
                ctx.game
                    .live_top(ctx.registry.raw(), &i.iid())
                    .is_some_and(|d| d.is_tamer())
            })
            .map(|i| (i.iid(), i.face_down_under_count()))
            .collect()
    }

    fn unsuspend_candidates(ctx: &Ctx, subject: &CostPlacementHost) -> Vec<Iid> {
        subject
            .candidates(ctx)
            .into_iter()
            .filter(|iid| {
                ctx.game.instance(iid).is_some_and(|inst| inst.suspended())
                    && !ctx.restricted(iid, Restriction::Unsuspend)
                    && Self::affected(ctx, iid)
            })
            .collect()
    }

    fn affected(ctx: &Ctx, iid: &Iid) -> bool {
        let Some(key) = ctx.instance_key(iid) else {
            return false;
        };
        !crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw()).immune_to_current_effect(
            key,
            ctx.rules_source(),
            ctx.controller,
        )
    }

    fn deletable(ctx: &Ctx, iid: &Iid) -> bool {
        let Some(key) = ctx.instance_key(iid) else {
            return false;
        };
        Self::affected(ctx, iid)
            && !crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw())
                .protected_from_deletion(key, Cause::Effect, Some(ctx.controller))
    }

    fn movable(ctx: &Ctx, iid: &Iid) -> bool {
        let Some(key) = ctx.instance_key(iid) else {
            return false;
        };
        Self::affected(ctx, iid)
            && !ctx
                .runtime_board()
                .modifiers(ctx.registry.raw(), key)
                .contains(&Modifier::Immune(Immunity::NonDeletionLeave))
    }

    fn returnable(ctx: &Ctx, iid: &Iid) -> bool {
        let Some(key) = ctx.instance_key(iid) else {
            return false;
        };
        Self::affected(ctx, iid)
            && !crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw()).immune_to_return(
                key,
                ctx.rules_source(),
                ctx.controller,
            )
    }

    fn stack_returnable(ctx: &Ctx, iid: &Iid) -> bool {
        let Some(key) = ctx.instance_key(iid) else {
            return false;
        };
        !crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw()).immune_to_stack_return(
            key,
            ctx.rules_source(),
            ctx.controller,
        )
    }

    fn candidates(&self, ctx: &Ctx) -> Vec<Iid> {
        let candidates = match self {
            Self::PlaceDistinctColorFieldUnder {
                host,
                candidates,
                max,
                ..
            } => host
                .candidates(ctx)
                .into_iter()
                .filter(|host| {
                    *max > 0
                        && candidates(ctx).into_iter().any(|iid| {
                            iid != *host
                                && Self::movable(ctx, &iid)
                                && !ctx
                                    .game
                                    .effective_colors(ctx.registry.raw(), &iid)
                                    .is_empty()
                        })
                })
                .collect(),
            Self::StageDistinctFieldOrTrash { .. } | Self::StageDistinctFaceUpSecurity { .. } => {
                vec![]
            }

            Self::TrashUnderSlots { .. } => vec![],

            Self::TrashThisSecurity | Self::PlaceLinkUnderThis => vec![],
            Self::StagePlayFieldUnder { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.instance(iid).is_some() && Self::movable(ctx, iid))
                .collect(),
            Self::PlaceFieldUnderField {
                source,
                destination,
            } => {
                let hosts = destination.candidates(ctx);
                source
                    .candidates(ctx)
                    .into_iter()
                    .filter(|iid| {
                        ctx.game.instance(iid).is_some()
                            && Self::movable(ctx, iid)
                            && hosts.iter().any(|host| host != iid)
                    })
                    .collect()
            }

            Self::ReturnOwnSecurityTopToDeckBottom | Self::ReturnTrashesToDeckBottom { .. } => {
                Vec::new()
            }
            Self::PlaceBattleLinkTrashUnder { host, .. } => host.candidates(ctx),
            Self::TrashOwnSecurityBottom => vec![],
            Self::TrashBottomDigivolution { host, minimum, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    *minimum > 0 && payable_under_positions(ctx, iid).len() >= usize::from(*minimum)
                })
                .collect(),

            Self::TrashSameLevelPair { host, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| !payable_under_pair_levels(ctx, iid.clone()).is_empty())
                .collect(),

            Self::Digivolve {
                host,
                card,
                payment,
            } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    !card
                        .candidates(ctx, iid.clone(), (*payment).clone())
                        .is_empty()
                })
                .collect(),

            Self::LinkHandOrSelfDigivolutionFree { .. } => vec![],
            Self::ReturnDigivolution { host, accept, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| Self::stack_returnable(ctx, iid))
                .filter(|iid| {
                    ctx.game.instance(iid).is_some_and(|inst| {
                        inst.under_cards(ctx.registry.raw()).any(|(_, d)| accept(d))
                    })
                })
                .collect(),

            Self::ReturnOpponentTrashByLevels { .. } => vec![],

            Self::PlayUnderDigimonFree { .. } | Self::PlayUnderTamerFree { .. } => vec![],

            Self::PlayOwnTrashToBreedingFree(_) | Self::PlayHandFree { .. } => vec![],

            Self::MoveOwnBreedingToBattle | Self::MoveThisBreedingToBattle => vec![],
            Self::TrashBreeding { host } | Self::DeleteBreeding { host } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.breeding(ctx.controller).any(|i| i.iid() == *iid))
                .collect(),
            Self::DeleteTogether { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.instance(iid).is_some() && Self::deletable(ctx, iid))
                .collect(),

            Self::PlaceDigivolutionOnSecurity {
                host,
                accept,
                count,
                ..
            } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game.instance(iid).is_some_and(|inst| {
                        count.minimum() > 0
                            && inst
                                .under_cards(ctx.registry.raw())
                                .filter(|(_, d)| accept(*d))
                                .count()
                                >= usize::from(count.minimum())
                    })
                })
                .collect(),

            Self::RevealHandToDeckBottom { .. }
            | Self::AttackWithSelf
            | Self::PayMemoryUpTo { .. } => Vec::new(),
            Self::ReturnTopToHand { host } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| Self::stack_returnable(ctx, iid))
                .filter(|iid| ctx.game.instance(iid).is_some_and(|i| i.stack_len() >= 2))
                .collect(),
            Self::TrashFieldTop { host } => host.candidates(ctx),
            Self::SuspendCards { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| can_pay_suspend_for_ctx(ctx, iid))
                .collect(),
            Self::TrashMostSecurityTop { .. } => Vec::new(),
            Self::ReturnDigiEggs { .. } | Self::TrashOwnSecurityToLimit { .. } => Vec::new(),
            Self::PlaceOwnCardOnSecurity { .. } | Self::FlipOwnSecurityFaceDown => Vec::new(),
            Self::CycleTopToBottom { host } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.instance(iid).is_some_and(|i| i.stack_len() >= 2))
                .collect(),
            Self::ReturnDigivolutionToDeck {
                host,
                accept,
                count,
                distinct_names,
                ..
            } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| Self::stack_returnable(ctx, iid))
                .filter(|iid| {
                    ctx.game.instance(iid).is_some_and(|inst| {
                        let cards: Vec<_> = inst
                            .under_cards(ctx.registry.raw())
                            .filter(|(_, d)| accept(*d))
                            .collect();
                        let available = if *distinct_names {
                            cards
                                .iter()
                                .map(|(_, d)| {
                                    crate::card_def::name_identity_key(
                                        d.definition().name,
                                        crate::in_collision_family(d),
                                    )
                                })
                                .collect::<std::collections::HashSet<_>>()
                                .len()
                        } else {
                            cards.len()
                        };
                        count.minimum() > 0 && available >= usize::from(count.minimum())
                    })
                })
                .collect(),
            Self::TrashLinks { host, count } => host
                .field_candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .instance(iid)
                        .is_some_and(|i| i.link_len() >= usize::from(*count))
                })
                .collect(),
            Self::RevealHand { .. }
            | Self::ReturnOpponentHandToLimit { .. }
            | Self::ReturnOwnHandOrTrashToDeckTop { .. }
            | Self::ReturnCardSetToDeck { .. }
            | Self::TrashOwnCard { .. }
            | Self::TrashMatchingDigivolution { .. } => Vec::new(),
            Self::FieldTopToSecurity { host, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .instance(iid)
                        .is_some_and(|i| i.digivolution_len() > 0)
                })
                .collect(),
            Self::PlaceOwnTrashPairUnder {
                host, include_self, ..
            } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| !*include_self || Some(iid) != ctx.self_iid.as_ref())
                .collect(),
            Self::PlaceThisTrashUnder { host } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .battle(ctx.controller)
                        .any(|inst| inst.iid() == *iid)
                        && ctx
                            .game
                            .live_top(ctx.registry.raw(), iid)
                            .is_some_and(|card| card.is_digimon())
                })
                .collect(),
            Self::PlaceOwnCardsUnder { host, .. } | Self::PlaceOwnTrashUnder { host, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| Self::affected(ctx, iid))
                .collect(),
            Self::PlaceOwnSecurityTopFacedownUnderTamer { host }
            | Self::PlaceOwnCardUnderTamer { host, .. }
            | Self::PlaceThisFacedownUnderTamer { host } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    Some(iid) != ctx.self_iid.as_ref()
                        || !matches!(self, Self::PlaceThisFacedownUnderTamer { .. })
                })
                .filter(|iid| {
                    ctx.game
                        .live_top(ctx.registry.raw(), iid)
                        .is_some_and(|d| d.is_tamer())
                })
                .collect(),
            Self::PlaceThisHandUnder { candidates, .. } => candidates(ctx),
            Self::SuspendField { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| can_pay_suspend_for_ctx(ctx, iid))
                .collect(),
            Self::ReturnFieldToHand { candidates, .. }
            | Self::ReturnFieldToDeckBottom { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.instance(iid).is_some() && Self::returnable(ctx, iid))
                .collect(),
            Self::FieldToSecurity { host, .. } => host
                .candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .live_top(ctx.registry.raw(), iid)
                        .is_some_and(|d| d.is_digimon() || d.is_tamer())
                        && Self::returnable(ctx, iid)
                })
                .collect(),
            Self::DeleteField { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .live_top(ctx.registry.raw(), iid)
                        .is_some_and(|d| d.is_digimon() || d.is_tamer())
                        && Self::deletable(ctx, iid)
                })
                .collect(),
            Self::TrashBattleOptions { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| ctx.game.is_battle_option(ctx.registry.raw(), iid))
                .collect(),
            Self::PlaceSelfUnderDigimon { accept, .. } => {
                let Some(source) = ctx.self_iid.clone() else {
                    return Vec::new();
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(source)))
                    .into_iter()
                    .filter(|iid| {
                        ctx.game
                            .live_top(ctx.registry.raw(), iid)
                            .is_some_and(|d| accept(&d))
                    })
                    .collect()
            }
            Self::PlaceFieldUnderSelf { candidates, .. } => candidates(ctx)
                .into_iter()
                .filter(|iid| {
                    Some(iid.clone()) != ctx.self_iid.clone()
                        && Self::movable(ctx, iid)
                        && ctx
                            .game
                            .live_top(ctx.registry.raw(), iid)
                            .is_some_and(|d| d.is_digimon() || d.is_tamer())
                })
                .collect(),
            Self::AddOwnSecurityTopToHand
            | Self::AddOwnSecurityEndToHand { .. }
            | Self::TrashOwnTamerStored { .. }
            | Self::PlaceOwnHandFacedownUnder { .. }
            | Self::PlaceOwnTrashFacedownUnderSelf { .. }
            | Self::PlaceOwnDeckTopFacedownUnderSelf
            | Self::PlaceOwnHandUnderSelf { .. }
            | Self::ReturnTrashToDeck { .. }
            | Self::ReturnThisTrashToDeck { .. }
            | Self::TrashHand { .. }
            | Self::TrashOwnSecurityEnd { .. }
            | Self::TrashOwnDeckTop { .. }
            | Self::TrashSecurityTop { .. }
            | Self::PayMemory { .. }
            | Self::TrashBottomFacedown { .. }
            | Self::TrashSelfDigivolution { .. }
            | Self::DigiBurst { .. }
            | Self::DigiBurstUpTo { .. }
            | Self::DeleteSelf
            | Self::SuspendSelf
            | Self::UnsuspendSelf
            | Self::ReturnSelfToHand
            | Self::ReturnSelfToDeckBottom
            | Self::TrashSelfOption
            | Self::PlaceUnderTamerCard { .. }
            | Self::PlaceHandOptionInBattle { .. }
            | Self::PlaceOptionInBattle { .. }
            | Self::PlaceSelfDigivolutionUnderTamer { .. }
            | Self::PlaceAllSelfDigivolutionUnderTamer { .. }
            | Self::UnsuspendTogether { .. } => Vec::new(),
        };
        candidates
            .into_iter()
            .filter(|iid| matches!(self, Self::TrashLinks { .. }) || Self::affected(ctx, iid))
            .collect()
    }

    fn available(&self, ctx: &Ctx) -> bool {
        match self {
            Self::PlaceDistinctColorFieldUnder { .. } => !self.candidates(ctx).is_empty(),
            Self::StageDistinctFieldOrTrash { accept, max, .. } => {
                *max > 0
                    && (ctx.game.battle(ctx.controller).any(|inst| {
                        Self::affected(ctx, &inst.iid())
                            && ctx
                                .game
                                .live_top(ctx.registry.raw(), &inst.iid())
                                .is_some_and(|d| accept(&d.into_card()))
                    }) || ctx.game.trash(ctx.controller).iter().any(|id| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|d| accept(&LiveCard::loose(d)))
                    }))
            }
            Self::StageDistinctFaceUpSecurity { accept, .. } => {
                ctx.game.security_face_up(ctx.controller).any(|(_, id)| {
                    ctx.registry
                        .raw()
                        .get(id)
                        .is_some_and(|card| (accept)(LiveCard::loose(card)))
                })
            }

            Self::TrashUnderSlots {
                candidates, count, ..
            } => {
                *count > 0
                    && candidates(ctx)
                        .into_iter()
                        .filter(|(host, position)| {
                            payable_under_positions(ctx, host).contains(position)
                        })
                        .fold(Vec::new(), |mut unique, slot| {
                            if !unique.contains(&slot) {
                                unique.push(slot);
                            }
                            unique
                        })
                        .len()
                        >= usize::from(*count)
            }

            Self::TrashThisSecurity => ctx
                .security_slot()
                .is_some_and(|(player, index)| index < ctx.game.security_available_len(player)),
            Self::PlaceLinkUnderThis => ctx
                .self_iid
                .clone()
                .and_then(|iid| ctx.game.instance(&iid))
                .is_some_and(|inst| inst.link_len() > 0 && Self::affected(ctx, &inst.iid())),
            Self::StagePlayFieldUnder { .. } | Self::PlaceFieldUnderField { .. } => {
                !self.candidates(ctx).is_empty()
            }

            Self::ReturnOwnSecurityTopToDeckBottom => {
                ctx.game.security_available_len(ctx.controller) > 0
            }
            Self::ReturnTrashesToDeckBottom { accept, count, .. } => {
                *count > 0 && mixed::trash_cards(ctx, *accept).len() >= usize::from(*count)
            }
            Self::PlaceBattleLinkTrashUnder {
                accept,
                count,
                host,
                ..
            } => mixed::under_available(ctx, *accept, *count, host),
            Self::TrashOwnSecurityBottom => ctx.game.security_available_len(ctx.controller) > 0,
            Self::TrashBottomDigivolution { .. } => !self.candidates(ctx).is_empty(),

            Self::MoveThisBreedingToBattle => ctx.self_iid.clone().is_some_and(|iid| {
                ctx.instance_key(&iid).is_some_and(|iid| {
                    crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw())
                        .breeding_can_move(iid)
                })
            }),
            Self::DeleteBreeding { .. } => !self.candidates(ctx).is_empty(),

            Self::TrashSameLevelPair { .. } => !self.candidates(ctx).is_empty(),

            Self::Digivolve { .. } => !self.candidates(ctx).is_empty(),

            Self::PlaceHandOptionInBattle { .. } => !self.hand_option_candidates(ctx).is_empty(),
            Self::PlaceOptionInBattle { .. } => !self.option_placement_candidates(ctx).is_empty(),
            Self::TrashBattleOptions { count, .. } => {
                *count > 0 && self.candidates(ctx).len() >= usize::from(*count)
            }

            Self::ReturnOpponentTrashByLevels { levels, .. } => levels.available(ctx),

            Self::PlayUnderDigimonFree { .. } | Self::PlayUnderTamerFree { .. } => {
                !self.under_play_locations(ctx).is_empty()
            }

            Self::PlayHandFree { .. } => !self.hand_play_candidates(ctx).is_empty(),

            Self::PlayOwnTrashToBreedingFree(card) => {
                ctx.game.breeding(ctx.controller).next().is_none()
                    && !card.play_candidates(ctx).is_empty()
            }

            Self::PlaceDigivolutionOnSecurity { .. } => {
                ctx.game.no_effect_security_adds_for() != Some(ctx.controller)
                    && !self.candidates(ctx).is_empty()
            }

            Self::RevealHandToDeckBottom { accept, count, .. } => {
                count.minimum() > 0
                    && ctx
                        .game
                        .own_hand()
                        .iter()
                        .filter(|id| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                        .count()
                        >= usize::from(count.minimum())
            }

            Self::ReturnTopToHand { .. } | Self::TrashFieldTop { .. } => {
                !self.candidates(ctx).is_empty()
            }
            Self::AttackWithSelf => ctx
                .self_iid
                .clone()
                .is_some_and(|iid| ctx.can_effect_attack(&iid, OptionalAttackScope::Any)),
            Self::PayMemoryUpTo { max, .. } => *max > 0 && ctx.memory_for(ctx.controller) > -10,
            Self::SuspendCards { count, .. } => {
                count.minimum() > 0 && self.candidates(ctx).len() >= usize::from(count.minimum())
            }
            Self::TrashMostSecurityTop { .. } => {
                let own = ctx.game.security_len(ctx.controller);
                let opponent = ctx.game.security_len(1 - ctx.controller);
                match own.cmp(&opponent) {
                    std::cmp::Ordering::Greater => {
                        ctx.game.security_available_len(ctx.controller) > 0
                    }
                    std::cmp::Ordering::Less => {
                        ctx.game.security_available_len(1 - ctx.controller) > 0
                    }
                    std::cmp::Ordering::Equal => {
                        ctx.game
                            .security_available_len(ctx.controller)
                            .max(ctx.game.security_available_len(1 - ctx.controller))
                            > 0
                    }
                }
            }
            Self::ReturnDigiEggs { count, .. } => {
                *count > 0 && self.egg_return_candidates(ctx).len() >= usize::from(*count)
            }
            Self::TrashOwnSecurityToLimit { keep, .. } => {
                ctx.game.security_len(ctx.controller) > usize::from(*keep)
                    && ctx.game.security_available_len(ctx.controller) > 0
            }
            Self::PlaceOwnCardOnSecurity {
                sources, accept, ..
            } => {
                ctx.game.no_effect_security_adds_for() != Some(ctx.controller)
                    && sources.cards(ctx).any(|(_, _, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
            }
            Self::FlipOwnSecurityFaceDown => {
                ctx.game.security_face_up(ctx.controller).next().is_some()
            }
            Self::ReturnDigivolutionToDeck { .. } => !self.candidates(ctx).is_empty(),
            Self::RevealHand { accept, .. } => ctx.game.own_hand().iter().any(|card| {
                ctx.registry
                    .raw()
                    .get(card)
                    .is_some_and(|d| accept(ctx, LiveCard::loose(d)))
            }),
            Self::ReturnOpponentHandToLimit { keep } => {
                ctx.game.hand_len(1 - ctx.controller) > usize::from(*keep)
            }
            Self::TrashBreeding { .. } => !self.candidates(ctx).is_empty(),
            Self::MoveOwnBreedingToBattle => {
                crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw())
                    .breeding_move_candidate(ctx.controller)
                    .is_some()
            }
            Self::DeleteTogether { count, .. } => {
                *count > 0 && self.candidates(ctx).len() >= usize::from(*count)
            }
            Self::ReturnOwnHandOrTrashToDeckTop { accept, count, .. } => {
                *count > 0
                    && CostCardSources::HandOrTrash
                        .cards(ctx)
                        .filter(|(_, _, card)| {
                            ctx.registry
                                .raw()
                                .get(card)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                        .count()
                        >= usize::from(*count)
            }
            Self::ReturnCardSetToDeck { sources, cards, .. } => {
                !cards.is_empty()
                    && crate::decision::can_assign_distinct(
                        &Self::card_set_roles(ctx, sources, cards),
                        &mut Vec::new(),
                    )
            }
            Self::TrashOwnCard {
                sources, accept, ..
            } => sources
                .candidates(ctx, *accept)
                .iter()
                .any(|source| match source.clone() {
                    SelectionSource::Under { host, position } => {
                        Self::under_cost_open(ctx, host, position)
                    }
                    SelectionSource::Hand(_) | SelectionSource::Link { .. } => true,
                    SelectionSource::Trash(_) => false,
                }),
            Self::TrashMatchingDigivolution { count, .. } => {
                let minimum = usize::from(count.minimum());
                minimum > 0
                    && self
                        .under_trash_candidates(ctx)
                        .iter()
                        .filter(|&&(ref host, position)| {
                            Self::under_cost_open(ctx, host.clone(), position)
                        })
                        .count()
                        >= minimum
            }
            Self::FieldTopToSecurity { .. } => {
                ctx.game.no_effect_security_adds_for() != Some(ctx.controller)
                    && !self.candidates(ctx).is_empty()
            }
            Self::FieldToSecurity { .. } => {
                ctx.game.no_effect_security_adds_for() != Some(ctx.controller)
                    && !self.candidates(ctx).is_empty()
            }
            Self::PlaceOwnTrashPairUnder {
                first,
                second,
                include_self,
                ..
            } => {
                let left = first.candidates(ctx);
                let right = second.candidates(ctx);
                !self.candidates(ctx).is_empty()
                    && (!*include_self
                        || ctx.self_iid.clone().is_some_and(|iid| {
                            ctx.game.instance(&iid).is_some() && Self::movable(ctx, &iid)
                        }))
                    && left.iter().any(|i| right.iter().any(|j| i != j))
            }
            Self::CycleTopToBottom { .. } => !self.candidates(ctx).is_empty(),
            Self::AddOwnSecurityTopToHand | Self::AddOwnSecurityEndToHand { .. } => {
                ctx.game.security_available_len(ctx.controller) > 0
            }
            Self::TrashOwnTamerStored { count } => {
                *count > 0
                    && Self::stored_tamers(ctx)
                        .iter()
                        .map(|(_, n)| n)
                        .sum::<usize>()
                        >= usize::from(*count)
            }
            Self::PlaceOwnCardsUnder {
                sources,
                accept,
                count,
                distinct_numbers,
                ..
            } => {
                let cards = sources.cards(ctx, *accept);
                let mut conflicts = Vec::new();
                if *distinct_numbers {
                    for (i, a) in cards.iter().enumerate() {
                        for (j, b) in cards.iter().enumerate().skip(i + 1) {
                            if ctx.registry.raw().same_card_number(&a.card, &b.card) {
                                conflicts.push([i, j]);
                            }
                        }
                    }
                }
                let available = crate::MaterialConstraints {
                    eligible: vec![vec![0]; cards.len()],
                    capacities: vec![usize::from(count.maximum())],
                    wildcards: Vec::new(),
                    conflicts,
                    limits: Vec::new(),
                }
                .complete_selection(&[], usize::from(count.minimum()))
                .is_some();
                count.minimum() > 0 && !self.candidates(ctx).is_empty() && available
            }
            Self::DeleteSelf => ctx
                .self_iid
                .clone()
                .is_some_and(|iid| ctx.game.instance(&iid).is_some() && Self::deletable(ctx, &iid)),
            Self::TrashOwnSecurityEnd { .. } => ctx.game.security_available_len(ctx.controller) > 0,
            Self::PlaceOwnSecurityTopFacedownUnderTamer { .. } => {
                ctx.game.security_available_len(ctx.controller) > 0
                    && !self.candidates(ctx).is_empty()
            }
            Self::PlaceOwnCardUnderTamer { accept, cards, .. } => {
                !self.candidates(ctx).is_empty()
                    && cards.sources().cards(ctx).any(|(_, _, id)| {
                        accept.is_none_or(|accept| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                    })
            }
            Self::PlaceThisFacedownUnderTamer { .. } => {
                !self.candidates(ctx).is_empty()
                    && ctx
                        .self_iid
                        .clone()
                        .is_some_and(|iid| ctx.game.battle(ctx.controller).any(|i| i.iid() == iid))
            }
            Self::PlaceOwnDeckTopFacedownUnderSelf => {
                ctx.game.deck_len(ctx.controller) > 0
                    && ctx.self_iid.clone().is_some_and(|iid| {
                        ctx.game.instance(&iid).is_some() && Self::affected(ctx, &iid)
                    })
            }
            Self::ReturnDigivolution { .. } => !self.candidates(ctx).is_empty(),
            Self::LinkHandOrSelfDigivolutionFree { .. } => !self.link_candidates(ctx).is_empty(),
            Self::PlaceOwnHandFacedownUnder { host, .. } => {
                !host.candidates(ctx).is_empty() && !ctx.game.own_hand().is_empty()
            }
            Self::PlaceOwnTrashFacedownUnderSelf { accept, count, .. } => {
                *count > 0
                    && ctx.self_iid.clone().is_some_and(|iid| {
                        ctx.game.instance(&iid).is_some() && Self::affected(ctx, &iid)
                    })
                    && ctx
                        .game
                        .trash(ctx.controller)
                        .iter()
                        .filter(|id| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                        .count()
                        >= usize::from(*count)
            }
            Self::PlaceOwnHandUnderSelf { accept, .. } => {
                ctx.self_iid.clone().is_some_and(|iid| {
                    ctx.game.instance(&iid).is_some() && Self::affected(ctx, &iid)
                }) && ctx.game.own_hand().iter().any(|id| {
                    ctx.registry
                        .raw()
                        .get(id)
                        .is_some_and(|card| (accept)(LiveCard::loose(card)))
                })
            }
            Self::PlaceOwnTrashUnder { accept, count, .. } => {
                !self.candidates(ctx).is_empty()
                    && count.minimum() > 0
                    && ctx
                        .game
                        .trash(ctx.controller)
                        .iter()
                        .filter(|id| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                        .count()
                        >= usize::from(count.minimum())
            }
            Self::ReturnTrashToDeck {
                opponent,
                accept,
                count,
                ..
            } => {
                count.minimum() > 0
                    && ctx
                        .game
                        .trash(if *opponent {
                            1 - ctx.controller
                        } else {
                            ctx.controller
                        })
                        .iter()
                        .filter(|id| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                        .count()
                        >= usize::from(count.minimum())
            }
            Self::PlaceThisTrashUnder { .. } => {
                ctx.source_trash_index().is_some() && !self.candidates(ctx).is_empty()
            }
            Self::ReturnThisTrashToDeck { .. } => ctx.source_trash_index().is_some(),
            Self::TrashHand { accept, count, .. } => {
                count.minimum() > 0
                    && ctx
                        .game
                        .own_hand()
                        .iter()
                        .filter(|id| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|d| accept(ctx, LiveCard::loose(d)))
                        })
                        .count()
                        >= usize::from(count.minimum())
            }
            Self::TrashOwnDeckTop { count } => {
                *count > 0 && ctx.game.deck_len(ctx.controller) >= usize::from(*count)
            }
            Self::TrashSecurityTop { opponent, count } => {
                *count > 0
                    && ctx.game.security_available_len(if *opponent {
                        1 - ctx.controller
                    } else {
                        ctx.controller
                    }) >= usize::from(*count)
            }
            Self::PayMemory { amount } => {
                // §4-2-2 / §15-7-4: the whole cost must fit before it can be chosen.
                i32::from(*amount) <= ctx.memory_for(ctx.controller) + 10
            }
            Self::PlaceThisHandUnder { .. } => {
                ctx.activating_hand_idx().is_some() && !self.candidates(ctx).is_empty()
            }
            Self::UnsuspendTogether { subjects } => {
                !subjects.is_empty()
                    && crate::decision::can_assign_distinct(
                        &subjects
                            .iter()
                            .map(|subject| Self::unsuspend_candidates(ctx, subject))
                            .collect::<Vec<_>>(),
                        &mut Vec::new(),
                    )
            }
            Self::SuspendSelf => ctx
                .self_iid
                .clone()
                .is_some_and(|me| can_pay_suspend_for_ctx(ctx, &me)),
            Self::UnsuspendSelf => ctx.self_iid.clone().is_some_and(|me| {
                ctx.game.instance(&me).is_some_and(|i| i.suspended())
                    && !ctx.restricted(&me, Restriction::Unsuspend)
                    && Self::affected(ctx, &me)
            }),
            Self::ReturnSelfToHand | Self::ReturnSelfToDeckBottom => {
                ctx.self_iid.clone().is_some_and(|iid| {
                    ctx.game.instance(&iid).is_some() && Self::returnable(ctx, &iid)
                })
            }
            Self::TrashSelfOption => ctx
                .self_iid
                .clone()
                .is_some_and(|iid| ctx.game.is_battle_option(ctx.registry.raw(), &iid)),
            Self::PlaceUnderTamerCard { .. } => !self.under_tamer_locations(ctx).is_empty(),
            Self::PlaceSelfDigivolutionUnderTamer {
                count, host_prompt, ..
            } => {
                *count > 0
                    && self.self_digivolution_tamer_sources(ctx).len() >= usize::from(*count)
                    && CostPlacementHost::OwnTamer(host_prompt)
                        .candidates(ctx)
                        .into_iter()
                        .any(|destination| Some(destination) != ctx.self_iid)
            }
            Self::PlaceAllSelfDigivolutionUnderTamer { prompt } => {
                ctx.self_iid.clone().is_some_and(|me| {
                    Self::affected(ctx, &me)
                        && ctx
                            .game
                            .instance(&me)
                            .is_some_and(|inst| inst.digivolution_len() > 0)
                }) && !CostPlacementHost::OwnTamer(prompt)
                    .candidates(ctx)
                    .is_empty()
            }
            Self::TrashLinks { count, .. } => *count > 0 && !self.candidates(ctx).is_empty(),
            Self::TrashBottomFacedown { host, count } => {
                *count > 0
                    && host.candidates(ctx).into_iter().any(|iid| {
                        ctx.game
                            .instance(&iid)
                            .is_some_and(|i| i.face_down_under_count() >= usize::from(*count))
                    })
            }
            Self::TrashSelfDigivolution { count, .. } => {
                *count > 0
                    && ctx.self_iid.clone().is_some_and(|iid| {
                        payable_under_positions(ctx, &iid).len() >= usize::from(*count)
                    })
            }
            Self::DigiBurstUpTo { count, .. } => {
                *count > 0
                    && ctx
                        .self_iid
                        .clone()
                        .is_some_and(|me| !payable_under_positions(ctx, &me).is_empty())
            }
            Self::DigiBurst { count, .. } => {
                *count > 0
                    && ctx.self_iid.clone().is_some_and(|me| {
                        payable_under_positions(ctx, &me).len() >= usize::from(*count)
                    })
            }
            Self::PlaceSelfUnderDigimon { .. } => {
                ctx.self_iid.clone().is_some_and(|iid| {
                    ctx.game.instance(&iid).is_some() && Self::movable(ctx, &iid)
                }) && !self.candidates(ctx).is_empty()
            }
            Self::PlaceFieldUnderSelf { .. } => {
                ctx.self_iid.clone().is_some() && !self.candidates(ctx).is_empty()
            }
            Self::DeleteField { .. }
            | Self::SuspendField { .. }
            | Self::ReturnFieldToHand { .. }
            | Self::ReturnFieldToDeckBottom { .. } => !self.candidates(ctx).is_empty(),
        }
    }

    fn select(&self, ctx: &Ctx) -> Result<Option<Vec<Op>>, NeedDecision> {
        if let Self::DigiBurst {
            count,
            may_decline: true,
        } = self
        {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Some(vec![]));
            };
            let cards = ctx.choose_under_trash_cost_prompt(
                &host,
                *count,
                true,
                &crate::ctx::DIGIBURST_TRASH_PICK,
            )?;
            return Ok((cards.len() == usize::from(*count)).then(|| {
                vec![Op::TrashChosenDigivolution {
                    iid: host,
                    count: Declared::Fixed(*count),
                    digiburst: true,
                    selected: Some(cards),
                }]
            }));
        }
        let ops = self.select_ops(ctx)?;
        if ops.is_empty()
            && matches!(
                self,
                Self::PlaceDistinctColorFieldUnder { .. }
                    | Self::PlaceDigivolutionOnSecurity {
                        count: CostCardCount::UpTo(_) | CostCardCount::OptionalExact(_),
                        ..
                    }
                    | Self::ReturnDigivolutionToDeck {
                        count: CostCardCount::UpTo(_) | CostCardCount::OptionalExact(_),
                        ..
                    }
                    | Self::RevealHandToDeckBottom {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::StageDistinctFieldOrTrash { .. }
                    | Self::PayMemoryUpTo { .. }
                    | Self::SuspendCards {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::TrashOwnSecurityEnd {
                        may_decline: true,
                        ..
                    }
                    | Self::TrashOwnSecurityToLimit { .. }
                    | Self::TrashMostSecurityTop {
                        may_decline: true,
                        ..
                    }
                    | Self::TrashMatchingDigivolution {
                        count: CostCardCount::OptionalExact(_),
                        ..
                    }
                    | Self::ReturnTrashToDeck {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::TrashHand {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::PlaceOwnTrashUnder {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::PlaceOwnCardsUnder {
                        count: CostCardCount::OptionalExact(_) | CostCardCount::UpTo(_),
                        ..
                    }
                    | Self::DeleteField {
                        may_decline: true,
                        ..
                    }
                    | Self::ReturnFieldToDeckBottom {
                        may_decline: true,
                        ..
                    }
                    | Self::SuspendField {
                        may_decline: true,
                        ..
                    }
            )
        {
            Ok(None)
        } else {
            Ok(Some(ops))
        }
    }

    fn select_ops(&self, ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
        let result = self.select_ops_inner(ctx);
        if matches!(
            self,
            Self::ReturnDigivolutionToDeck { .. }
                | Self::ReturnTrashToDeck { .. }
                | Self::ReturnCardSetToDeck { .. }
                | Self::ReturnOpponentTrashByLevels { .. }
                | Self::ReturnOwnHandOrTrashToDeckTop { .. }
                | Self::ReturnDigiEggs { .. }
                | Self::RevealHandToDeckBottom { .. }
                | Self::PlaceOwnTrashUnder { .. }
                | Self::PlaceThisTrashUnder { .. }
                | Self::PlaceOwnCardsUnder { .. }
                | Self::PlaceOwnTrashFacedownUnderSelf { .. }
                | Self::PlaceDigivolutionOnSecurity { .. }
                | Self::StageDistinctFaceUpSecurity { .. }
                | Self::StageDistinctFieldOrTrash { .. }
                | Self::PlaceSelfDigivolutionUnderTamer { .. }
                | Self::PlaceAllSelfDigivolutionUnderTamer { .. }
        ) {
            let excluded = if matches!(self, Self::StageDistinctFieldOrTrash { .. }) {
                &[][..]
            } else {
                &[CardZone::Battle][..]
            };
            ctx.for_ordered_placement(result, excluded)
        } else {
            result
        }
    }

    fn select_ops_inner(&self, ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
        match self {
            Self::PlaceDistinctColorFieldUnder {
                host,
                candidates,
                max,
                prompt,
            } => {
                let hosts: Vec<_> = self
                    .candidates(ctx)
                    .into_iter()
                    .filter_map(|iid| ctx.iid_top_card(&iid).map(|card| (iid, card)))
                    .collect();
                let sources: Vec<_> = candidates(ctx)
                    .into_iter()
                    .filter(|iid| Self::movable(ctx, iid))
                    .filter_map(|iid| ctx.iid_top_card(&iid).map(|card| (iid, card)))
                    .collect();
                let colors = [
                    Color::Red,
                    Color::Blue,
                    Color::Yellow,
                    Color::Green,
                    Color::Black,
                    Color::Purple,
                    Color::White,
                ];
                let mut eligible: Vec<_> = sources
                    .iter()
                    .map(|(iid, _)| {
                        let live = ctx.game.effective_colors(ctx.registry.raw(), iid);
                        colors
                            .iter()
                            .enumerate()
                            .filter_map(|(role, color)| live.contains(color).then_some(role))
                            .collect()
                    })
                    .collect();
                eligible.extend(hosts.iter().map(|_| vec![colors.len()]));
                let offset = sources.len();
                let conflicts = sources
                    .iter()
                    .enumerate()
                    .flat_map(|(i, (source, _))| {
                        hosts
                            .iter()
                            .enumerate()
                            .filter(move |(_, (host, _))| host == source)
                            .map(move |(j, _)| [i, offset + j])
                    })
                    .collect();
                let mut requirements: Vec<_> = colors
                    .iter()
                    .map(|&color| {
                        GroupLabel::Text(PromptText::new(
                            color_word(color, 0),
                            color_word(color, 1),
                            color_word(color, 2),
                            color_word(color, 3),
                        ))
                    })
                    .collect();
                requirements.push(GroupLabel::Text(
                    host.prompt().unwrap_or(prompt).text().clone(),
                ));
                let chosen = ctx.pick_materials_prompt(
                    sources
                        .iter()
                        .chain(&hosts)
                        .map(|(_, card)| card.clone())
                        .collect(),
                    vec![CardZone::Battle; sources.len() + hosts.len()],
                    sources
                        .iter()
                        .chain(&hosts)
                        .map(|(iid, _)| {
                            Some(PickLocation {
                                iid: iid.clone(),
                                position: None,
                            })
                        })
                        .collect(),
                    requirements,
                    MaterialConstraints {
                        eligible,
                        capacities: vec![1; colors.len() + 1],
                        wildcards: Vec::new(),
                        conflicts,
                        limits: vec![
                            MaterialLimit {
                                min: 0,
                                indices: (0..offset).collect(),
                                max: usize::from(*max),
                            },
                            MaterialLimit {
                                min: 1,
                                indices: (offset..offset + hosts.len()).collect(),
                                max: 1,
                            },
                        ],
                    },
                    1,
                    true,
                    prompt,
                )?;
                let Some(host) = chosen.iter().find_map(|index| {
                    index
                        .checked_sub(offset)
                        .and_then(|index| hosts.get(index))
                        .map(|(iid, _)| iid.clone())
                }) else {
                    return Ok(vec![]);
                };
                Ok(Simultaneous::PlaceUnder {
                    targets: chosen
                        .into_iter()
                        .filter_map(|index| sources.get(index).map(|(iid, _)| iid.clone()))
                        .collect(),
                    host,
                }
                .into_ops())
            }

            Self::StageDistinctFieldOrTrash {
                accept,
                max,
                prompt,
            } => {
                let p = ctx.controller;
                let mut sources = Vec::new();
                let mut options = Vec::new();
                let mut zones = Vec::new();
                let mut keys = Vec::new();
                let mut locations = Vec::new();
                for inst in ctx.game.battle(p) {
                    let iid = inst.iid();
                    let Some(def) = ctx
                        .game
                        .live_top(ctx.registry.raw(), &iid)
                        .map(|d| d.into_card())
                    else {
                        continue;
                    };
                    let Some(name) = ctx
                        .game
                        .effective_names(ctx.registry.raw(), &iid)
                        .first()
                        .copied()
                    else {
                        continue;
                    };
                    if Self::affected(ctx, &iid)
                        && accept(&def)
                        && let Some(card) = ctx.iid_top_card(&iid)
                    {
                        sources.push(PlayStageSource::Battle(iid.clone()));
                        options.push(card);
                        zones.push(CardZone::Battle);
                        locations.push(Some(PickLocation {
                            iid,
                            position: None,
                        }));
                        keys.push(crate::card_def::name_identity_key(
                            name,
                            crate::in_collision_family(&def),
                        ));
                    }
                }
                for (index, card) in ctx.game.trash(p).iter().enumerate() {
                    let Some(def) = ctx.registry.raw().get(card) else {
                        continue;
                    };
                    if accept(&LiveCard::loose(def)) {
                        sources.push(PlayStageSource::Trash(index));
                        options.push(card.clone());
                        zones.push(CardZone::Trash);
                        locations.push(None);
                        keys.push(crate::card_def::name_identity_key(
                            def.name,
                            crate::in_collision_family(def),
                        ));
                    }
                }
                let selected = ctx
                    .pick_from_cards_keyed_count(
                        options,
                        (0, *max),
                        false,
                        zones,
                        Some(prompt.text().clone()),
                        keys,
                    )
                    .map_err(|mut needed| {
                        if let DecisionKind::ChooseCards {
                            locations: shown, ..
                        } = &mut needed.0.kind
                        {
                            *shown = ctx.wire_locations(locations);
                        }
                        needed
                    })?;
                let chosen: Vec<_> = selected
                    .into_iter()
                    .filter_map(|index| sources.get(index).cloned())
                    .collect();

                Ok(if chosen.is_empty() {
                    vec![]
                } else {
                    Simultaneous::StagePlayCardsUnder {
                        order: PlacementOrder::Selected,
                        player: p,
                        cards: chosen,
                    }
                    .into_ops()
                })
            }
            Self::StageDistinctFaceUpSecurity {
                accept,
                prompt,
                group,
            } => {
                let candidates: Vec<_> = ctx
                    .game
                    .security_face_up(ctx.controller)
                    .filter_map(|(index, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .filter(|d| accept(LiveCard::loose(d)))
                            .map(|_| (index, id.clone()))
                    })
                    .collect();
                let indices = ctx.choose_one_per_printed_name(
                    &candidates,
                    CardZone::Security,
                    prompt,
                    group,
                )?;
                Ok(vec![Op::StagePlaySecurityCardsUnder {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    indices,
                }])
            }

            Self::TrashUnderSlots {
                candidates,
                count,
                prompt,
            } => {
                let cards = ctx.choose_under_trash_locations_prompt(
                    &candidates(ctx),
                    (*count, *count),
                    prompt,
                )?;
                Ok(Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                    cards,
                    count: Some(Declared::Fixed(*count)),
                })
                .into_ops())
            }

            Self::TrashThisSecurity => Ok(ctx
                .security_slot()
                .map(|(player, index)| Op::TrashThisSecurityCardAt { player, index })
                .into_iter()
                .collect()),
            Self::PlaceLinkUnderThis => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::PlaceLinkCardUnder { iid, picked: true })
                .into_iter()
                .collect()),
            Self::StagePlayFieldUnder { prompt, .. } => Ok(ctx
                .pick_from_iids_prompt(self.candidates(ctx), 1, 1, prompt)?
                .first()
                .map(|source| Op::StagePlayBattleCardUnder {
                    source: source.clone(),
                })
                .into_iter()
                .collect()),
            Self::PlaceFieldUnderField {
                source,
                destination,
            } => {
                let sources = self.candidates(ctx);
                let hosts = destination.candidates(ctx);
                let Some(prompt) = source.prompt().or_else(|| destination.prompt()) else {
                    return Ok(sources
                        .first()
                        .cloned()
                        .zip(hosts.first().cloned())
                        .filter(|(source, host)| source != host)
                        .map(|(source, host)| Op::PlaceUnderAsDigivolution { source, host })
                        .into_iter()
                        .collect());
                };
                let source_cards: Vec<_> = sources
                    .iter()
                    .cloned()
                    .filter_map(|iid| ctx.iid_top_card(&iid).map(|card| (iid, card)))
                    .collect();
                let pairs = source_cards
                    .iter()
                    .enumerate()
                    .flat_map(|(index, (iid, _))| {
                        hosts
                            .iter()
                            .filter(move |&host| host != iid)
                            .cloned()
                            .map(move |host| (index, host))
                    })
                    .collect::<Vec<_>>();
                let selected = ctx
                    .pick_card_host_pair_prompt(
                        source_cards.iter().map(|(_, card)| card.clone()).collect(),
                        CardZone::Battle,
                        &pairs,
                        source.prompt().unwrap_or(prompt),
                        destination.prompt().unwrap_or(prompt),
                    )
                    .map_err(|mut needed| {
                        if let DecisionKind::ChooseGrouped { locations, .. } = &mut needed.0.kind {
                            for (location, wire) in locations.iter_mut().zip(
                                ctx.wire_locations(
                                    source_cards
                                        .iter()
                                        .map(|(iid, _)| {
                                            Some(PickLocation {
                                                iid: iid.clone(),
                                                position: None,
                                            })
                                        })
                                        .collect(),
                                ),
                            ) {
                                *location = wire;
                            }
                        }
                        needed
                    })?;
                Ok(selected
                    .and_then(|(index, host)| {
                        source_cards
                            .get(index)
                            .map(|(source, _)| Op::PlaceUnderAsDigivolution {
                                source: source.clone(),
                                host,
                            })
                    })
                    .into_iter()
                    .collect())
            }

            Self::TrashOwnSecurityBottom => Ok(vec![Op::TrashThisSecurityCardAt {
                player: ctx.controller,
                index: 0,
            }]),
            Self::TrashBottomDigivolution {
                host: _,
                minimum,
                prompt,
            } => {
                let mut locations = Vec::new();
                let mut combinations = Vec::new();
                for iid in self.candidates(ctx) {
                    let offset = locations.len();
                    let Some(inst) = ctx.game.instance(&iid) else {
                        continue;
                    };
                    let open = payable_under_positions(ctx, &iid);
                    let Some(&last_required) = open.get(usize::from(*minimum).saturating_sub(1))
                    else {
                        continue;
                    };
                    let length = inst.digivolution_len().min(255);
                    locations.extend((0..length).map(|position| (iid.clone(), position)));
                    combinations.extend(
                        ((last_required + 1)..=length)
                            .map(|count| (offset..offset + count).collect()),
                    );
                }
                let selected = ctx.choose_under_sets_prompt(&locations, combinations, prompt)?;
                let Some(first) = selected.first() else {
                    return Ok(Vec::new());
                };
                Ok(vec![Op::TrashBottomDigivolution {
                    iid: first.host(),
                    count: Declared::AtLeast {
                        min: *minimum,
                        declared: selected.len() as u8,
                    },
                }])
            }

            Self::MoveThisBreedingToBattle => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::MoveBreedingInstanceToBattle { iid })
                .into_iter()
                .collect()),
            Self::DeleteBreeding { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::DeleteBreedingDigimon { iid })
                .into_iter()
                .collect()),

            Self::TrashSameLevelPair { pair_prompt, .. } => {
                let stack_indices = pick_same_level_under_trash_from_hosts(
                    ctx,
                    &self.candidates(ctx),
                    pair_prompt,
                )?;
                let Some(iid) = stack_indices.first().map(|card| card.host()) else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::TrashDigivolutionAt {
                    iid,
                    stack_indices,
                    count: Some(Declared::Fixed(2)),
                }])
            }

            Self::Digivolve {
                host,
                card,
                payment,
            } => {
                let choice = match (host.prompt(), card.prompt()) {
                    (Some(host_prompt), Some(prompt)) => {
                        let pool = card.pool(ctx);
                        let pairs: Vec<_> = self
                            .candidates(ctx)
                            .into_iter()
                            .flat_map(|target| {
                                card.candidates(ctx, target.clone(), (*payment).clone())
                                    .into_iter()
                                    .filter_map(|(zone, index)| {
                                        pool.iter()
                                            .position(|(z, i, _)| *z == zone && *i == index)
                                            .map(|position| (position, target.clone()))
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .collect();
                        ctx.pick_card_host_pair_zones_prompt(
                            pool.iter().map(|(_, _, card)| card.clone()).collect(),
                            pool.iter().map(|(zone, _, _)| *zone).collect(),
                            &pairs,
                            prompt,
                            host_prompt,
                        )?
                        .and_then(|(position, target)| {
                            pool.get(position)
                                .map(|(zone, index, _)| ((*zone, *index), target))
                        })
                    }
                    _ => {
                        let Some(target) = host.select_from(ctx, self.candidates(ctx))? else {
                            return Ok(vec![]);
                        };
                        card.select(ctx, target.clone(), (*payment).clone())?
                            .map(|slot| (slot, target))
                    }
                };
                let Some(((zone, index), target)) = choice else {
                    return Ok(vec![]);
                };
                Ok(vec![match zone {
                    CardZone::Hand => Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target,
                        hand_index: index,
                        payment: (*payment).clone(),
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    _ => Op::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target,
                        trash_index: index,
                        payment: (*payment).clone(),
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                }])
            }

            Self::PlaceHandOptionInBattle { prompt, .. } => {
                let candidates = self.hand_option_candidates(ctx);
                let options = candidates
                    .iter()
                    .map(|&index| ctx.game.own_hand()[index].clone())
                    .collect();
                let Some(hand_index) = ctx
                    .pick_from_cards_prompt(options, 1, 1, prompt)?
                    .first()
                    .and_then(|&index| candidates.get(index))
                    .copied()
                else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::PlaceOptionFromHandInBattle {
                    player: ctx.controller,
                    hand_index,
                }])
            }
            Self::PlaceOptionInBattle { prompt, .. } => {
                let candidates = self.option_placement_candidates(ctx);
                let options = candidates.iter().map(|(_, _, card)| card.clone()).collect();
                let zones = candidates.iter().map(|(zone, _, _)| *zone).collect();
                let Some((zone, index, _)) = ctx
                    .pick_from_cards_zoned_prompt(options, zones, 1, 1, prompt)?
                    .first()
                    .and_then(|&index| candidates.get(index))
                else {
                    return Ok(Vec::new());
                };
                let op = match zone {
                    CardZone::Hand => Op::PlaceOptionFromHandInBattle {
                        player: ctx.controller,
                        hand_index: *index,
                    },
                    CardZone::Trash => Op::PlaceOptionFromTrashInBattle {
                        player: ctx.controller,
                        index: *index,
                    },
                    _ => return Ok(Vec::new()),
                };
                Ok(vec![op])
            }
            Self::TrashBattleOptions { count, prompt, .. } => {
                let targets =
                    ctx.pick_from_iids_prompt(self.candidates(ctx), *count, *count, prompt)?;
                if let [iid] = targets.as_slice() {
                    Ok(vec![Op::TrashOptionInBattle { iid: iid.clone() }])
                } else {
                    Ok(Simultaneous::TrashOptions { targets }.into_ops())
                }
            }

            Self::ReturnOpponentTrashByLevels {
                levels,
                prompt,
                bottom,
            } => Ok(vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                order: PlacementOrder::Selected,
                selections: vec![(1 - ctx.controller, levels.select(ctx, prompt)?)],
                bottom: *bottom,
            })]),

            Self::PlayUnderDigimonFree { prompt, .. } | Self::PlayUnderTamerFree { prompt, .. } => {
                let locations = self.under_play_locations(ctx);
                let selected = ctx.for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(&locations, (1, 1), prompt),
                )?;
                Ok(selected
                    .into_iter()
                    .map(|card| {
                        if matches!(self, Self::PlayUnderTamerFree { .. }) {
                            Op::PlayUnderCardAsTamer {
                                card,
                                payment: Payment::WithoutPaying,
                            }
                        } else if ctx
                            .game
                            .live_top(ctx.registry.raw(), &card.host())
                            .is_some_and(|d| d.is_tamer())
                        {
                            Op::PlayUnderTamerCardAsDigimon { card }
                        } else {
                            Op::PlayUnderCardAsDigimon {
                                card,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                            }
                        }
                    })
                    .collect())
            }

            Self::PlayHandFree { prompt, .. } => self.select_hand_play(ctx, prompt),

            Self::PlayOwnTrashToBreedingFree(card) => Ok(card
                .select(ctx, &card.play_candidates(ctx))?
                .map(|trash_index| Op::PlayTrashCardToBreeding {
                    player: ctx.controller,
                    trash_index,
                    payment: Payment::WithoutPaying,
                })
                .into_iter()
                .collect()),

            Self::PlaceDigivolutionOnSecurity {
                host,
                accept,
                count,
                prompt,
                bottom,
            } => {
                let Some(host) = host.select_from(ctx, self.candidates(ctx))? else {
                    return Ok(vec![]);
                };
                let (min, max) = count.bounds();
                let cards =
                    ctx.choose_under_cards_where_prompt(&host, *accept, min, max, prompt)?;
                if cards.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }

                Ok(Simultaneous::PlaceDigivolutionCardsOnSecurity {
                    order: PlacementOrder::Selected,
                    host,
                    cards,
                    bottom: *bottom,
                }
                .into_ops())
            }

            Self::RevealHandToDeckBottom {
                accept,
                count,
                prompt,
            } => {
                let matching: Vec<_> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let options = matching.iter().map(|(_, id)| (*id).clone()).collect();
                let chosen = count.select(ctx, options, vec![], prompt, false)?;
                if chosen.is_empty() {
                    return Ok(vec![]);
                }
                Ok(vec![Op::PlaceCardsOnDeckBottom {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    cards: chosen
                        .into_iter()
                        .filter_map(|position| {
                            matching
                                .get(position)
                                .map(|(index, _)| (Zone::Hand, *index))
                        })
                        .collect(),
                }])
            }

            Self::AttackWithSelf => Ok(ctx
                .self_iid
                .clone()
                .map(|attacker| Op::ForceAttack {
                    attacker,
                    end_of_turn: true,
                    suspend: true,
                    digimon_only: false,
                })
                .into_iter()
                .collect()),

            Self::ReturnTopToHand { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::ReturnTopOfStackToHand { iid })
                .into_iter()
                .collect()),
            Self::TrashFieldTop { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::TrashTopOfStack { iid })
                .into_iter()
                .collect()),
            Self::PayMemoryUpTo { max, prompt } => {
                let max = i32::from(*max)
                    .min(ctx.memory_for(ctx.controller).saturating_add(10))
                    .max(0);
                let amount = ctx.pick_number_prompt(0, max, NumberSense::Tradeoff, prompt)?;
                Ok(if amount > 0 {
                    vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: -amount,
                    }]
                } else {
                    vec![]
                })
            }
            Self::SuspendCards { count, prompt, .. } => {
                let candidates = self.candidates(ctx);
                let targets = match *count {
                    CostCardCount::Exact(n) => {
                        ctx.pick_from_iids_prompt(candidates, n, n, prompt)?
                    }
                    CostCardCount::OptionalExact(n) => {
                        ctx.pick_from_iids_or_none_prompt(candidates, n, prompt)?
                    }
                    CostCardCount::UpTo(n) => {
                        let max = n.min(candidates.len().min(255) as u8);
                        ctx.pick_from_iids_prompt(candidates, 0, max, prompt)?
                    }
                };
                Ok(if targets.is_empty() {
                    vec![]
                } else {
                    Simultaneous::Suspend { targets }.into_ops()
                })
            }
            Self::TrashMostSecurityTop {
                may_decline,
                prompt,
                own_label,
                opponent_label,
            } => {
                let own = ctx.game.security_len(ctx.controller);
                let opponent = ctx.game.security_len(1 - ctx.controller);
                let player = match own.cmp(&opponent) {
                    std::cmp::Ordering::Greater => ctx.controller,
                    std::cmp::Ordering::Less => 1 - ctx.controller,
                    std::cmp::Ordering::Equal => {
                        let choices: Vec<_> = [
                            (ctx.controller, *own_label),
                            (1 - ctx.controller, *opponent_label),
                        ]
                        .into_iter()
                        .filter(|(player, _)| ctx.game.security_available_len(*player) > 0)
                        .collect();
                        let labels: Vec<_> = choices.iter().map(|(_, label)| *label).collect();
                        if labels.is_empty() {
                            return Ok(vec![]);
                        }
                        let choice = if *may_decline {
                            ctx.pick_optional_mode_prompt(&labels, prompt)?
                        } else {
                            Some(ctx.pick_mode_prompt(&labels, prompt)?)
                        };
                        let Some((player, _)) = choice.and_then(|index| choices.get(index)) else {
                            return Ok(vec![]);
                        };
                        *player
                    }
                };
                Ok(vec![Op::TrashSecurityTop { player, n: 1 }])
            }
            Self::ReturnDigiEggs { count, prompt, .. } => {
                let choices = self.egg_return_candidates(ctx);
                let sources: Vec<_> = ctx
                    .choose_card_sources_prompt(&choices, (*count, *count), prompt)?
                    .into_iter()
                    .filter_map(|source| match source {
                        SelectedSource::Trash(index) => Some(DigiEggReturnSource::Trash(index)),
                        SelectedSource::Under(card) => {
                            Some(DigiEggReturnSource::Digivolution { card })
                        }
                        _ => None,
                    })
                    .collect();
                if sources.len() != usize::from(*count) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::ReturnDigiEggsToBottom {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    sources,
                    count: Declared::Fixed(*count),
                }])
            }
            Self::TrashOwnSecurityToLimit { keep, prompt } => {
                let max = ctx
                    .game
                    .security_len(ctx.controller)
                    .saturating_sub(usize::from(*keep))
                    .min(ctx.game.security_available_len(ctx.controller))
                    .min(usize::from(u8::MAX)) as i32;
                let count = ctx.pick_number_prompt(0, max, NumberSense::Tradeoff, prompt)?;
                Ok(if count > 0 {
                    vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: count as u8,
                    }]
                } else {
                    vec![]
                })
            }
            Self::PlaceOwnCardOnSecurity {
                sources,
                accept,
                prompt,
                top,
                face_up,
            } => {
                let candidates: Vec<_> = sources
                    .cards(ctx)
                    .filter(|(_, _, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let options = candidates.iter().map(|(_, _, id)| (*id).clone()).collect();
                let zones = if !matches!(sources, CostCardSources::Hand) {
                    candidates.iter().map(|(zone, _, _)| *zone).collect()
                } else {
                    Vec::new()
                };
                let picks = CostCardCount::Exact(1).select(ctx, options, zones, prompt, false)?;
                let Some(&(zone, index, _)) =
                    picks.first().and_then(|&position| candidates.get(position))
                else {
                    return Ok(vec![]);
                };
                Ok(vec![match zone {
                    CardZone::Hand => Op::PlaceHandCardOnSecurityTopFacedown {
                        player: ctx.controller,
                        index,
                        bottom: !*top,
                        face_up: *face_up,
                    },
                    CardZone::Trash => Op::ToSecurityFromTrash {
                        player: ctx.controller,
                        index,
                        top: *top,
                        face_up: *face_up,
                    },
                    _ => return Ok(vec![]),
                }])
            }
            Self::FlipOwnSecurityFaceDown => Ok(vec![Op::FlipSecurityFaceDown {
                player: ctx.controller,
            }]),
            Self::ReturnDigivolutionToDeck {
                accept,
                count,
                distinct_names,
                prompt,
                ..
            } => {
                let selected = ctx.choose_under_cards_from_one_host_count_prompt(
                    &self.candidates(ctx),
                    *accept,
                    count.bounds(),
                    *distinct_names,
                    prompt,
                )?;
                let Some(host) = selected.first().map(|card| card.host()) else {
                    return Ok(vec![]);
                };
                if selected.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::ReturnDigivolutionCardsToDeckBottom {
                    order: PlacementOrder::Selected,
                    host,
                    cards: UnderCardSet::Chosen(selected),
                }])
            }
            Self::RevealHand {
                accept,
                then,
                prompt,
            } => {
                let candidates: Vec<_> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| {
                        ctx.registry
                            .raw()
                            .get(card)
                            .is_some_and(|d| accept(ctx, LiveCard::loose(d)))
                    })
                    .collect();
                let options = candidates.iter().map(|(_, card)| (*card).clone()).collect();
                let selected = ctx.pick_from_cards_prompt(options, 1, 1, prompt)?;
                let Some(&(index, _)) = selected.first().and_then(|&i| candidates.get(i)) else {
                    return Ok(vec![]);
                };
                Ok(match then {
                    CostRevealAction::Hold => vec![Op::BeginHandReveal {
                        player: ctx.controller,
                        index,
                    }],
                    CostRevealAction::ReturnToDeckTop => vec![
                        Op::RevealHandCard {
                            player: ctx.controller,
                            index,
                        },
                        Op::ReturnHandToDeckTop {
                            player: ctx.controller,
                            index,
                        },
                    ],
                })
            }
            Self::ReturnOpponentHandToLimit { keep } => {
                Ok(vec![Op::BlindReturnOpponentHandToDeckBottom {
                    chooser: ctx.controller,
                    keep: usize::from(*keep),
                }])
            }
            Self::TrashBreeding { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::TrashBreedingDigimon { iid })
                .into_iter()
                .collect()),
            Self::MoveOwnBreedingToBattle => Ok(vec![Op::MoveBreedingToBattle {
                player: ctx.controller,
            }]),
            Self::DeleteTogether { count, prompt, .. } => {
                let targets =
                    ctx.pick_from_iids_prompt(self.candidates(ctx), *count, *count, prompt)?;
                Ok(if targets.len() == usize::from(*count) {
                    Simultaneous::Delete { targets }.into_ops()
                } else {
                    vec![]
                })
            }
            Self::ReturnOwnHandOrTrashToDeckTop {
                accept,
                count,
                prompt,
            } => {
                let candidates: Vec<_> = CostCardSources::HandOrTrash
                    .cards(ctx)
                    .filter(|(_, _, card)| {
                        ctx.registry
                            .raw()
                            .get(card)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let options = candidates
                    .iter()
                    .map(|(_, _, card)| (*card).clone())
                    .collect();
                let zones = candidates.iter().map(|(zone, _, _)| *zone).collect();
                let selected =
                    CostCardCount::Exact(*count).select(ctx, options, zones, prompt, false)?;
                if selected.len() != usize::from(*count) {
                    return Ok(vec![]);
                }
                let cards = selected
                    .into_iter()
                    .filter_map(|i| candidates.get(i))
                    .map(|(zone, index, _)| match zone {
                        CardZone::Hand => crate::op::DeckReturnSource::RevealedHand(*index),
                        _ => crate::op::DeckReturnSource::Trash(*index),
                    })
                    .collect();
                Ok(Simultaneous::ReturnCardsToDeckTop {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    cards,
                }
                .into_ops())
            }
            Self::ReturnCardSetToDeck {
                sources,
                cards,
                bottom,
            } => Self::select_card_set_return(ctx, sources, cards, *bottom),
            Self::TrashOwnCard {
                sources,
                accept,
                prompt,
            } => {
                let candidates = sources.candidates(ctx, *accept);
                ctx.choose_card_trash_op(&candidates, prompt)
            }
            Self::TrashMatchingDigivolution {
                count,
                prompt,
                auto_all,
                ..
            } => {
                let candidates = self.under_trash_candidates(ctx);
                let minimum = usize::from(count.minimum());
                let requested = match count {
                    CostCardCount::Exact(n)
                    | CostCardCount::OptionalExact(n)
                    | CostCardCount::UpTo(n) => *n,
                };
                let max = requested.min(candidates.len().min(255) as u8);
                let cards = if !ctx.offering_selection()
                    && *auto_all
                    && matches!(count, CostCardCount::Exact(_))
                    && candidates.len() == minimum
                    && candidates
                        .iter()
                        .all(|&(ref h, p)| Self::under_cost_open(ctx, h.clone(), p))
                {
                    candidates
                        .iter()
                        .filter_map(|(host, position)| ctx.selected_under(host, *position))
                        .collect()
                } else {
                    ctx.choose_under_slot_locations_count(
                        &candidates,
                        (minimum as u8, max),
                        matches!(count, CostCardCount::OptionalExact(_)),
                        true,
                        prompt,
                    )?
                };
                if cards.len() < minimum {
                    return Ok(vec![]);
                }
                let selected_count = cards.len().min(usize::from(u8::MAX)) as u8;
                Ok(Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                    cards,
                    count: Some(Declared::Fixed(selected_count)),
                })
                .into_ops())
            }
            Self::ReturnOwnSecurityTopToDeckBottom => Ok(vec![Op::SecurityTopToDeckBottom {
                player: ctx.controller,
            }]),
            Self::ReturnTrashesToDeckBottom {
                accept,
                count,
                prompt,
            } => mixed::select_trashes(ctx, *accept, *count, prompt),
            Self::PlaceBattleLinkTrashUnder {
                accept,
                count,
                host,
                prompt,
            } => mixed::select_under(ctx, *accept, *count, host, prompt),
            Self::FieldTopToSecurity { host, bottom } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::MoveStackTop {
                    iid,
                    count: 1,
                    destination: StackTopDestination::Security { top: !bottom },
                })
                .into_iter()
                .collect()),
            Self::FieldToSecurity { host, top, face_up } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::FieldToSecurity {
                    iid,
                    top: *top,
                    face_up: *face_up,
                })
                .into_iter()
                .collect()),
            Self::PlaceOwnTrashPairUnder {
                first,
                second,
                host,
                host_first: _,
                include_self,
            } => {
                let left = first.candidates(ctx);
                let right = second.candidates(ctx);
                let pool: Vec<_> = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| left.contains(index) || right.contains(index))
                    .collect();
                let mut options: Vec<_> = pool.iter().map(|(_, card)| (*card).clone()).collect();
                let mut zones = vec![CardZone::Trash; options.len()];
                let mut locations = vec![None; options.len()];
                let mut eligible: Vec<Vec<usize>> = pool
                    .iter()
                    .map(|(index, _)| {
                        [(&left, 0), (&right, 1)]
                            .into_iter()
                            .filter_map(|(group, role)| group.contains(index).then_some(role))
                            .collect()
                    })
                    .collect();
                let mut requirements = vec![
                    GroupLabel::Text(first.prompt.text().clone()),
                    GroupLabel::Text(second.prompt.text().clone()),
                ];
                let mut capacities = vec![1, 1];
                let source = if *include_self {
                    let Some(iid) = ctx.self_iid.clone() else {
                        return Ok(vec![]);
                    };
                    let Some(card) = ctx.iid_top_card(&iid) else {
                        return Ok(vec![]);
                    };
                    options.push(card);
                    zones.push(CardZone::Battle);
                    locations.push(Some(PickLocation {
                        iid: iid.clone(),
                        position: None,
                    }));
                    eligible.push(vec![2]);
                    requirements.push(GroupLabel::Text(first.prompt.text().clone()));
                    capacities.push(1);
                    Some(iid)
                } else {
                    None
                };
                let offset = options.len();
                let host_role = capacities.len();
                let hosts = self.candidates(ctx);
                let fixed_host = matches!(host, CostPlacementHost::This)
                    .then(|| hosts.first().cloned())
                    .flatten();
                let mut targets = Vec::new();
                if let Some(prompt) = host.prompt() {
                    for iid in hosts {
                        if let Some(card) = ctx.iid_top_card(&iid) {
                            targets.push(iid.clone());
                            options.push(card);
                            zones.push(CardZone::Battle);
                            locations.push(Some(PickLocation {
                                iid,
                                position: None,
                            }));
                            eligible.push(vec![host_role]);
                        }
                    }
                    requirements.push(GroupLabel::Text(prompt.text().clone()));
                    capacities.push(1);
                }
                let min = 2 + usize::from(source.is_some()) + usize::from(fixed_host.is_none());
                let selected = ctx
                    .pick_materials_prompt(
                        options,
                        zones,
                        locations,
                        requirements,
                        MaterialConstraints {
                            eligible,
                            capacities,
                            wildcards: Vec::new(),
                            conflicts: Vec::new(),
                            limits: Vec::new(),
                        },
                        min,
                        false,
                        first.prompt,
                    )
                    .map_err(|mut needed| {
                        needed.0.prompt.selection_order = (0..offset).collect();
                        needed
                    })?;
                let selected_host = fixed_host.or_else(|| {
                    selected.iter().find_map(|&index| {
                        index
                            .checked_sub(offset)
                            .and_then(|index| targets.get(index))
                            .cloned()
                    })
                });
                let Some(host) = selected_host else {
                    return Ok(vec![]);
                };
                let cards: Vec<_> = selected
                    .into_iter()
                    .filter_map(|index| {
                        if let Some(&(index, _)) = pool.get(index) {
                            Some(UnderCardPlacement::Trash {
                                player: ctx.controller,
                                index,
                                bottom: true,
                            })
                        } else if index == pool.len() {
                            source.clone().map(|iid| UnderCardPlacement::Field { iid })
                        } else {
                            None
                        }
                    })
                    .collect();
                if cards.len() != 2 + usize::from(source.is_some()) {
                    return Ok(vec![]);
                }
                Ok(Simultaneous::PlaceCardsUnder {
                    order: PlacementOrder::Selected,
                    host,
                    cards,
                }
                .into_ops())
            }
            Self::CycleTopToBottom { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::PlaceOwnTopStackAsBottomDigivolution { iid })
                .into_iter()
                .collect()),
            Self::AddOwnSecurityTopToHand | Self::AddOwnSecurityEndToHand { .. } => {
                let Some(top) = ctx
                    .game
                    .security_available_len(ctx.controller)
                    .checked_sub(1)
                else {
                    return Ok(vec![]);
                };
                let index = match self {
                    Self::AddOwnSecurityEndToHand {
                        prompt,
                        top_label,
                        bottom_label,
                    } if top > 0 => {
                        if ctx.pick_mode_prompt(&[top_label, bottom_label], prompt)? == 0 {
                            top
                        } else {
                            0
                        }
                    }
                    _ => top,
                };
                Ok(vec![Op::MoveToHand {
                    player: ctx.controller,
                    zone: CardZone::Security,
                    indices: vec![index],
                }])
            }
            Self::TrashOwnTamerStored { count } => {
                let remaining = Self::stored_tamers(ctx);
                let options: Vec<_> = remaining.iter().map(|(iid, _)| iid.clone()).collect();
                let quantity_prompt = PromptRef::engine(PromptText::owned(
                    format!("Choose Tamers to trash a total of {count} bottom face-down cards"),
                    format!(
                        "テイマーの下から裏向きカードを合計{count}枚、下から破棄するテイマーを選ぶ"
                    ),
                    format!("選擇馴獸師，從最下面廢除合計{count}張背面朝上的卡片"),
                    format!("选择驯兽师，从最下方丢弃合计{count}张正面朝下的卡牌"),
                ));
                let chosen = if *count == 1 {
                    match options.as_slice() {
                        [] => return Ok(vec![]),
                        [only] if !ctx.offering_selection() => vec![only.clone()],
                        _ => ctx.pick_from_iids_prompt(
                            options,
                            1,
                            1,
                            &TRASH_STORED_TAMER_PICK_PROMPT,
                        )?,
                    }
                } else {
                    let caps = remaining
                        .iter()
                        .map(|(_, n)| (*n).min(u8::MAX as usize) as u8)
                        .collect();
                    ctx.pick_from_iids_multi_prompt(options, caps, *count, &quantity_prompt)?
                };
                if chosen.len() != usize::from(*count) {
                    return Ok(vec![]);
                }
                Ok(chosen
                    .into_iter()
                    .map(|tamer| Op::TrashUnderTamerFacedownBottom { tamer })
                    .collect())
            }
            Self::PlaceOwnCardsUnder {
                distinct_numbers,
                sources,
                accept,
                count,
                pick,
                host,
                position,
            } => {
                let candidates = sources.cards(ctx, *accept);
                let (prompt, source_label) = match pick {
                    CostMixedCardPick::Together(prompt) => (*prompt, *prompt),
                    CostMixedCardPick::ChooseZone { prompt, .. } => (*prompt, *prompt),
                };
                let hosts = self.candidates(ctx);
                let fixed_host = matches!(host, CostPlacementHost::This)
                    .then(|| hosts.first().cloned())
                    .flatten();
                if hosts.is_empty() {
                    return Ok(vec![]);
                }
                let positions: Vec<_> = match position {
                    CostPlacementPosition::Bottom => vec![(true, source_label)],
                    CostPlacementPosition::Top => vec![(false, source_label)],
                    CostPlacementPosition::Choose { top, bottom, .. } => {
                        vec![(false, *top), (true, *bottom)]
                    }
                };
                let mut options = Vec::new();
                let mut zones = Vec::new();
                let mut placements = Vec::new();
                let mut eligible = Vec::new();
                for (role, &(bottom, _)) in positions.iter().enumerate() {
                    for (index, candidate) in candidates.iter().enumerate() {
                        options.push(candidate.card.clone());
                        zones.push(candidate.zone);
                        placements.push((index, bottom));
                        eligible.push(vec![role]);
                    }
                }
                let card_count = options.len();
                let mut conflicts = Vec::new();
                for first in 0..placements.len() {
                    for second in first + 1..placements.len() {
                        let (Some(&(a, _)), Some(&(b, _))) =
                            (placements.get(first), placements.get(second))
                        else {
                            continue;
                        };
                        let same_number =
                            *distinct_numbers
                                && candidates.get(a).zip(candidates.get(b)).is_some_and(
                                    |(a, b)| ctx.registry.raw().same_card_number(&a.card, &b.card),
                                );
                        let different_zone = matches!(pick, CostMixedCardPick::ChooseZone { .. })
                            && candidates
                                .get(a)
                                .zip(candidates.get(b))
                                .is_some_and(|(a, b)| a.zone != b.zone);
                        if a == b || same_number || different_zone {
                            conflicts.push([first, second]);
                        }
                    }
                }
                let mut requirements: Vec<_> = positions
                    .iter()
                    .map(|(_, label)| GroupLabel::Text(label.text().clone()))
                    .collect();
                let mut capacities = vec![usize::from(count.maximum()); positions.len()];
                let mut locations: Vec<_> = placements
                    .iter()
                    .filter_map(|(index, _)| candidates.get(*index))
                    .map(|card| card.location.clone())
                    .collect();
                let mut target_hosts = Vec::new();
                if let Some(host_prompt) = host.prompt() {
                    for iid in &hosts {
                        if let Some(card) = ctx.iid_top_card(iid) {
                            options.push(card);
                            zones.push(CardZone::Battle);
                            locations.push(Some(PickLocation {
                                iid: iid.clone(),
                                position: None,
                            }));
                            eligible.push(vec![positions.len()]);
                            target_hosts.push(iid.clone());
                        }
                    }
                    capacities.push(1);
                    requirements.push(GroupLabel::Text(host_prompt.text().clone()));
                }
                let min = usize::from(count.minimum()) + usize::from(fixed_host.is_none());
                let constraints = MaterialConstraints {
                    eligible,
                    capacities,
                    wildcards: Vec::new(),
                    conflicts,
                    limits: vec![
                        MaterialLimit {
                            min: usize::from(count.minimum()),
                            indices: (0..card_count).collect(),
                            max: usize::from(count.maximum()),
                        },
                        MaterialLimit {
                            min: usize::from(fixed_host.is_none()),
                            indices: (card_count..card_count + target_hosts.len()).collect(),
                            max: 1,
                        },
                    ],
                };
                let chosen = ctx.pick_materials_prompt(
                    options,
                    zones,
                    locations,
                    requirements,
                    constraints,
                    min,
                    (matches!(host, CostPlacementHost::OptionalField { .. })
                        || matches!(count, CostCardCount::OptionalExact(_)))
                        && !ctx.offering_selection()
                        || matches!(count, CostCardCount::UpTo(_)),
                    prompt,
                )?;
                let selected_host = fixed_host.or_else(|| {
                    chosen.iter().find_map(|&index| {
                        index
                            .checked_sub(card_count)
                            .and_then(|index| target_hosts.get(index))
                            .cloned()
                    })
                });
                let Some(host) = selected_host else {
                    return Ok(vec![]);
                };
                let mut cards = Vec::new();
                for index in chosen {
                    let Some(&(index, bottom)) = placements.get(index) else {
                        continue;
                    };
                    let Some(candidate) = candidates.get(index) else {
                        return Ok(vec![]);
                    };
                    cards.push(candidate.placement(bottom));
                }
                if cards.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }
                Ok(Simultaneous::PlaceCardsUnder {
                    order: PlacementOrder::Selected,
                    host,
                    cards,
                }
                .into_ops())
            }

            Self::DeleteSelf => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::Delete { iid })
                .into_iter()
                .collect()),
            Self::TrashOwnSecurityEnd {
                may_decline,
                prompt,
                top_label,
                bottom_label,
            } => {
                let only = ctx.game.security_len(ctx.controller) == 1;
                let top = if *may_decline {
                    let labels: &[&PromptRef] = if only {
                        &[top_label]
                    } else {
                        &[top_label, bottom_label]
                    };
                    let Some(choice) = ctx.pick_optional_mode_prompt(labels, prompt)? else {
                        return Ok(vec![]);
                    };
                    choice == 0
                } else {
                    only || ctx.pick_mode_prompt(&[top_label, bottom_label], prompt)? == 0
                };
                Ok(vec![if top {
                    Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }
                } else {
                    Op::TrashThisSecurityCardAt {
                        player: ctx.controller,
                        index: 0,
                    }
                }])
            }
            Self::PlaceOwnSecurityTopFacedownUnderTamer { host } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|host| Op::PlaceFacedownAsDigivolution {
                    player: ctx.controller,
                    host,
                    source: FacedownSource::SecurityTop,
                })
                .into_iter()
                .collect()),
            Self::PlaceOwnCardUnderTamer {
                accept,
                card_prompt,
                host,
                cards,
            } => {
                let matching: Vec<_> = cards
                    .sources()
                    .cards(ctx)
                    .filter(|(_, _, id)| {
                        accept.is_none_or(|accept| {
                            ctx.registry
                                .raw()
                                .get(id)
                                .is_some_and(|card| (accept)(LiveCard::loose(card)))
                        })
                    })
                    .collect();
                let options = matching.iter().map(|(_, _, id)| (*id).clone()).collect();
                let zones = if matches!(
                    cards,
                    CostTamerCards::FaceUp(CostCardSources::HandOrTrash | CostCardSources::Trash)
                ) {
                    matching.iter().map(|(zone, _, _)| *zone).collect()
                } else {
                    vec![]
                };
                let (picked, tamer) = if let Some(host_prompt) = host.prompt() {
                    let zones = matching.iter().map(|(zone, _, _)| *zone).collect();
                    let Some(selected) = ctx.choose_cards_and_host(
                        options,
                        zones,
                        (1, 1),
                        &self.candidates(ctx),
                        matches!(host, CostPlacementHost::OptionalField { .. }),
                        card_prompt,
                        host_prompt,
                    )?
                    else {
                        return Ok(vec![]);
                    };
                    selected
                } else {
                    let picked =
                        ctx.pick_from_cards_zoned_prompt(options, zones, 1, 1, card_prompt)?;
                    let Some(tamer) = host.select_from(ctx, self.candidates(ctx))? else {
                        return Ok(vec![]);
                    };
                    (picked, tamer)
                };
                let Some(&(zone, index, _)) = picked.first().and_then(|&index| matching.get(index))
                else {
                    return Ok(vec![]);
                };
                Ok(vec![match cards {
                    CostTamerCards::HandFaceDown => Op::PlaceUnderTamerFacedownFromHand {
                        tamer,
                        hand_idx: index,
                    },
                    CostTamerCards::FaceUp(_) => match zone {
                        CardZone::Hand => Op::PlaceUnderTamerFromHand {
                            tamer,
                            hand_indices: vec![index],
                        },
                        CardZone::Trash => Op::PlaceTrashCardUnderTamer {
                            player: ctx.controller,
                            trash_index: index,
                            tamer,
                        },
                        _ => return Ok(vec![]),
                    },
                }])
            }
            Self::PlaceThisFacedownUnderTamer { host } => {
                let Some(iid) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let Some(tamer) = host.select_from(ctx, self.candidates(ctx))? else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::MoveThisBattleCardUnderTamerFacedown {
                    iid,
                    tamer,
                }])
            }
            Self::LinkHandOrSelfDigivolutionFree { prompt, .. } => {
                let Some(host) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let candidates = self.link_candidates(ctx);
                let Some((_, source)) = ctx
                    .choose_link_sources_prompt(Some(host.clone()), &candidates, (1, 1), prompt)?
                    .first()
                    .cloned()
                else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::LinkCardWithPayment {
                    host,
                    source,
                    payment: Payment::WithoutPaying,
                }])
            }
            Self::ReturnDigivolution {
                host,
                accept,
                prompt,
                to_deck_bottom,
            } => {
                let locations: Vec<_> = self
                    .candidates(ctx)
                    .into_iter()
                    .flat_map(|host| {
                        ctx.game.instance(&host).into_iter().flat_map(move |inst| {
                            let host = host.clone();
                            inst.under_cards(ctx.registry.raw())
                                .filter(|(_, d)| accept(*d))
                                .map(move |(position, _)| (host.clone(), position))
                        })
                    })
                    .collect();
                let selected = ctx.choose_under_locations_prompt(
                    &locations,
                    (
                        u8::from(!matches!(host, CostPlacementHost::OptionalField { .. })),
                        1,
                    ),
                    prompt,
                )?;
                Ok(selected
                    .first()
                    .map(|card| Op::ReturnDigivolutionCardToHand {
                        card: card.clone(),
                        to_deck_bottom: *to_deck_bottom,
                    })
                    .into_iter()
                    .collect())
            }
            Self::TrashLinks { host, count } => Ok(host
                .select_from(ctx, self.candidates(ctx))?
                .map(|iid| Op::TrashLinks {
                    iid,
                    amount: LinkTrashAmount::Exact(*count),
                    picked: true,
                })
                .into_iter()
                .collect()),
            Self::TrashBottomFacedown { host, count } => {
                let candidates = host
                    .candidates(ctx)
                    .into_iter()
                    .filter(|iid| {
                        ctx.game
                            .instance(iid)
                            .is_some_and(|i| i.face_down_under_count() >= usize::from(*count))
                    })
                    .collect();
                let Some(iid) = host.select_from(ctx, candidates)? else {
                    return Ok(vec![]);
                };
                Ok((0..*count)
                    .map(|_| Op::TrashBottomFacedownDigivolution { iid: iid.clone() })
                    .collect())
            }
            Self::TrashSelfDigivolution { count, prompt } => {
                let Some(iid) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::TrashChosenDigivolution {
                    iid: iid.clone(),
                    count: Declared::Fixed(*count),
                    digiburst: false,
                    selected: Some(
                        ctx.choose_under_trash_cost_prompt(&iid, *count, false, prompt)?,
                    ),
                }])
            }
            Self::PlaceOwnHandFacedownUnder { host, prompt } => {
                let picked = if let Some(host_prompt) = host.prompt() {
                    let cards = ctx.game.own_hand().to_vec();
                    ctx.choose_cards_and_host(
                        cards.clone(),
                        vec![CardZone::Hand; cards.len()],
                        (1, 1),
                        &host.candidates(ctx),
                        false,
                        prompt,
                        host_prompt,
                    )?
                } else {
                    let cards = ctx.pick_zone_cards_prompt(
                        ctx.controller,
                        CardZone::Hand,
                        CardFilter::any(),
                        1,
                        1,
                        prompt,
                    )?;
                    host.select(ctx)?.map(|iid| (cards, iid))
                };
                Ok(picked
                    .and_then(|(cards, host)| {
                        cards.first().map(|&index| Op::PlaceFacedownAsDigivolution {
                            player: ctx.controller,
                            host,
                            source: FacedownSource::Hand { index },
                        })
                    })
                    .into_iter()
                    .collect())
            }
            Self::PlaceOwnTrashFacedownUnderSelf {
                accept,
                count,
                prompt,
            } => {
                let Some(host) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let matching: Vec<_> = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let options = matching.iter().map(|(_, id)| (*id).clone()).collect();
                let picked = ctx.pick_from_cards_prompt(options, *count, *count, prompt)?;
                let indices: Vec<_> = picked
                    .into_iter()
                    .filter_map(|position| matching.get(position).map(|&(index, _)| index))
                    .collect();
                if indices.len() != usize::from(*count) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::PlaceFacedownAsDigivolution {
                    player: ctx.controller,
                    host,
                    source: FacedownSource::Trash {
                        indices,
                        order: PlacementOrder::Selected,
                    },
                }])
            }
            Self::PlaceOwnDeckTopFacedownUnderSelf => Ok(ctx
                .self_iid
                .clone()
                .map(|host| Op::PlaceFacedownAsDigivolution {
                    player: ctx.controller,
                    host,
                    source: FacedownSource::DeckTop,
                })
                .into_iter()
                .collect()),
            Self::PlaceOwnHandUnderSelf {
                accept,
                prompt,
                bottom,
            } => {
                let Some(host) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let matching: Vec<_> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let options = matching.iter().map(|(_, id)| (*id).clone()).collect();
                let Some(&position) = ctx.pick_from_cards_prompt(options, 1, 1, prompt)?.first()
                else {
                    return Ok(vec![]);
                };
                Ok(matching
                    .get(position)
                    .map(|&(hand_index, _)| Op::PlaceHandCardUnderAsDigivolution {
                        host,
                        hand_index,
                        bottom: *bottom,
                    })
                    .into_iter()
                    .collect())
            }
            Self::PlaceOwnTrashUnder {
                host,
                accept,
                count,
                auto_all: _,
                prompt,
                below_top,
            } => {
                let matching: Vec<_> = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| ctx.registry.get(card).is_some_and(accept))
                    .collect();
                let options: Vec<_> = matching.iter().map(|(_, card)| (*card).clone()).collect();
                let (selected, host) = if let Some(host_prompt) = host.prompt() {
                    let zones = vec![CardZone::Trash; options.len()];
                    let Some(choice) = ctx.choose_cards_and_host(
                        options,
                        zones,
                        count.bounds(),
                        &host.candidates(ctx),
                        (matches!(host, CostPlacementHost::OptionalField { .. })
                            || matches!(count, CostCardCount::OptionalExact(_)))
                            && !ctx.offering_selection()
                            || matches!(count, CostCardCount::UpTo(_)),
                        prompt,
                        host_prompt,
                    )?
                    else {
                        return Ok(vec![]);
                    };
                    choice
                } else {
                    let selected = count.select(ctx, options, Vec::new(), prompt, false)?;
                    let Some(host) = host.select(ctx)? else {
                        return Ok(vec![]);
                    };
                    (selected, host)
                };
                let indices: Vec<_> = selected
                    .into_iter()
                    .filter_map(|index| matching.get(index).map(|(index, _)| *index))
                    .collect();
                if indices.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    host,
                    indices,
                    below_top: *below_top,
                }])
            }
            Self::PlaceThisTrashUnder { host } => {
                let Some(index) = ctx.source_trash_index() else {
                    return Ok(vec![]);
                };
                let Some(host) = host.select_from(ctx, self.candidates(ctx))? else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Selected,
                    player: ctx.controller,
                    host,
                    indices: vec![index],
                    below_top: false,
                }])
            }
            Self::ReturnThisTrashToDeck { bottom } => Ok(ctx
                .source_trash_index()
                .map(|index| {
                    Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                        order: PlacementOrder::Selected,
                        selections: vec![(ctx.controller, vec![index])],
                        bottom: *bottom,
                    })
                })
                .into_iter()
                .collect()),
            Self::ReturnTrashToDeck {
                auto_all: _,
                opponent,
                accept,
                count,
                prompt,
                position,
            } => {
                let player = if *opponent {
                    1 - ctx.controller
                } else {
                    ctx.controller
                };
                let matching: Vec<_> = ctx
                    .game
                    .trash(player)
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|card| (accept)(LiveCard::loose(card)))
                    })
                    .collect();
                let (selected, bottom) =
                    if let CostPlacementPosition::Choose { top, bottom, .. } = position {
                        let length = matching.len();
                        let options = matching
                            .iter()
                            .chain(&matching)
                            .map(|(_, id)| (*id).clone())
                            .collect();
                        let constraints = MaterialConstraints {
                            eligible: (0..length * 2)
                                .map(|i| vec![usize::from(i >= length)])
                                .collect(),
                            capacities: vec![usize::from(count.maximum()); 2],
                            wildcards: Vec::new(),
                            conflicts: (0..length)
                                .flat_map(|first| {
                                    (length..length * 2).map(move |second| [first, second])
                                })
                                .collect(),
                            limits: vec![MaterialLimit {
                                min: usize::from(count.minimum()),
                                indices: (0..length * 2).collect(),
                                max: usize::from(count.maximum()),
                            }],
                        };
                        let chosen = ctx.pick_materials_prompt(
                            options,
                            vec![CardZone::Trash; length * 2],
                            vec![None; length * 2],
                            vec![
                                GroupLabel::Text(top.text().clone()),
                                GroupLabel::Text(bottom.text().clone()),
                            ],
                            constraints,
                            usize::from(count.minimum()),
                            matches!(count, CostCardCount::OptionalExact(_))
                                && !ctx.offering_selection(),
                            prompt,
                        )?;
                        let is_bottom = chosen.first().is_some_and(|&i| i >= length);
                        (
                            chosen
                                .into_iter()
                                .map(|i| if is_bottom { i - length } else { i })
                                .collect::<Vec<_>>(),
                            is_bottom,
                        )
                    } else {
                        let options = matching.iter().map(|(_, id)| (*id).clone()).collect();
                        (
                            count.select(ctx, options, Vec::new(), prompt, false)?,
                            matches!(position, CostPlacementPosition::Bottom),
                        )
                    };
                let indices: Vec<_> = selected
                    .into_iter()
                    .filter_map(|position| matching.get(position).map(|(index, _)| *index))
                    .collect();
                if indices.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                    order: PlacementOrder::Selected,
                    selections: vec![(player, indices)],
                    bottom,
                })])
            }
            Self::TrashHand {
                accept,
                count,
                auto_single,
                prompt,
            } => {
                let matching: Vec<_> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry
                            .raw()
                            .get(id)
                            .is_some_and(|d| accept(ctx, LiveCard::loose(d)))
                    })
                    .collect();
                let options = matching.iter().map(|(_, id)| (*id).clone()).collect();
                let selected = count.select(ctx, options, Vec::new(), prompt, *auto_single)?;
                let indices: Vec<_> = selected
                    .into_iter()
                    .filter_map(|position| matching.get(position).map(|(index, _)| *index))
                    .collect();
                if indices.len() < usize::from(count.minimum()) {
                    return Ok(vec![]);
                }
                Ok(vec![Op::TrashFromHand {
                    player: ctx.controller,
                    indices,
                }])
            }
            Self::TrashOwnDeckTop { count } => Ok(vec![Op::TrashTopDeck {
                player: ctx.controller,
                n: *count,
            }]),
            Self::TrashSecurityTop { opponent, count } => Ok(vec![Op::TrashSecurityTop {
                player: if *opponent {
                    1 - ctx.controller
                } else {
                    ctx.controller
                },
                n: *count,
            }]),
            Self::PayMemory { amount } => Ok(vec![Op::GainMemory {
                player: ctx.controller,
                delta: -i32::from(*amount),
            }]),
            Self::PlaceThisHandUnder {
                prompt,
                bottom,
                auto_single,
                ..
            } => {
                let Some(hand_index) = ctx.activating_hand_idx() else {
                    return Ok(vec![]);
                };
                let candidates = self.candidates(ctx);
                let host = if !ctx.offering_selection() && *auto_single && candidates.len() == 1 {
                    candidates.first().cloned()
                } else {
                    ctx.pick_from_iids_prompt(candidates, 1, 1, prompt)?
                        .first()
                        .cloned()
                };
                let Some(host) = host else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index,
                    bottom: *bottom,
                }])
            }
            Self::UnsuspendTogether { subjects } => {
                let candidates: Vec<_> = subjects
                    .iter()
                    .map(|subject| Self::unsuspend_candidates(ctx, subject))
                    .collect();
                let Some(prompt) = subjects.iter().find_map(CostPlacementHost::prompt) else {
                    return Ok(Simultaneous::Unsuspend {
                        targets: candidates.into_iter().flatten().collect(),
                    }
                    .into_ops());
                };
                let mut targets = Vec::new();
                for iid in candidates.iter().flatten() {
                    if !targets.contains(iid) {
                        targets.push(iid.clone());
                    }
                }
                let targets: Vec<_> = targets
                    .into_iter()
                    .filter_map(|iid| ctx.iid_top_card(&iid).map(|card| (iid, card)))
                    .collect();
                let constraints = crate::decision::MaterialConstraints {
                    eligible: targets
                        .iter()
                        .map(|(iid, _)| {
                            candidates
                                .iter()
                                .enumerate()
                                .filter_map(|(role, choices)| choices.contains(iid).then_some(role))
                                .collect()
                        })
                        .collect(),
                    capacities: vec![1; subjects.len()],
                    wildcards: Vec::new(),
                    conflicts: Vec::new(),
                    limits: Vec::new(),
                };
                let chosen = ctx.pick_materials_prompt(
                    targets.iter().map(|(_, card)| card.clone()).collect(),
                    vec![CardZone::Battle; targets.len()],
                    targets
                        .iter()
                        .map(|(iid, _)| {
                            Some(PickLocation {
                                iid: iid.clone(),
                                position: None,
                            })
                        })
                        .collect(),
                    subjects
                        .iter()
                        .map(|subject| {
                            crate::decision::GroupLabel::Text(
                                subject.prompt().unwrap_or(prompt).text().clone(),
                            )
                        })
                        .collect(),
                    constraints,
                    subjects.len(),
                    false,
                    prompt,
                )?;
                Ok(Simultaneous::Unsuspend {
                    targets: chosen
                        .into_iter()
                        .filter_map(|index| targets.get(index).map(|(iid, _)| iid.clone()))
                        .collect(),
                }
                .into_ops())
            }
            Self::SuspendSelf => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::Suspend { iid })
                .into_iter()
                .collect()),
            Self::UnsuspendSelf => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::Unsuspend { iid })
                .into_iter()
                .collect()),
            Self::ReturnSelfToHand => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::ReturnToHand { iid })
                .into_iter()
                .collect()),
            Self::ReturnSelfToDeckBottom => Ok(ctx
                .self_iid
                .clone()
                .map(|iid| Op::ReturnToDeckBottom { iid, top: false })
                .into_iter()
                .collect()),
            Self::TrashSelfOption => Ok(ctx
                .self_iid
                .clone()
                .filter(|iid| ctx.game.is_battle_option(ctx.registry.raw(), iid))
                .map(|iid| Op::TrashOptionInBattle { iid })
                .into_iter()
                .collect()),
            Self::PlaceUnderTamerCard {
                destination,
                auto_single: _,
                prompt,
                bottom,
                ..
            } => {
                let locations = self.under_tamer_locations(ctx);
                let Some((cards, dest_host)) = ctx.choose_under_transfer_prompt(
                    &locations,
                    (1, 1),
                    false,
                    &destination.candidates(ctx),
                    prompt,
                    destination.prompt().unwrap_or(prompt),
                )?
                else {
                    return Ok(vec![]);
                };
                Ok(cards
                    .first()
                    .map(|card| Op::PlaceUnderTamerStackCardUnderDigimon {
                        card: card.clone(),
                        dest_host,
                        bottom: *bottom,
                    })
                    .into_iter()
                    .collect())
            }
            Self::PlaceSelfDigivolutionUnderTamer {
                count,
                prompt,
                host_prompt,
                ..
            } => {
                let Some(from) = ctx.self_iid.clone() else {
                    return Ok(Vec::new());
                };
                let locations = self.self_digivolution_tamer_sources(ctx);
                let destinations: Vec<_> = CostPlacementHost::OwnTamer(host_prompt)
                    .candidates(ctx)
                    .into_iter()
                    .filter(|target| *target != from)
                    .collect();
                let Some((cards, tamer)) = ctx.choose_under_transfer_prompt(
                    &locations,
                    (*count, *count),
                    false,
                    &destinations,
                    prompt,
                    host_prompt,
                )?
                else {
                    return Ok(Vec::new());
                };
                Ok(vec![Op::SaveDigivolutionCardsUnderTamer {
                    order: PlacementOrder::Selected,
                    from,
                    tamer,
                    cards: UnderCardSet::Chosen(cards),
                }])
            }
            Self::PlaceAllSelfDigivolutionUnderTamer { prompt } => {
                let Some(from) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let Some(inst) = ctx.game.instance(&from) else {
                    return Ok(vec![]);
                };
                let Ok(count) = u8::try_from(inst.digivolution_len()) else {
                    return Ok(vec![]);
                };
                let locations = (0..usize::from(count))
                    .map(|position| (from.clone(), position))
                    .collect::<Vec<_>>();
                let Some((cards, tamer)) = ctx.choose_under_transfer_prompt(
                    &locations,
                    (count, count),
                    false,
                    &CostPlacementHost::OwnTamer(prompt).candidates(ctx),
                    &crate::decision::prompt::catalog::engine_sim_placement_order::ORDER_UNDERNEATH,
                    prompt,
                )?
                else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::SaveDigivolutionCardsUnderTamer {
                    order: PlacementOrder::Selected,
                    from,
                    tamer,
                    cards: UnderCardSet::Chosen(cards),
                }])
            }
            Self::SuspendField { prompt, .. }
            | Self::ReturnFieldToHand { prompt, .. }
            | Self::ReturnFieldToDeckBottom { prompt, .. }
            | Self::PlaceSelfUnderDigimon { prompt, .. }
            | Self::PlaceFieldUnderSelf { prompt, .. }
            | Self::DeleteField { prompt, .. } => {
                let min = u8::from(!matches!(
                    self,
                    Self::DeleteField {
                        may_decline: true,
                        ..
                    } | Self::ReturnFieldToDeckBottom {
                        may_decline: true,
                        ..
                    } | Self::SuspendField {
                        may_decline: true,
                        ..
                    }
                ));
                let Some(target) = ctx
                    .pick_from_iids_prompt(self.candidates(ctx), min, 1, prompt)?
                    .first()
                    .cloned()
                else {
                    return Ok(Vec::new());
                };
                Ok(vec![match self {
                    Self::DeleteField {
                        read: Some(read), ..
                    } => Op::DeleteWithFacts {
                        iid: target,
                        read: *read,
                    },
                    Self::DeleteField { read: None, .. } => Op::Delete { iid: target },
                    Self::SuspendField { .. } => Op::Suspend { iid: target },
                    Self::ReturnFieldToHand { .. } => Op::ReturnToHand { iid: target },
                    Self::ReturnFieldToDeckBottom { .. } => Op::ReturnToDeckBottom {
                        iid: target,
                        top: false,
                    },
                    Self::PlaceSelfUnderDigimon { .. } => Op::PlaceUnderAsDigivolution {
                        source: match ctx.self_iid.clone() {
                            Some(source) => source,
                            None => return Ok(vec![]),
                        },
                        host: target,
                    },
                    Self::PlaceFieldUnderSelf { .. } => Op::PlaceUnderAsDigivolution {
                        source: target,
                        host: match ctx.self_iid.clone() {
                            Some(me) => me,
                            None => return Ok(vec![]),
                        },
                    },
                    _ => return Ok(Vec::new()),
                }])
            }
            Self::DigiBurstUpTo { count, prompt } => {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                let maximum = payable_under_positions(ctx, &me)
                    .len()
                    .min(usize::from(*count));
                if maximum == 0 {
                    return Ok(vec![]);
                }
                let n =
                    ctx.pick_number_prompt(1, maximum as i32, NumberSense::Tradeoff, prompt)? as u8;
                Ok(vec![Op::TrashChosenDigivolution {
                    iid: me.clone(),
                    count: Declared::Fixed(n),
                    digiburst: true,
                    selected: Some(ctx.choose_under_trash_cost_prompt(
                        &me,
                        n,
                        false,
                        &crate::ctx::DIGIBURST_TRASH_PICK,
                    )?),
                }])
            }
            Self::DigiBurst { count, .. } => {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(vec![]);
                };
                Ok(vec![Op::TrashChosenDigivolution {
                    iid: me.clone(),
                    count: Declared::Fixed(*count),
                    digiburst: true,
                    selected: Some(ctx.choose_under_trash_cost_prompt(
                        &me,
                        *count,
                        false,
                        &crate::ctx::DIGIBURST_TRASH_PICK,
                    )?),
                }])
            }
        }
    }
}

impl CostPlan {
    fn available(&self, ctx: &Ctx) -> bool {
        match self {
            Self::Either { first, second, .. } => {
                first.1.part(first.0).available(ctx) || second.1.part(second.0).available(ctx)
            }
            Self::One(part) => part.available(ctx),
            Self::InOrder(IndependentCosts { first, then })
            | Self::Prepared(IndependentCosts { first, then }) => {
                first.available(ctx) && then.iter().all(|part| part.available(ctx))
            }
        }
    }

    fn pay<S: 'static>(
        &'static self,
        ctx: &Ctx,
        benefit: &'static EffectStage<S>,
        input: StageInput<S>,
        otherwise: Option<&'static EffectStage<S>>,
    ) -> RunResult {
        match self {
            Self::Either {
                first,
                second,
                prompt,
            } => {
                let mut tiles = Vec::new();
                let mut selections = Vec::new();
                let mut groups = Vec::new();
                for (role, (label, part)) in [first, second].into_iter().enumerate() {
                    let start = tiles.len();
                    let alternatives = part.choices(ctx, label);
                    let max = alternatives
                        .selections
                        .iter()
                        .map(|(indices, _)| indices.len())
                        .max()
                        .unwrap_or(1) as u8;
                    tiles.extend(alternatives.tiles);
                    selections.extend(alternatives.selections.into_iter().map(|(indices, ops)| {
                        (
                            role,
                            indices.into_iter().map(|i| start + i).collect::<Vec<_>>(),
                            ops,
                        )
                    }));
                    groups.push(PromptGroup::selection(
                        label,
                        (start..tiles.len()).collect(),
                        (0, max),
                    ));
                }
                let selected = ctx
                    .pick_grouped_combinations_prompt(
                        tiles.iter().map(|(card, _, _)| card.clone()).collect(),
                        groups,
                        tiles.iter().map(|(_, zone, _)| *zone).collect(),
                        selections
                            .iter()
                            .map(|(_, indices, _)| indices.clone())
                            .collect(),
                        prompt,
                    )
                    .map_err(|mut needed| {
                        if let DecisionKind::ChooseGrouped {
                            locations,
                            headings_always,
                            ..
                        } = &mut needed.0.kind
                        {
                            *locations = ctx.wire_locations(
                                tiles
                                    .iter()
                                    .map(|(_, _, location)| location.clone())
                                    .collect(),
                            );
                            *headings_always = true;
                        }
                        needed
                    })?;
                let mut sorted = selected.clone();
                sorted.sort_unstable();
                let Some((_, _, ops)) = selections.iter().find(|(_, indices, _)| {
                    let mut candidate = indices.clone();
                    candidate.sort_unstable();
                    candidate == sorted
                }) else {
                    return Self::unpaid(ctx, input, otherwise);
                };
                let mut requirements = PaymentRequirements::default();
                requirements.push(0..ops.len());
                Ok(Self::pay_selected(
                    ops.clone(),
                    requirements,
                    &[],
                    benefit,
                    input,
                    otherwise,
                ))
            }
            Self::One(part) => Self::pay_part(part, &[], ctx, benefit, input, otherwise),
            Self::InOrder(IndependentCosts { first, then }) => {
                Self::pay_part(first, then, ctx, benefit, input, otherwise)
            }
            Self::Prepared(parts @ IndependentCosts { first, then }) => {
                if let Some(selection) = parts.select_field_pair(ctx) {
                    let (ops, requirements) = selection?;
                    return Ok(Self::pay_selected(
                        ops,
                        requirements,
                        &[],
                        benefit,
                        input,
                        otherwise,
                    ));
                }
                let mut ops = Vec::new();
                let mut requirements = PaymentRequirements::default();
                for part in std::iter::once(first).chain(then.iter()) {
                    let Some(selected) = part.select(ctx)? else {
                        return Self::unpaid(ctx, input, otherwise);
                    };
                    if selected.is_empty() {
                        if otherwise.is_some() {
                            return Self::unpaid(ctx, input, otherwise);
                        }
                        return Ok(Self::pay_selected(
                            vec![],
                            PaymentRequirements::default(),
                            &[],
                            benefit,
                            input,
                            otherwise,
                        ));
                    }
                    requirements.push(ops.len()..ops.len() + selected.len());
                    ops.extend(selected);
                }
                Ok(Self::pay_selected(
                    ops,
                    requirements,
                    &[],
                    benefit,
                    input,
                    otherwise,
                ))
            }
        }
    }

    fn pay_part<S: 'static>(
        part: &'static CostPart,
        rest: &'static [CostPart],
        ctx: &Ctx,
        benefit: &'static EffectStage<S>,
        input: StageInput<S>,
        otherwise: Option<&'static EffectStage<S>>,
    ) -> RunResult {
        if !part.available(ctx) {
            return Self::unpaid(ctx, input, otherwise);
        }
        let Some(ops) = part.select(ctx)? else {
            return Self::unpaid(ctx, input, otherwise);
        };
        if ops.is_empty() && otherwise.is_some() {
            return Self::unpaid(ctx, input, otherwise);
        }
        let mut requirements = PaymentRequirements::default();
        requirements.push(0..ops.len());
        Ok(Self::pay_selected(
            ops,
            requirements,
            rest,
            benefit,
            input,
            otherwise,
        ))
    }

    fn pay_selected<S: 'static>(
        ops: Vec<Op>,
        requirements: PaymentRequirements,
        rest: &'static [CostPart],
        benefit: &'static EffectStage<S>,
        mut input: StageInput<S>,
        otherwise: Option<&'static EffectStage<S>>,
    ) -> Outcome {
        let selected = ops.clone();
        Outcome::PaidSequence(PaidContinuation {
            cost: ops,
            requirements: requirements.clone(),
            failure: if otherwise.is_some() {
                PaymentFailure::OriginalProcessing
            } else {
                PaymentFailure::Stop
            },
            then: Box::new(move |ctx, applied| {
                if !requirements.met(applied) {
                    return Self::unpaid(ctx, input, otherwise);
                }
                input.record_payment(selected, applied);
                match rest.split_first() {
                    None => benefit.enter(ctx, None, input),
                    Some((part, rest)) => {
                        Self::pay_part(part, rest, ctx, benefit, input, otherwise)
                    }
                }
            }),
        })
    }

    fn unpaid<S: 'static>(
        ctx: &Ctx,
        input: StageInput<S>,
        otherwise: Option<&'static EffectStage<S>>,
    ) -> RunResult {
        match otherwise {
            Some(stage) => stage.enter(ctx, None, input),
            None => Ok(Outcome::Nothing),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CostClauseId;
    #[test]
    fn main_declarations_share_initial_payment_checks_in_all_source_zones() {
        use crate::*;
        static STAGE: EffectStage = EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Required,
            payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
            benefit: &EffectStage::Process(|_, _| Ok(crate::OutcomeData::Sequence(vec![]))),
        });
        static CARD: CardDef = CardDef {
            number: "T-COST-DECLARATION",
            card_type: CardType::Tamer,
            effects: &[
                Effect::staged(
                    When::Main,
                    StagedEffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        stages: &STAGE,
                    },
                ),
                Effect::staged_option_use(StagedProgram {
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &STAGE,
                }),
                Effect::staged(
                    When::Main,
                    StagedEffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Trash,
                        uses_per_turn: 0,
                        condition: None,
                        stages: &STAGE,
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        game.players[0].hand.push(CARD.number.into());
        game.players[0].trash.push(CARD.number.into());
        for (memory, available) in [(-8, false), (-7, true)] {
            game.memory = memory;
            let reader = crate::sim::Reader::new(&game, &registry);
            assert_eq!(reader.can_activate_main(1), available);
            assert_eq!(reader.can_activate_hand_main(0, 0), available);
            assert_eq!(reader.can_activate_trash_main(0, 0), available);
        }
    }

    #[test]
    fn suspend_optional_exact_accepts_zero_or_full_count_only() {
        use crate::*;
        static PROMPT: PromptRef = PromptRef::new("Suspend two", "2体レスト", "休息2隻", "休息2只");
        static CARD: CardDef = CardDef {
            number: "T-SUSPEND-COST",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        for iid in 1..=3 {
            game.players[0]
                .battle
                .push(Instance::new(iid, vec![CARD.number.into()]));
        }
        let part = CostPart::SuspendCards {
            candidates: |ctx| {
                vec![
                    ctx.game.test_reference(1),
                    ctx.game.test_reference(2),
                    ctx.game.test_reference(3),
                ]
            },
            count: CostCardCount::OptionalExact(2),
            prompt: &PROMPT,
        };
        for (answer, expected) in [(vec![], Some(0)), (vec![1], None), (vec![1, 3], Some(1))] {
            let answers = [Answer::Iids(answer)];
            let ctx = Ctx::new(
                &game,
                &registry,
                Some(1),
                Some(CARD.number.into()),
                0,
                crate::LiveEvent::MainActivated { iid: Some(1) },
                When::Main,
                None,
                None,
                None,
                &answers,
                0,
            );
            match expected {
                Some(count) => assert_eq!(part.select_ops(&ctx).unwrap().len(), count),
                None => assert!(part.select_ops(&ctx).is_err()),
            }
        }
    }

    #[test]
    fn memory_cost_requires_full_room_after_the_previous_step_for_either_player() {
        use crate::*;
        static PAY: PromptRef = PromptRef::new("Pay 3?", "3払う？", "支付3？", "支付3？");
        static CARD: CardDef = CardDef {
            number: "T-MEMORY-PAYMENT",
            card_type: CardType::Tamer,
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EffectStage::Then {
                        run: |ctx, _| {
                            Ok(vec![crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: -13,
                            }])
                        },
                        next: &EffectStage::By(CostClause {
                            clause: CostClauseId::By(0),
                            offer: CostOffer::Optional(&PAY),
                            payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
                            benefit: &EffectStage::Process(|ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 1,
                                    },
                                ]))
                            }),
                        }),
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for player in [0, 1] {
            for (initial, payable, expected) in [(6, true, -9), (5, false, -8), (3, false, -10)] {
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 2;
                game.memory = if player == 0 { initial } else { -initial };
                game.next_iid = 2;
                game.players[player]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
                for pl in &mut game.players {
                    pl.deck = vec![CARD.number.into(); 5];
                }
                let mut engine = Engine::new(game, &registry);
                let result = engine.act(Action::ActivateMain { iid: 1 });
                if payable {
                    assert_eq!(result, StepResult::AwaitDecision);
                    assert_eq!(
                        engine.decision().unwrap().prompt.label.as_ref(),
                        Some(PAY.text())
                    );
                    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
                } else {
                    assert_eq!(
                        result,
                        StepResult::Idle,
                        "an unpayable cost cannot be chosen"
                    );
                }
                assert_eq!(
                    engine.committed().memory,
                    if player == 0 { expected } else { -expected }
                );
                assert!(
                    !engine
                        .events()
                        .iter()
                        .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
                );
            }
        }
    }

    #[test]
    fn variable_memory_payment_is_bounded_by_the_remaining_room() {
        use crate::*;
        static PAY: PromptRef =
            PromptRef::new("Pay up to 5", "5まで払う", "支付最多5", "支付最多5");
        static CARD: CardDef = CardDef {
            number: "T-VARIABLE-MEMORY",
            card_type: CardType::Tamer,
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EffectStage::Then {
                        run: |ctx, _| {
                            Ok(vec![crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: -13,
                            }])
                        },
                        next: &EffectStage::By(CostClause {
                            clause: CostClauseId::By(0),
                            offer: CostOffer::Required,
                            payment: CostPlan::One(CostPart::PayMemoryUpTo {
                                max: 5,
                                prompt: &PAY,
                            }),
                            benefit: &EffectStage::Process(|ctx, input| {
                                let actual = input.paid().unwrap().applied().count(0);
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                    player: ctx.controller,
                                    n: actual as u8,
                                }]))
                            }),
                        }),
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for player in [0, 1] {
            for amount in [0, 2] {
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 2;
                game.memory = if player == 0 { 5 } else { -5 };
                game.next_iid = 2;
                game.players[player]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
                for pl in &mut game.players {
                    pl.deck = vec![CARD.number.into(); 5];
                }
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    engine.act(Action::ActivateMain { iid: 1 }),
                    StepResult::AwaitDecision
                );
                assert!(matches!(
                    engine.decision().unwrap().kind,
                    DecisionKind::ChooseNumber { min: 0, max: 2, .. }
                ));
                assert_eq!(
                    engine.answer_choice(Answer::Number(3)),
                    StepResult::AwaitDecision
                );
                assert!(matches!(
                    engine.decision().unwrap().kind,
                    DecisionKind::ChooseNumber { min: 0, max: 2, .. }
                ));
                assert_eq!(
                    engine.answer_choice(Answer::Number(amount)),
                    StepResult::Idle
                );
                let expected = -8 - amount;
                assert_eq!(
                    engine.committed().memory,
                    if player == 0 { expected } else { -expected }
                );
                assert_eq!(
                    engine.committed().players[player].hand.len(),
                    amount as usize
                );
                assert!(
                    !engine
                        .events()
                        .iter()
                        .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
                );
            }
        }
    }

    #[test]
    fn breeding_play_payment_requires_space_and_obeys_effect_play_locks() {
        use crate::*;
        static PROMPT: PromptRef = PromptRef::new("Play?", "登場？", "登場？", "登场？");
        static LARVA: CardDef = CardDef {
            number: "T-COST-BREEDING",
            card_type: CardType::Digimon,
            level: CardNumber::new(6),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CARD: CardDef = CardDef {
            number: "T-COST-PLAY-HOLDER",
            card_type: CardType::Tamer,
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&PROMPT),
                        payment: CostPlan::One(CostPart::PlayOwnTrashToBreedingFree(
                            CostTrashCard {
                                accept: |_| true,
                                prompt: &PROMPT,
                                auto_single: true,
                            },
                        )),
                        benefit: &EffectStage::Process(|ctx, input| {
                            assert_eq!(input.paid().unwrap().applied().played().len(), 1);
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                },
                            ]))
                        }),
                    }),
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &LARVA]);
        for player in [0, 1] {
            for (occupied, locked) in [(false, false), (true, false), (false, true)] {
                let mut game = Game::new();
                game.turn = player;
                game.phase = Phase::Main;
                game.turn_count = 2;
                game.memory = if player == 0 { 3 } else { -3 };
                game.next_iid = 3;
                game.players[player]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
                game.players[player].trash = vec![LARVA.number.into()];
                if occupied {
                    game.players[player]
                        .breeding
                        .push(Instance::new(2, vec![LARVA.number.into()]));
                }
                if locked {
                    game.cant_play_digimon_by_effect = Some(player);
                }
                let mut engine = Engine::new(game, &registry);
                let result = engine.act(Action::ActivateMain { iid: 1 });
                if occupied || locked {
                    assert_eq!(result, StepResult::Idle);
                    assert_eq!(engine.committed().players[player].trash.len(), 1);
                    assert!(
                        !engine
                            .events()
                            .iter()
                            .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
                    );
                } else {
                    assert_eq!(result, StepResult::AwaitDecision);
                    assert_eq!(
                        engine.answer_choice(Answer::Indices(vec![0])),
                        StepResult::Idle
                    );
                    assert!(engine.committed().players[player].trash.is_empty());
                    assert_eq!(engine.committed().players[player].breeding.len(), 1);
                    assert_eq!(engine.committed().memory, if player == 0 { 4 } else { -4 });
                }
            }
        }
    }

    #[test]
    fn captured_fact_survives_payment_and_restored_followup() {
        use crate::*;
        static PAY: PromptRef = PromptRef::new("Pay?", "払う？", "付款？", "付款？");
        static BENEFIT: PromptRef = PromptRef::new("Continue?", "続ける？", "繼續？", "继续？");
        static BEFORE: Capture<(), bool> = Capture::new(
            |ctx, _| {
                Ok(Some(
                    !ctx.game
                        .instance(&ctx.self_iid.clone().unwrap())
                        .unwrap()
                        .suspended(),
                ))
            },
            &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&PAY),
                payment: CostPlan::One(CostPart::SuspendSelf),
                benefit: &EffectStage::Process(|ctx, input| {
                    assert!(
                        ctx.game
                            .instance(&ctx.self_iid.clone().unwrap())
                            .unwrap()
                            .suspended()
                    );
                    assert!(input.paid().is_some());
                    if !ctx.pick_yesno_prompt(&BENEFIT)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: i32::from(*input.captured()),
                        },
                    ]))
                }),
            }),
        );
        static CARD: CardDef = CardDef {
            number: "T-CAPTURE-PAYMENT",
            card_type: CardType::Tamer,
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &BEFORE.stage(),
                },
            )],
            ..CardDef::EMPTY
        };
        assert_eq!(CARD.effects[0].cost_clauses().len(), 1);
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 2;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref(),
            Some(PAY.text())
        );
        let mut declined = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert!(!declined.committed().players[0].battle[0].suspended);
        assert_eq!(declined.committed().memory, 0);
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref(),
            Some(BENEFIT.text())
        );
        let wire = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&wire).unwrap(), &registry);
        for e in [&mut engine, &mut restored] {
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(
                e.committed().memory,
                1,
                "the captured pre-payment value survives"
            );
        }
        assert_eq!(
            serde_json::to_value(engine.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }

    #[test]
    fn declared_costs_reference_their_own_printed_clause() {
        let mut seen = 0;
        for card in crate::cards::all_cards() {
            for (registration, effect) in card.effects.iter().enumerate() {
                for clause in effect.cost_clauses() {
                    seen += 1;
                    let text = card
                        .effect_texts
                        .iter()
                        .find(|text| text.registrations.contains(&registration))
                        .unwrap_or_else(|| {
                            panic!("{}: registration {registration} has no text", card.number)
                        });
                    // Security can reference Main instead of repeating its processing text.
                    let text = if text.section == crate::EffectSection::Security
                        && text
                            .text
                            .ja
                            .contains("このカードの【メイン】効果を発揮する")
                    {
                        let matching: Vec<_> = card
                            .effects
                            .iter()
                            .enumerate()
                            .filter(|(_, main)| {
                                main.when == crate::When::Main
                                    && main.active_at == crate::ActiveAt::Hand
                                    && effect.same_staged_program(main)
                            })
                            .collect();
                        assert_eq!(
                            matching.len(),
                            1,
                            "{}: Security must execute its referenced Main program",
                            card.number
                        );
                        card.effect_texts
                            .iter()
                            .find(|text| text.registrations.contains(&matching[0].0))
                            .expect("referenced Main has printed text")
                    } else {
                        text
                    };
                    assert!(
                        match clause.clause() {
                            CostClauseId::By(index) =>
                                usize::from(index)
                                    < crate::card_text::without_keyword_annotations(&text.text.ja)
                                        .matches("ことで")
                                        .count(),
                            CostClauseId::IfYouDo(index) =>
                                usize::from(index) < text.text.ja.matches("そうしたとき").count(),
                            CostClauseId::DigiBurst => text.text.ja.contains("≪デジバースト"),
                            CostClauseId::Training => text.text.ja.contains("≪トレーニング≫"),
                            CostClauseId::Delay => text.text.ja.contains("≪ディレイ≫"),
                        },
                        "{} {}: no printed cost {:?}",
                        card.number,
                        text.id,
                        clause.clause()
                    );
                }
            }
        }
        assert!(seen > 0, "no registered cost declarations");
    }
}

fn payable_under_positions(ctx: &Ctx, host: &Iid) -> Vec<usize> {
    let Some(key) = ctx.instance_key(host) else {
        return Vec::new();
    };
    let reader = crate::sim::Reader::on(ctx.runtime_board(), ctx.registry.raw());
    if reader.immune_to_stack_trash(key, ctx.rules_source(), ctx.controller) {
        return Vec::new();
    }
    ctx.game
        .digivolution_trash_positions(ctx.registry.raw(), host, true)
        .open
}

pub fn under_card_can_pay_trash_cost(ctx: &Ctx, host: &Iid, position: usize) -> bool {
    payable_under_positions(ctx, host).contains(&position)
}

/// Matching face-up source cards that can currently pay a trash cost.
pub fn payable_under_card_count(
    ctx: &Ctx,
    host: Iid,
    accept: impl Fn(LiveCard<'_>) -> bool,
) -> usize {
    ctx.game.instance(&host).map_or(0, |inst| {
        inst.under_cards(ctx.registry.raw())
            .filter(|(position, card)| {
                under_card_can_pay_trash_cost(ctx, &host.clone(), *position) && accept(*card)
            })
            .count()
    })
}

pub fn pick_matching_under_trash_cost(
    ctx: &Ctx,
    host: Iid,
    accept: impl Fn(LiveCard<'_>) -> bool,
    count: u8,
    prompt: &PromptRef,
) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
    let candidates: Vec<_> = ctx.game.instance(&host).map_or_else(Vec::new, |inst| {
        inst.under_cards(ctx.registry.raw())
            .filter(|(_, card)| accept(*card))
            .map(|(position, _)| (host.clone(), position))
            .collect()
    });
    if let [(host, position)] = candidates.as_slice()
        && count == 1
        && under_card_can_pay_trash_cost(ctx, host, *position)
    {
        return Ok(ctx
            .choose_under_card_prompt(host, accept, prompt)?
            .into_iter()
            .collect());
    }
    ctx.choose_under_trash_locations_prompt(&candidates, (count, count), prompt)
}

/// Only levels with two payable cards can be declared as a same-level pair cost.
pub fn payable_under_pair_levels(ctx: &Ctx, host: Iid) -> Vec<u8> {
    let mut counts = std::collections::BTreeMap::<u8, usize>::new();
    if let Some(inst) = ctx.game.instance(&host) {
        for (position, card) in inst.under_cards(ctx.registry.raw()) {
            if under_card_can_pay_trash_cost(ctx, &host.clone(), position)
                && let Some(level) = card.printed_level().raw()
            {
                *counts.entry(level).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .filter_map(|(level, count)| (count >= 2).then_some(level))
        .collect()
}

pub fn pick_same_level_under_trash_cost(
    ctx: &Ctx,
    host: Iid,
    _level_prompt: &PromptRef,
    pair_prompt: &PromptRef,
) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
    pick_same_level_under_trash_from_hosts(ctx, &[host], pair_prompt)
}

fn pick_same_level_under_trash_from_hosts(
    ctx: &Ctx,
    hosts: &[Iid],
    pair_prompt: &PromptRef,
) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
    let cards: Vec<_> = hosts
        .iter()
        .flat_map(|host| {
            ctx.game.instance(host).into_iter().flat_map(move |inst| {
                inst.under_cards(ctx.registry.raw())
                    .filter_map(move |(position, card)| {
                        card.printed_level()
                            .raw()
                            .map(|level| (host.clone(), position, level))
                    })
            })
        })
        .collect();
    let blocked: Vec<_> = cards
        .iter()
        .enumerate()
        .filter_map(|(index, (host, position, _))| {
            (!under_card_can_pay_trash_cost(ctx, host, *position)).then_some(index)
        })
        .collect();
    let combinations = cards
        .iter()
        .enumerate()
        .flat_map(|(first, &(ref host, position, level))| {
            let first_open = under_card_can_pay_trash_cost(ctx, host, position);
            cards
                .iter()
                .enumerate()
                .skip(first + 1)
                .filter(move |(_, (other_host, position, other))| {
                    first_open
                        && *other_host == *host
                        && *other == level
                        && under_card_can_pay_trash_cost(ctx, host, *position)
                })
                .map(move |(second, _)| vec![first, second])
        })
        .collect();
    ctx.choose_under_sets_prompt(
        &cards
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect::<Vec<_>>(),
        combinations,
        pair_prompt,
    )
    .map_err(|mut needed| {
        needed.0.prompt.untrashable_options = blocked;
        needed
    })
}

#[cfg(test)]
mod authority_tests {
    use crate::*;

    static ASK: PromptRef = PromptRef::new("Suspend?", "レスト？", "休息？", "休息？");
    static PAYMENT: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ASK),
        payment: CostPlan::One(CostPart::SuspendCards {
            candidates: |ctx| ctx.all_digimons(crate::FilterData::opponent_digimon()),
            count: CostCardCount::Exact(1),
            prompt: &ASK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    });
    static TAMER: CardDef = CardDef {
        number: "T-COST-SOURCE-TAMER",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAYMENT,
            },
        )],
        ..CardDef::EMPTY
    };
    static CHANGING: CardDef = CardDef {
        number: "T-COST-SOURCE-CHANGING",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::Then {
                    run: |ctx, _| {
                        Ok(vec![crate::OpData::TreatTamerAsDigimon {
                            iid: ctx.self_iid.clone().unwrap(),
                            dp: 3000,
                            duration: crate::DurationData::Permanent,
                        }])
                    },
                    next: &PAYMENT,
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DUAL: CardDef = CardDef {
        number: "T-COST-SOURCE-DUAL",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        dual: Some(DualSide {
            name: "Cost Option",
            colors: &[Color::Red],
            use_cost: CardNumber::new(0),
            option_effect: &[Effect::staged_option_use(StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &PAYMENT,
            })],
        }),
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T-COST-SOURCE-TARGET",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn board(source: &'static CardDef, immunity: Immunity) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![source.number.into()]));
        let mut target = Instance::new(2, vec![TARGET.number.into()]);
        target.buffs.push(Buff::rule(
            BuffKind::Immune(immunity),
            crate::DurationData::Permanent,
        ));
        game.players[1].battle.push(target);
        for player in &mut game.players {
            player.deck = vec![TARGET.number.into(); 5];
        }
        game
    }

    fn finish_payment(engine: &mut Engine<'_>) {
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref(),
            Some(ASK.text())
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![2])),
            StepResult::Idle
        );
        assert!(engine.committed().players[1].battle[0].suspended);
        assert_eq!(engine.committed().memory, 1);
    }

    #[test]
    fn payment_rechecks_live_source_type_after_a_prior_step() {
        let registry = Registry::new(vec![&TAMER, &CHANGING, &TARGET]);
        for (source, allowed) in [(&TAMER, true), (&CHANGING, false)] {
            let mut engine =
                Engine::new(board(source, Immunity::OpponentDigimonEffects), &registry);
            let result = engine.act(Action::ActivateMain { iid: 1 });
            if allowed {
                assert_eq!(result, StepResult::AwaitDecision);
                finish_payment(&mut engine);
            } else {
                assert_eq!(result, StepResult::Idle);
                assert!(!engine.committed().players[1].battle[0].suspended);
                assert_eq!(engine.committed().memory, 0);
                assert!(
                    !engine
                        .events()
                        .iter()
                        .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
                );
            }
        }
    }

    #[test]
    fn dual_payment_uses_option_authority_instead_of_its_printed_digimon_type() {
        let registry = Registry::new(vec![&TAMER, &DUAL, &TARGET]);
        for (immunity, allowed) in [
            (Immunity::OpponentDigimonEffects, true),
            (Immunity::OpponentOptionEffects, false),
        ] {
            let mut game = board(&TAMER, immunity);
            game.players[0].hand.push(DUAL.number.into());
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            if allowed {
                assert_eq!(result, StepResult::AwaitDecision);
                finish_payment(&mut engine);
            } else {
                assert_eq!(result, StepResult::Idle);
                assert!(!engine.committed().players[1].battle[0].suspended);
                assert_eq!(engine.committed().memory, 0);
            }
        }
    }
}

#[cfg(test)]
mod printed_cost_audit {
    use crate::*;

    #[test]
    fn every_printed_by_clause_has_a_registered_payment() {
        let mut missing = Vec::new();
        for card in crate::cards::all_cards() {
            for text in card.effect_texts {
                if text.registrations.is_empty() {
                    continue;
                }
                let clauses: Vec<_> = text
                    .registrations
                    .iter()
                    .flat_map(|&index| {
                        card.effects
                            .get(index)
                            .or_else(|| {
                                card.dual
                                    .as_ref()?
                                    .option_effect
                                    .get(index.checked_sub(card.effects.len())?)
                            })
                            .into_iter()
                            .flat_map(|effect| effect.cost_clauses())
                    })
                    .collect();
                for index in 0..crate::card_text::without_keyword_annotations(&text.text.ja)
                    .matches("ことで")
                    .count()
                {
                    if !clauses
                        .iter()
                        .any(|clause| clause.clause() == CostClauseId::By(index as u8))
                    {
                        missing.push(format!(
                            "{} {} By({index}): {}",
                            card.number, text.id, text.text.ja
                        ));
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "missing printed cost declarations:\n{}",
            missing.join("\n")
        );
    }
}

#[cfg(test)]
mod evolution_cost_tests {
    use crate::*;

    static PICK: PromptRef = PromptRef::new("Digivolve", "進化", "進化", "进化");
    const HAND_PAYMENT: CostPart = CostPart::Digivolve {
        host: CostPlacementHost::This,
        card: CostEvolutionCard::Hand {
            accept: |_| true,
            prompt: &PICK,
        },
        payment: &Payment::FULL,
    };
    const TRASH_PAYMENT: CostPart = CostPart::Digivolve {
        host: CostPlacementHost::This,
        card: CostEvolutionCard::Trash(CostTrashCard {
            accept: |_| true,
            prompt: &PICK,
            auto_single: false,
        }),
        payment: &Payment::FULL,
    };
    static BENEFIT: EffectStage = EffectStage::Process(|ctx, _| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 3,
            },
        ]))
    });
    static SOURCE: CardDef = CardDef {
        number: "T-EVOLUTION-COST-SOURCE",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        colors: &[Color::Red],
        dp: CardNumber::new(1000),
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(&PICK),
                    payment: CostPlan::One(HAND_PAYMENT),
                    benefit: &BENEFIT,
                }),
            },
        )],
        ..CardDef::EMPTY
    };
    static TRASH_SOURCE: CardDef = CardDef {
        number: "T-EVOLUTION-COST-TRASH-SOURCE",
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(&PICK),
                    payment: CostPlan::One(TRASH_PAYMENT),
                    benefit: &BENEFIT,
                }),
            },
        )],
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        colors: &[Color::Red],
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static DESTINATION: CardDef = CardDef {
        number: "T-EVOLUTION-COST-DESTINATION",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        colors: &[Color::Red],
        dp: CardNumber::new(4000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn a_digivolution_cost_uses_the_executors_payment_preparation() {
        let registry = Registry::new(vec![&SOURCE, &TRASH_SOURCE, &DESTINATION]);
        for trash in [false, true] {
            for memory in [-9, 0] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 2;
                game.memory = memory;
                game.next_iid = 2;
                let source = if trash { &TRASH_SOURCE } else { &SOURCE };
                game.players[0]
                    .battle
                    .push(Instance::new(1, vec![source.number.into()]));
                for player in &mut game.players {
                    player.deck = vec![SOURCE.number.into(); 5];
                }
                if trash {
                    game.players[0].trash.push(DESTINATION.number.into());
                } else {
                    game.players[0].hand.push(DESTINATION.number.into());
                }
                let mut engine = Engine::new(game, &registry);
                let action = Action::ActivateMain { iid: 1 };
                if memory == -9 {
                    assert_eq!(engine.act(action), StepResult::Idle);
                    assert_eq!(engine.committed().memory, -9);
                    assert!(engine.decision().is_none());
                } else {
                    assert_eq!(engine.act(action), StepResult::AwaitDecision);

                    assert_eq!(
                        engine.answer_choice(Answer::Indices(vec![0])),
                        StepResult::Idle
                    );
                    assert_eq!(
                        engine.committed().players[0].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(DESTINATION.number)
                    );
                    assert_eq!(engine.committed().memory, 1);
                }
            }
        }
    }
}

fn can_pay_suspend_for_ctx(ctx: &Ctx, iid: &Iid) -> bool {
    ctx.instance_key(iid).is_some_and(|iid| {
        can_pay_suspend(
            ctx.runtime_board(),
            ctx.registry.raw(),
            ctx.controller,
            ctx.rules_source(),
            iid,
        )
    })
}

/// Optional suspension costs cannot offer an already suspended, restricted, or immune subject.
pub(in crate::internals) fn can_pay_suspend(
    game: Board<'_>,
    registry: &Registry,
    controller: Pid,
    source: Option<crate::sim::EffectSource<'_>>,
    iid: crate::Iid,
) -> bool {
    crate::state::field_instance(game.raw(), iid).is_some_and(|instance| !instance.suspended)
        && !game.restricted(registry, iid, Restriction::Suspend)
        && source.is_none_or(|source| {
            !crate::sim::Reader::on(game, registry).immune_to_current_effect(
                iid,
                Some(source),
                controller,
            )
        })
}

#[cfg(test)]
mod source_protection_tests {
    use super::*;
    #[test]
    fn placement_payment_picker_excludes_immune_hosts_but_link_trash_keeps_them() {
        static PROMPT: PromptRef = PromptRef::new("Place", "置く", "放置", "放置");
        static CARD: CardDef = CardDef {
            number: "T546-COST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(9000),
            level: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]).with_buffs(vec![Buff::rule(
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
                crate::DurationData::Permanent,
            )]),
            Instance::new(2, vec![CARD.number.into()]),
        ];
        g.players[0].battle[0].links = vec![CARD.number.into()];
        g.players[0].hand = vec![CARD.number.into()];
        let ctx = Ctx::new(
            &g,
            &reg,
            Some(2),
            Some(CARD.number.into()),
            0,
            crate::LiveEvent::MainActivated { iid: Some(2) },
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        )
        .with_rules_source(Some(
            crate::sim::EffectSource::effect(CARD.number, crate::sim::BoxIdx::Effect(0))
                .on_instance(Some(2)),
        ));
        let part = CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: |_| true,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&PROMPT),
            host: CostPlacementHost::OwnDigimon(&PROMPT),
            position: CostPlacementPosition::Bottom,
        };
        assert!(part.available(&ctx));
        let decision = part.select_ops(&ctx).unwrap_err().0;
        let DecisionKind::ChooseMaterials { locations, .. } = decision.kind.selection_kind() else {
            panic!("{decision:?}")
        };
        assert_eq!(
            locations
                .iter()
                .flatten()
                .map(|l| l.iid)
                .collect::<Vec<_>>(),
            vec![2]
        );
        assert_eq!(
            CostPart::TrashLinks {
                host: CostPlacementHost::OwnDigimon(&PROMPT),
                count: 1
            }
            .candidates(&ctx),
            vec![ctx.game.test_reference(1)]
        );
    }
}

#[cfg(test)]
mod staged_reference_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, ReferenceMapper};

    #[test]
    fn opaque_stage_capture_keeps_prior_report_and_each_paid_subject() {
        let game = Game::new();
        let mut issuer = ExposeReferences::new(&game);
        let source = issuer.instance(50).unwrap();
        let host = issuer.instance(51).unwrap();
        let previous =
            AppliedData::from_reports(vec![OpReportData::deletion(source.clone(), true)]);
        let mut input = CardStageInput {
            captured: (),
            previous: Some(previous),
            paid: None,
        };
        input.record_payment(
            vec![OpData::Suspend {
                iid: source.clone(),
            }],
            &AppliedData::from_reports(vec![OpReportData::taken_if(true)]),
        );
        input.record_payment(
            vec![OpData::PlaceTrashCardsUnder {
                order: PlacementOrder::Selected,
                player: 0,
                host: host.clone(),
                indices: vec![0],
                below_top: false,
            }],
            &AppliedData::from_reports(vec![OpReportData::counted(
                CountSubjectData::Cards,
                1,
                true,
            )]),
        );
        let input = input.capture(source.clone());
        assert_eq!(input.captured(), &source);
        assert!(input.previous().unwrap().deleted(source.clone()));
        let paid = input.paid().unwrap();
        assert_eq!(paid.field_target(0), Some(source));
        assert_eq!(paid.placement_host(1), Some(host.clone()));
        assert_eq!(paid.placement_hosts().collect::<Vec<_>>(), vec![host]);
        assert!(paid.applied().took_effect(0));
        assert_eq!(paid.applied().count(1), 1);
    }
}

#[cfg(test)]
mod option_placement_tests;

#[cfg(test)]
mod selected_under_tamer_tests;

#[cfg(test)]
mod selected_payment_tests;

#[cfg(test)]
mod security_resource_tests {
    use super::*;

    #[test]
    fn held_security_counts_without_becoming_an_optional_payment_resource() {
        for held in [0, 1, 3] {
            let mut game = Game::new();
            game.players[0].security = vec![SecCard::down("ST1-03".into()); 3];
            game.ensure_card_ids();
            if held > 0 {
                let start = 3 - held;
                let cards = game.players[0].security.split_off(start);
                game.owned_reveals.push(Some(crate::state::OwnedReveal {
                    requested: held,
                    root: Some(1),
                    player: 0,
                    slots: cards.into_iter().map(|card| Some(card.card)).collect(),
                    from_hand: false,
                    security: Some(crate::state::OwnedSecurityInspection {
                        kind: crate::state::SecurityRevealKind::PrivateInspection,
                        viewer: 0,
                        known: vec![crate::decision::information::KnownIdentity::PUBLIC; held],
                        faces: vec![false; held],
                        return_at: start,
                    }),
                }));
            }
            let registry = Registry::new(crate::cards::all_cards());
            let ctx = Ctx::new(
                &game,
                &registry,
                None,
                None,
                0,
                LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &[],
                0,
            );
            assert_eq!(
                ctx.game.security_len(0),
                3,
                "the public source count is unchanged"
            );
            assert_eq!(ctx.game.security_available_len(0), 3 - held);
            assert_eq!(ctx.game.security_available_len(2), 0);
            if held < 3 {
                let ops = CostPart::AddOwnSecurityTopToHand.select_ops(&ctx).unwrap();
                assert!(
                    matches!(ops.as_slice(), [Op::MoveToHand { player: 0, zone: CardZone::Security, indices }]
                    if indices == &[2 - held]),
                    "payment names the actual stored top slot"
                );
            }
            for count in [1, 2, 3] {
                let part = CostPart::TrashSecurityTop {
                    opponent: false,
                    count,
                };
                assert_eq!(part.available(&ctx), usize::from(count) <= 3 - held);
            }
            for part in [
                CostPart::ReturnOwnSecurityTopToDeckBottom,
                CostPart::TrashOwnSecurityBottom,
                CostPart::AddOwnSecurityTopToHand,
            ] {
                assert_eq!(part.available(&ctx), held < 3);
            }
        }
    }
}

#[cfg(test)]
mod original_trash_placement_tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};

    static HOST_PICK: PromptRef = PromptRef::new(
        "Choose your receiving Digimon",
        "置く自分のデジモンを選ぶ",
        "選擇接受卡片的我方數碼寶貝",
        "选择接受卡牌的我方数码宝贝",
    );
    static COST_PICK: PromptRef = PromptRef::new("Pay?", "払う？", "付款？", "付款？");

    fn hosts(ctx: &Ctx) -> Vec<Iid> {
        [ctx.controller, 1 - ctx.controller]
            .into_iter()
            .flat_map(|player| ctx.game.battle(player).chain(ctx.game.breeding(player)))
            .map(|instance| instance.iid())
            .filter(|iid| {
                ctx.game
                    .live_top(ctx.registry.raw(), iid)
                    .is_some_and(|card| card.name_is("Receiver"))
            })
            .collect()
    }

    const fn placement() -> CostPart {
        CostPart::PlaceThisTrashUnder {
            host: CostPlacementHost::Field {
                candidates: hosts,
                prompt: &HOST_PICK,
                auto_single: false,
            },
        }
    }
    static BENEFIT: EffectStage = EffectStage::Process(|ctx, input| {
        let paid = input
            .paid()
            .expect("a completed payment reaches its benefit");
        assert_eq!(paid.applied().count(0), 1);
        assert_eq!(paid.placement_hosts().count(), 1);
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    });
    static PAYMENT: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_PICK),
        payment: CostPlan::One(placement()),
        benefit: &BENEFIT,
    });

    const fn deletion_payment(stage: &'static EffectStage) -> Effect {
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: stage,
            },
        )
    }
    const fn body(number: &'static str, name: &'static str, card_type: CardType) -> CardDef {
        CardDef {
            number,
            name,
            card_type,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    const fn mover(original: bool) -> Effect {
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: if original {
                    |ctx| {
                        Ok(Outcome::Sequence(vec![Op::Simultaneous(
                            Simultaneous::ReturnTrashToDeck {
                                order: PlacementOrder::Selected,
                                selections: vec![(
                                    ctx.controller,
                                    vec![ctx.source_trash_index().expect("original trash source")],
                                )],
                                bottom: true,
                            },
                        )]))
                    }
                } else {
                    |ctx| {
                        Ok(Outcome::Sequence(vec![Op::Simultaneous(
                            Simultaneous::ReturnTrashToDeck {
                                order: PlacementOrder::Selected,
                                selections: vec![(ctx.controller, vec![0])],
                                bottom: true,
                            },
                        )]))
                    }
                },
            },
        )
    }
    static SOURCE: CardDef = CardDef {
        effects: &[deletion_payment(&PAYMENT)],
        ..body("T-ORIGINAL-TRASH", "Original", CardType::Digimon)
    };
    static NO_BENEFIT: CardDef = CardDef {
        effects: &[deletion_payment(&EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&COST_PICK),
            payment: CostPlan::One(placement()),
            benefit: &EffectStage::Process(|_, input| {
                assert_eq!(
                    input.paid().expect("the cost was paid").applied().count(0),
                    1
                );
                Ok(Outcome::Nothing)
            }),
        }))],
        ..body("T-ORIGINAL-NO-BENEFIT", "Original", CardType::Digimon)
    };
    static SHIFT: CardDef = CardDef {
        effects: &[deletion_payment(&PAYMENT), mover(false)],
        ..body("T-ORIGINAL-SHIFT", "Original", CardType::Digimon)
    };
    static DEPART: CardDef = CardDef {
        effects: &[deletion_payment(&PAYMENT), mover(true)],
        ..body("T-ORIGINAL-DEPART", "Original", CardType::Digimon)
    };
    static DRIVER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..body("T-ORIGINAL-DRIVER", "Driver", CardType::Digimon)
    };
    static HOST: CardDef = body("T-ORIGINAL-HOST", "Receiver", CardType::Digimon);
    static TAMER: CardDef = body("T-ORIGINAL-TAMER", "Receiver", CardType::Tamer);
    static OTHER: CardDef = body("T-ORIGINAL-OTHER", "Other", CardType::Digimon);
    static FIELD_SOURCE: CardDef = CardDef {
        effects: &[Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAYMENT,
            },
        )],
        ..body("T-ORIGINAL-FIELD", "Original", CardType::Digimon)
    };

    // Synthetic adversarial payment: its first cost enables the recipient's immunity.
    static PREPARED: CardDef = CardDef {
        effects: &[deletion_payment(&EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&COST_PICK),
            payment: CostPlan::Prepared(IndependentCosts::test_pair(
                CostPart::TrashOwnTamerStored { count: 1 },
                placement(),
            )),
            benefit: &EffectStage::Process(|ctx, _| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            }),
        }))],
        ..body("T-ORIGINAL-PREPARED", "Original", CardType::Digimon)
    };
    static AURA: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|card| card.name_is("Receiver")),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |ctx| {
                    ctx.self_iid
                        .as_ref()
                        .and_then(|iid| ctx.game.instance(iid))
                        .is_some_and(|instance| instance.stack_len() == 1)
                },
                grants: &[Modifier::Immune(Immunity::OtherEffectsOfType(
                    CardType::Digimon,
                ))],
            },
        }],
        ..body("T-ORIGINAL-AURA", "Aura", CardType::Tamer)
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &SOURCE,
            &NO_BENEFIT,
            &SHIFT,
            &DEPART,
            &DRIVER,
            &HOST,
            &TAMER,
            &OTHER,
            &FIELD_SOURCE,
            &PREPARED,
            &AURA,
        ])
    }
    fn game(source: &'static CardDef, controller: usize) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = controller;
        game.turn_count = 4;
        game.memory = if controller == 0 { 5 } else { -5 };
        game.next_iid = 30;
        for player in &mut game.players {
            player.deck = vec![OTHER.number.into(); 4];
            player.security = vec![OTHER.number.into(); 3];
        }
        game.players[controller].trash = vec![source.number.into()];
        game.players[controller].battle = vec![
            Instance::new(1, vec![source.number.into()]),
            Instance::new(2, vec![OTHER.number.into(), HOST.number.into()]),
            Instance::new(3, vec![TAMER.number.into()]),
            Instance::new(4, vec![OTHER.number.into()]),
            Instance::new(20, vec![DRIVER.number.into()]),
        ];
        game.players[controller].breeding = vec![Instance::new(5, vec![HOST.number.into()])];
        game.players[1 - controller].battle = vec![Instance::new(10, vec![HOST.number.into()])];
        game
    }
    fn start<'r>(engine: &mut Engine<'r>, registry: &'r Registry) -> StepResult {
        input(engine, registry, Ok(Action::ActivateMain { iid: 20 }))
    }
    fn select_host<'r>(engine: &mut Engine<'r>, registry: &'r Registry) -> StepResult {
        let decision = engine.decision().expect("host pause");
        let DecisionKind::ChooseDigimon {
            options, min, max, ..
        } = decision.kind.selection_kind()
        else {
            panic!("host-only choice: {decision:?}");
        };
        assert_eq!(options, &[2]);
        assert_eq!((*min, *max), (1, 1));
        assert_eq!(decision.prompt.label.as_ref(), Some(HOST_PICK.text()));
        assert!(
            decision
                .prompt
                .source
                .as_deref()
                .is_some_and(|source| source.starts_with("T-ORIGINAL-"))
        );
        assert_eq!(decision.prompt.timing, Some(EffectTiming::OnDeletion));
        answer(engine, registry, Answer::Iids(vec![2]))
    }
    fn original_cid(engine: &Engine<'_>, controller: usize) -> Cid {
        engine.game().players[controller].battle[0].stack[0]
            .card
            .identity
            .cid
    }

    #[test]
    fn original_copy_alone_pays_bottom_placement_for_both_controllers() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(game(&SOURCE, controller), &registry);
            let original = original_cid(&engine, controller);
            let neighbor = engine.game().players[controller].trash[0].identity.cid;
            assert_ne!(original, neighbor);
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(engine.decision().unwrap().chooser, controller);
            assert_eq!(
                engine.game().players[controller]
                    .trash
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect::<Vec<_>>(),
                vec![neighbor, original],
                "identical printed cards remain distinct adjacent physical copies"
            );
            assert_eq!(select_host(&mut engine, &registry), StepResult::Idle);
            let player = &engine.game().players[controller];
            assert_eq!(player.trash.len(), 1);
            assert_eq!(player.trash[0].identity.cid, neighbor);
            let host = player.battle.iter().find(|host| host.iid == 2).unwrap();
            assert_eq!(host.stack[0].card.identity.cid, original);
            assert_eq!(
                host.stack
                    .iter()
                    .map(|slot| slot.card.number().as_str())
                    .collect::<Vec<_>>(),
                vec![SOURCE.number, OTHER.number, HOST.number]
            );
            assert_eq!(player.hand.len(), 1);
        }
    }

    #[test]
    fn payable_original_placement_does_not_require_an_executable_benefit() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(game(&NO_BENEFIT, controller), &registry);
            let original = original_cid(&engine, controller);
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(select_host(&mut engine, &registry), StepResult::Idle);
            let player = &engine.game().players[controller];
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 2)
                    .unwrap()
                    .stack[0]
                    .card
                    .identity
                    .cid,
                original
            );
            assert_eq!(player.trash.len(), 1);
            assert!(player.hand.is_empty());
        }
    }

    #[test]
    fn earlier_pending_moves_the_neighbor_and_the_original_anchor_follows_its_shift() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(game(&SHIFT, controller), &registry);
            let original = original_cid(&engine, controller);
            let neighbor = engine.game().players[controller].trash[0].identity.cid;
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind
            else {
                panic!("two real deletion effects are pending");
            };
            assert_eq!(options.len(), 2);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Number(1)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.game().players[controller].trash[0].identity.cid,
                original
            );
            assert_eq!(
                engine.game().players[controller].deck[0].identity.cid,
                neighbor
            );
            assert_eq!(select_host(&mut engine, &registry), StepResult::Idle);
            let player = &engine.game().players[controller];
            assert!(player.trash.is_empty());
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 2)
                    .unwrap()
                    .stack[0]
                    .card
                    .identity
                    .cid,
                original
            );
            assert_eq!(player.hand.len(), 1);
        }
    }

    #[test]
    fn departed_original_never_spends_the_remaining_same_number_copy() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(game(&DEPART, controller), &registry);
            let original = original_cid(&engine, controller);
            let neighbor = engine.game().players[controller].trash[0].identity.cid;
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ));
            assert_eq!(
                answer(&mut engine, &registry, Answer::Number(1)),
                StepResult::Idle
            );
            let player = &engine.game().players[controller];
            assert_eq!(player.deck[0].identity.cid, original);
            assert_eq!(player.trash.len(), 1);
            assert_eq!(player.trash[0].identity.cid, neighbor);
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 2)
                    .unwrap()
                    .stack
                    .len(),
                2
            );
            assert!(player.hand.is_empty());
        }
    }

    #[test]
    fn missing_source_or_a_known_unpayable_recipient_offers_no_payment() {
        let registry = registry();
        for controller in [0, 1] {
            let engine = Engine::new(game(&FIELD_SOURCE, controller), &registry);
            assert!(
                !crate::legal_actions(engine.game(), &registry)
                    .unwrap()
                    .contains(&Action::ActivateMain { iid: 1 })
            );
            for case in ["none", "tamer", "foreign", "breeding", "filter", "immune"] {
                let mut game = game(&SOURCE, controller);
                game.players[controller]
                    .battle
                    .retain(|host| host.iid == 1 || host.iid == 20);
                game.players[1 - controller].battle.clear();
                game.players[controller].breeding.clear();
                match case {
                    "tamer" => game.players[controller]
                        .battle
                        .push(Instance::new(3, vec![TAMER.number.into()])),
                    "foreign" => game.players[1 - controller]
                        .battle
                        .push(Instance::new(10, vec![HOST.number.into()])),
                    "breeding" => game.players[controller]
                        .breeding
                        .push(Instance::new(5, vec![HOST.number.into()])),
                    "filter" => game.players[controller]
                        .battle
                        .push(Instance::new(2, vec![OTHER.number.into()])),
                    "immune" => game.players[controller].battle.push(
                        Instance::new(2, vec![HOST.number.into()]).with_buffs(vec![Buff::rule(
                            BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
                            crate::DurationData::Permanent,
                        )]),
                    ),
                    _ => {}
                }
                let mut engine = Engine::new(game, &registry);
                let original = original_cid(&engine, controller);
                assert_eq!(start(&mut engine, &registry), StepResult::Idle, "{case}");
                let player = &engine.game().players[controller];
                assert!(
                    player
                        .trash
                        .iter()
                        .any(|card| card.identity.cid == original)
                );
                assert!(player.hand.is_empty());
                assert!(
                    !engine
                        .events()
                        .iter()
                        .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
                );
            }
        }
    }

    #[test]
    fn declining_the_host_choice_preserves_both_original_and_neighbor() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(game(&SOURCE, controller), &registry);
            let original = original_cid(&engine, controller);
            let neighbor = engine.game().players[controller].trash[0].identity.cid;
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Bool(false)),
                StepResult::Idle
            );
            let player = &engine.game().players[controller];
            assert_eq!(
                player
                    .trash
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect::<Vec<_>>(),
                vec![neighbor, original]
            );
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 2)
                    .unwrap()
                    .stack
                    .len(),
                2
            );
            assert!(player.hand.is_empty());
        }
    }

    #[test]
    fn prepared_payment_preserves_the_first_cost_when_actual_placement_fails() {
        let registry = registry();
        for controller in [0, 1] {
            let mut game = game(&PREPARED, controller);
            game.players[controller].battle.push(
                Instance::new(6, vec![AURA.number.into()])
                    .with_stored_facedown(vec![OTHER.number.into()]),
            );
            let mut engine = Engine::new(game, &registry);
            let original = original_cid(&engine, controller);
            let stored = engine.game().players[controller]
                .battle
                .iter()
                .find(|host| host.iid == 6)
                .unwrap()
                .stack[0]
                .card
                .identity
                .cid;
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Iids(vec![6])),
                StepResult::AwaitDecision
            );
            assert_eq!(select_host(&mut engine, &registry), StepResult::Idle);
            let player = &engine.game().players[controller];
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 6)
                    .unwrap()
                    .stack
                    .len(),
                1
            );
            assert!(
                player.trash.iter().any(|card| card.identity.cid == stored),
                "the first cost really moved its stored card"
            );
            assert!(
                player
                    .trash
                    .iter()
                    .any(|card| card.identity.cid == original),
                "the failed placement keeps the original in trash"
            );
            assert_eq!(
                player
                    .battle
                    .iter()
                    .find(|host| host.iid == 2)
                    .unwrap()
                    .stack
                    .len(),
                2
            );
            assert!(player.hand.is_empty());
            assert!(
                engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            assert!(!engine.refusals().is_empty());
        }
    }
}
