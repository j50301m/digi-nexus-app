//! Resolve protection, replacement and per-card guards before executing an operation.
//! Each stage reads current state after any decision; shared leave funnels keep their own checks.
//! Protected timed modifiers retain their duration while the handler suppresses current results.
//! Effect refusals name the protected card and source so the player can see what prevented them.

use super::*;
use crate::sim::protection::{
    Ask, Condition, GuardAnswer, GuardShape, Pile, PileWork, Question, RedirectAnswer,
    RedirectShape, Refused, Settled, Shape, narrowed, pile_work, plan,
};

/// One of the three protection questions, in the order the engine settles them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    /// "Is this whole target protected from this effect?" — the `Sim::immune_to_*` family.
    WholeTarget,
    /// "Does one of the controller's other Digimon replace this trash with one on its own stack?"
    /// — `Sim::poll_would_trash_digivolution`. The stage that asks a player, hence the stage that
    /// suspends: it is why [`Sim::checkpoint`] returns [`Settled`], and why nothing settled before
    /// it may be carried past it.
    ///
    /// §15-8-5-2 puts it BEFORE the per-card guard: the replacement interrupts right before the
    /// cause, and how much of the pile the guard would let go is part of carrying that cause out
    /// (Q2007/Q2008 — a target with no digivolution cards at all still opens the window).
    Redirect,
    /// "Which of the cards on the stack may be taken?" — BT9-109's per-card guard, asked through
    /// [`Reader::stack_positions_open_to_a_trash`]. Settled on the board the redirect stage left
    /// behind, which is the same doctrine the final [`Checked::RunOn`] read already followed.
    PerCardGuard,
}

/// What one stage settled about one op.
enum Verdict {
    /// Nothing settled at this stage stops the op — either nothing was found, or the stage's
    /// classification says the question does not arise for this op and names the rule that says
    /// so ([`GuardAnswer::DoesNotApply`] / [`RedirectAnswer::NotPolled`]). Which whole-target
    /// questions the checkpoint asks at all is the ledger in [`Sim::whole_target_answer`].
    Clear,
    /// The stage settled it: the op does not happen, about this card, for this reason. Whether
    /// the player is SHOWN anything follows from the reason (see the module doc), so the verdict
    /// does not carry a separate display flag — but WHICH cards the line names is the settling
    /// stage's own knowledge, so it says so in `unaffected`: the target for a whole-target
    /// question, each held digivolution card for the per-card guard. `card` stays the card the
    /// REASON is recorded about, which for the guard is the Digimon whose stack kept them.
    Refuse {
        card: Iid,
        reason: FailReason,
        unaffected: Vec<CardRef>,
    },
    /// Some of the cards the op names are protected, and the op still happens: what protection
    /// changes is which cards it reaches. The `shape` is the classification's, and says how — an
    /// answer that stopped the op outright would have refused above instead of arriving here.
    Protected { cards: Vec<Iid>, shape: Shape },
    /// The stage settled the whole op without REFUSING it: a responder replaced the trash with one
    /// on its own stack, so it did happen — elsewhere — or the op reached the pile with nothing in
    /// its window to lose. The report is the op's own, carrying what was really removed (Q2006
    /// judges a "by trashing N" cost on the count, so `Failed` would not answer it).
    ///
    /// Apart from [`Verdict::Refuse`] because neither path is the op being turned down. The
    /// replacement records its own reason where it happens (§15-8-5, the same one the engine's
    /// other prevention windows record) alongside a report that can say cards moved — which a
    /// refusal's report never can. The empty window records nothing: why a pile held no card is
    /// the handler's own knowledge, not protection, and the checkpoint does not speak for it.
    Finished(OpReport),
}

/// Display instructions produced only by the operation checkpoint.
pub(super) struct Announcements {
    suppressed: Vec<Iid>,
}

impl Announcements {
    fn all() -> Self {
        Self {
            suppressed: Vec::new(),
        }
    }

    pub(super) fn suppresses(&self, iid: Iid) -> bool {
        self.suppressed.contains(&iid)
    }
}

/// What will actually happen to the op.
pub(super) enum Checked {
    /// Hand it to the code that performs it, as it was written.
    Run(Announcements),
    /// Perform THIS op in its place: the same action with the protected cards taken out of it. The
    /// handler is given an action, not a filter, so nothing downstream has to know why the list is
    /// shorter — or that a card was ever in it. Boxed: an `Op` is by far the biggest thing here
    /// and this is the rare answer, so the common ones do not pay for it.
    RunInstead(Box<Op>, Announcements),
    /// It happens, in full, to every card it names — and the player is not TOLD it happened to
    /// these. §15-15-5 (Q6274): an opponent's timed modifier lands on a protected card and sleeps
    /// there, so for these cards it has not happened yet, and a log line would claim a keyword
    /// `has_keyword` would deny. Only the line is withheld: whether the modifier is asleep is
    /// re-decided at every read, in `collect_modifiers`, which is untouched.
    ///
    /// The handler is handed the DISPLAY fact and never the protection behind it. "Say nothing
    /// about these" is something an action can carry out; "these are protected" would be the same
    /// question back in the handler in a different spelling.
    RunUnannounced(Announcements),
    /// It happens, to the cards at these stack positions and no others — BT9-109's per-card guard
    /// (Q1922/Q1923), handed on as the cards the handler may take rather than as the guard behind
    /// them. Read AFTER the redirect stage, because that stage pauses and a list of positions read
    /// before it would name cards that had since moved.
    ///
    /// An empty list is a real answer: an op whose payload named nothing takes nothing, which is
    /// not the same as the guard stopping it (that answers [`Checked::DidNotRun`] instead).
    RunOn(Vec<usize>, Announcements),
    /// The handler is never reached, and this is what the op reports. Either the checkpoint refused
    /// it — a `FailReason` recorded — or a stage settled it without one: every card protected
    /// (nothing happened) or the trash moved to a responder's own stack (it happened elsewhere).
    /// The report is the op's own, so the dispatcher returns it unchanged instead of re-deriving a
    /// verdict from what stopped it.
    DidNotRun(OpReport),
}

/// Why a trash takes nothing — a different question from whether it takes nothing.
///
/// Both answers end the op, and they reach a player as different sentences: a card protecting the
/// pile, or a pile with nothing in the op's reach. `open` cannot tell them apart — it is empty
/// either way — so each arm of [`Sim::guard_left`] says which of the two it found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stopped {
    /// Not stopped: the op runs, on whatever `open` leaves it.
    No,
    /// Every position the op could have taken is protected. This is the per-card guard refusing a
    /// trash — the printed sentence is the one the whole-target question answers, a card further
    /// down the same stack — so it is recorded as a refusal carrying the reason all printed
    /// protection carries.
    ByTheGuard,
    /// The op never had a position to lose: a pile holding no digivolution card, or a window of
    /// zero. Nothing to do with protection, and the checkpoint does not answer for a handler's own
    /// reasons — see the module doc for which reasons stay there.
    NothingToTake,
}

/// What one op is left with after the guard, for the op's own reading of the pile.
struct WhatTheGuardLeft {
    /// The stack positions the op may take. This is the instruction the handler is handed.
    open: Vec<usize>,
    /// The positions the op reached for and the guard held — the other half of the same window,
    /// which is what §15-15-5's line names. Empty for the 「選んで」 printing: its pick has not
    /// happened yet at this stage, so its handler settles that half itself.
    held: Vec<usize>,
    /// Whether the trash happens at all — and, when it does not, why. A stopped trash ends before
    /// the redirect window and reports that none of the cards went.
    ///
    /// NOT derived from `open`. An op that named nothing takes nothing without being stopped, and
    /// each printing draws that line in its own place — which is why this is settled per
    /// [`GuardShape`] rather than read off the list afterwards.
    stopped: Stopped,
}

/// The report an op makes when the checkpoint settles it instead of its handler, given how many
/// cards really moved — zero when it was refused or every card was protected, the responder's own
/// count when a redirect took the trash (E-5).
///
/// Read off the op's own entry in the classification rather than decided here. It used to be a
/// four-arm match with a `_ => OpReport::Failed` wildcard, which was right for every op then
/// migrated and would have stayed silently right-looking for one where it was not: mutating it
/// left the whole suite passing but for one assertion. The answer is per-op knowledge — the report
/// an op's handler produces on ITS blocked path, which no other classification implies (＜De-
/// Digivolve＞ reports a COUNT when it works and a plain failure when it is blocked) — so it is
/// written down once, beside the questions, where [`Plan::asks`] cannot be constructed without it.
/// Whether a positional window is stopped, for the two printings that measure one — and by what.
///
/// `window` is how many positions the op could have reached before any guard was consulted, which
/// is what separates the two ways `open` ends up empty: a window of zero had nothing in it to
/// protect, while a window the guard emptied is the guard refusing.
fn positional_stop(guarded_at_all: bool, open_is_empty: bool, window: usize) -> Stopped {
    match (guarded_at_all && open_is_empty, window) {
        (false, _) => Stopped::No,
        (true, 0) => Stopped::NothingToTake,
        (true, _) => Stopped::ByTheGuard,
    }
}

/// Split the positions an op reaches for into the ones `open` leaves it and the ones the guard
/// held — the two halves of one window, so neither can be re-derived from the other later.
fn split_by_guard(
    reached: impl Iterator<Item = usize>,
    open: &[usize],
) -> (Vec<usize>, Vec<usize>) {
    reached.partition(|pos| open.contains(pos))
}

fn report_with(op: &Op, moved: usize) -> OpReport {
    match plan(op).refused() {
        // A caller counting digivolution cards is asking a "by trashing N" question (Q2006), which
        // only a count can answer — `Failed` carries none, so these cannot borrow the answer below.
        Some(Refused::NoneOfTheDigivolutionCards { host, declared }) => OpReport::counted(
            CountSubject::DigivolutionCards { host },
            moved,
            declared.complete(moved),
        ),
        // A whole-op refusal of a counted op is never complete — whatever moved elsewhere, the
        // op named did not happen — and its reader still gets the count under its own subject.
        Some(Refused::NoneOfTheCount { subject }) => OpReport::counted(subject, moved, false),
        Some(Refused::NothingHappened) | None => OpReport::taken_if(moved >= 1),
    }
}

impl Sim<'_> {
    /// Settle every protection stage the checkpoint owns, in order, and hand back what will
    /// actually happen to `op`. Called once from [`Sim::apply_op`], before the dispatch match.
    ///
    /// The loop is the staging: each stage is asked only when the cursor reaches it, so a stage
    /// that pauses cannot leave a later stage holding a read taken before the pause.
    pub(super) fn checkpoint(
        &mut self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Settled<Checked> {
        self.checkpoint_with_stages(
            op,
            source,
            controller,
            generation,
            &[Stage::WholeTarget, Stage::Redirect, Stage::PerCardGuard],
            true,
        )
    }

    pub(super) fn checkpoint_before_redirect(
        &mut self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Settled<Checked> {
        self.checkpoint_with_stages(
            op,
            source,
            controller,
            generation,
            &[Stage::WholeTarget],
            false,
        )
    }

    pub(super) fn checkpoint_after_redirect(
        &mut self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Settled<Checked> {
        self.checkpoint_with_stages(
            op,
            source,
            controller,
            generation,
            &[Stage::WholeTarget, Stage::PerCardGuard],
            true,
        )
    }

    fn checkpoint_with_stages(
        &mut self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        stages: &[Stage],
        finish_guard: bool,
    ) -> Settled<Checked> {
        let mut outcome = Checked::Run(Announcements::all());
        for &s in stages {
            match self.settle_stage(s, op, source, controller, generation)? {
                Verdict::Clear => {}
                // The op does not reach its handler, and it was not turned down — whatever the
                // settling stage had to say about why, it has already said. See
                // [`Verdict::Finished`].
                Verdict::Finished(report) => return Ok(Checked::DidNotRun(report)),
                // The op still happens, so the cursor goes on — a later stage may still refuse it,
                // and a refusal outranks a narrowing. When a later stage takes ownership of
                // anything, it will have to be settled against the op AS NARROWED here, not
                // against the one handed in.
                Verdict::Protected { cards, shape } => {
                    outcome = match shape {
                        Shape::WhichCards => Checked::RunInstead(
                            Box::new(narrowed(op, &cards)),
                            Announcements::all(),
                        ),
                        Shape::LogOnly => {
                            Checked::RunUnannounced(Announcements { suppressed: cards })
                        }
                        Shape::StoreInactive => {
                            for &iid in &cards {
                                if let Some(source) = source {
                                    self.say_unaffected(self.card_ref(iid), source);
                                }
                                self.refuse(Some(iid), FailReason::Immune);
                            }
                            Checked::RunUnannounced(Announcements { suppressed: cards })
                        }
                        // Not reachable: an answer that stops the whole op refuses below rather
                        // than arriving here. Running the op unchanged is the honest reading if one
                        // ever did — it is what the engine does today.
                        Shape::YesNo(_) => Checked::Run(Announcements::all()),
                    };
                }
                Verdict::Refuse {
                    card,
                    reason,
                    unaffected,
                } => {
                    // Shown before the refusal is recorded. See the module doc: protection is the
                    // one refusal a player cannot see on the board, so it says so — about the
                    // cards §15-15-5 leaves standing, which the settling stage named and which are
                    // not always the card the reason is recorded about.
                    if let (FailReason::Immune, Some(source)) = (reason, source) {
                        for stayed in unaffected {
                            self.say_unaffected(stayed, source);
                        }
                    }
                    // The single production point for a protection refusal's reason: recorded
                    // here, once, rather than at each place that could have asked.
                    self.refuse(Some(card), reason);
                    return Ok(Checked::DidNotRun(report_with(op, 0)));
                }
            }
        }
        // The per-card guard's answer is read LAST, off the board the redirect stage left behind,
        // and handed on as the positions the handler may take. Reading it before the poll would
        // name cards from before a pause; asking it again inside the handler would put the
        // question back where this module took it from.
        if let PileWork::Trashes {
            host,
            guard: GuardAnswer::Consults(shape),
            ..
        } = pile_work(op)
            && finish_guard
        {
            let left = self.read_query(|r| r.guard_left(shape, op, source.is_some()))?;
            // §15-15-5 is written per card: a digivolution card the guard held stays where it
            // is whether or not the rest of the window went, so each one gets its line — the
            // same line a wholly held window says through the refusal above. Only an effect's
            // trash has something to be unaffected by.
            if let Some(source) = source {
                for stayed in self.read_query(|r| r.pile_cards(host, &left.held))? {
                    self.say_unaffected(stayed, source);
                }
            }
            outcome = Checked::RunOn(left.open, Announcements::all());
        }
        Ok(outcome)
    }

    /// Settle ONE stage, against the board as it is NOW. Nothing is carried in from an earlier
    /// stage on purpose — see the module doc.
    fn settle_stage(
        &mut self,
        stage: Stage,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Settled<Verdict> {
        match stage {
            Stage::WholeTarget => {
                self.read_op_query(|r| r.settle_whole_target(op, source, controller))
            }
            // A §17 rule trim is not an effect's trash, so it meets no per-card guard: the subject
            // of both printings is an EFFECT ("Effects can't trash [X] …", "When an effect would
            // trash …"), and `source` is what says whether one is resolving.
            Stage::PerCardGuard => {
                self.read_query(|r| r.settle_per_card_guard(op, source.is_some()))
            }
            Stage::Redirect => self.settle_redirect(op, source, generation),
        }
    }

    /// Stage 2: BT10-084's replacement (§15-8-5) — "[Opponent's Turn] When an effect would trash
    /// one of your other Digimon's digivolution cards, you may trash this Digimon's digivolution
    /// cards instead". The stage that asks a player, so the only one that can suspend.
    ///
    /// Two limits ride with the face-down trash's window and neither is carried in the shape: "one
    /// of your OTHER Digimon" is already the responder scan's own requirement, and face state is
    /// not a shape constraint because the responder trashes its own bottom digivolution card
    /// whatever the replaced card's is.
    fn settle_redirect(
        &mut self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Settled<Verdict> {
        // §18-2-4: overwrite processing for immediate-type effects can't be interrupted. Once a
        // replacement is chosen it is carried out to the end, so the ops carrying it never open a
        // second window — even when the responder's own pile gives up nothing (Q2002/Q2004: the
        // replacement stands at requested = N, actual = 0). Without this the redirect is native
        // recursion and two responders with unpayable piles hand the trash back and forth.
        if source.is_some_and(|s| s.overwrite_processing) {
            return Ok(Verdict::Clear);
        }
        let PileWork::Trashes {
            host,
            pile,
            redirect,
            // The guard's output is no part of what the replacement is asked for — see
            // `Self::named_digivolution_count`.
            ..
        } = pile_work(op)
        else {
            return Ok(Verdict::Clear);
        };
        let RedirectAnswer::MustPoll(shape) = redirect else {
            return Ok(Verdict::Clear);
        };
        if !self.read_op_query(|r| r.a_digivolution_card_trash(host, pile))? {
            return Ok(Verdict::Clear);
        }
        let shape = match shape {
            RedirectShape::Fixed(shape) => shape,
            RedirectShape::ChooseWhatTheOpNamed => TrashDigivolutionShape::Choose(Declared::Fixed(
                self.read_op_query(|r| r.named_digivolution_count(op))?,
            )),
        };
        match self.poll_would_trash_digivolution(&[host], shape, generation)? {
            // The trash happened, on the responder's own stack. The op reports what the replacement
            // REALLY removed, because that is what a "by trashing N" cost is judged on (Q2006) — a
            // responder holding no digivolution cards still replaces (Q2002) and pays nothing.
            Some((_, moved)) => {
                // §15-8-5, the same sentence the engine already writes at its three other
                // prevention windows: the cards this op named stayed where they were because
                // someone paid to move the trash elsewhere. Recorded ALONGSIDE a report that can
                // say cards moved, so a reader of both can tell "nothing happened" from "it
                // happened somewhere else" — reading the reason alone would answer neither.
                self.refuse(Some(host), FailReason::Prevented);
                Ok(Verdict::Finished(report_with(op, moved)))
            }
            None => Ok(Verdict::Clear),
        }
    }
}

impl Reader<'_> {
    /// Stage 1: ask each whole-target question the classification says `op` asks, about the card it
    /// says the op asks it about, in the order the engine asks them.
    fn settle_whole_target(
        &self,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Verdict {
        let mut protected: Vec<Iid> = Vec::new();
        let plan = plan(op);
        let Some(shape) = plan.shape() else {
            return Verdict::Clear;
        };
        for ask in plan.asks_list() {
            if self.whole_target_answer(ask, op, source, controller) != Some(true) {
                continue;
            }
            if matches!(shape, Shape::YesNo(_)) {
                // All five whole-target questions are printed protection ("their effects can't
                // …", "isn't affected by …"), and protection is one reason, not five.
                return Verdict::Refuse {
                    card: ask.card,
                    reason: FailReason::Immune,
                    // The target itself: the question was asked ABOUT this card, the op named it,
                    // and it is what stayed.
                    unaffected: vec![self.card_ref(ask.card)],
                };
            }
            if !protected.contains(&ask.card) {
                protected.push(ask.card);
            }
        }
        if protected.is_empty() {
            Verdict::Clear
        } else {
            Verdict::Protected {
                cards: protected,
                shape,
            }
        }
    }
    /// The answer to one whole-target question, or `None` when the checkpoint does not ask it yet.
    ///
    /// The match is exhaustive on purpose: a new protection question cannot be added without
    /// someone deciding whether the checkpoint owns it, and `None` is then a decision that was
    /// written down rather than a question nobody thought about.
    fn whole_target_answer(
        &self,
        ask: &Ask,
        op: &Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Option<bool> {
        // Shared funnels retain their own protection check.
        if !ask.settled_at_the_checkpoint() {
            return None;
        }
        // A question the payload does not reach is settled, not skipped: the checkpoint owns this
        // ask and found nothing that stops the op. `None` stays reserved for a question the
        // checkpoint does not own at all, which is a different thing to be told.
        if !self.condition_holds(ask.condition, op) {
            return Some(false);
        }
        match ask.question {
            Question::StackTrash { .. } => {
                Some(self.immune_to_stack_trash(ask.card, source, controller))
            }
            Question::CurrentEffect => {
                Some(self.immune_to_current_effect(ask.card, source, controller))
            }
            Question::Return => Some(self.immune_to_return(ask.card, source, controller)),
            Question::StackReturn => {
                Some(self.immune_to_stack_return(ask.card, source, controller))
            }
            Question::DeDigivolve => Some(self.immune_to_dedigivolve(ask.card, source, controller)),
            // Reached only for a payload the condition above admitted really is a reduction — a
            // printed "can't have its DP reduced" bars nothing else, so asking it for a raise
            // would block DP being GIVEN.
            Question::DpReduction => {
                Some(self.immune_to_dp_reduction(ask.card, source, controller))
            }
        }
    }
    /// Whether `condition` makes the question worth asking about `op` at all.
    ///
    /// The op is matched, not only the condition: a condition names the payload it reads, so one
    /// paired with a different op would have nothing to read. That pairing belongs to the
    /// classification and is held there by
    /// `a_conditional_question_is_asked_only_about_the_op_whose_payload_it_reads`; the catch-all
    /// arm is where an unpaired one would land, and answering `false` there leaves the question
    /// unasked rather than answered off a payload that is not its own.
    fn condition_holds(&self, condition: Condition, op: &Op) -> bool {
        match (condition, op) {
            (Condition::Always, _) => true,
            // §2-5-3: a card with no DP has none to reduce, and its handler has already turned the
            // op away for that reason. See [`Condition::ReducesDpItHas`] for why both halves are
            // here rather than only the sign.
            (Condition::ChangesDpItHas, Op::ModifyDp { iid, .. } | Op::SetBaseDp { iid, .. }) => {
                self.has_dp(*iid)
            }
            (Condition::ReducesDpItHas, Op::ModifyDp { iid, delta, .. }) => {
                *delta < 0 && self.has_dp(*iid)
            }
            (Condition::ReducesDpItHas | Condition::ChangesDpItHas, _) => false,
        }
    }
    /// Stage 3: BT9-109's per-card guard — "[All Turns] Effects can't trash [X Antibody] in this
    /// Digimon's digivolution cards". It protects a CARD IN THE PILE rather than the Digimon, so
    /// what it settles here is only whether the trash happens at all, and only for the POSITIONAL
    /// printings: a window the guard emptied is refused here, once nobody has replaced the trash.
    /// The 「選んで」 printing declares over guarded cards too (Q1923), so it is never refused here —
    /// a wholly guarded pile reaches its handler, which trashes nothing and says why.
    /// WHICH cards survive is not settled here either — that is the final read, off the same board.
    fn settle_per_card_guard(&self, op: &Op, by_effect: bool) -> Verdict {
        let PileWork::Trashes { host, guard, .. } = pile_work(op) else {
            return Verdict::Clear;
        };
        match guard {
            // The rule that says the guard has no subject on this path is written in the
            // classification, quotable, beside the op it belongs to.
            GuardAnswer::DoesNotApply(_) => Verdict::Clear,
            GuardAnswer::Consults(shape) => {
                let left = self.guard_left(shape, op, by_effect);
                match left.stopped {
                    Stopped::No => Verdict::Clear,
                    // The REASON is recorded about the host — it is the card the op named, and the
                    // only one a reader of the reason has in hand. The player-facing line is not:
                    // §15-15-5 leaves the DIGIVOLUTION CARDS standing, so each card the op would
                    // have taken and the guard held is named. Naming the host there says "X isn't
                    // affected by X" whenever the op is a §15-8-5 redirect onto the source's own
                    // stack.
                    Stopped::ByTheGuard => Verdict::Refuse {
                        card: host,
                        reason: FailReason::Immune,
                        unaffected: self.pile_cards(host, &left.held),
                    },
                    Stopped::NothingToTake => Verdict::Finished(report_with(op, 0)),
                }
            }
        }
    }
    /// How many digivolution positions the op's payload NAMED — the amount a §15-8-5 replacement
    /// carries onto the responder, read before any guard.
    ///
    /// Q1922: protection changes how many cards actually go, never how many the effect asked for —
    /// "trash the bottom 2" over an [X Antibody] is still a request for 2, of which 1 moves.
    /// Q2004/Q2005: the replacement reproduces the ORIGINAL's shape and amount on the responder
    /// (3 stays 3 even where only 2 can go), and only then takes what it can. So the guard is not
    /// consulted here at all — not even collected. What IS excluded is a position the pile does
    /// not have: §4-3-2 makes only the cards below the active top digivolution cards, so an index
    /// past them was never part of the request.
    fn named_digivolution_count(&self, op: &Op) -> u8 {
        // Paired with its own op by the classification; no other payload names positions.
        let Op::TrashDigivolutionAt {
            iid, stack_indices, ..
        } = op
        else {
            return 0;
        };
        let pile = self.stack_positions_open_to_a_trash(*iid, false);
        // A position repeated in the payload names one card, not two.
        let mut named: Vec<usize> = stack_indices
            .iter()
            .filter(|card| card.host == *iid)
            .filter_map(|card| card.resolve(self.game))
            .filter(|&i| i < pile.digivolution_cards)
            .collect();
        named.sort_unstable();
        named.dedup();
        named.len().min(u8::MAX as usize) as u8
    }
    /// Whether an op on `pile` is an effect that "would trash digivolution cards" — the §15-8-5
    /// cause BT10-084 replaces.
    ///
    /// How much the pile can actually give up is NOT part of the question. Q2007/Q2008: a target
    /// holding no digivolution cards at all still opens the window, and Q2002/Q2004 say the same
    /// from the responder's side — a replacement neither promises one card nor the full count.
    /// A guard holding every card the op reached for is the same kind of answer, so it does not
    /// close the window either; if nobody replaces, the op goes on to the result it would have
    /// had.
    fn a_digivolution_card_trash(&self, host: Iid, pile: Pile) -> bool {
        match pile {
            // §4-8-1 keeps a face-down card a digivolution card too, and §4-7-9/10 only keeps it
            // out of `stack` (which is why no per-card guard can answer for it).
            // A Tamer's stored cards become digivolution cards only while it is a Digimon.
            Pile::FaceUpDigivolution | Pile::FaceDownDigivolution => self.is_field_digimon(host),
            // Q4563 puts a peel of the active top outside "trashing digivolution cards" in the
            // same answer that puts the cards below inside it, so no op on this pile polls.
            Pile::ActiveTop => false,
            Pile::FaceDownUnderTamer => self.is_tamer_top(host) && self.is_field_digimon(host),
        }
    }
    /// What the per-card guard leaves of the cards `op` would take off its host's stack, read from
    /// the board as it is NOW.
    ///
    /// Each printing divides the pile differently, so each is read against its own payload: a
    /// positional window spends one of its N on a guarded card (Q1922), while a 「選んで」 printing
    /// has no window to spend — it declares over the guarded card too (Q1923), and what this
    /// answers for it is only which of the declared cards the trash may really take.
    fn guard_left(&self, shape: GuardShape, op: &Op, by_effect: bool) -> WhatTheGuardLeft {
        match (shape, op) {
            (
                GuardShape::PositionalWindowFromBottom,
                Op::TrashBottomDigivolution { iid, count },
            ) => {
                let pile = self.stack_positions_open_to_a_trash(*iid, by_effect);
                let window = pile.digivolution_cards.min(count.declared() as usize);
                let (open, held) = split_by_guard(0..window, &pile.open);
                WhatTheGuardLeft {
                    stopped: positional_stop(pile.guarded_at_all, open.is_empty(), window),
                    open,
                    held,
                }
            }
            (GuardShape::PositionalWindowFromTop, Op::TrashTopDigivolution { iid, count }) => {
                let pile = self.stack_positions_open_to_a_trash(*iid, by_effect);
                let window = pile.digivolution_cards.min(*count as usize);
                let lowest = pile.digivolution_cards.saturating_sub(window);
                let (open, held) = split_by_guard(lowest..pile.digivolution_cards, &pile.open);
                WhatTheGuardLeft {
                    stopped: positional_stop(pile.guarded_at_all, open.is_empty(), window),
                    open,
                    held,
                }
            }
            (GuardShape::ChosenSetFilter, Op::TrashChosenDigivolution { iid, .. }) => {
                let pile = self.stack_positions_open_to_a_trash(*iid, by_effect);
                // Q1923 / §15-15-5: a guarded card is still one the player may declare over, so
                // the guard cannot end this op here — the pick is made inside the handler, and
                // what the guard leaves is what that pick is allowed to take. The one thing that
                // ends the op at this stage is a pile holding no digivolution card at all.
                WhatTheGuardLeft {
                    stopped: match pile.digivolution_cards {
                        0 => Stopped::NothingToTake,
                        _ => Stopped::No,
                    },
                    open: pile.open,
                    // Nothing is held at this stage: which declared cards the guard keeps is only
                    // knowable once the player has declared, so the handler says that line.
                    held: Vec::new(),
                }
            }
            (
                GuardShape::NamedSetFilter,
                Op::TrashDigivolutionAt {
                    iid, stack_indices, ..
                },
            ) => {
                let pile = self.stack_positions_open_to_a_trash(*iid, by_effect);
                // With no guard in play the engine has never touched this payload at all — not
                // even to drop an index that is not a digivolution position — and the redirect
                // shape it reproduces is the payload's own size. The handler bounds-checks every
                // index it removes regardless (§4-3-2: only the cards below the top are
                // digivolution cards), so nothing here depends on the payload being clean.
                if !pile.guarded_at_all {
                    return WhatTheGuardLeft {
                        open: stack_indices
                            .iter()
                            .filter(|card| card.host == *iid)
                            .filter_map(|card| card.resolve(self.game))
                            .collect(),
                        stopped: Stopped::No,
                        held: Vec::new(),
                    };
                }
                let named: Vec<usize> = stack_indices
                    .iter()
                    .filter(|card| card.host == *iid)
                    .filter_map(|card| card.resolve(self.game))
                    .filter(|&i| i < pile.digivolution_cards)
                    .collect();
                // Kept in the payload's order, which for a player's set is pick order — the order
                // §15-15-5's per-card line is read in.
                let (open, held) = split_by_guard(named.iter().copied(), &pile.open);
                WhatTheGuardLeft {
                    // An op that named no digivolution position takes nothing without being
                    // stopped — it never had a card to lose. Reaching here at all means a guard is
                    // in play (the unguarded pile returned above), so a payload that DID name one
                    // and came away with nothing was emptied by that guard.
                    stopped: if open.is_empty() && !named.is_empty() {
                        Stopped::ByTheGuard
                    } else {
                        Stopped::No
                    },
                    open,
                    held,
                }
            }
            // A shape paired with an op whose payload it cannot read has nothing to measure, so it
            // narrows nothing and stops nothing. The pairing belongs to the classification and is
            // held there by `a_guard_shape_is_paired_with_the_op_whose_pile_it_divides`.
            _ => WhatTheGuardLeft {
                open: Vec::new(),
                stopped: Stopped::No,
                held: Vec::new(),
            },
        }
    }
    /// The face-up cards at `positions` on `host`'s stack, as the client names them. A
    /// digivolution card has no field instance of its own, so it is named rather than pointed at
    /// — the same shape the two handlers push for a pick the guard held.
    fn pile_cards(&self, host: Iid, positions: &[usize]) -> Vec<CardRef> {
        let Some(inst) = self
            .find_instance(host)
            .and_then(|(p, ix)| self.game.players.get(p)?.battle.get(ix))
        else {
            return Vec::new();
        };
        positions
            .iter()
            .filter_map(|&pos| inst.stack.get(pos))
            .map(|c| {
                c.face_up()
                    .map_or_else(CardRef::hidden, |id| CardRef::named(id.clone()))
            })
            .collect()
    }
    /// The face-up digivolution positions on `iid`'s stack that an EFFECT's trash may take.
    ///
    /// The one place BT9-109's per-card guard is asked. What comes back is positions, never
    /// guards: everything downstream is handed the cards it may take and never learns that a card
    /// was passed over, or why.
    ///
    /// `by_effect` is the subject of the printed line — "EFFECTS can't trash [X Antibody] …" bars
    /// the owner's own effects and costs too (Q1923), but a §17 rule trim is not an effect and
    /// meets no guard. The ＜Fragment≪n≫＞ payment passes `true` unconditionally, a §16-37 keyword
    /// reaction being an effect by definition (Q1920); it is the one caller that never reaches the
    /// dispatcher, exactly as `Sim::delete` is for the whole-target question.
    pub(super) fn stack_positions_open_to_a_trash(
        &self,
        iid: Iid,
        by_effect: bool,
    ) -> crate::state::DigivolutionTrashPositions {
        self.board
            .digivolution_trash_positions(self.registry, iid, by_effect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 5000-DP Digimon, and a DP-less Tamer, to aim a DP change at.
    static DGM: CardDef = CardDef {
        number: "T-DP",
        name: "T-DP",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TMR: CardDef = CardDef {
        number: "T-TMR",
        name: "T-TMR",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn field(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up((card.to_string()).into())],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    /// The Digimon whose effect every op below is applied by. Its card TYPE is load-bearing:
    /// `Sim::immune_to_current_effect` matches "isn't affected by your opponent's DIGIMON effects"
    /// against the source card, not against the controller alone.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "T-SRC",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    /// One `card` on player 1's field, optionally protected. Player 0 is to act, so an effect it
    /// controls is the opponent's — which `Immunity::OpponentDigimonEffects` requires and
    /// `Immunity::DpReduction` does not (EX1-073 prints the latter without a side).
    fn board(card: &'static CardDef, protection: Option<Immunity>) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        let mut inst = field(1, card.number);
        if let Some(immunity) = protection {
            inst.buffs.push(Buff::rule(
                BuffKind::Immune(immunity),
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[1].battle.push(inst);
        g
    }

    fn dp_protected(card: &'static CardDef, protected: bool) -> Game {
        board(card, protected.then_some(Immunity::DpReduction))
    }

    /// The buffs on iid 1, by kind — what actually landed, as opposed to what was announced.
    fn landed(g: &Game) -> Vec<BuffKind> {
        g.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.buffs.iter().map(|b| b.kind.clone()).collect())
            .unwrap_or_default()
    }

    fn run(g: &mut Game, reg: &Registry, op: Op) -> (OpReport, Vec<Refusal>) {
        let mut sim = Sim::new(g, reg, &[]);
        let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
        let report = sim.apply_op(op, Some(src), 0, 0).expect("no pause");
        (report, sim.take_refusals())
    }

    /// The whole point of a [`Condition`]: "can't have its DP reduced" bars a reduction and
    /// nothing else. A checkpoint that asked unconditionally would block DP being GIVEN — the
    /// protection would start hurting the card it protects.
    #[test]
    fn dp_protection_stops_a_reduction_and_leaves_a_raise_alone() {
        let reg = Registry::new(vec![&DGM]);

        let mut g = dp_protected(&DGM, true);
        let (report, refusals) = run(
            &mut g,
            &reg,
            crate::OpData::ModifyDp {
                iid: 1,
                delta: -3000,
                duration: crate::DurationData::ThisTurn,
            },
        );
        assert_eq!(
            report,
            crate::OpReportData::Failed,
            "a reduction is refused"
        );
        assert_eq!(refusals, vec![Refusal::new(Some(1), FailReason::Immune)]);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "DP did not move");

        let mut g = dp_protected(&DGM, true);
        let (report, refusals) = run(
            &mut g,
            &reg,
            crate::OpData::ModifyDp {
                iid: 1,
                delta: 3000,
                duration: crate::DurationData::ThisTurn,
            },
        );
        assert_eq!(
            report,
            crate::OpReportData::Took,
            "a raise is not a reduction"
        );
        assert!(refusals.is_empty(), "nothing refused a raise: {refusals:?}");
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000);
    }

    /// §15-12-2: information changes do not become DP-minus effects when lowering DP.
    #[test]
    fn original_dp_changes_are_not_negative_modifiers() {
        let reg = Registry::new(vec![&DGM]);

        let mut g = dp_protected(&DGM, true);
        let (report, refusals) = run(
            &mut g,
            &reg,
            crate::OpData::SetBaseDp {
                iid: 1,
                value: 1000,
                duration: crate::DurationData::ThisTurn,
            },
        );
        assert_eq!(report, crate::OpReportData::Took);
        assert!(refusals.is_empty());
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000);

        let mut g = dp_protected(&DGM, true);
        let (report, refusals) = run(
            &mut g,
            &reg,
            crate::OpData::SetBaseDp {
                iid: 1,
                value: 9000,
                duration: crate::DurationData::ThisTurn,
            },
        );
        assert_eq!(report, crate::OpReportData::Took);
        assert!(refusals.is_empty(), "{refusals:?}");
        assert_eq!(crate::effective_dp(&g, &reg, 1), 9000);
    }

    /// §2-5-3 comes first, and the checkpoint must not overtake it. A Tamer has no DP to reduce,
    /// so the engine has always turned this away as ineligible — and the reason is what the player
    /// is shown (ADR-0007). Asking about protection before the handler's own gate would rename
    /// this refusal `Immune`, which would tell the player a card protected it.
    #[test]
    fn a_card_with_no_dp_is_ineligible_rather_than_protected() {
        let reg = Registry::new(vec![&TMR]);
        let mut g = dp_protected(&TMR, true);
        let (report, refusals) = run(
            &mut g,
            &reg,
            crate::OpData::ModifyDp {
                iid: 1,
                delta: -3000,
                duration: crate::DurationData::ThisTurn,
            },
        );
        assert_eq!(report, crate::OpReportData::Failed);
        assert_eq!(
            refusals,
            vec![Refusal::new(Some(1), FailReason::NotEligible)],
            "a DP-less target is ineligible, not protected"
        );
    }

    /// One op whose protection answer only gates a battle-log line: what it does, and how to
    /// recognise the line it would have written.
    struct Case {
        label: &'static str,
        card: &'static CardDef,
        op: Op,
        announcement: fn(&ClientEvent) -> bool,
    }

    /// §15-15-5 (Q6274/Q6276): an opponent's timed modifier LANDS on a protected target and sleeps
    /// until the protection lapses, so what protection changes here is not the board but the
    /// battle log — the same defect fixed for `DpChanged`, which announced a DP change
    /// that had not happened. Both halves matter and pull opposite ways: withholding the buff
    /// would break the rule, announcing it would claim something `has_keyword` denies.
    #[test]
    fn a_dormant_modifier_still_lands_and_is_still_not_announced() {
        let reg = Registry::new(vec![&DGM, &TMR, &SRC]);
        let cases = [
            Case {
                label: "keyword",
                card: &DGM,
                op: crate::OpData::GrantKeyword {
                    targets: vec![1],
                    keyword: Kw::Rush,
                    duration: crate::DurationData::ThisTurn,
                },
                announcement: |e| matches!(e, ClientEvent::KeywordChanged { .. }),
            },
            Case {
                label: "restriction",
                card: &DGM,
                op: crate::OpData::Restrict {
                    iid: 1,
                    restriction: Restriction::Attack,
                    duration: crate::DurationData::ThisTurn,
                },
                announcement: |e| matches!(e, ClientEvent::Restricted { .. }),
            },
            Case {
                label: "treat-as",
                card: &TMR,
                op: crate::OpData::TreatTamerAsDigimon {
                    iid: 1,
                    dp: 3000,
                    duration: crate::DurationData::ThisTurn,
                },
                announcement: |e| matches!(e, ClientEvent::DpChanged { .. }),
            },
        ];
        for Case {
            label,
            card,
            op,
            announcement: is_the_announcement,
        } in cases
        {
            let mut g = board(card, Some(Immunity::OpponentDigimonEffects));
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
            sim.apply_op(op.clone(), Some(src), 0, 0).expect("no pause");
            let events = sim.take_events();
            drop(sim);
            let modifiers = landed(&g)
                .into_iter()
                .filter(|k| !matches!(k, BuffKind::Immune(_)))
                .count();
            assert!(
                modifiers >= 1,
                "{label}: the modifier must land on a protected target (§15-15-5) — buffs {:?}",
                landed(&g)
            );
            assert!(
                !events.iter().any(is_the_announcement),
                "{label}: a dormant modifier was announced — {events:?}"
            );

            // The control: the same op on an unprotected target lands AND is announced, so the
            // assertion above is about protection rather than about an op that never logs.
            let mut g = board(card, None);
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(op, Some(src), 0, 0).expect("no pause");
            let events = sim.take_events();
            assert!(
                events.iter().any(is_the_announcement),
                "{label}: an unprotected target must still be announced — {events:?}"
            );
        }
    }

    /// A refused op still has to report what its caller reads. Everything reports "did not happen";
    /// the four that count digivolution cards report zero out of what they asked for, because a
    /// "by trashing N" cost is judged on the count (Q2006) and `Failed` carries no count at all.
    #[test]
    fn a_refused_op_reports_what_its_caller_reads() {
        for (op, label) in [
            (
                crate::OpData::TrashBottomDigivolution {
                    iid: 7,
                    count: Declared::Fixed(2),
                },
                "bottom",
            ),
            (
                crate::OpData::TrashTopDigivolution { iid: 7, count: 1 },
                "top",
            ),
            (
                crate::OpData::TrashChosenDigivolution {
                    iid: 7,
                    count: Declared::Fixed(3),
                    digiburst: true,
                    selected: None,
                },
                "chosen",
            ),
            (
                crate::OpData::TrashDigivolutionAt {
                    iid: 7,
                    stack_indices: vec![0, 2]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(7, position))
                        .collect(),
                    count: None,
                },
                "at-index",
            ),
        ] {
            assert_eq!(
                report_with(&op, 0),
                crate::OpReportData::Counted {
                    subject: CountSubject::DigivolutionCards { host: 7 },
                    actual: 0,
                    complete: false,
                },
                "{label}"
            );
        }
        // The other two of the migrated family carry no count of their own.
        for (op, label) in [
            (
                crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
                "face-down bottom",
            ),
            (crate::OpData::TrashTopOfStack { iid: 7 }, "top of stack"),
        ] {
            assert_eq!(report_with(&op, 0), crate::OpReportData::Failed, "{label}");
        }
        // A blocked peel owes its reader a count of zero under the peel's own subject (Q4563).
        assert_eq!(
            report_with(&crate::OpData::DeDigivolve { iid: 7, max: 2 }, 0),
            crate::OpReportData::Counted {
                subject: CountSubject::Peeled { host: 7 },
                actual: 0,
                complete: false,
            },
            "de-digivolve"
        );
    }

    /// The same reports, for the other way an op ends at the checkpoint: a BT10-084 responder took
    /// the trash onto its own stack. Nothing was refused — cards moved, elsewhere — so what the op
    /// reports is the responder's own count, which is what a "by trashing N" cost is judged on
    /// (Q2006: a responder that could supply only one of two leaves the cost unmet). A migration
    /// that reported this as a plain refusal would answer that question `0` for a redirect that
    /// really paid.
    #[test]
    fn a_redirected_op_reports_what_the_responder_really_removed() {
        assert_eq!(
            report_with(
                &crate::OpData::TrashBottomDigivolution {
                    iid: 7,
                    count: Declared::Fixed(2)
                },
                2
            ),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 7 },
                actual: 2,
                complete: true,
            },
            "all of them: the cost is met"
        );
        assert_eq!(
            report_with(
                &crate::OpData::TrashBottomDigivolution {
                    iid: 7,
                    count: Declared::Fixed(2)
                },
                1
            ),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 7 },
                actual: 1,
                complete: false,
            },
            "Q2006: a responder that could only supply one leaves the cost unmet"
        );
        // Q2002: a responder holding no digivolution cards still replaces, and pays nothing.
        assert_eq!(
            report_with(
                &crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
                0
            ),
            crate::OpReportData::Failed
        );
        assert_eq!(
            report_with(
                &crate::OpData::TrashBottomFacedownDigivolution { iid: 7 },
                1
            ),
            crate::OpReportData::Took
        );
    }

    // ─── The second and third questions: the per-card guard, and the redirect ───

    /// A plain digivolution card to bury, and two the guard can tell apart by name.
    static UNDER: CardDef = under("T-UNDER");
    static A: CardDef = under("T-A");
    static B: CardDef = under("T-B");

    const fn under(number: &'static str) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        }
    }

    /// BT9-109's printed shape, reduced to what the checkpoint reads: while buried, it bars an
    /// effect from trashing a card of its own name out of the stack it sits in. NAME-keyed
    /// (§2-3-1-2), and against ANY source — "EFFECTS can't trash" covers the owner's own (Q1923).
    static SHIELD: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("T-SHIELD") },
                ))]
            }),
        }],
        ..under("T-SHIELD")
    };

    static REDIRECT_GATE: PromptRef = PromptRef::new("r", "r", "r", "r");

    /// BT10-084's shape: an opt-in that takes the trash onto the responder's own stack.
    static RESPONDER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let crate::LiveEvent::WouldTrashDigivolution { shape, .. } = ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !ctx.pick_yesno_prompt(&REDIRECT_GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    let count = match shape {
                        TrashDigivolutionShape::Bottom(n) | TrashDigivolutionShape::Choose(n) => n,
                        TrashDigivolutionShape::Top(n) => Declared::Fixed(n),
                    };
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::TrashBottomDigivolution {
                            iid: me,
                            count,
                        }],
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                },
            },
        )],
        ..under("T-RESP")
    };

    /// A responder that DECLINES and then moves cards into the pile the trash was aimed at. Its
    /// gate is a pause like any other, so it is the board on the far side of that pause that the
    /// trash has to be measured against.
    static SHIFTER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldTrashDigivolution { ref targets, .. } = ctx.event
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if ctx.pick_yesno_prompt(&REDIRECT_GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: targets.first().cloned().expect("fixture target"),
                            indices: vec![0, 1],
                            below_top: false,
                        }],
                        // No replacement is offered, so the trash still lands on its original target —
                        // but on the pile as it is now.
                        |_, _| Ok(crate::OutcomeData::Nothing),
                    ))
                },
            },
        )],
        ..under("T-SHIFT")
    };

    fn pile_reg() -> Registry {
        Registry::new(vec![
            &DGM, &SRC, &UNDER, &A, &B, &SHIELD, &RESPONDER, &SHIFTER,
        ])
    }

    /// An instance whose stack is `cards`, bottom-first — the last entry is the active top.
    fn stacked(iid: Iid, cards: &[&str]) -> Instance {
        Instance {
            stack: cards.iter().map(|c| (*c).to_string().into()).collect(),
            ..field(iid, "")
        }
    }

    /// p0's target buried under `under`, plus p0's `responder` holding one card of its own. p1 is
    /// to act, so the trash aimed at the target is an opponent's effect.
    fn pile_board(under: &[&str], responder: &str) -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        let mut target: Vec<&str> = under.to_vec();
        target.push(DGM.number);
        g.players[0].battle.push(stacked(1, &target));
        g.players[0]
            .battle
            .push(stacked(2, &[UNDER.number, responder]));
        g
    }

    /// The §4-3-2 digivolution cards under `iid`, by name, bottom-first.
    fn dv_cards(g: &Game, iid: Iid) -> Vec<String> {
        g.players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .map(|i| i.stack()[..i.stack().len().saturating_sub(1)].to_vec())
            .unwrap_or_default()
    }

    fn apply(g: &mut Game, reg: &Registry, op: Op, answers: &[Answer]) -> Settled<OpReport> {
        let mut sim = Sim::new(g, reg, answers);
        let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
        sim.apply_op(op, Some(src), 1, 0)
    }

    /// [`apply`], plus what the run wrote on the reason channel.
    fn apply_recording(
        g: &mut Game,
        reg: &Registry,
        op: Op,
        answers: &[Answer],
    ) -> (Settled<OpReport>, Vec<Refusal>) {
        let mut sim = Sim::new(g, reg, answers);
        let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
        let report = sim.apply_op(op, Some(src), 1, 0);
        (report, sim.take_refusals())
    }

    /// The redirect is the only stage that asks a player, and nothing else in the engine makes
    /// [`Sim::checkpoint`] return `Err(NeedDecision)`. This is what says the staged design works
    /// rather than merely compiles: the op suspends BEFORE its handler is reached, having moved
    /// nothing, and the same call re-run with the answer carries the replacement out.
    #[test]
    fn the_redirect_stage_suspends_and_the_replay_carries_it_out() {
        let reg = pile_reg();
        let op = crate::OpData::TrashBottomDigivolution {
            iid: 1,
            count: Declared::Fixed(1),
        };

        let mut g = pile_board(&[UNDER.number], RESPONDER.number);
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
            assert!(
                sim.checkpoint(&op, Some(src), 1, 0).is_err(),
                "the redirect asks a player, so the checkpoint itself has to suspend"
            );
        }
        assert_eq!(
            dv_cards(&g, 1).len(),
            1,
            "a suspended checkpoint moved nothing"
        );
        assert_eq!(dv_cards(&g, 2).len(), 1);

        // Opted in: the trash happens on the responder's own stack, and the op reports what the
        // responder REALLY removed (Q2006) rather than a refusal.
        let mut g = pile_board(&[UNDER.number], RESPONDER.number);
        let report = apply(&mut g, &reg, op.clone(), &[Answer::Bool(true)]).expect("resumed");
        assert_eq!(
            dv_cards(&g, 1).len(),
            1,
            "the trash was replaced, so the target kept its card"
        );
        assert_eq!(dv_cards(&g, 2).len(), 0, "the responder paid instead");
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: true,
            }
        );

        // Declined: the trash lands where it was aimed.
        let mut g = pile_board(&[UNDER.number], RESPONDER.number);
        let report = apply(&mut g, &reg, op, &[Answer::Bool(false)]).expect("resumed");
        assert_eq!(dv_cards(&g, 1).len(), 0);
        assert_eq!(
            dv_cards(&g, 2).len(),
            1,
            "a declined replacement leaves the responder alone"
        );
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: true,
            }
        );
    }

    /// The order of the first two stages, asserted by what IS asked. Every card the trash could
    /// have taken is protected, and the window opens anyway: Q2007/Q2008 open it for a target with
    /// no digivolution cards at all, so a target whose cards a guard holds is no different. The
    /// responder takes the trash onto its own stack and pays in full.
    #[test]
    fn a_wholly_guarded_trash_still_reaches_the_redirect() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number], RESPONDER.number);
        let report = apply(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            &[Answer::Bool(true)],
        )
        .expect("resumed");
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: true,
            },
            "the count is the responder's own (Q2006), not what the guarded target could give"
        );
        assert_eq!(
            dv_cards(&g, 1),
            vec![SHIELD.number],
            "an effect can't trash the protected card, the owner's own included (Q1923)"
        );
        assert_eq!(
            dv_cards(&g, 2).len(),
            0,
            "the responder was offered the window and paid instead"
        );
    }

    /// The same board, declined: the trash goes on to the result it would have had before the
    /// window existed — nothing taken, refused as protection, and the responder untouched.
    #[test]
    fn a_declined_redirect_leaves_a_wholly_guarded_trash_exactly_as_it_was() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number], RESPONDER.number);
        let (report, refusals) = apply_recording(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            &[Answer::Bool(false)],
        );
        assert_eq!(
            report.expect("resumed"),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 0,
                complete: false,
            }
        );
        assert_eq!(dv_cards(&g, 1), vec![SHIELD.number], "the guard held");
        assert_eq!(dv_cards(&g, 2).len(), 1, "the responder paid nothing");
        assert_eq!(
            refusals,
            vec![Refusal::new(Some(1), FailReason::Immune)],
            "the guard is still why nothing went"
        );
    }

    /// Q1922: the positional printing spends one of its N on examining a protected card and does
    /// NOT reach past it for a replacement. With [T-SHIELD][T-A][T-B] and "trash the bottom 2", the
    /// window is the bottom two positions, the protected one is passed over, and T-B — the third
    /// position — is not pulled up into the window.
    ///
    /// The op does not refuse (one card really went), but §15-15-5 is written per card: the
    /// position the guard held is named, the same way the chosen and ＜Fragment＞ handlers name
    /// theirs, so a player reading the log sees why T-SHIELD stayed.
    #[test]
    fn a_guarded_card_costs_the_window_a_slot_rather_than_being_replaced() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number, A.number, B.number], RESPONDER.number);
        let (report, events, refusals) = {
            let mut sim = Sim::new(&mut g, &reg, &[Answer::Bool(false)]);
            let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
            let report = sim
                .apply_op(
                    crate::OpData::TrashBottomDigivolution {
                        iid: 1,
                        count: Declared::Fixed(2),
                    },
                    Some(src),
                    1,
                    0,
                )
                .expect("resumed");
            (report, sim.take_events(), sim.take_refusals())
        };
        assert_eq!(
            dv_cards(&g, 1),
            vec![SHIELD.number, B.number],
            "only T-A went: T-SHIELD is protected and T-B was outside the window"
        );
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: false,
            },
            "one of the two asked-for cards went, so a \"by trashing 2\" cost is unmet (Q2006)"
        );
        assert_eq!(
            events
                .into_iter()
                .filter(|e| matches!(e, ClientEvent::EffectUnaffected { .. }))
                .collect::<Vec<_>>(),
            vec![ClientEvent::EffectUnaffected {
                card: CardRef::named(SHIELD.number.to_string()),
                source: CardRef::named("T-SRC".to_string()),
            }],
            "the card the guard held is named even though the other went"
        );
        assert_eq!(
            refusals,
            vec![],
            "something went, so the op does not refuse"
        );
    }

    /// A protected pile is a REFUSAL, and it says so on the same channel as every other protection.
    ///
    /// The per-card printing and the whole-stack one are the same sentence about the same pile
    /// ("effects can't trash …"), one card apart, so a channel that answered for one and stayed
    /// silent for the other would leave a player-facing "this does nothing, because X" marker able
    /// to explain only half of them. What is left otherwise is a board that did not move, which
    /// reads identically to a pile that was empty.
    #[test]
    fn a_trash_the_guard_empties_refuses_and_says_why() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number], RESPONDER.number);
        let (report, refusals) = apply_recording(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            // The §15-8-5 window opens first and is declined, which leaves the guard to answer.
            &[Answer::Bool(false)],
        );
        assert_eq!(
            report.expect("resumed"),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 0,
                complete: false,
            }
        );
        assert_eq!(
            refusals,
            vec![Refusal::new(Some(1), FailReason::Immune)],
            "protection is why nothing went, recorded once about the Digimon the op named"
        );
    }

    /// The line that refusal owes the player, and WHICH card it names. §15-15-5 leaves the
    /// DIGIVOLUTION CARD standing, so that is what is named — the Digimon is only where it stayed,
    /// and on a §15-8-5 redirect it is the effect's own source, which would read as "X isn't
    /// affected by X". The named-set printing carries the player's own picks, so each held
    /// position is one card the player chose and did not get.
    #[test]
    fn a_guarded_named_set_names_the_card_that_stayed() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number], RESPONDER.number);
        // The §15-8-5 window opens first and is declined, which leaves the guard to answer.
        let mut sim = Sim::new(&mut g, &reg, &[Answer::Bool(false)]);
        let src = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
        let report = sim
            .apply_op(
                crate::OpData::TrashDigivolutionAt {
                    iid: 1,
                    stack_indices: vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                        .collect(),
                    count: None,
                },
                Some(src),
                1,
                0,
            )
            .expect("resumed");
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 0,
                complete: false,
            }
        );
        assert_eq!(
            sim.take_events()
                .into_iter()
                .filter(|e| matches!(e, ClientEvent::EffectUnaffected { .. }))
                .collect::<Vec<_>>(),
            vec![ClientEvent::EffectUnaffected {
                card: CardRef::named(SHIELD.number.to_string()),
                source: CardRef::named("T-SRC".to_string()),
            }],
            "the guarded digivolution card is what stayed, not the Digimon holding it"
        );
    }

    /// A pile with nothing in the window is NOT that refusal.
    ///
    /// Both end the op with the same report, so the reason is the only thing that tells them
    /// apart — and calling this one protection would name a card that protected nothing. Why a
    /// pile is empty belongs to the handler that reads the pile; the checkpoint answers for
    /// protection and stops there.
    #[test]
    fn an_empty_window_is_not_a_protected_one() {
        let reg = pile_reg();
        let mut g = pile_board(&[SHIELD.number], RESPONDER.number);
        let (report, refusals) = apply_recording(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(0),
            },
            // The window opens on the effect, not on the pile, so it is offered here too.
            &[Answer::Bool(false)],
        );
        assert_eq!(
            report.expect("resumed"),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 0,
                complete: false,
            },
            "§16-14: a declaration of zero is not a payment, so it never reads as complete"
        );
        assert_eq!(
            refusals,
            vec![],
            "nothing was protected from a trash that reached for nothing"
        );
    }

    /// A replacement is recorded where the engine's other prevention windows record theirs.
    ///
    /// §15-8-5 is one mechanism: the deletion and the two return windows each write `Prevented`
    /// when a responder pays to move the leave elsewhere, and this window is the fourth. The report
    /// still carries the responder's own count, so the record is read ALONGSIDE it — "it happened
    /// somewhere else" is not "nothing happened", and neither half says that on its own.
    #[test]
    fn a_redirected_trash_records_the_prevention() {
        let reg = pile_reg();
        let mut g = pile_board(&[UNDER.number], RESPONDER.number);
        let (report, refusals) = apply_recording(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            &[Answer::Bool(true)],
        );
        assert_eq!(
            report.expect("resumed"),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: true,
            },
            "Q2006: the replacement paid in full, so the cost is met"
        );
        assert_eq!(dv_cards(&g, 1).len(), 1, "the target kept its card");
        assert_eq!(dv_cards(&g, 2).len(), 0, "the responder paid instead");
        assert_eq!(
            refusals,
            vec![Refusal::new(Some(1), FailReason::Prevented)],
            "recorded about the target whose cards stayed, as the other three windows record theirs"
        );
    }

    /// A declined replacement is nothing at all: the trash lands where it was aimed, so there is
    /// no prevention to record. Without this the test above would pass for a `Prevented` written
    /// on every poll rather than on the ones a responder took.
    #[test]
    fn a_declined_replacement_records_nothing() {
        let reg = pile_reg();
        let mut g = pile_board(&[UNDER.number], RESPONDER.number);
        let (report, refusals) = apply_recording(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            &[Answer::Bool(false)],
        );
        assert_eq!(
            report.expect("resumed"),
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 1,
                complete: true,
            }
        );
        assert_eq!(dv_cards(&g, 1).len(), 0, "the trash landed on its target");
        assert_eq!(
            refusals,
            vec![],
            "nothing was prevented and nothing refused"
        );
    }

    /// The guard is read on the far side of the pause, not before it.
    ///
    /// The responder declines and then puts two cards into the pile the trash was aimed at, so the
    /// board the poll returns to is not the board it was called on. A checkpoint that had computed
    /// the positions up front and carried them across would take one card — the one that was at the
    /// bottom before the question was asked. Measured against the board the cards actually move on,
    /// the window is the bottom two of a three-card pile, and both arrivals go.
    #[test]
    fn the_pile_is_measured_on_the_board_the_pause_left_behind() {
        let reg = pile_reg();
        let mut g = pile_board(&[UNDER.number], SHIFTER.number);
        g.players[0].trash = vec![(A.number.to_string()).into(), (B.number.to_string()).into()];
        let report = apply(
            &mut g,
            &reg,
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(2),
            },
            &[Answer::Bool(false), Answer::Indices(vec![0, 1])],
        )
        .expect("resumed");
        assert_eq!(
            dv_cards(&g, 1),
            vec![UNDER.number],
            "the two cards that arrived DURING the pause are the bottom two now, so they are what \
             the trash took"
        );
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 2,
                complete: true,
            },
            "the window was re-measured against the pile that exists when the cards move"
        );
    }
    /// Synthetic checkpoint responder: inserting equal-number copies must not replace the
    /// physical cards selected before the interruption. This is a mechanism test, not a ruling.
    #[test]
    fn preselected_burst_keeps_physical_copies_across_a_shifting_checkpoint() {
        let reg = pile_reg();
        let mut g = pile_board(&[A.number, A.number, UNDER.number], SHIFTER.number);
        g.players[0].trash = vec![A.number.into(), A.number.into()];
        g.ensure_card_ids();
        let selected: Vec<_> = g.players[0].battle[0].stack[..2]
            .iter()
            .map(|slot| slot.card.identity.cid)
            .collect();
        let inserted: Vec<_> = g.players[0]
            .trash
            .iter()
            .map(|card| card.identity.cid)
            .collect();
        assert_ne!(selected, inserted);
        let op = crate::OpData::TrashChosenDigivolution {
            iid: 1,
            count: Declared::Fixed(2),
            digiburst: true,
            selected: Some(vec![
                crate::SelectedUnderCardData::test_selected(1, 0),
                crate::SelectedUnderCardData::test_selected(1, 1),
            ]),
        };
        let before = serde_json::to_value(&g).unwrap();
        assert!(apply(&mut g, &reg, op.clone(), &[]).is_err());
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            before,
            "the unanswered checkpoint must not move cards"
        );
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        let report = apply(
            &mut g,
            &reg,
            op,
            &[Answer::Bool(false), Answer::Indices(vec![0, 1])],
        )
        .expect("resumed");
        assert_eq!(
            report,
            crate::OpReportData::Counted {
                subject: CountSubject::DigivolutionCards { host: 1 },
                actual: 2,
                complete: true,
            }
        );
        assert_eq!(dv_cards(&g, 1), vec![A.number, A.number, UNDER.number]);
        let remaining: Vec<_> = g.players[0].battle[0].stack[..2]
            .iter()
            .map(|slot| slot.card.identity.cid)
            .collect();
        let trashed: Vec<_> = g.players[0]
            .trash
            .iter()
            .map(|card| card.identity.cid)
            .collect();
        assert_eq!(remaining.len(), inserted.len());
        assert!(
            remaining.iter().all(|id| inserted.contains(id)),
            "new same-name arrivals are not payment"
        );
        assert_eq!(trashed.len(), selected.len());
        assert!(
            trashed.iter().all(|id| selected.contains(id)),
            "only the preselected physical copies pay"
        );
    }
}
