//! [`Applied`] — what one op batch ACTUALLY did. Built by `Sim::apply_sequence` from the [`OpReport`]
//! each op handler returns, and handed read-only to an [`Outcome::ThenSequence`](crate::Outcome)
//! continuation so a two-step effect answers "did I delete / how many / which one / did the cost
//! go through" from the resolved board (§15-7-2, Q1814, Q2006, Q6863) instead of from its own
//! intentions.
//!
//! Scope: only the ops of THIS batch. A nested resolution inside one of them (a would-be-deleted
//! responder paying its own cost, a ＜Decoy＞ sacrificing itself) reports into ITS batch, never
//! this one — `Q3302`/`Q3169`: a scapegoat deleted by its own effect is not "deleted by this
//! effect". §17 rule-check deletions (a 0-DP target) happen after the whole effect and are not
//! ops of this batch either.

use crate::{CardId, RevealBatchData, RevealedHandCardData};

/// What a [`OpReport::Counted`] number counts. The subject is part of the report because two
/// counts in one batch are not interchangeable: "for each card trashed from your hand" and "for
/// each digivolution card trashed" are different questions, and a peel is neither (Q4563).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CountSubjectData<I: crate::IdentityFamily> {
    /// Loose cards moved between a player's own zones — drawn, milled, trashed from the hand,
    /// returned to the deck, added to security, revealed, placed under a Tamer or a Digimon,
    /// staged for a play.
    Cards,
    /// Digivolution cards taken off `host` by a trash or a return to the deck — the number a
    /// "by trashing N" cost is judged on (Q2006), read AFTER any redirect (a BT10-084 Tactimon
    /// counts the cards taken from ITS stack, reported against the op's own target) and after
    /// any per-card guard.
    DigivolutionCards { host: I::Instance },
    /// Cards a ＜De-Digivolve＞ took off the TOP of `host`'s stack. Kept apart from
    /// [`CountSubject::DigivolutionCards`] because Q4563 says a peel removes the cards stacked
    /// ABOVE and is not "digivolution cards being trashed" — so a reader asking "did this effect
    /// trash digivolution cards" must not see a peel.
    Peeled { host: I::Instance },
    /// Link cards trashed from `host` (§4-3-5 — a link card is not a digivolution card).
    LinkCards { host: I::Instance },
    /// The field instances a multi-target grant (a keyword, a colour, an immunity, an installed
    /// box, …) really landed on.
    Targets,
    /// Steps the memory marker really moved. §1-4-2-2 stops the marker at 10, so "+3" at 8 moves
    /// it 2 and is reported as 2 of 3, not complete; whether the rules would call that gain
    /// "performed" has no ruling of its own (evidence grade B — the count is the report's own
    /// definition, the stop is the rule).
    Memory,
}

pub type CountSubject = CountSubjectData<crate::RuntimeIdentities>;

/// Where a single moved card actually landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardDestination {
    /// Its owner's hand.
    Hand,
    /// The bottom of its owner's deck.
    DeckBottom,
    /// A Digi-Egg redirected to the bottom of its owner's Digi-Egg deck.
    EggDeckBottom,
    Security {
        bottom: bool,
    },
}

/// The requested attribute; `None` means the deleted card had no such value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeletedFact {
    Level(Option<u8>),
    PlayCost(Option<i32>),
}

/// The attribute captured after immediate reactions, just before the actual deletion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletedDigimonData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub(in crate::internals) fact: DeletedFact,
    pub(in crate::internals) card: Option<Box<crate::CardAtEventData<I>>>,
}

pub type DeletedDigimon = DeletedDigimonData<crate::RuntimeIdentities>;

/// One op handler's verdict on its own op. Every arm of `Sim::apply_op` must produce one — the
/// dispatcher's exhaustive match is what makes silent success impossible for a NEW op; the
/// guard test in `sim/actual_operation_outcomes_tests.rs` is what checks the EXISTING guarded handlers really
/// report `Failed` when immunity / prevention / a redirect blocks them.
///
/// The shape follows the question a continuation can ask of the op: a yes/no for an op that
/// does one thing to one card, a count for an op that moves N cards, an iid for an op that
/// puts an instance on the field. An op whose outcome a yes/no cannot express must not report
/// one — "trash 3, trashed 2" is neither `Took` nor `Failed` to a "for each card trashed" reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpReportData<I: crate::IdentityFamily> {
    /// A completed field departure, retaining the actual pre-departure characteristics.
    LeftField {
        iid: I::Instance,
        facts: Option<Box<crate::CardAtEventData<I>>>,
    },
    /// Member receipts in request order; prevention never changes another member's receipt.
    Simultaneous {
        members: Vec<OpReportData<I>>,
        complete: bool,
    },
    /// One hand card actually publicly revealed and held for routing.
    HandRevealed(RevealedHandCardData<I>),
    /// One Security top card actually publicly revealed and held for routing.
    SecurityRevealed(crate::RevealedCardReceiptData<I>),
    /// Cards actually moved from a hand to its owner's trash.
    TrashedHandCards {
        cards: Vec<CardId>,
        complete: bool,
    },
    /// Public trash cards actually returned to a deck; completion remains separate.
    ReturnedCards {
        cards: Vec<CardId>,
        complete: bool,
    },
    /// Public trash cards actually placed under `host`, in placement order.
    PlacedCards {
        host: I::Instance,
        cards: Vec<CardId>,
        complete: bool,
    },
    /// The actual public batch produced by BeginReveal; partial reveals still have a handle.
    RevealBatch {
        batch: RevealBatchData<I>,
        revealed: usize,
        complete: bool,
    },
    /// The op did what it says. Also the report of every op that cannot be blocked (a turn-level
    /// flag, a scheduled end-of-turn leave, …): such an op IS its own proof of effect. An op that
    /// moves cards or the memory marker is not one of these — an empty zone or a marker already
    /// at its ±10 bound (§1-4-2) leaves it having done nothing, which is [`OpReport::Failed`].
    ///
    /// Also the report of `PlayThisSecurityCardEndOfBattle`, whose landing is deferred until
    /// after the §13-1-8-3 battle. Its instance does not exist while this report is built.
    /// Immediate Option placements instead report their actual landing at their own op index.
    Took,
    InspectedEgg(crate::InspectedEgg<I>),
    /// A guarded op was blocked — immunity, a "can't be X" prohibition, a §15-8-5 prevention or
    /// redirect, a play lock, or the target was already gone / already in the state asked for.
    Failed,
    /// `Op::Delete`: the target really left the field as a deletion (trashed or, for a token,
    /// removed from the game). A `Replace::MoveTo` redirect is NOT a deletion and reports
    /// [`OpReport::Failed`]; where the replacement sent the card is read from the board, not
    /// from this report — no shipped effect asks, and a destination on every deletion would be
    /// a field carried for nobody.
    Deleted(I::Instance),
    /// An actual deletion with its final on-field characteristics.
    DeletedWithFacts(DeletedDigimonData<I>),
    /// The op put ONE instance on the field and this is it — so a continuation can read "that
    /// Digimon" on the post-op board (Q1494) instead of diffing the board or guessing the next
    /// id. A play (new instance), a DNA digivolution (§8-2-2-1: the result is a new card), a
    /// hatch or a play into the breeding area (new instance there), a placed Option, and the
    /// §6-4 breeding move (the instance it moved) all answer this way; an effect that must tell a
    /// play from a digivolution has the op it issued. An Option "played" by an effect is used and
    /// trashed, which is [`OpReport::Took`] (no instance).
    Played(I::Instance),
    /// The op put SEVERAL instances on the field — tokens, the chosen cards of a reveal, every
    /// named card under a host — in op order. `complete` is the handler's verdict on whether the
    /// amount the op asked for was fully applied (a "play N" whose Nth play a lock barred was
    /// not), so a partial landing still hands out the instances that did enter.
    PlayedMany {
        iids: Vec<I::Instance>,
        complete: bool,
    },
    /// `Op::ReturnDigivolutionCardToHand`: the one digivolution card really moved, and where it
    /// went — the op's text offers the hand or the deck bottom, and a continuation that acts on
    /// "the card returned to the hand" must not act on one that went to the deck.
    MovedTo {
        destination: CardDestination,
        public_card: Option<CardId>,
    },
    /// A reveal's actual exposed count and its actual hand additions are separate results.
    /// `complete` keeps the reveal operation's contract: all requested cards were revealed.
    Revealed {
        revealed: usize,
        to_hand: usize,
        complete: bool,
    },
    /// The op moved a NUMBER of things and `actual` is how many really moved, judged by the
    /// handler after every guard, lock, empty zone and redirect. `complete` is whether the amount
    /// the op asked for was fully applied — a "trash N" is complete iff all N went, a
    /// ＜De-Digivolve N＞ whenever it was not blocked (§16-12 legally peels fewer). It is the
    /// report's own definition, not a rule: only the cost gate ([`Applied::cost_paid`], §15-7)
    /// turns "not complete" into "the effect stops". The two are reported together because a
    /// "for each card trashed" reader wants `actual` even when a cost reader calls the op unmet.
    Counted {
        subject: CountSubjectData<I>,
        actual: usize,
        complete: bool,
    },
}

pub type OpReport = OpReportData<crate::RuntimeIdentities>;

impl OpReport {
    pub(in crate::internals) fn loop_value(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::LeftField { iid, facts } => json!(["LeftField", iid, facts]),
            Self::Simultaneous { members, complete } => json!([
                "Simultaneous",
                members.iter().map(Self::loop_value).collect::<Vec<_>>(),
                complete
            ]),
            Self::HandRevealed(card) => json!(["HandRevealed", card]),
            Self::SecurityRevealed(card) => json!(["SecurityRevealed", card]),
            Self::TrashedHandCards { cards, complete } => {
                json!(["TrashedHandCards", cards, complete])
            }
            Self::ReturnedCards { cards, complete } => json!(["ReturnedCards", cards, complete]),
            Self::PlacedCards {
                host,
                cards,
                complete,
            } => json!(["PlacedCards", host, cards, complete]),
            Self::RevealBatch {
                batch,
                revealed,
                complete,
            } => json!(["RevealBatch", batch, revealed, complete]),
            Self::Took => json!(["Took"]),
            Self::InspectedEgg(egg) => json!(["InspectedEgg", egg]),
            Self::Failed => json!(["Failed"]),
            Self::Deleted(iid) => json!(["Deleted", iid]),
            Self::DeletedWithFacts(DeletedDigimon { iid, fact, card }) => {
                let fact = match fact {
                    DeletedFact::Level(level) => json!(["Level", level]),
                    DeletedFact::PlayCost(cost) => json!(["PlayCost", cost]),
                };
                json!(["DeletedWithFacts", iid, fact, card])
            }
            Self::Played(iid) => json!(["Played", iid]),
            Self::PlayedMany { iids, complete } => json!(["PlayedMany", iids, complete]),
            Self::MovedTo {
                destination,
                public_card,
            } => {
                let destination = match destination {
                    CardDestination::Hand => json!(["Hand"]),
                    CardDestination::DeckBottom => json!(["DeckBottom"]),
                    CardDestination::EggDeckBottom => json!(["EggDeckBottom"]),
                    CardDestination::Security { bottom } => json!(["Security", bottom]),
                };
                json!(["MovedTo", destination, public_card])
            }
            Self::Revealed {
                revealed,
                to_hand,
                complete,
            } => json!(["Revealed", revealed, to_hand, complete]),
            Self::Counted {
                subject,
                actual,
                complete,
            } => {
                let subject = match subject {
                    CountSubject::Cards => json!(["Cards"]),
                    CountSubject::DigivolutionCards { host } => json!(["DigivolutionCards", host]),
                    CountSubject::Peeled { host } => json!(["Peeled", host]),
                    CountSubject::LinkCards { host } => json!(["LinkCards", host]),
                    CountSubject::Targets => json!(["Targets"]),
                    CountSubject::Memory => json!(["Memory"]),
                };
                json!(["Counted", subject, actual, complete])
            }
        }
    }
}

impl<I: crate::IdentityFamily> OpReportData<I> {
    /// Ordinary batches complete only when every declared member completes.
    pub fn simultaneous(members: Vec<OpReportData<I>>) -> Self {
        let complete = !members.is_empty() && members.iter().all(Self::took);
        Self::Simultaneous { members, complete }
    }

    /// `Took` when `ok`, else `Failed` — for a handler whose guard is a single boolean.
    pub fn taken_if(ok: bool) -> Self {
        if ok {
            OpReportData::<I>::Took
        } else {
            OpReportData::<I>::Failed
        }
    }

    /// The `Op::Delete` report from `Sim::delete`'s boolean.
    pub fn deletion(iid: I::Instance, removed: bool) -> Self {
        if removed {
            OpReportData::<I>::Deleted(iid)
        } else {
            OpReportData::<I>::Failed
        }
    }

    /// The `Op::PlayCardFromZone` report: `Played(iid)` when the new instance entered, `Took`
    /// for a card that was played but left no instance (an Option used and trashed), `Failed`
    /// when the play was blocked.
    pub fn play(entered: Option<I::Instance>, happened: bool) -> Self {
        match entered {
            Some(iid) => OpReportData::<I>::Played(iid),
            None => Self::taken_if(happened),
        }
    }

    /// The report of an op that either put one instance on the field or did nothing — a hatch,
    /// a breeding play, a placed Option, a DNA digivolution.
    pub fn entered(iid: Option<I::Instance>) -> Self {
        Self::play(iid, false)
    }

    /// A counted op: `actual` of `subject` moved, and the handler's own `complete` verdict.
    pub fn counted(subject: CountSubjectData<I>, actual: usize, complete: bool) -> Self {
        OpReportData::<I>::Counted {
            subject,
            actual,
            complete,
        }
    }

    /// A digivolution-card removal that asked for `requested` cards and removed `actual`
    /// (complete iff all were removed — the "trash / return N" shape).
    pub fn dv_removed(host: I::Instance, requested: usize, actual: usize) -> Self {
        Self::counted(
            CountSubjectData::<I>::DigivolutionCards { host },
            actual,
            actual == requested,
        )
    }

    /// A ＜De-Digivolve＞ that was not blocked and peeled `actual` cards off `host` — complete
    /// whatever the number, because §16-12 stopping early is the rule working, not a block. This
    /// is the one place a zero is not a failure: a Lv.3 top or an empty pile peels nothing and
    /// still did what it says. A card reading this as a step 1 would need that spelled out.
    pub fn peeled(host: I::Instance, actual: usize) -> Self {
        Self::counted(CountSubjectData::<I>::Peeled { host }, actual, true)
    }

    /// A multi-instance play: the instances that entered, and whether that was all of them.
    pub fn played_many(iids: Vec<I::Instance>, complete: bool) -> Self {
        OpReportData::<I>::PlayedMany { iids, complete }
    }

    /// A single-card move that reached `to`.
    pub fn moved_to(destination: CardDestination, public_card: Option<CardId>) -> Self {
        OpReportData::<I>::MovedTo {
            destination,
            public_card,
        }
    }

    /// The instance a play op put on the field, if it put one there (the first, for a
    /// multi-instance play).
    pub fn new_instance(&self) -> Option<I::Instance> {
        match self {
            OpReportData::<I>::Played(iid) => Some(iid.clone()),
            OpReportData::<I>::PlayedMany { iids, .. } => iids.first().cloned(),
            _ => None,
        }
    }

    /// Whether the op did what it says (see the variant docs; a partial count or a partial
    /// multi-play did not).
    pub fn took(&self) -> bool {
        match self {
            OpReportData::<I>::Simultaneous { complete, .. } => *complete,
            OpReportData::<I>::Took
            | OpReportData::<I>::Deleted(_)
            | OpReportData::<I>::LeftField { .. }
            | OpReportData::<I>::DeletedWithFacts(_)
            | OpReportData::<I>::Played(_)
            | OpReportData::<I>::MovedTo { .. }
            | OpReportData::<I>::HandRevealed(_)
            | OpReportData::<I>::SecurityRevealed(_)
            | OpReportData::<I>::InspectedEgg(_) => true,
            OpReportData::<I>::Failed => false,
            OpReportData::<I>::PlayedMany { complete, .. }
            | OpReportData::<I>::Counted { complete, .. }
            | OpReportData::<I>::Revealed { complete, .. }
            | OpReportData::<I>::RevealBatch { complete, .. }
            | OpReportData::<I>::TrashedHandCards { complete, .. }
            | OpReportData::<I>::ReturnedCards { complete, .. }
            | OpReportData::<I>::PlacedCards { complete, .. } => *complete,
        }
    }

    /// How many things the op really did: the count of a counted op, the instances of a play,
    /// one for a single-target op that took effect, zero for one that did not.
    pub fn count(&self) -> usize {
        match self {
            OpReportData::<I>::Simultaneous { members, .. } => {
                members.iter().map(Self::count).sum()
            }
            OpReportData::<I>::Took
            | OpReportData::<I>::Deleted(_)
            | OpReportData::<I>::LeftField { .. }
            | OpReportData::<I>::DeletedWithFacts(_)
            | OpReportData::<I>::Played(_)
            | OpReportData::<I>::MovedTo { .. }
            | OpReportData::<I>::HandRevealed(_)
            | OpReportData::<I>::SecurityRevealed(_)
            | OpReportData::<I>::InspectedEgg(_) => 1,
            OpReportData::<I>::Failed => 0,
            OpReportData::<I>::PlayedMany { iids, .. } => iids.len(),
            OpReportData::<I>::TrashedHandCards { cards, .. }
            | OpReportData::<I>::ReturnedCards { cards, .. }
            | OpReportData::<I>::PlacedCards { cards, .. } => cards.len(),
            OpReportData::<I>::Counted { actual, .. } => *actual,
            OpReportData::<I>::Revealed { revealed, .. }
            | OpReportData::<I>::RevealBatch { revealed, .. } => *revealed,
        }
    }
}

/// The report of one op batch, in op order (see the module doc).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedData<I: crate::IdentityFamily> {
    reports: Vec<OpReportData<I>>,
}

pub type Applied = AppliedData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> AppliedData<I> {
    #[cfg(test)]
    pub(crate) fn test_from_reports(reports: Vec<OpReportData<I>>) -> Self {
        Self::from_reports(reports)
    }

    /// The member receipts of a simultaneous operation; ordinary operations have no members.
    pub fn members(&self, index: usize) -> &[OpReportData<I>] {
        match self.reports.get(index) {
            Some(OpReportData::<I>::Simultaneous { members, .. }) => members,
            _ => &[],
        }
    }

    fn leaves(&self) -> impl Iterator<Item = &OpReportData<I>> {
        self.reports.iter().flat_map(|report| match report {
            OpReportData::<I>::Simultaneous { members, .. } => members.as_slice(),
            other => std::slice::from_ref(other),
        })
    }
    /// Build from per-op reports (in op order). `Sim::apply_sequence` is the normal producer; sites
    /// that apply a batch op-by-op (the `[Security]` marker loop) concatenate.
    pub(in crate::internals) fn from_reports(reports: Vec<OpReportData<I>>) -> Self {
        Self { reports }
    }

    /// Append one op's report (op order is preserved).
    pub(in crate::internals) fn push(&mut self, report: OpReportData<I>) {
        self.reports.push(report);
    }

    /// Append another batch's reports after this one's (op order preserved).
    pub(in crate::internals) fn extend(&mut self, other: AppliedData<I>) {
        self.reports.extend(other.reports);
    }

    /// The per-op reports, in op order.
    pub fn reports(&self) -> &[OpReportData<I>] {
        &self.reports
    }

    /// Whether the op completed its handler-defined requirement, NOT whether any part happened.
    /// Read `count` or the relevant result accessor for actual quantities. Out-of-range is false.
    pub fn took_effect(&self, op_index: usize) -> bool {
        self.reports
            .get(op_index)
            .is_some_and(OpReportData::<I>::took)
    }

    /// How many things the batch's `op_index`-th op really did — "for each card trashed by this
    /// effect" reads the trash op's slot. `0` for an index outside the batch. Each op answers for
    /// itself: an effect that spreads one question over several ops adds their slots, and says
    /// so, rather than reading a total that would silently fold in ops it did not mean.
    pub fn count(&self, op_index: usize) -> usize {
        self.reports
            .get(op_index)
            .map_or(0, OpReportData::<I>::count)
    }

    /// Public hand cards actually trashed by this batch, including partial processing.
    pub fn trashed_hand_cards(&self) -> impl Iterator<Item = &CardId> {
        self.leaves().flat_map(|report| match report {
            OpReportData::<I>::TrashedHandCards { cards, .. } => cards.as_slice(),
            _ => &[],
        })
    }

    fn single_report(&self, op_index: usize) -> Option<&OpReportData<I>> {
        self.reports.get(op_index).map(|report| match report {
            OpReportData::<I>::Simultaneous { members, .. } if members.len() == 1 => &members[0],
            other => other,
        })
    }

    /// The public card actually moved by this single-card return; hidden identities stay hidden.
    pub fn moved_card(&self, op_index: usize) -> Option<&CardId> {
        match self.single_report(op_index) {
            Some(OpReportData::<I>::MovedTo { public_card, .. }) => public_card.as_ref(),
            _ => None,
        }
    }

    /// Public cards actually returned by this op, including a partial return.
    pub fn returned_cards(&self, op_index: usize) -> &[CardId] {
        match self.single_report(op_index) {
            Some(OpReportData::<I>::ReturnedCards { cards, .. }) => cards,
            _ => &[],
        }
    }

    /// Public cards this op actually placed under `host`, including a partial placement.
    pub fn placed_cards(
        &self,
        op_index: usize,
        host: I::Instance,
    ) -> impl Iterator<Item = &CardId> {
        self.reports
            .get(op_index)
            .into_iter()
            .flat_map(|report| match report {
                OpReportData::<I>::Simultaneous { members, .. } => members.as_slice(),
                other => std::slice::from_ref(other),
            })
            .flat_map(move |report| match report {
                OpReportData::<I>::PlacedCards {
                    host: placed_host,
                    cards,
                    ..
                } if *placed_host == host => cards.as_slice(),
                _ => &[],
            })
    }

    /// Cards actually added to hand by a reveal-and-route op. The reveal count (`count`) and
    /// completion (`took_effect`) do not answer this. Other ops / missing slots report zero.
    pub fn revealed_to_hand(&self, op_index: usize) -> usize {
        match self.reports.get(op_index) {
            Some(OpReportData::<I>::Revealed { to_hand, .. }) => *to_hand,
            _ => 0,
        }
    }

    /// The actual single Security receipt, only after its public disclosure succeeded.
    pub fn revealed_security_card(
        &self,
        op_index: usize,
    ) -> Option<crate::RevealedCardReceiptData<I>> {
        match self.reports.get(op_index) {
            Some(OpReportData::<I>::SecurityRevealed(card)) => Some(card.clone()),
            _ => None,
        }
    }

    /// The actual held hand card, only after public disclosure succeeded.
    pub fn revealed_hand_card(&self, op_index: usize) -> Option<RevealedHandCardData<I>> {
        match self.reports.get(op_index) {
            Some(OpReportData::<I>::HandRevealed(card)) => Some(card.clone()),
            _ => None,
        }
    }

    pub fn inspected_egg(&self, op_index: usize) -> Option<crate::InspectedEgg<I>> {
        match self.reports.get(op_index) {
            Some(OpReportData::InspectedEgg(egg)) => Some(egg.clone()),
            _ => None,
        }
    }

    /// The actual BeginReveal or InspectSecurity handle, including a short or empty collection.
    pub fn reveal_batch(&self, op_index: usize) -> Option<RevealBatchData<I>> {
        match self.reports.get(op_index) {
            Some(OpReportData::<I>::RevealBatch { batch, .. }) => Some(batch.clone()),
            _ => None,
        }
    }

    /// §15-7-2 / §15-7-3: whether EVERY op of this batch took effect — the "by X" content was
    /// executed in full, so the post-condition may follow. An empty batch is vacuously paid.
    pub fn cost_paid(&self) -> bool {
        self.reports.iter().all(OpReportData::<I>::took)
    }

    /// Whether this batch really deleted `iid` (an `Op::Delete` that removed it).
    pub fn deleted(&self, iid: I::Instance) -> bool {
        self.deleted_iids().any(|deleted| deleted == iid)
    }

    /// The deleted target's actual characteristics, never a selected or redirected card's.
    pub fn deleted_facts(&self, iid: I::Instance) -> Option<&DeletedDigimonData<I>> {
        self.leaves().find_map(|report| match report {
            OpReportData::<I>::DeletedWithFacts(facts) if facts.iid == iid => Some(facts),
            _ => None,
        })
    }

    /// Characteristics captured immediately before a completed departure or requested deletion.
    pub fn departed_card(&self, iid: I::Instance) -> Option<&crate::CardAtEventData<I>> {
        self.leaves().find_map(|report| match report {
            OpReportData::<I>::LeftField { iid: target, facts } if *target == iid => {
                facts.as_deref()
            }
            OpReportData::<I>::DeletedWithFacts(deleted) if deleted.iid == iid => {
                deleted.card.as_deref()
            }
            _ => None,
        })
    }

    /// The requested level, if the deleted target had one.
    pub fn deleted_level(&self, iid: I::Instance) -> crate::CardNumber<u8> {
        crate::CardNumber::from_option((|| match self.deleted_facts(iid)?.fact {
            DeletedFact::Level(level) => level,
            _ => None,
        })())
    }

    /// The requested play cost, if the deleted target had one.
    pub fn deleted_play_cost(&self, iid: I::Instance) -> crate::CardNumber<i32> {
        crate::CardNumber::from_option((|| match self.deleted_facts(iid)?.fact {
            DeletedFact::PlayCost(cost) => cost,
            _ => None,
        })())
    }

    /// How many Digimon this batch really deleted ("for each Digimon deleted by this effect").
    pub fn deleted_count(&self) -> usize {
        self.deleted_iids().count()
    }

    /// The iids this batch really deleted, in op order.
    pub fn deleted_iids(&self) -> impl Iterator<Item = I::Instance> + '_ {
        self.leaves().filter_map(|r| match r {
            OpReportData::<I>::Deleted(iid) => Some(iid.clone()),
            OpReportData::<I>::DeletedWithFacts(facts) => Some(facts.iid.clone()),
            _ => None,
        })
    }

    /// The instances this batch put on the field, in op order (Q1494: read them on the post-op
    /// board) — one per [`OpReportData::<I>::Played`], every one of a [`OpReportData::<I>::PlayedMany`].
    pub fn played(&self) -> Vec<I::Instance> {
        self.leaves()
            .flat_map(|r| match r {
                OpReportData::<I>::Played(iid) => vec![iid.clone()],
                OpReportData::<I>::PlayedMany { iids, .. } => iids.clone(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// How many digivolution cards this batch really trashed or returned to the deck from
    /// `host` — after any redirect (a Tactimon redirect counts the cards taken from ITS stack,
    /// reported against the op's own target) and any per-card guard. A ＜De-Digivolve＞ peel is
    /// not counted here (Q4563 — read [`AppliedData::<I>::peeled`]).
    pub fn trashed_dv(&self, host: I::Instance) -> usize {
        self.count_of(CountSubjectData::<I>::DigivolutionCards { host })
    }

    /// Whether the batch trashed or returned ANY digivolution card from ANY host ("if this effect
    /// didn't trash", EX7-067). A peel does not answer yes (Q4563).
    pub fn trashed_any_dv(&self) -> bool {
        self.leaves().any(|r| {
            matches!(
                r,
                OpReportData::<I>::Counted {
                    subject: CountSubjectData::<I>::DigivolutionCards { .. },
                    actual,
                    ..
                } if *actual > 0
            )
        })
    }

    /// How many cards this batch's ＜De-Digivolve＞s peeled off the top of `host`'s stack.
    pub fn peeled(&self, host: I::Instance) -> usize {
        self.count_of(CountSubjectData::<I>::Peeled { host })
    }

    /// How many field instances the batch's `op_index`-th grant really landed on ("each Digimon
    /// this effect gave ＜Blocker＞"). `0` for an index outside the batch or an op that is not a
    /// grant. Per-op like [`AppliedData::<I>::count`], never a batch total: two grants on one Digimon are
    /// two ops, and adding them answers 2 to a question about how many Digimon.
    pub fn granted_to(&self, op_index: usize) -> usize {
        match self.reports.get(op_index) {
            Some(OpReportData::<I>::Counted {
                subject: CountSubjectData::<I>::Targets,
                actual,
                ..
            }) => *actual,
            _ => 0,
        }
    }

    /// Where the batch's `op_index`-th op moved its card, for an op that reports a destination;
    /// `None` when it moved nothing or is not that kind of op (or the index is outside the batch).
    pub fn destination(&self, op_index: usize) -> Option<CardDestination> {
        match self.single_report(op_index) {
            Some(OpReportData::<I>::MovedTo { destination, .. }) => Some(*destination),
            _ => None,
        }
    }

    /// The sum of `actual` over every counted op of `subject`.
    fn count_of(&self, subject: CountSubjectData<I>) -> usize {
        self.leaves()
            .filter_map(|r| match r {
                OpReportData::<I>::Counted {
                    subject: s, actual, ..
                } if s == &subject => Some(*actual),
                OpReportData::<I>::TrashedHandCards { cards, .. }
                | OpReportData::<I>::ReturnedCards { cards, .. }
                | OpReportData::<I>::PlacedCards { cards, .. }
                    if subject == CountSubjectData::<I>::Cards =>
                {
                    Some(cards.len())
                }
                _ => None,
            })
            .sum()
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for CountSubjectData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> CountSubjectData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CountSubjectData<J>, M::Error> {
        Ok(match self {
            Self::Cards => CountSubjectData::Cards,
            Self::DigivolutionCards { host } => CountSubjectData::DigivolutionCards {
                host: mapper.instance(host)?,
            },
            Self::Peeled { host } => CountSubjectData::Peeled {
                host: mapper.instance(host)?,
            },
            Self::LinkCards { host } => CountSubjectData::LinkCards {
                host: mapper.instance(host)?,
            },
            Self::Targets => CountSubjectData::Targets,
            Self::Memory => CountSubjectData::Memory,
        })
    }
}

impl<I: crate::IdentityFamily> DeletedDigimonData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DeletedDigimonData<J>, M::Error> {
        let Self { iid, fact, card } = self;
        Ok(DeletedDigimonData::<J> {
            iid: mapper.instance(iid)?,
            fact,
            card: (card)
                .map(|value| Ok(Box::new((*(value)).map_references(mapper)?)))
                .transpose()?,
        })
    }
}

impl<I: crate::IdentityFamily> OpReportData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<OpReportData<J>, M::Error> {
        Ok(match self {
            Self::LeftField { iid, facts } => OpReportData::LeftField {
                iid: mapper.instance(iid)?,
                facts: (facts)
                    .map(|value| Ok(Box::new((*(value)).map_references(mapper)?)))
                    .transpose()?,
            },
            Self::Simultaneous { members, complete } => OpReportData::Simultaneous {
                members: (members)
                    .into_iter()
                    .map(|value| value.map_references(mapper))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                complete,
            },
            Self::SecurityRevealed(card) => {
                OpReportData::SecurityRevealed(card.map_references(mapper)?)
            }
            Self::HandRevealed(field0) => {
                OpReportData::HandRevealed((field0).map_references(mapper)?)
            }
            Self::TrashedHandCards { cards, complete } => {
                OpReportData::TrashedHandCards { cards, complete }
            }
            Self::ReturnedCards { cards, complete } => {
                OpReportData::ReturnedCards { cards, complete }
            }
            Self::PlacedCards {
                host,
                cards,
                complete,
            } => OpReportData::PlacedCards {
                host: mapper.instance(host)?,
                cards,
                complete,
            },
            Self::RevealBatch {
                batch,
                revealed,
                complete,
            } => OpReportData::RevealBatch {
                batch: (batch).map_references(mapper)?,
                revealed,
                complete,
            },
            Self::Took => OpReportData::Took,
            Self::InspectedEgg(egg) => OpReportData::InspectedEgg(egg.map_references(mapper)?),
            Self::Failed => OpReportData::Failed,
            Self::Deleted(field0) => OpReportData::Deleted(mapper.instance(field0)?),
            Self::DeletedWithFacts(field0) => {
                OpReportData::DeletedWithFacts((field0).map_references(mapper)?)
            }
            Self::Played(field0) => OpReportData::Played(mapper.instance(field0)?),
            Self::PlayedMany { iids, complete } => OpReportData::PlayedMany {
                iids: (iids)
                    .into_iter()
                    .map(|value| mapper.instance(value))
                    .collect::<Result<Vec<_>, M::Error>>()?,
                complete,
            },
            Self::MovedTo {
                destination,
                public_card,
            } => OpReportData::MovedTo {
                destination,
                public_card,
            },
            Self::Revealed {
                revealed,
                to_hand,
                complete,
            } => OpReportData::Revealed {
                revealed,
                to_hand,
                complete,
            },
            Self::Counted {
                subject,
                actual,
                complete,
            } => OpReportData::Counted {
                subject: (subject).map_references(mapper)?,
                actual,
                complete,
            },
        })
    }
}

impl<I: crate::IdentityFamily> AppliedData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<AppliedData<J>, M::Error> {
        let Self { reports } = self;
        Ok(AppliedData::<J> {
            reports: (reports)
                .into_iter()
                .map(|value| value.map_references(mapper))
                .collect::<Result<Vec<_>, M::Error>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_answer_the_step_two_questions() {
        let a = crate::Applied::from_reports(vec![
            crate::OpReport::Deleted(7),
            crate::OpReport::Failed,
            crate::OpReport::Played(9),
            crate::OpReport::dv_removed(3, 2, 1),
            crate::OpReport::Took,
        ]);
        assert!(a.deleted(7));
        assert!(!a.deleted(8));
        assert_eq!(a.deleted_count(), 1);
        assert_eq!(a.deleted_iids().collect::<Vec<_>>(), vec![7]);
        assert_eq!(a.played(), vec![9]);
        assert_eq!(a.trashed_dv(3), 1);
        assert_eq!(a.trashed_dv(4), 0);
        assert!(a.trashed_any_dv());
        assert!(a.took_effect(0));
        assert!(!a.took_effect(1));
        assert!(a.took_effect(2));
        assert!(
            !a.took_effect(3),
            "a partial dv removal did not do what it says"
        );
        assert!(a.took_effect(4));
        assert!(!a.took_effect(99), "out of range reads as not happened");
        assert!(!a.cost_paid());
        assert!(
            crate::Applied::from_reports(vec![crate::OpReport::Took, crate::OpReport::Deleted(1)])
                .cost_paid()
        );
        assert!(
            crate::Applied::from_reports(Vec::new()).cost_paid(),
            "an empty cost is vacuously paid"
        );
    }

    #[test]
    fn constructors_map_handler_booleans() {
        assert_eq!(crate::OpReport::taken_if(true), crate::OpReport::Took);
        assert_eq!(crate::OpReport::taken_if(false), crate::OpReport::Failed);
        assert_eq!(
            crate::OpReport::deletion(4, true),
            crate::OpReport::Deleted(4)
        );
        assert_eq!(crate::OpReport::deletion(4, false), crate::OpReport::Failed);
        assert_eq!(
            crate::OpReport::play(Some(5), true),
            crate::OpReport::Played(5)
        );
        assert_eq!(crate::OpReport::play(None, true), crate::OpReport::Took);
        assert_eq!(crate::OpReport::play(None, false), crate::OpReport::Failed);
        assert_eq!(
            crate::OpReport::entered(Some(6)),
            crate::OpReport::Played(6)
        );
        assert_eq!(crate::OpReport::entered(None), crate::OpReport::Failed);
        assert!(crate::OpReport::dv_removed(1, 2, 2).took());
        assert!(!crate::OpReport::dv_removed(1, 2, 1).took());
        assert_eq!(
            crate::OpReport::dv_removed(1, 2, 1),
            crate::OpReport::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: false,
            }
        );
        assert!(
            crate::OpReport::peeled(1, 0).took(),
            "a de-digivolve that legally peeled nothing still took effect"
        );
        assert_eq!(
            crate::OpReport::peeled(1, 0),
            crate::OpReport::Counted {
                subject: CountSubject::Peeled { host: 1 },
                actual: 0,
                complete: true,
            }
        );
    }

    /// Every count shape answers `count`, and only `complete` decides `took`.
    #[test]
    fn a_count_and_its_completeness_are_two_answers() {
        let cards = crate::OpReport::counted(CountSubject::Cards, 2, false);
        assert_eq!(cards.count(), 2);
        assert!(!cards.took(), "2 of 3 is not what a 'trash 3' says");
        let all = crate::OpReport::counted(CountSubject::Cards, 3, true);
        assert_eq!(all.count(), 3);
        assert!(all.took());
        let none = crate::OpReport::counted(CountSubject::Targets, 0, false);
        assert_eq!(none.count(), 0);
        assert!(!none.took());
        let memory = crate::OpReport::counted(CountSubject::Memory, 2, false);
        assert_eq!(memory.count(), 2, "the marker moved 2 of the 3 asked");
        assert!(!memory.took());
        let links = crate::OpReport::counted(CountSubject::LinkCards { host: 4 }, 1, true);
        assert_eq!(links.count(), 1);
        assert!(links.took());
        // The single-target reports count one when they took effect and zero otherwise.
        assert_eq!(crate::OpReport::Took.count(), 1);
        assert_eq!(crate::OpReport::Deleted(2).count(), 1);
        assert_eq!(crate::OpReport::Played(2).count(), 1);
        assert_eq!(crate::OpReport::Failed.count(), 0);
    }

    /// A batch mixing every subject: each reader sees only its own subject, and a peel is
    /// neither a trash nor a return (Q4563).
    #[test]
    fn each_subject_is_read_by_its_own_reader() {
        let a = crate::Applied::from_reports(vec![
            crate::OpReport::counted(CountSubject::Cards, 2, true),
            crate::OpReport::dv_removed(3, 2, 2),
            crate::OpReport::peeled(3, 1),
            crate::OpReport::peeled(5, 2),
            crate::OpReport::counted(CountSubject::LinkCards { host: 3 }, 1, true),
            crate::OpReport::counted(CountSubject::Targets, 3, true),
            crate::OpReport::counted(CountSubject::Targets, 1, false),
            crate::OpReport::dv_removed(6, 1, 0),
        ]);
        assert_eq!(a.count(0), 2);
        assert_eq!(a.count(1), 2);
        assert_eq!(a.count(2), 1);
        assert_eq!(a.count(7), 0);
        assert_eq!(a.count(99), 0, "out of range counts nothing");
        assert_eq!(a.trashed_dv(3), 2, "the peel on host 3 is not a trash");
        assert_eq!(a.trashed_dv(6), 0);
        assert_eq!(a.peeled(3), 1);
        assert_eq!(a.peeled(5), 2);
        assert_eq!(a.peeled(6), 0);
        assert_eq!(a.granted_to(5), 3);
        assert_eq!(
            a.granted_to(6),
            1,
            "a grant that missed one target still counts its own"
        );
        assert_eq!(
            a.granted_to(1),
            0,
            "a digivolution-card trash is not a grant"
        );
        assert_eq!(a.granted_to(99), 0, "out of range grants nothing");
        assert!(a.trashed_any_dv());
        assert!(
            !crate::Applied::from_reports(vec![crate::OpReport::peeled(3, 2)]).trashed_any_dv(),
            "a peel alone does not answer 'this effect trashed digivolution cards'"
        );
        assert!(
            !crate::Applied::from_reports(vec![crate::OpReport::dv_removed(3, 2, 0)])
                .trashed_any_dv(),
            "a trash that removed nothing did not trash"
        );
        assert!(a.took_effect(2), "a peel that was not blocked took effect");
        assert!(!a.took_effect(6), "a grant that missed a target did not");
        assert!(!a.took_effect(7));
        assert!(!a.cost_paid());
    }

    /// Multi-instance plays hand out every iid, in op order, and `complete` alone decides whether
    /// the op took effect — a partial landing still names what entered.
    #[test]
    fn a_multi_play_reports_every_instance_and_its_completeness() {
        let a = crate::Applied::from_reports(vec![
            crate::OpReport::Played(4),
            crate::OpReport::played_many(vec![7, 8], true),
            crate::OpReport::played_many(vec![9], false),
            crate::OpReport::played_many(vec![], false),
        ]);
        assert_eq!(a.played(), vec![4, 7, 8, 9]);
        assert_eq!(a.count(1), 2);
        assert_eq!(a.count(2), 1);
        assert_eq!(a.count(3), 0);
        assert!(a.took_effect(1));
        assert!(
            !a.took_effect(2),
            "one of two chosen plays barred: the op did not do what it says"
        );
        assert!(!a.took_effect(3));
        assert_eq!(
            crate::OpReport::played_many(vec![7, 8], true).new_instance(),
            Some(7)
        );
        assert_eq!(
            crate::OpReport::played_many(vec![], true).new_instance(),
            None
        );
        assert_eq!(crate::OpReport::Played(4).new_instance(), Some(4));
        assert_eq!(crate::OpReport::Took.new_instance(), None);
    }

    /// A two-destination move says where the card went, and only that op answers the question.
    #[test]
    fn a_moved_card_reports_its_destination() {
        let a = crate::Applied::from_reports(vec![
            crate::OpReport::moved_to(CardDestination::Hand, None),
            crate::OpReport::moved_to(CardDestination::DeckBottom, None),
            crate::OpReport::Failed,
            crate::OpReport::Took,
        ]);
        assert_eq!(a.destination(0), Some(CardDestination::Hand));
        assert_eq!(a.destination(1), Some(CardDestination::DeckBottom));
        assert_eq!(a.destination(2), None, "nothing moved");
        assert_eq!(
            a.destination(3),
            None,
            "not a move that names a destination"
        );
        assert_eq!(a.destination(99), None, "out of range");
        assert!(a.took_effect(0) && a.took_effect(1) && !a.took_effect(2));
        assert_eq!(a.count(0), 1);
        assert_eq!(
            crate::OpReport::moved_to(CardDestination::Hand, None).new_instance(),
            None
        );
    }
    #[test]
    fn returned_cards_keep_partial_count_separate_from_cost_completion() {
        let applied = crate::Applied::from_reports(vec![crate::OpReport::ReturnedCards {
            cards: vec!["T-RETURNED".into()],
            complete: false,
        }]);
        assert_eq!(applied.returned_cards(0), &["T-RETURNED".to_string()]);
        assert!(applied.returned_cards(1).is_empty());
        assert_eq!(applied.count(0), 1);
        assert_eq!(applied.count_of(CountSubject::Cards), 1);
        assert!(!applied.took_effect(0));
        assert!(!applied.cost_paid());
        let complete = crate::Applied::from_reports(vec![crate::OpReport::ReturnedCards {
            cards: vec!["T-RETURNED".into()],
            complete: true,
        }]);
        assert!(complete.cost_paid());
    }

    #[test]
    fn placed_receipts_are_scoped_to_the_op_and_host() {
        let applied = crate::Applied::from_reports(vec![
            crate::OpReport::PlacedCards {
                host: 7,
                cards: vec!["T-PLACED".into()],
                complete: false,
            },
            crate::OpReport::ReturnedCards {
                cards: vec!["T-RETURNED".into()],
                complete: true,
            },
            crate::OpReport::PlacedCards {
                host: 8,
                cards: vec!["T-OTHER".into()],
                complete: true,
            },
            crate::OpReport::Failed,
        ]);
        assert_eq!(
            applied.placed_cards(0, 7).cloned().collect::<Vec<_>>(),
            &["T-PLACED".to_string()]
        );
        assert_eq!(
            applied.placed_cards(2, 8).cloned().collect::<Vec<_>>(),
            &["T-OTHER".to_string()]
        );
        for (op, host) in [(0, 8), (1, 7), (2, 7), (3, 7), (99, 7)] {
            assert!(applied.placed_cards(op, host).next().is_none());
        }
        assert!(applied.returned_cards(0).is_empty());
        assert_eq!(applied.count(0), 1);
        assert_eq!(applied.count_of(CountSubject::Cards), 3);
        assert_eq!(applied.trashed_dv(7), 0);
        assert!(!applied.trashed_any_dv());
        assert!(applied.played().is_empty());
        assert!(!applied.took_effect(0));
        assert!(applied.took_effect(2));
        assert!(!applied.cost_paid());
        assert!(crate::Applied::from_reports(vec![applied.reports()[2].clone()]).cost_paid());
    }

    #[test]
    fn placed_cards_include_simultaneous_members_without_other_hosts() {
        let applied = crate::Applied::from_reports(vec![crate::OpReport::simultaneous(vec![
            crate::OpReport::PlacedCards {
                host: 7,
                cards: vec!["A".into()],
                complete: true,
            },
            crate::OpReport::PlacedCards {
                host: 8,
                cards: vec!["B".into()],
                complete: true,
            },
            crate::OpReport::Failed,
            crate::OpReport::PlacedCards {
                host: 7,
                cards: vec!["C".into()],
                complete: true,
            },
        ])]);
        assert_eq!(
            applied
                .placed_cards(0, 7)
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["A", "C"]
        );
        assert!(!applied.cost_paid());
    }
}

#[cfg(test)]
mod report_projection_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, ForeignReference, LowerReferences};
    use crate::{CardIdentities, Game};

    #[test]
    fn nested_receipts_keep_batch_order_and_reject_another_game() {
        let game = Game::new();
        let raw = crate::Applied::from_reports(vec![
            crate::OpReport::Played(50),
            crate::OpReport::simultaneous(vec![
                crate::OpReport::PlacedCards {
                    host: 50,
                    cards: vec!["T-A".into()],
                    complete: true,
                },
                crate::OpReport::Deleted(51),
            ]),
        ]);
        let projected: AppliedData<CardIdentities> = raw
            .clone()
            .map_references(&mut ExposeReferences::new(&game))
            .unwrap();
        let debug = format!("{projected:?}");
        assert!(!debug.contains("Played(50)"));
        assert!(!debug.contains("Deleted(51)"));
        assert!(projected.took_effect(0));
        assert!(projected.cost_paid());
        assert_eq!(projected.played().len(), 1);
        assert_eq!(projected.deleted_iids().count(), 1);
        assert_eq!(projected.members(1).len(), 2);
        let lowered: Applied = projected
            .clone()
            .map_references(&mut LowerReferences::new(&game))
            .unwrap();
        assert_eq!(lowered, raw);
        assert_eq!(
            projected.map_references(&mut LowerReferences::new(&Game::new())),
            Err(ForeignReference)
        );
    }
}
