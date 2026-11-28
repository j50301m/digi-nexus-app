//! [`Engine`] — the public pausable replay machine, and the serializable
//! [`Continuation`] it snapshots to. Drives the internal [`Sim`].

use crate::sim::Sim;
use crate::*;
use serde::{Deserialize, Serialize};

/// The serializable pause continuation — everything needed to resume after a save.
/// `decision`/`preview` are NOT stored: they are re-derived by re-running the action.
/// `pregame` (B7) is `Some` while the §5-2 mulligan flow runs; `committed` is then a
/// placeholder (an empty [`Game`]) and `answers` carries the mulligan yes/nos. The first-turn
/// opening runs as a chained [`Action::OpenTurn`] AFTER the set-up game commits.
#[derive(Clone, Serialize, Deserialize)]
pub struct Continuation {
    pub committed: Game,
    pub in_flight: Option<Action>,
    pub answers: Vec<Answer>,
    #[serde(default)]
    pub pregame: Option<PreGame>,
}

/// one action COMMITTED during the last `act`/`resume` call. A single external
/// input can commit several: the player's action (ending the turn at the handover) followed
/// by the chained [`Action::OpenTurn`] system step(s). The engine stamps the attribution
/// here from the pre-action board: `OpenTurn` belongs to the turn it started opening,
/// even when turn-start effects end that turn before unsuspending.
#[derive(Clone, Debug)]
pub struct CompletedAction {
    /// The committed action; `None` for the pre-game setup commit (the "game start" step).
    pub action: Option<Action>,
    pub actor: Pid,
    pub turn_count: u32,
    /// The action's FULL event list (resolution order).
    pub events: EventLog,
    /// The action's FULL refusal list (resolution order) — display-only, see [`Refusal`].
    pub refusals: Vec<Refusal>,
    /// The action's FULL note list (resolution order) — display-only, see [`ResolutionNote`].
    pub notes: Vec<ResolutionNote>,
    /// The intermediate settled boards captured while this action resolved, in order;
    /// each frame's `events_len` indexes into `events`. The last frame is the last SETTLE
    /// POINT, which is not always the committed result: a run can keep going without settling
    /// again (`OpenTurn`'s last frame is the Draw phase — stepping on to Main emits no event and
    /// marks no frame). Whether it IS the committed result is stamped on
    /// [`Self::final_frame_is_committed`]; a consumer that needs the committed board must take
    /// it from the commit itself. Empty when frame recording is off ([`Engine::set_record_frames`]).
    pub frames: Vec<BoardFrame>,
    /// whether the LAST frame's board is state-identical to this commit's result —
    /// judged here, at commit, by full-state [`Game`] comparison, so every delivery path (both
    /// live seats AND the frozen replay) shares one seat-independent verdict (comparing per-seat
    /// views could make the seats disagree and break their shared numbering). Vacuously `true`
    /// when `frames` is empty (there is no frame to deduplicate). `false` means the run kept
    /// resolving past its last settle point, so that frame is a REAL intermediate board a
    /// delivery layer must not drop as "the committed board again".
    pub final_frame_is_committed: bool,
}

// Inputs for one warning replay; execution state belongs to Sim::ProbeRun.
type ProbeRequest = (Pid, usize, Option<(usize, usize)>);

/// The engine: a **pausable replay machine**. It keeps the last `committed` (stable)
/// game, the `in_flight` action being resolved, and the `answers` given so far.
/// `act`/`resume` re-simulate the whole action on a clone of `committed`, feeding
/// answers in order; an unanswered choice pauses (`AwaitDecision`); a full run
/// commits the result. The only state that needs saving is [`Continuation`].
/// Continuations retain physical identities and resume against the same engine version.
/// Deployments do not migrate live games across engine versions.
#[derive(Clone)]
pub struct Engine<'r> {
    probe: Option<ProbeRequest>,
    asking_read_scope: Option<(usize, usize)>,
    probe_ordering_stop: bool,
    committed: Game,
    in_flight: Option<Action>,
    answers: Vec<Answer>,
    decision: Option<Decision>,
    payment_scopes: Vec<crate::sim::PaymentScope>,
    preview: Option<Game>,
    /// B7: the in-flight §5-2 pre-game config. Holds the shuffle/deck config; the field
    /// stays `Some` through the mulligan flow, so the deal replays deterministically from
    /// this config on each resume; cleared once both mulligans resolve and the built game
    /// commits (the first-turn opening then chains as `OpenTurn` —).
    pregame: Option<PreGame>,
    /// The [`ClientEvent`] log of the LAST committed step (empty while paused). Re-derived
    /// each step from the simulation, not persisted in [`Continuation`] (events are a
    /// pure projection of `committed`+`action`+`answers`).
    events: EventLog,
    /// The [`Refusal`] log of the LATEST run, aligned with [`Self::events`] in lifecycle: the
    /// full step on commit, the run-so-far while paused, and — like the events — a STABLE PREFIX
    /// of every later run of the same action (replay determinism), which is what lets
    /// [`Engine::probe_choice_warnings`] read a probe's tail. Never persisted in a
    /// [`Continuation`]; nothing in the rules reads it back.
    refusals: Vec<Refusal>,
    /// The [`ResolutionNote`] log of the LATEST run — display-only facts about how a resolution
    /// ENDED that no board diff and no event tail can recover (see [`NoteKind`]). Same lifecycle,
    /// same stable-prefix property and the same display-only invariant as [`Self::refusals`];
    /// [`Engine::probe_choice_warnings`] reads a probe run's tail off it.
    notes: Vec<ResolutionNote>,
    /// the actions committed during the LAST `act`/`resume` call, in commit
    /// order (cleared at each external input). See [`CompletedAction`].
    completed: Vec<CompletedAction>,
    /// The intermediate boards of the LATEST run WHILE PAUSED (aligned with [`Self::events`],
    /// a stable prefix like it). Cleared on commit — a committed step's frames live on its
    /// [`CompletedAction`] instead (no duplicate `Game` clones).
    frames: Vec<BoardFrame>,
    /// Whether the simulation captures intermediate boards. On by default; turn it off on
    /// engines driven purely for search/probing, where nobody reads frames (a pure
    /// clone-cost saving — recording never affects resolution either way).
    record_frames: bool,
    registry: &'r Registry,
}

impl<'r> Engine<'r> {
    pub fn new(mut game: Game, registry: &'r Registry) -> Self {
        game.ensure_card_ids();
        // An unresolved condition cannot replace its last known start time.
        if let Ok(sources) = crate::query_board(&game, game.turn, |board| {
            crate::state::persistent_source_observations(board, registry, None)
        }) {
            game.persistent_order.observe(sources);
        }
        Engine {
            probe: None,
            asking_read_scope: None,
            probe_ordering_stop: false,
            committed: game,
            in_flight: None,
            answers: Vec::new(),
            decision: None,
            payment_scopes: Vec::new(),
            preview: None,
            pregame: None,
            events: EventLog::default(),
            refusals: Vec::new(),
            notes: Vec::new(),
            completed: Vec::new(),
            frames: Vec::new(),
            record_frames: true,
            registry,
        }
    }

    /// B7 / §5-2: start a game through the **mulligan decision flow** (Method B). The
    /// engine deals opening hands and pauses on each player's mulligan `YesNo` (first
    /// player, then opponent, §5-2-1-4); answer with [`Engine::resume`]. Returns
    /// [`StepResult::AwaitDecision`] (the first player's mulligan) — or [`StepResult::Idle`]
    /// in the degenerate case of no decisions. Once both answer, the first turn auto-advances
    /// through the empty Unsuspend/Draw phases and pauses where the player actually acts (the
    /// Breeding hatch choice, then Main) — via the chained [`Action::OpenTurn`].
    pub fn begin(
        d0: Deck,
        d1: Deck,
        first: Pid,
        seed: u64,
        registry: &'r Registry,
    ) -> (Self, StepResult) {
        let cfg = PreGame {
            d0_main: d0.main,
            d0_eggs: d0.eggs,
            d1_main: d1.main,
            d1_eggs: d1.eggs,
            first,
            seed,
        };
        let mut e = Engine {
            probe: None,
            asking_read_scope: None,
            probe_ordering_stop: false,
            committed: Game::new(),
            in_flight: None,
            answers: Vec::new(),
            decision: None,
            payment_scopes: Vec::new(),
            preview: None,
            pregame: Some(cfg),
            events: EventLog::default(),
            refusals: Vec::new(),
            notes: Vec::new(),
            completed: Vec::new(),
            frames: Vec::new(),
            record_frames: true,
            registry,
        };
        let r = e.advance();
        (e, r)
    }

    /// The board to show: the mid-action preview while paused, else the committed state.
    pub fn game(&self) -> &Game {
        self.preview.as_ref().unwrap_or(&self.committed)
    }
    /// Test-only: the registry this engine was built with, so a test helper can ask
    /// [`crate::legal_actions`] whether the action it is about to drive is even legal. An illegal
    /// action is a silent no-op, which reads exactly like an effect that ran and did nothing.
    #[cfg(test)]
    pub(crate) fn registry(&self) -> &'r Registry {
        self.registry
    }
    pub fn committed(&self) -> &Game {
        &self.committed
    }
    /// Whether the §5-2 opening is still in flight. While it is, `committed` is a placeholder
    /// (the real deal lives in the pregame), so callers must not read it as a playable board.
    /// A cheap flag read — `snapshot()` answers the same question but clones the whole `Game`.
    pub fn in_pregame(&self) -> bool {
        self.pregame.is_some()
    }
    /// The open question while paused (`None` when idle).
    pub fn decision(&self) -> Option<&Decision> {
        self.decision.as_ref()
    }

    /// The [`ClientEvent`] log of the LATEST resolution run, in resolution order: the full
    /// step on commit, the run-so-far while paused on a decision. The replay model makes the
    /// paused list a STABLE PREFIX of every later run of the same action (same committed
    /// game, same answer prefix, same RNG ⇒ same events), so a delivery layer can stream just
    /// the suffix beyond what it already sent and the UI animates each decision
    /// point as it happens instead of one late batch at commit.
    ///
    /// "Latest run" is the whole contract: a run that commits and then pauses AGAIN (a
    /// turn-ending action chaining [`Action::OpenTurn`]) has already moved the committed
    /// action's events onto [`Engine::completed_steps`] and reset this to the new run's. A
    /// reader that wants everything one `act`/`resume` produced must span both —,
    /// where reading this alone made every probed warning vanish.
    pub fn events(&self) -> &[ClientEvent] {
        &self.events
    }
    /// Recorded facts with their delivery authority, including private inspections.
    pub fn event_log(&self) -> &EventLog {
        &self.events
    }

    /// The [`Refusal`] log of the LATEST resolution run, in resolution order — every board action
    /// a rule turned down while resolving, and why. Same lifecycle and same stable-prefix property
    /// as [`Engine::events`]; [`Engine::probe_choice_warnings`] reads a probe run's tail off it.
    ///
    /// Display-only: the rules never read it, it is not part of a [`Continuation`], and dropping
    /// it changes no resolution.
    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    /// The [`ResolutionNote`] log of the LATEST resolution run, in resolution order — the
    /// display-only facts about how each resolution ended. Same lifecycle and same stable-prefix
    /// property as [`Engine::events`]; [`Engine::probe_choice_warnings`] reads a probe run's tail
    /// off it.
    ///
    /// Display-only: the rules never read it, it is not part of a [`Continuation`], and dropping
    /// it changes no resolution.
    pub fn notes(&self) -> &[ResolutionNote] {
        &self.notes
    }

    /// the actions committed during the last `act`/`resume` call, in commit order.
    /// One external input can commit several — the player's turn-ending action followed by
    /// the chained [`Action::OpenTurn`] system step(s) — each with its own full event list
    /// (the delivery layer writes one log entry per element). Empty while nothing committed
    /// (a pure pause) and after a bare read.
    pub fn completed_steps(&self) -> &[CompletedAction] {
        &self.completed
    }

    /// Everything one per-run list ([`Engine::events`] / [`Engine::refusals`]) holds for the last
    /// `act`/`resume`, in resolution order, INCLUDING the commits the call chained through.
    ///
    /// The two accessors describe the LATEST run, and that is not the same list in both end
    /// states. On commit each is the concatenation over everything that committed; but a run that
    /// commits and then pauses AGAIN has moved the committed action's lists onto
    /// [`CompletedAction`] and reset the accessor to the new run's — normally empty.
    /// [`Engine::probe_choice_warnings`] compares a mark against a probe's list, and the probe's
    /// answer routinely ends the turn, which chains [`Action::OpenTurn`] and stops on the manual
    /// breeding choice every production match asks for. Reading the accessor alone
    /// there yields an empty tail — not "the answer caused nothing", but "the facts moved" — and
    /// EVERY warning silently disappears. One helper for both lists so the rule has one home.
    fn whole_run<'a, T>(
        &'a self,
        per_commit: fn(&'a CompletedAction) -> &'a [T],
        latest: &'a [T],
    ) -> Vec<&'a T> {
        // Not paused: `latest` is already the concatenation across the commits.
        if self.decision.is_none() {
            return latest.iter().collect();
        }
        self.completed
            .iter()
            .flat_map(|c| per_commit(c).iter())
            .chain(latest.iter())
            .collect()
    }

    /// The intermediate settled boards of the LATEST paused run, aligned with
    /// [`Engine::events`] (and, like it, a stable prefix of every later run of the same
    /// action). Empty once the input commits: a committed step's frames live on its
    /// [`CompletedAction::frames`] (per commit, indexed into that commit's `events`) —
    /// kept there rather than concatenated here so each `Game` snapshot exists once.
    pub fn frames(&self) -> &[BoardFrame] {
        &self.frames
    }

    /// Turn intermediate-board capture on/off (default: on). Purely observational — the
    /// resolution, events, and committed results are identical either way; turning it off
    /// only saves the per-batch `Game` clones on engines nobody reads frames from
    /// (search bots, throwaway probes).
    pub fn set_record_frames(&mut self, on: bool) {
        self.record_frames = on;
    }

    /// Take a player action; resolve until stable or a decision is needed.
    pub fn act(&mut self, action: Action) -> StepResult {
        self.in_flight = Some(action);
        self.answers.clear();
        self.completed.clear();
        self.advance()
    }

    /// Answer the open decision and continue.
    pub fn resume(&mut self, answer: Answer) -> StepResult {
        if self.probe.is_none()
            && let Some(decision) = self.decision.as_mut()
            && let Some(action) = self.in_flight.as_ref()
            && !Sim::preparation_answer_allowed(
                &self.committed,
                self.registry,
                action,
                &self.payment_scopes,
                decision.chooser,
                &self.answers,
                &answer,
            )
        {
            decision.prompt.answer_rejection = Some(AnswerRejection::CannotCompletePayment);
            return StepResult::AwaitDecision;
        }
        self.answers.push(answer);
        self.decision = None;
        self.completed.clear();
        self.advance()
    }

    /// Resolve one step. Two symmetric drivers, each ending in [`commit`](Self::commit) or
    /// [`pause`](Self::pause): while a pre-game is in flight, run the §5-2 mulligan flow
    /// ([`advance_pregame`](Self::advance_pregame)); otherwise re-simulate the `in_flight`
    /// action on a clone of `committed`, feeding `answers` in order. An unanswered choice
    /// pauses (leaving `committed`/`in_flight`/`pregame` so the next resume replays from
    /// scratch); a full run commits.
    ///
    /// a commit that leaves the board at a freshly handed-over `Unsuspend` (a
    /// turn-ending action, or the pre-game setup) CHAINS the system [`Action::OpenTurn`]
    /// step — the new turn's opening is its own commit (own log entry), not part of the
    /// action that ended the previous turn. The guard mirrors the old `advance_turn_if_over`
    /// cap: past 8 immediate re-ends (degenerate [Start of Your Turn] memory ping-pong) the
    /// board is left at `Unsuspend`, where `AdvancePhase` remains the manual escape.
    fn advance(&mut self) -> StepResult {
        // one advance call = one trace run. Records made while resolving are
        // provisional — each commit inside the loop drains them to the sink, a pause drops
        // them with the draft they described (the next resume replays and re-records the
        // whole action), and the close on `Idle` returns out-of-run records (registry
        // dumps, direct-`Sim` tests) to landing immediately. Test-only instrumentation:
        // the production engine keeps its no-ambient-state discipline.
        #[cfg(test)]
        crate::trace::run_begin();
        let result = self.advance_loop();
        #[cfg(test)]
        match result {
            StepResult::AwaitDecision | StepResult::Failed(_) => crate::trace::run_abandon(),
            StepResult::Idle => crate::trace::run_end(),
        }
        result
    }

    /// The resolution loop behind [`advance`](Self::advance), split out so the trace-run
    /// lifecycle above wraps every exit path exactly once.
    fn advance_loop(&mut self) -> StepResult {
        let mut chain_guard = 0u32;
        loop {
            let result = if let Some(cfg) = self.pregame.clone() {
                self.advance_pregame(&cfg)
            } else {
                let Some(action) = self.in_flight.clone() else {
                    return StepResult::Idle;
                };
                // Attribute to the turn that began this action, even when its opening ends it early.
                let (actor, turn_count) = (self.committed.turn, self.committed.turn_count);
                let mut draft = self.committed.clone();
                let mut sim = Sim::new(&mut draft, self.registry, &self.answers);
                sim.record_frames = self.record_frames;
                {
                    sim.probe = self.probe.map(|(chooser, index, invocation)| {
                        let mut p = crate::sim::ProbeRun::new(chooser, index);
                        p.asking_read_scope = invocation;
                        p
                    });
                }
                let outcome = sim.run_action(&action);
                self.payment_scopes = sim.payment_question();
                {
                    self.asking_read_scope = sim.asking_read_scope;
                    self.probe_ordering_stop = sim.probe.as_ref().is_some_and(|p| p.ordering_stop);
                    sim.restore_probe_siblings();
                }
                // Take the recorded facts before dropping `sim` (which holds `&mut draft`).
                // The log is only delivered on commit; a paused run's facts are dropped (the
                // next resume re-derives the whole action's log from `committed`).
                let events = sim.take_events();
                let refusals = sim.take_refusals();
                let notes = sim.take_notes();
                let frames = sim.take_frames();
                let fault = sim.take_fault();
                let consumed = sim.answers_consumed();
                let stopped_before_answer =
                    sim.probe.as_ref().is_some_and(|p| p.stopped_before_answer);
                drop(sim);
                // Checked BEFORE the commit/pause split, and on the draft rather than on
                // `committed`: an abandoned run must not commit a half-resolved effect, and must
                // not pause on a decision it can no longer honour either.
                if let Some(fault) = fault {
                    return self.fail(fault);
                }
                match outcome {
                    Ok(()) => self.commit(
                        draft,
                        events,
                        refusals,
                        notes,
                        frames,
                        Some(action),
                        actor,
                        turn_count,
                    ),
                    Err(pause) => {
                        let d = pause.0;
                        if stopped_before_answer && let Some((_, answer_index, _)) = self.probe {
                            // A closure ancestor was blocked before reaching the current choice.
                            // This draft is historical, not a hypothetical successor. Retain the
                            // actual question's preview/facts cloned before replay, without
                            // replaying secret-dependent history or accepting placeholder ops.
                            self.answers.truncate(answer_index);
                            self.decision = Some(*d);
                            return StepResult::AwaitDecision;
                        }
                        let mut d = d;
                        if self.probe.is_none() {
                            let (forced, unavailable) = Sim::preparation_gate(
                                &self.committed,
                                self.registry,
                                &action,
                                &self.payment_scopes,
                                &self.answers[..consumed],
                                &d,
                            );
                            if let Some(answer) = forced {
                                self.answers.truncate(consumed);
                                self.answers.push(Answer::Bool(answer));
                                // Replay mandatory processing without presenting a false choice.
                                #[cfg(test)]
                                {
                                    crate::trace::run_abandon();
                                    crate::trace::run_begin();
                                }
                                continue;
                            }
                            d.prompt.unavailable_bool_answer = unavailable;
                        }
                        // Drop any answer the run did NOT consume: a rejected answer kept in
                        // the list re-raises the same decision on every later replay (the
                        // poisoned-cursor class), and its removal gives the delivery layer a
                        // truthful progress signal — the retained list grows ⇔ the last
                        // answer was accepted.
                        self.answers.truncate(consumed);
                        self.pause(*d, draft, events, refusals, notes, frames)
                    }
                }
            };
            if result == StepResult::AwaitDecision {
                return result;
            }
            // Committed. Open a freshly handed-over turn as its own system step.
            if self.needs_open_turn() && chain_guard < 8 {
                chain_guard += 1;
                self.in_flight = Some(Action::OpenTurn);
                self.answers.clear();
                continue;
            }
            return StepResult::Idle;
        }
    }

    /// Abandon the in-flight action: `committed` keeps the board it had before the call, the
    /// action and its answers are dropped (there is nothing left to resume), and the per-run
    /// lists are cleared — a failed run committed nothing, so it has no facts to deliver.
    fn fail(&mut self, fault: EngineFault) -> StepResult {
        self.in_flight = None;
        self.answers.clear();
        self.decision = None;
        self.preview = None;
        self.events.clear();
        self.refusals.clear();
        self.notes.clear();
        self.frames.clear();
        StepResult::Failed(fault)
    }

    /// a committed board sitting at `Unsuspend` is a freshly handed-over (or
    /// freshly set-up) turn awaiting its opening — the handover and the pre-game setup both
    /// commit exactly there, and every mid-opening choice pauses via `NeedDecision` (never
    /// commits). Deliberately NOT any-non-`Main`: a hand-built Draw/Breeding board stepped
    /// with explicit `AdvancePhase` (tests; the degenerate chain-guard escape) keeps its
    /// one-phase-per-action semantics.
    fn needs_open_turn(&self) -> bool {
        // `turn < 2` is B1 defense for a malformed deserialized Game (run_action rejects
        // those anyway; this just keeps the chain from spinning on one).
        self.committed.result.is_none()
            && self.committed.phase == Phase::Unsuspend
            && self.committed.turn < 2
    }

    /// B7: drive the §5-2 pre-game mulligan flow, replayed from `cfg` + `answers` each step.
    /// An unanswered mulligan pauses showing the freshly-dealt opening hand
    /// ([`pregame_preview`](crate::state::pregame_preview)); once both answer, the built game
    /// COMMITS at its set-up `Unsuspend` — the first turn then opens through the
    /// same chained [`Action::OpenTurn`] step as every later turn. (Older continuations that
    /// carried opening answers past the mulligans lose them here — the chained opening simply
    /// re-raises those decisions afresh.)
    fn advance_pregame(&mut self, cfg: &PreGame) -> StepResult {
        let mut used = 0;
        let game = match crate::state::setup_with_decisions(cfg, &self.answers, &mut used) {
            Ok(game) => game,
            // Still gathering mulligans: show the deciding player the hand they are judging
            // (without this the placeholder `committed` would leave the prompt hand-less).
            // No sim ran, so there are no events yet.
            Err(pause) => {
                let d = pause.0;
                // Same contract as the action path: drop what the mulligan flow did not
                // consume, so a rejected pregame answer cannot poison the cursor and the
                // retained list stays a truthful progress signal.
                self.answers.truncate(used);
                return self.pause(
                    *d,
                    crate::state::pregame_preview(cfg, &self.answers),
                    EventLog::default(),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                );
            }
        };
        let (actor, turn_count) = (game.turn, game.turn_count);
        self.commit(
            game,
            EventLog::default(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
            actor,
            turn_count,
        )
    }

    /// Commit `draft` as the new stable state and record the [`CompletedAction`]; clears
    /// every in-flight marker (`in_flight`/`pregame`/`answers`/`decision`/`preview`). The
    /// single commit site for both drivers. `events` (visible to the UI via
    /// [`Engine::events`]) accumulates across the chained commits of one external input.
    /// Returns [`StepResult::Idle`].
    #[allow(clippy::too_many_arguments)] // one parameter per thing the run produced
    fn commit(
        &mut self,
        draft: Game,
        events: EventLog,
        refusals: Vec<Refusal>,
        notes: Vec<ResolutionNote>,
        frames: Vec<BoardFrame>,
        action: Option<Action>,
        actor: Pid,
        turn_count: u32,
    ) -> StepResult {
        // the action really completed — the run's provisional trace records
        // may land. Drained per commit, so the chained `OpenTurn` commit that follows a
        // turn-ending action flushes only its own increment.
        #[cfg(test)]
        crate::trace::run_commit();
        // judged by board equivalence ([`Game::board_equals`] — full state modulo the
        // in-flight attack bookkeeping), once, at the only site holding both boards. A run that
        // settled exactly at its end compares equal; one that kept resolving past its last
        // settle point (`OpenTurn` walking Draw→Main) does not.
        let final_frame_is_committed = frames.last().is_none_or(|f| f.board.board_equals(&draft));
        self.committed = draft;
        self.in_flight = None;
        self.pregame = None;
        self.answers.clear();
        self.decision = None;
        self.preview = None;
        // Committed frames live on the CompletedAction only (per-commit, indices into its
        // own `events`); the run-so-far accessor empties — see [`Engine::frames`].
        self.frames = Vec::new();
        self.completed.push(CompletedAction {
            action,
            actor,
            turn_count,
            events: events.clone(),
            refusals: refusals.clone(),
            notes: notes.clone(),
            frames,
            final_frame_is_committed,
        });
        // Back-compat view: at Idle, `events()` is everything the input resolved — the
        // concatenation across chained commits matches what the pre-split single-action
        // commit used to deliver (its list included the turn opening).
        self.events.clear();
        for completed in &self.completed {
            self.events.append(&completed.events);
        }
        // The refusals ride the same route as the events, for the same reason: one external
        // input can commit several actions, and the probe reads the whole tail past its mark.
        self.refusals = self
            .completed
            .iter()
            .flat_map(|c| c.refusals.iter().copied())
            .collect();
        // Same route again, for the same reason.
        self.notes = self
            .completed
            .iter()
            .flat_map(|c| c.notes.iter().cloned())
            .collect();
        StepResult::Idle
    }

    /// Pause on `decision`, showing `preview` as the mid-run board and `events` as the
    /// run-so-far facts (a stable prefix of the eventual commit — see [`Self::events`]).
    /// Leaves `committed`, `in_flight`/`pregame` and `answers` intact so the next resume
    /// replays from scratch. The single pause site for both drivers. Returns
    /// [`StepResult::AwaitDecision`].
    fn pause(
        &mut self,
        mut decision: Decision,
        preview: Game,
        events: EventLog,
        refusals: Vec<Refusal>,
        notes: Vec<ResolutionNote>,
        frames: Vec<BoardFrame>,
    ) -> StepResult {
        self.frames = frames;
        // Any decision raised while an attack is in flight names that attack — without it,
        // mid-attack picks (retarget yes/nos, [When Attacking] effects, security effects)
        // give the answering player no clue WHO is attacking WHAT (the attack animation is
        // deliberately deferred until the decision resolves,). Block decisions
        // already carry it; this single post-fill covers every other pause site.
        if decision.prompt.attack.is_none() {
            decision.prompt.attack = preview.current_attack.as_ref().map(|a| AttackContext {
                attacker: a.attacker,
                target: a.target,
                attacker_card: None,
                target_card: None,
                security_battle: None,
                security_battle_dp: None,
                original_target: None,
                original_target_card: None,
            });
        }
        // Resolve the context's display names against the paused board; an attacker that
        // already LEFT the field mid-attack (a battle loss before an [End of Attack] pause)
        // falls back to its face frozen at declaration — the UI must never show a bare iid.
        if let Some(a) = decision.prompt.attack.as_mut() {
            let top = |iid: Iid| {
                crate::find_instance(&preview, iid)
                    .and_then(|(p, ix)| preview.players[p].battle[ix].top().cloned())
            };
            if a.attacker_card.is_none() {
                a.attacker_card = top(a.attacker).or_else(|| {
                    preview
                        .current_attack
                        .as_ref()
                        .and_then(|s| s.attacker_card.clone())
                });
            }
            if a.target_card.is_none()
                && let AttackTarget::Digimon(t) = a.target
            {
                a.target_card = top(t).or_else(|| {
                    preview
                        .current_attack
                        .as_ref()
                        .and_then(|s| s.target_card.clone())
                });
            }
            if a.security_battle.is_none() {
                a.security_battle = preview.current_security_battle.clone();
                // the DP pair belongs to the battle the card names, so it rides the
                // same fill — never attach numbers to a `security_battle` set by someone else.
                a.security_battle_dp = preview.current_security_battle_dp;
            }
            // surface the DECLARED target when a §11-2-7-2/3 switch moved the
            // attack — a defender who saw "attack on the player" then gets a redirect
            // window claiming "attacking Y" needs the provenance to make sense of it.
            // Filled for block contexts too (they carry the already-switched target).
            if a.original_target.is_none()
                && let Some(s) = preview.current_attack.as_ref()
                && s.declared_target.is_some_and(|d| d != a.target)
            {
                a.original_target = s.declared_target;
                a.original_target_card = s.declared_target_card.clone();
            }
        }
        self.decision = Some(decision);
        self.preview = Some(preview);
        self.events = events;
        self.refusals = refusals;
        self.notes = notes;
        StepResult::AwaitDecision
    }

    /// Predict the display-only consequences of answering the open decision each plausible way:
    /// replay determinism means resuming a THROWAWAY clone with a candidate answer reproduces
    /// bit-for-bit what the real resume would do, so a legal-but-self-destructive choice (a lone
    /// HiAndromon deleting itself, a DP-less Digimon dying to the §17 check as it enters) — or a
    /// legal choice that accomplishes NOTHING (§15-15-5,) — can be shown before the
    /// player commits to it. Pull-based: the delivery layer calls this per surfaced decision; a
    /// probe's own pause never probes recursively. Never affects legality, the cursor, or replay.
    ///
    /// # The limits, written down (ADR-0004: an unwritten limit gets trusted past)
    ///
    /// * **`OPTION_CAP` = 12.** Every option is one full action replay, so a window with more
    ///   candidates than this is not probed AT ALL — it returns no warnings rather than some.
    ///   Silence here means "not asked", never "asked and found nothing".
    /// * **A probe answers "what happens if I pick THIS ONE, alone".** For targets that resolve
    ///   independently that is the whole truth. It cannot speak for an effect whose outcome
    ///   depends on the COMBINATION picked — such an effect would need a probe over sets, and
    ///   this one would answer confidently and wrongly.
    /// * **A window that needs more than one pick (`min > 1`) is probed with the candidate plus
    ///   filler options**, because a shorter answer is not legal and the run would simply
    ///   re-raise. Only the per-candidate [`WarningKind::NoEffect`] survives that padding: it is
    ///   attributed by iid to the option under test, where `SourceLeaves` / `EnteredDies` are
    ///   read off the whole run and could be caused by a filler. So those two are withheld for
    ///   padded probes rather than reported against the wrong candidate.
    /// * Field-target refusals name their iid. A card-list candidate is marked only when
    ///   its own run reports that all processing after that answer did nothing; padded
    ///   selections stay silent. Payment notes likewise name the run and exact answer,
    ///   including optional costs asked inside a continuation.
    pub fn probe_choice_warnings(&self) -> Vec<ChoiceWarning> {
        self.probe_choice_warnings_inner(
            #[cfg(test)]
            None,
        )
    }

    fn probe_choice_warnings_inner(
        &self,
        #[cfg(test)] mut observations: Option<&mut Vec<ProbeObservation>>,
    ) -> Vec<ChoiceWarning> {
        let Some(d) = &self.decision else {
            return Vec::new();
        };
        // FE-specialized system panels with no trap potential.
        if matches!(d.prompt.intent, PickIntent::Mulligan | PickIntent::Breeding) {
            return Vec::new();
        }
        // Bound the per-decision probe count (each probe is one action replay).
        const OPTION_CAP: usize = 12;
        // Per candidate: which option it is, the answer that picks it, and the field instance it
        // names (`None` when the option is not an instance — no iid, no refusal to attribute).
        let candidates: Vec<(Option<usize>, Answer, Option<Iid>)> = match d.kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => vec![(None, Answer::Bool(true), None)],
            DecisionKind::ChooseDigimon { options, min, .. } if options.len() <= OPTION_CAP => {
                options
                    .iter()
                    .enumerate()
                    .map(|(i, iid)| {
                        let picked = pad_to_min(options, i, *min);
                        (Some(i), Answer::Iids(picked), Some(*iid))
                    })
                    .collect()
            }
            DecisionKind::ChooseCards { options, min, .. } if options.len() <= OPTION_CAP => {
                let ix: Vec<usize> = (0..options.len()).collect();
                ix.iter()
                    .map(|&i| (Some(i), Answer::Indices(pad_to_min(&ix, i, *min)), None))
                    .collect()
            }
            DecisionKind::ChooseMaterials {
                options,
                constraints,
                min,
                ..
            } if options.len() <= OPTION_CAP => (0..options.len())
                .filter_map(|i| {
                    constraints
                        .complete_selection(&[i], *min)
                        .map(|picked| (Some(i), Answer::Indices(picked), None))
                })
                .collect(),
            DecisionKind::ChooseGrouped {
                options,
                groups,
                min_total,
                combos,
                color_sets,
                zones,
                zone_limits,
                locations,
                ..
            } if options.len() <= OPTION_CAP => {
                let valid = |indices: &[usize]| {
                    crate::ctx::valid_grouped(
                        indices,
                        groups,
                        options.len(),
                        *min_total,
                        combos,
                        color_sets,
                    ) && zone_limits
                        .iter()
                        .all(|limit| limit.accepts(indices, zones))
                };
                (0..options.len())
                    .filter_map(|index| {
                        let complete = if combos.is_empty() {
                            (1usize..1usize << options.len())
                                .filter(|mask| mask & (1 << index) != 0)
                                .map(|mask| {
                                    (0..options.len())
                                        .filter(|i| mask & (1 << i) != 0)
                                        .collect::<Vec<_>>()
                                })
                                .find(|indices| valid(indices))
                        } else {
                            combos
                                .iter()
                                .find(|indices| indices.contains(&index) && valid(indices))
                                .cloned()
                        }?;
                        let iid = locations
                            .get(index)
                            .and_then(|location| location.as_ref())
                            .filter(|location| location.position.is_none())
                            .map(|location| location.iid);
                        Some((Some(index), Answer::Indices(complete), iid))
                    })
                    .collect()
            }
            DecisionKind::ChooseMode { labels, .. } if labels.len() <= OPTION_CAP => (0..labels
                .len())
                .map(|i| (Some(i), Answer::Number(i as i32), None))
                .collect(),
            _ => Vec::new(),
        };
        if candidates.is_empty() {
            return Vec::new();
        }
        // every probe below replays — and, for a completing answer, COMMITS —
        // an action the player never chose, on a throwaway clone. Trace records from that
        // are indistinguishable from real coverage, so the whole probe scope (construction
        // replays the paused action too) runs with the trace silenced.
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        let pre = self.game();
        let source_iid = d.prompt.source_iid;
        let source_zone = source_iid
            .and_then(|iid| find_field_instance(pre, iid))
            .map(|(_, zone, _)| match zone {
                FieldZone::Battle => Zone::BattleArea,
                FieldZone::Breeding => Zone::Breeding,
            });
        let pre_source_card = source_iid.and_then(|i| crate::sim::field_top_display_id(pre, i));
        let pre_events = self.events.len();
        let pre_refusals = self.refusals.len();
        let pre_notes = self.notes.len();
        let pre_next_iid = pre.next_iid;
        let mut out = Vec::new();
        for (opt, ans, opt_iid) in candidates {
            let padded = match &ans {
                Answer::Indices(selected) => selected.len() > 1,
                Answer::Iids(selected) => selected.len() > 1,
                _ => false,
            };
            // A probe's frames are never read — skip their capture cost.
            // The asking scope was recorded by the actual run. Cloning its pause avoids
            // an unobserved restore replay merely to rediscover the same question.
            let mut probe = self.clone();
            {
                probe.probe = Some((d.chooser, self.answers.len(), self.asking_read_scope));
                probe.record_frames = false;
                probe.frames.clear();
            }
            probe.resume(d.kind.selected_answer(ans));
            // The paused event list is a stable prefix of every later run of the same
            // action, so everything this hypothetical answer caused is the tail.
            let probe_events = probe.whole_run(|c| &c.events, &probe.events);
            let tail = probe_events.get(pre_events..).unwrap_or(&[]);
            #[cfg(test)]
            if let Some(observations) = observations.as_deref_mut() {
                observations.push(ProbeObservation {
                    events: tail.iter().copied().cloned().collect(),
                    game: probe.game().clone(),
                    refusals: probe
                        .whole_run(|c| &c.refusals, &probe.refusals)
                        .into_iter()
                        .skip(pre_refusals)
                        .copied()
                        .collect(),
                    notes: probe
                        .whole_run(|c| &c.notes, &probe.notes)
                        .into_iter()
                        .skip(pre_notes)
                        .cloned()
                        .collect(),
                    pause: probe
                        .decision()
                        .and_then(|d| d.prompt.label.as_ref())
                        .map(|p| p.en.to_string()),
                    committed: !probe.completed.is_empty(),
                });
            }
            if probe.probe_ordering_stop {
                continue;
            }
            // WHY picking this one does nothing — read off the refusal the blocked op
            // recorded (ADR-0007/0008), never re-derived from the board. Refusals are a stable
            // prefix like the events, so this hypothetical answer's are the tail; a refusal
            // naming some OTHER instance (a filler in a padded probe, an unrelated op) belongs
            // to that instance, not to this candidate. The first refusal about this candidate
            // that maps to a player-facing reason wins; one that maps to none leaves the option
            // unmarked rather than marked with a guess.
            if let Some(iid) = opt_iid {
                let probe_refusals = probe.whole_run(|c| &c.refusals, &probe.refusals);
                let reason = probe_refusals
                    .get(pre_refusals..)
                    .unwrap_or(&[])
                    .iter()
                    .filter(|r| r.iid == Some(iid))
                    .find_map(|r| NoEffectReason::from_fail(r.reason));
                if let Some(reason) = reason {
                    out.push(ChoiceWarning {
                        blocked: None,
                        source_zone: None,
                        option: opt,
                        kind: WarningKind::NoEffect(reason),
                        card: crate::sim::field_top_display_id(pre, iid),
                    });
                }
            }
            // The same run can ask twice; only the answer that authorized payment owns its note.
            let own_notes = probe.whole_run(|c| &c.notes, &probe.notes);
            let own_note = |kind| {
                own_notes.iter().skip(pre_notes).find(|n| {
                    n.kind == kind
                        && n.origin.is_some_and(|(root, answer)| {
                            self.asking_read_scope
                                .is_some_and(|(asking, _)| asking == root)
                                && answer == Some(self.answers.len())
                        })
                })
            };
            let reason = if (opt.is_none()
                && matches!(
                    d.kind.selection_kind(),
                    DecisionKind::YesNo | DecisionKind::Confirm
                )
                || !padded && matches!(d.kind, DecisionKind::Optional { .. }))
                && own_note(NoteKind::PaidForNothing).is_some()
            {
                Some(NoEffectReason::PaidForNothing)
            } else if !padded
                && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. })
                && own_note(NoteKind::ChoiceDidNothing).is_some()
            {
                Some(NoEffectReason::ResolvesToNothing)
            } else {
                None
            };
            if let Some(reason) = reason {
                let kind = if reason == NoEffectReason::PaidForNothing {
                    NoteKind::PaidForNothing
                } else {
                    NoteKind::ChoiceDidNothing
                };
                let blocked = own_note(kind).and_then(|note| note.blocked.clone());
                out.push(ChoiceWarning {
                    blocked,
                    source_zone: None,
                    option: opt,
                    kind: WarningKind::NoEffect(reason),
                    card: match (d.kind.selection_kind(), opt) {
                        (DecisionKind::ChooseCards { options, .. }, Some(i)) => {
                            options.get(i).cloned()
                        }
                        _ => d.prompt.source.clone(),
                    },
                });
            }
            if padded {
                // Everything below is read off the whole run, which a filler also drove.
                continue;
            }
            let post = probe.game();
            if let Some(iid) = source_iid
                && pre_source_card.is_some()
                && find_field_instance(post, iid).is_none()
            {
                out.push(ChoiceWarning {
                    blocked: None,
                    source_zone,
                    option: opt,
                    kind: WarningKind::SourceLeaves,
                    card: pre_source_card.clone(),
                });
            }
            // A card that entered during the run (a fresh iid) and is gone again by its
            // end died before it ever settled — the "plays straight into the trash" trap.
            for new_iid in pre_next_iid..post.next_iid {
                if find_field_instance(post, new_iid).is_none() {
                    let card = tail.iter().copied().find_map(|e| match e {
                        ClientEvent::Played {
                            card:
                                CardRef {
                                    iid: Some(i),
                                    card: Some(c),
                                },
                            ..
                        } if *i == new_iid => Some(c.clone()),
                        ClientEvent::Digivolved {
                            card:
                                CardRef {
                                    iid: Some(i),
                                    card: Some(c),
                                },
                            ..
                        } if *i == new_iid => Some(c.clone()),
                        _ => None,
                    });
                    // Only warn when the run visibly shows the card arriving — an internal
                    // transient with no entry fact isn't a player-facing trap.
                    if card.is_some() {
                        out.push(ChoiceWarning {
                            blocked: None,
                            source_zone: None,
                            option: opt,
                            kind: WarningKind::EnteredDies,
                            card,
                        });
                    }
                }
            }
        }
        out
    }

    /// The serializable pause continuation (for save/load).
    pub fn snapshot(&self) -> Continuation {
        Continuation {
            committed: self.committed.clone(),
            in_flight: self.in_flight.clone(),
            answers: self.answers.clone(),
            pregame: self.pregame.clone(),
        }
    }

    /// Restore from a [`Continuation`]: re-derives `decision`/`preview` by replaying.
    pub fn restore(cont: Continuation, registry: &'r Registry) -> Self {
        Self::restore_inner(cont, registry, true)
    }

    /// [`Engine::restore`] with intermediate-board capture OFF from the very first replay
    /// (`set_record_frames(false)` would come too late: restoring already replays the
    /// in-flight action). For engines driven purely to be inspected/searched — resolution,
    /// events, and committed results are identical, only the frame clones are skipped.
    pub fn restore_without_frames(cont: Continuation, registry: &'r Registry) -> Self {
        Self::restore_inner(cont, registry, false)
    }

    fn restore_inner(cont: Continuation, registry: &'r Registry, record_frames: bool) -> Self {
        let resume_needed = cont.in_flight.is_some() || cont.pregame.is_some();
        let mut e = Engine {
            committed: cont.committed,
            probe: None,
            asking_read_scope: None,
            probe_ordering_stop: false,
            in_flight: cont.in_flight,
            answers: cont.answers,
            decision: None,
            payment_scopes: Vec::new(),
            preview: None,
            pregame: cont.pregame,
            events: EventLog::default(),
            refusals: Vec::new(),
            notes: Vec::new(),
            completed: Vec::new(),
            frames: Vec::new(),
            record_frames,
            registry,
        };
        if resume_needed {
            e.advance();
        }
        e
    }
}

/// The probe's answer for the option at `at`: that option first, then as many of the others (in
/// list order) as `min` demands. A window that takes several picks rejects a one-element answer
/// outright, so without the padding the probe would re-raise the same question and learn nothing;
/// with it, the option under test is always in the answer and always first.
///
/// The fillers are why a padded probe reports only what it can pin on the tested option — see
/// [`Engine::probe_choice_warnings`]'s doc.
fn pad_to_min<T: Copy>(options: &[T], at: usize, min: u8) -> Vec<T> {
    let mut picked: Vec<T> = options.get(at).copied().into_iter().collect();
    for (i, o) in options.iter().enumerate() {
        if picked.len() >= min as usize {
            break;
        }
        if i != at {
            picked.push(*o);
        }
    }
    picked
}

#[cfg(test)]
struct ProbeObservation {
    events: Vec<ClientEvent>,
    game: Game,
    refusals: Vec<Refusal>,
    notes: Vec<ResolutionNote>,
    pause: Option<String>,
    committed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn digimon(number: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        }
    }

    static BASE: CardDef = digimon("T-447-BASE", 5, 9000);
    static SMALL: CardDef = digimon("T-447-SMALL", 3, 1000);
    static BOOM: CardDef = digimon("T-447-BOOM", 7, 15000);
    static TRASH: PromptRef = PromptRef::new(
        "Choose 1 card in your hand to trash",
        "トラッシュする手札を1枚選ぶ",
        "選擇 1 張手牌廢除",
        "选择 1 张手牌丢弃",
    );

    // Synthetic card: pay one hand card, mill one, then delete itself if that card is BOOM.
    static MILLER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let indices =
                        ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH)?;
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices,
                        }],
                        |ctx, _| {
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::TrashTopDeck {
                                    player: ctx.controller,
                                    n: 1,
                                }],
                                |ctx, applied| {
                                    if applied.took_effect(0)
                                        && ctx.game.trash(ctx.controller).last().map(String::as_str)
                                            == Some("T-447-BOOM")
                                        && let Some(iid) = ctx.self_iid.clone()
                                    {
                                        return Ok(crate::OutcomeData::Sequence(vec![
                                            crate::OpData::Delete { iid },
                                        ]));
                                    }
                                    Ok(crate::OutcomeData::Nothing)
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        ..digimon("T-447-MILLER", 6, 11000)
    };

    fn game(stack: &[&str]) -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 10;
        g.players[0].battle.push(Instance::new(
            1,
            stack.iter().map(|c| c.to_string()).collect(),
        ));
        g.players[0].hand = vec!["T-447-SMALL".into(), "T-447-BASE".into()];
        g.players[0].deck = vec!["T-447-SMALL".into(); 2];
        g.players[1].deck = vec!["T-447-SMALL".into(); 2];
        g
    }

    fn assert_hand_choice(e: &Engine) {
        let d = e.decision().expect("hand cost decision");
        assert_eq!(d.chooser, 0);
        assert_eq!(d.prompt.source_iid, Some(1));
        assert_eq!(
            d.kind.selection_kind().clone(),
            DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: vec!["T-447-SMALL".into(), "T-447-BASE".into()],
                min: 1,
                max: 1,
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            }
        );
    }

    #[test]
    fn st16_12_choice_probe_stops_before_security_check() {
        let cards = card_registry();
        let reg = Registry::new(vec![cards.get("ST16-12").unwrap(), &BASE, &SMALL, &BOOM]);
        let mut g = game(&["T-447-BASE", "ST16-12"]);
        g.players[1].security = vec![SecCard::down("T-447-BOOM".into())];
        let mut other = g.clone();
        other.players[1].security = vec![SecCard::down("T-447-SMALL".into())];
        let mut runs = Vec::new();
        for board in [g, other] {
            let mut e = Engine::new(board, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ));
            assert_hand_choice(&e);
            let mut tails = Vec::new();
            let warnings = e.probe_choice_warnings_inner(Some(&mut tails));
            assert_eq!(warnings, e.probe_choice_warnings());
            assert_eq!(warnings.len(), 2);
            assert!(
                warnings.iter().enumerate().all(|(option, warning)| {
                    warning.option == Some(option)
                        && warning.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing)
                }),
                "no opponent Digimon means the optional cost has no benefit: {warnings:?}"
            );
            assert_eq!(tails.len(), 2, "both hand candidates must be probed");
            for (option, observation) in tails.iter().enumerate() {
                let tail = &observation.events;
                assert!(tail.iter().any(|event| matches!(
                    event,
                    ClientEvent::Moved { player: 0, from: Zone::Hand, to: Zone::Trash, cards, .. }
                        if cards == &vec![Some(e.game().players[0].hand[option].number().clone())]
                )), "the candidate must pay its hand cost: {tail:?}");
            }
            runs.push(tails.into_iter().map(|o| o.events).collect::<Vec<_>>());
        }
        assert!(
            runs.iter()
                .flatten()
                .flatten()
                .all(|event| !matches!(event, ClientEvent::SecurityChecked { .. })),
            "choice probes must stop before security checks; event tails: {runs:#?}"
        );
        assert_eq!(
            runs[0], runs[1],
            "face-down security must not change probe events"
        );
    }

    #[test]
    fn synthetic_mill_choice_warnings_do_not_depend_on_hidden_deck_top() {
        let reg = Registry::new(vec![&BASE, &SMALL, &BOOM, &MILLER]);
        let mut g = game(&["T-447-MILLER"]);
        g.players[0].deck = vec!["T-447-SMALL".into(), "T-447-BOOM".into()];
        let mut other = g.clone();
        other.players[0].deck[1] = "T-447-SMALL".into();
        let mut engines = [Engine::new(g, &reg), Engine::new(other, &reg)];
        for e in &mut engines {
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_hand_choice(e);
        }
        assert_eq!(
            serde_json::to_value(
                player_view(engines[0].game(), 0, &reg).expect("board query settles")
            )
            .unwrap(),
            serde_json::to_value(
                player_view(engines[1].game(), 0, &reg).expect("board query settles")
            )
            .unwrap(),
            "the chooser must see identical boards before probing"
        );
        assert_eq!(
            engines[0].probe_choice_warnings(),
            engines[1].probe_choice_warnings(),
            "changing only the hidden deck top must not change warnings"
        );
        for e in &engines {
            let mut observations = Vec::new();
            assert!(
                e.probe_choice_warnings_inner(Some(&mut observations))
                    .is_empty()
            );
            assert_eq!(observations.len(), 2);
            for (option, observation) in observations.iter().enumerate() {
                assert_eq!(
                    observation.pause.as_deref(),
                    Some("Preview paused before unknown information")
                );
                assert!(!observation.committed);
                let before = &e.game().players[0];
                let after = &observation.game.players[0];
                assert_eq!(after.deck, before.deck, "mill must be rolled back");
                assert_eq!(
                    after.trash,
                    vec![{
                        let mut paid = before.hand[option].clone();
                        paid.renew();
                        paid.area = Some(crate::internals::card_instance::CardArea::Trash(0));
                        paid
                    }],
                    "only the known cost remains"
                );
                assert_eq!(after.hand.len(), 1);
                assert_eq!(after.battle.len(), 1);
                assert!(observation.refusals.is_empty());
                assert!(observation.notes.is_empty());
                assert_eq!(
                    observation.events.len(),
                    2,
                    "only activation and hand cost: {:?}",
                    observation.events
                );
                assert!(matches!(
                    &observation.events[1],
                    ClientEvent::Moved {
                        from: Zone::Hand,
                        to: Zone::Trash,
                        ..
                    }
                ));
            }
        }
    }

    fn nested_unknown_child(ctx: &Ctx, hidden_op: bool) -> RunResult {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(1),
            }],
            move |ctx, _| {
                if hidden_op {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::FlipSecurityFaceUp { player: 0 }],
                        |_, _| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 3,
                                },
                            ]))
                        },
                    ))
                } else {
                    let _ = ctx
                        .game
                        .own_security_matching(ctx.registry.raw(), CardFilter::any())
                        .next();
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 3,
                        },
                    ]))
                }
            },
        ))
    }

    fn assert_nested_unknown_prefix(child: fn(&crate::ActivationCtx) -> RunResult) {
        static PICK: PromptRef = PromptRef::new("Continue?", "続けますか？", "繼續？", "继续？");
        let effects = Box::leak(Box::new([
            Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        ctx.pick_yesno_prompt(&PICK)?;
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::ForceAttack {
                                attacker: ctx.game.test_reference(1),
                                end_of_turn: false,
                                suspend: true,
                                digimon_only: false,
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: 0,
                                        delta: 3,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            ),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: child,
                },
            ),
        ]));
        let card = Box::leak(Box::new(CardDef {
            effects,
            ..digimon("T-447-NESTED", 3, 3000)
        }));
        let reg = Registry::new(vec![card, &SMALL]);
        let mut g = game(&["T-447-NESTED"]);
        g.players[0].security = vec![SecCard::down("T-447-SMALL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let mut observations = Vec::new();
        let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
        assert_eq!(observations.len(), 1);
        let observation = &observations[0];
        assert!(
            observation.game.players[0].battle.is_empty(),
            "completed child deletion survives ancestor unwind"
        );
        assert!(observation.events.iter().any(|event| matches!(event,
            ClientEvent::Deleted { card, .. } if card.iid == Some(1))));
        assert_eq!(
            observation.game.memory, 9,
            "the declaration's parent tail completed before the attacking child"
        );
        assert_eq!(
            observation.game.players[0].security,
            e.game().players[0].security
        );
        assert_eq!(
            observation.pause.as_deref(),
            Some("Preview paused before unknown information")
        );
        assert_eq!(
            warnings,
            vec![ChoiceWarning {
                blocked: None,
                source_zone: Some(Zone::BattleArea),
                option: None,
                kind: WarningKind::SourceLeaves,
                card: Some("T-447-NESTED".into()),
            }]
        );
    }

    #[test]
    fn nested_ctx_unknown_preserves_public_prefix_and_source_warning() {
        assert_nested_unknown_prefix(|ctx| nested_unknown_child(ctx, false));
    }

    #[test]
    fn nested_hidden_op_preserves_public_prefix_and_source_warning() {
        assert_nested_unknown_prefix(|ctx| nested_unknown_child(ctx, true));
    }

    #[test]
    fn whole_m1_parent_attached_read_keeps_completed_child() {
        thread_local! {
            static CHILDREN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
            static HIDDEN_BODIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        static GATE: PromptRef = PromptRef::new("Delete?", "消滅？", "消滅？", "消灭？");
        static ASKING: CardDef = CardDef {
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        ctx.activation_gate(&GATE)?;
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: 0,
                                        delta: 3,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..digimon("T-447-WHOLE-A", 3, 3000)
        };
        static REACTING: CardDef = CardDef {
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        // Candidate viability may read the callback without applying its ops.
                        // Count the completed public child, not those shallow evaluations.
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            }],
                            |_, _| {
                                CHILDREN.set(CHILDREN.get() + 1);
                                Ok(crate::OutcomeData::Nothing)
                            },
                        ))
                    },
                },
            )],
            ..digimon("T-447-WHOLE-B", 3, 3000)
        };
        const HIDDEN: CardDef = CardDef {
            properties: &[Property::Overflow(1)],
            effects: &[Effect::new(
                When::ThisDigivolutionCardTrashed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        HIDDEN_BODIES.set(HIDDEN_BODIES.get() + 1);
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            )],
            ..digimon("T-447-WHOLE-HIDDEN", 3, 3000)
        };
        static OTHER: CardDef = CardDef {
            number: "T-447-WHOLE-OTHER",
            properties: &[Property::Overflow(2)],
            ..HIDDEN
        };
        let reg = Registry::new(vec![&ASKING, &REACTING, &HIDDEN, &OTHER, &SMALL]);
        let mut public_tails = Vec::new();
        for hidden in [HIDDEN.number, OTHER.number] {
            let mut g = game(&[ASKING.number]);
            let mut target = Instance::new(2, vec![REACTING.number.into()]);
            target.push_facedown_bottom(hidden.into());
            g.players[1].battle.push(target);
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let before = serde_json::to_value(e.game()).unwrap();
            CHILDREN.set(0);
            HIDDEN_BODIES.set(0);
            let mut observations = Vec::new();
            let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
            assert_eq!(observations.len(), 1);
            let o = &observations[0];
            assert_eq!(CHILDREN.get(), 1, "the public child runs exactly once");
            assert_eq!(
                HIDDEN_BODIES.get(),
                0,
                "unknown identity never reaches its body"
            );
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused before unknown information")
            );
            assert!(!o.committed);
            assert!(o.refusals.is_empty() && o.notes.is_empty());
            let mut expected = e.game().clone();
            let mut deleted = expected.players[0].battle.remove(0).stack.remove(0).card;
            deleted.renew();
            deleted.area = Some(crate::internals::card_instance::CardArea::Trash(0));
            expected.players[0].trash.push(deleted);
            assert_eq!(
                serde_json::to_value(&o.game).unwrap(),
                serde_json::to_value(expected).unwrap(),
                "completed child deletion survives the parent's later attached read; B and its hidden pile stay untouched"
            );
            let deleted: Vec<_> = o
                .events
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::Deleted { card, .. } => Some(card.iid),
                    _ => None,
                })
                .collect();
            assert_eq!(deleted, vec![Some(1)]);
            assert!(
                !o.events.iter().any(|event| matches!(
                    event,
                    ClientEvent::Moved { .. } | ClientEvent::MemoryChanged { .. }
                )),
                "no attached identity disclosure, Overflow, or parent continuation"
            );
            assert_eq!(
                warnings,
                vec![ChoiceWarning {
                    blocked: None,
                    source_zone: Some(Zone::BattleArea),
                    option: None,
                    kind: WarningKind::SourceLeaves,
                    card: Some(ASKING.number.into()),
                }]
            );
            assert_eq!(
                serde_json::to_value(e.game()).unwrap(),
                before,
                "preview never commits"
            );
            public_tails.push(o.events.clone());
            CHILDREN.set(0);
            HIDDEN_BODIES.set(0);
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(CHILDREN.get(), 1);
            assert_eq!(
                HIDDEN_BODIES.get(),
                0,
                "rule residue does not activate effect-trash bodies"
            );
            let overflow = if hidden == HIDDEN.number { 1 } else { 2 };
            assert!(e.events().iter().any(|event| matches!(event, ClientEvent::MemoryChanged { to, .. } if *to == 6 + overflow)), "the actual run reads the revealed card's Overflow");
            assert!(e.game().players[0].battle.is_empty() && e.game().players[1].battle.is_empty());
            assert!(
                e.game().players[1]
                    .trash
                    .iter()
                    .any(|card| card.number() == &hidden.to_string())
            );
        }
        assert_eq!(
            public_tails[0], public_tails[1],
            "hidden identity cannot change the known prefix"
        );
    }

    fn assert_security_child_prefix(later_known: bool) {
        thread_local! {
            static CHILDREN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
            static HIDDEN_BODIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        static GATE: PromptRef = PromptRef::new(
            "Trash security?",
            "セキュリティ破棄？",
            "廢除安全區？",
            "丢弃安防？",
        );
        static ASKING: CardDef = CardDef {
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        ctx.activation_gate(&GATE)?;
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::TrashSecurityTop {
                                player: 1,
                                n: ctx.game.security_len(1) as u8,
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: 0,
                                        delta: 3,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..digimon("T-447-RAW-ASKING", 3, 3000)
        };
        static SECURITY: CardDef = CardDef {
            security_effects_on_effect_trash: true,
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        CHILDREN.set(CHILDREN.get() + 1);
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..digimon("T-447-RAW-SECURITY", 3, 3000)
        };
        const HIDDEN: CardDef = CardDef {
            security_effects_on_effect_trash: true,
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        HIDDEN_BODIES.set(HIDDEN_BODIES.get() + 1);
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            )],
            ..digimon("T-447-RAW-HIDDEN", 3, 3000)
        };
        static OTHER: CardDef = CardDef {
            number: "T-447-RAW-OTHER",
            ..HIDDEN
        };
        let reg = Registry::new(vec![&ASKING, &SECURITY, &HIDDEN, &OTHER, &SMALL]);
        let mut tails = Vec::new();
        for hidden in [HIDDEN.number, OTHER.number] {
            let mut g = game(&[ASKING.number]);
            g.players[1].security.push(SecCard::down(hidden.into()));
            if later_known {
                g.players[1].security.push(SecCard::up(SMALL.number.into()));
            }
            g.players[1]
                .security
                .push(SecCard::up(SECURITY.number.into()));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let before = serde_json::to_value(e.game()).unwrap();
            CHILDREN.set(0);
            HIDDEN_BODIES.set(0);
            let mut observations = Vec::new();
            let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
            assert_eq!(observations.len(), 1);
            let o = &observations[0];
            assert_eq!(CHILDREN.get(), 0);
            assert_eq!(HIDDEN_BODIES.get(), 0);
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused before unknown information")
            );
            assert_eq!(
                serde_json::to_value(&o.game).unwrap(),
                before,
                "an unknown member stops the whole security-trash batch"
            );
            assert!(o.refusals.is_empty() && o.notes.is_empty());
            assert!(!o.committed);
            assert!(!o.events.iter().any(|event| matches!(
                event,
                ClientEvent::Deleted { .. } | ClientEvent::MemoryChanged { .. }
            )));
            assert!(warnings.is_empty());
            assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
            tails.push(o.events.clone());
            CHILDREN.set(0);
            HIDDEN_BODIES.set(0);
            let mut result = e.answer_choice(Answer::Bool(true));
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChoosePendingEffect { .. }
                ));
                result = e.answer_choice(Answer::Number(0));
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                e.events()
                    .iter()
                    .filter(|event| matches!(event,
                        ClientEvent::Deleted { card, .. } if card.iid == Some(1)
                    ))
                    .count(),
                1
            );
            assert!(e.game().players[1].security.is_empty());
            assert!(
                e.game().players[1]
                    .trash
                    .iter()
                    .any(|card| card.number() == &hidden.to_string())
            );
            assert_eq!(e.game().memory, 9);
        }
        assert_eq!(tails[0], tails[1]);
    }

    #[test]
    fn security_batch_does_not_activate_a_known_member_before_an_unknown_one() {
        assert_security_child_prefix(false);
    }

    #[test]
    fn security_batch_with_an_intermediate_known_card_still_stops_before_disclosure() {
        assert_security_child_prefix(true);
    }

    #[test]
    fn public_deletion_trigger_still_warns_source_leaves() {
        static AVENGER: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(
                            ctx.all_digimons(crate::FilterData::opponent_digimon())
                                .into_iter()
                                .map(|iid| crate::OpData::Delete { iid })
                                .collect(),
                        ))
                    },
                },
            )],
            ..digimon("T-447-AVENGER", 3, 1000)
        };
        let cards = card_registry();
        let reg = Registry::new(vec![cards.get("ST16-12").unwrap(), &BASE, &SMALL, &AVENGER]);
        let mut g = game(&["T-447-BASE", "ST16-12"]);
        g.players[1].battle = vec![
            Instance::new(2, vec!["T-447-AVENGER".into()]),
            Instance::new(3, vec!["T-447-AVENGER".into()]),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &[2, 3])
        );
        let expected: Vec<_> = (0..2)
            .map(|i| ChoiceWarning {
                blocked: None,
                source_zone: Some(Zone::BattleArea),
                option: Some(i),
                kind: WarningKind::SourceLeaves,
                card: Some("ST16-12".into()),
            })
            .collect();
        assert_eq!(e.probe_choice_warnings(), expected);
    }
    #[test]
    fn engine_anchors_the_pre_answer_read_invocation() {
        static PRELOOKER: CardDef = CardDef {
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let found = ctx
                            .game
                            .own_security_matching(
                                ctx.registry.raw(),
                                CardFilter::any().any_traits(
                                    const { &[&crate::TraitRef::test_exact("天使型")] },
                                ),
                            )
                            .next()
                            .is_some();
                        let indices =
                            ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH)?;
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices,
                            }],
                            move |ctx, _| {
                                if found && let Some(iid) = ctx.self_iid.clone() {
                                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid,
                                    }]))
                                } else {
                                    Ok(crate::OutcomeData::Nothing)
                                }
                            },
                        ))
                    },
                },
            )],
            ..digimon("T-447-PRELOOKER", 6, 11000)
        };
        static ANGEL: CardDef = CardDef {
            traits: &[crate::TypeTrait::ANGEL],
            ..digimon("T-447-ANGEL", 3, 1000)
        };
        let reg = Registry::new(vec![&BASE, &SMALL, &ANGEL, &PRELOOKER]);
        let mut views = Vec::new();
        let mut results = Vec::new();
        for hidden in ["T-447-ANGEL", "T-447-SMALL"] {
            let mut g = game(&["T-447-PRELOOKER"]);
            g.players[0].security = vec![SecCard::down(hidden.into())];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_hand_choice(&e);
            assert!(e.asking_read_scope.is_some());
            views.push(
                serde_json::to_value(player_view(e.game(), 0, &reg).expect("board query settles"))
                    .unwrap(),
            );
            let mut observations = Vec::new();
            results.push(e.probe_choice_warnings_inner(Some(&mut observations)));
            assert_eq!(observations.len(), 2);
            for o in observations {
                assert_eq!(
                    o.pause.as_deref(),
                    Some("Preview paused before unknown information")
                );
                assert!(
                    o.events.is_empty(),
                    "the read precedes even the known hand cost: {:?}",
                    o.events
                );
                assert!(o.notes.is_empty());
                assert!(o.game == *e.game());
            }
        }
        assert_eq!(views[0], views[1]);
        assert_eq!(results[0], results[1]);
        assert!(results[0].is_empty());
    }
    std::thread_local! {
        static CAPTURE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        static CAPTURE_LIVE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn captured_chain(ctx: &Ctx, paid: bool) -> RunResult {
        let found = ctx
            .game
            .own_security_matching(
                ctx.registry.raw(),
                CardFilter::any().any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
            )
            .inspect(|_| {
                // Count both carriers so a viability read cannot bypass the observer silently.
                if ctx.runtime_board().probe_reads().is_some() {
                    CAPTURE_READS.with(|n| n.set(n.get() + 1));
                } else {
                    CAPTURE_LIVE_READS.with(|n| n.set(n.get() + 1));
                }
            })
            .next()
            .is_some();
        let ops = vec![crate::OpData::GainMemory {
            player: ctx.controller,
            delta: 1,
        }];
        let then = move |ctx: &Ctx, _: &crate::AppliedData<crate::CardIdentities>| {
            let _ = ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH)?;
            if found && let Some(iid) = ctx.self_iid.clone() {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid,
                }]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        };
        Ok(if paid {
            crate::OutcomeData::paid_sequence(ops, then)
        } else {
            crate::OutcomeData::then_sequence(ops, then)
        })
    }

    static CAPTURE_THEN: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| captured_chain(ctx, false),
            },
        )],
        ..digimon("T-447-CAPTURE-THEN", 6, 11000)
    };
    static CAPTURE_PAID: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| captured_chain(ctx, true),
            },
        )],
        ..digimon("T-447-CAPTURE-PAID", 6, 11000)
    };

    fn assert_captured_chain(card: &'static CardDef) {
        static ANGEL: CardDef = CardDef {
            traits: &[crate::TypeTrait::ANGEL],
            ..digimon("T-447-CAPTURE-ANGEL", 3, 1000)
        };
        let reg = Registry::new(vec![&BASE, &SMALL, &ANGEL, card]);
        let mut views = Vec::new();
        let mut results = Vec::new();
        let mut runs = Vec::new();
        let mut reads = Vec::new();
        let mut live_reads = Vec::new();
        for hidden in [ANGEL.number, SMALL.number] {
            let mut g = game(&[card.number]);
            g.players[0].security = vec![SecCard::down(hidden.into())];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_hand_choice(&e);
            assert_eq!(
                e.game().memory,
                7,
                "actual prefix has already resolved at this question"
            );
            views.push(
                serde_json::to_value(player_view(e.game(), 0, &reg).expect("board query settles"))
                    .unwrap(),
            );
            CAPTURE_READS.with(|n| n.set(0));
            CAPTURE_LIVE_READS.with(|n| n.set(0));
            let mut observations = Vec::new();
            results.push(e.probe_choice_warnings_inner(Some(&mut observations)));
            reads.push(CAPTURE_READS.with(|n| n.get()));
            live_reads.push(CAPTURE_LIVE_READS.with(|n| n.get()));
            runs.push((e.game().clone(), observations));
        }
        assert_eq!(views[0], views[1]);
        assert_eq!(
            results[0], results[1],
            "a root read captured across Then/Paid must not change warnings"
        );
        assert!(results[0].is_empty());
        assert_eq!(
            reads,
            [0, 0],
            "observed resolution must not consume unknown matches"
        );
        assert_eq!(
            live_reads,
            [0, 0],
            "the viability probe must not consume unknown matches either"
        );
        for (at_question, observations) in runs {
            assert_eq!(observations.len(), 2);
            for o in observations {
                assert_eq!(
                    o.pause.as_deref(),
                    Some("Preview paused before unknown information")
                );
                assert!(
                    o.game == at_question,
                    "an early ancestry stop must preserve the ACTUAL question prefix"
                );
                assert_eq!(o.game.memory, 7);
                assert!(o.events.is_empty(), "no hypothetical tail: {:?}", o.events);
                assert!(o.refusals.is_empty());
                assert!(
                    o.notes.is_empty(),
                    "placeholder must not become PaidForNothing"
                );
                assert!(!o.committed);
            }
        }
    }

    #[test]
    fn capture_then_keeps_actual_prefix_without_hidden_tail() {
        assert_captured_chain(&CAPTURE_THEN);
    }

    #[test]
    fn capture_paid_keeps_actual_prefix_without_hidden_tail() {
        assert_captured_chain(&CAPTURE_PAID);
    }

    #[test]
    fn effect_boundary_precedes_public_security_check() {
        let cards = card_registry();
        let reg = Registry::new(vec![cards.get("ST16-12").unwrap(), &BASE, &SMALL]);
        let mut g = game(&["T-447-BASE", "ST16-12"]);
        let mut public = SecCard::down("T-447-SMALL".into());
        public.faceup = true;
        g.players[1].security = vec![public];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_hand_choice(&e);
        let mut observations = Vec::new();
        let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
        assert_eq!(warnings.len(), 2);
        assert!(warnings.iter().enumerate().all(|(option, warning)| {
            warning.option == Some(option)
                && warning.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing)
        }));
        assert_eq!(observations.len(), 2);
        for o in observations {
            assert!(
                o.events
                    .iter()
                    .all(|event| !matches!(event, ClientEvent::SecurityChecked { .. })),
                "even a public security check is beyond the asking effect: {:?}",
                o.events
            );
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused after resolving the effect")
            );
            assert!(
                o.game.current_attack.is_some(),
                "the attack must not finish in the choice probe"
            );
            assert_eq!(o.game.players[1].security.len(), 1);
            assert!(
                o.events.iter().any(|event| matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::Hand,
                        to: Zone::Trash,
                        ..
                    }
                )),
                "the known hand cost still resolves"
            );
        }
    }
    #[test]
    fn descendant_ordering_silences_even_an_existing_source_leaves_warning() {
        static ASK: PromptRef = PromptRef::new("Continue?", "続けますか？", "繼續？", "继续？");
        static ROOT: CardDef = CardDef {
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        ctx.pick_yesno_prompt(&ASK)?;
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            },
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            },
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(3),
                            },
                        ]))
                    },
                },
            )],
            ..digimon("T-ORDER-ROOT", 3, 3000)
        };
        const REACTOR: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..digimon("T-ORDER-A", 3, 3000)
        };
        static A: CardDef = REACTOR;
        static B: CardDef = CardDef {
            number: "T-ORDER-B",
            name: "T-ORDER-B",
            ..REACTOR
        };
        let reg = Registry::new(vec![&ROOT, &A, &B]);
        let mut g = game(&["T-ORDER-ROOT"]);
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["T-ORDER-A".into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec!["T-ORDER-B".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let mut observations = Vec::new();
        assert!(
            e.probe_choice_warnings_inner(Some(&mut observations))
                .is_empty()
        );
        assert_eq!(observations.len(), 1);
        assert!(
            observations[0].game.players[0].battle.is_empty(),
            "source already left before ordering"
        );
        assert_eq!(
            observations[0].game.memory, 6,
            "neither descendant was auto-selected"
        );
        assert_eq!(observations[0].game.pending.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChoosePendingEffect { .. }
        ));
    }
    #[test]
    fn real_deletion_draw_and_mill_keep_the_known_cost_and_deletion() {
        let registry = card_registry();
        for draw in [false, true] {
            let mut tails = Vec::new();
            for hidden in ["ST1-02", "ST1-04"] {
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 2;
                g.memory = 6;
                g.next_iid = 3;
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec!["ST16-12".into()]));
                g.players[0].hand = vec!["ST1-02".into(), "ST1-04".into()];
                let stack = if draw {
                    vec!["BT2-069".into(), "ST1-04".into()]
                } else {
                    vec!["BT2-068".into()]
                };
                g.players[1]
                    .battle
                    .push(Instance::new(2, stack).with_suspended(true));
                g.players[1].deck = vec![hidden.into(); 4];
                g.players[1].security.push(SecCard::down("ST1-02".into()));
                let mut e = Engine::new(g, &registry);
                assert_eq!(
                    e.act(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(2)
                    }),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![0])),
                    StepResult::AwaitDecision
                );
                assert!(
                    matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &vec![2])
                );
                let before = e.game().clone();
                let mut observations = Vec::new();
                e.probe_choice_warnings_inner(Some(&mut observations));
                assert_eq!(observations.len(), 1);
                for o in &observations {
                    assert_eq!(
                        o.pause.as_deref(),
                        Some("Preview paused before unknown information")
                    );
                    assert!(o.game.players[1].battle.is_empty());
                    assert_eq!(o.game.players[0].hand.len(), 1);
                    assert_eq!(o.game.players[1].deck, before.players[1].deck);
                    assert!(o.events.iter().any(
                        |e| matches!(e, ClientEvent::Deleted { card, .. } if card.iid == Some(2))
                    ));
                    assert!(o.events.iter().all(|e| !matches!(
                        e,
                        ClientEvent::Drew { .. }
                            | ClientEvent::Revealed { .. }
                            | ClientEvent::Moved {
                                from: Zone::DeckTop,
                                ..
                            }
                    )));
                }
                tails.push(
                    observations
                        .into_iter()
                        .map(|o| (o.events, format!("{:?}", (o.refusals, o.notes))))
                        .collect::<Vec<_>>(),
                );
                let _ = e.answer_choice(Answer::Iids(vec![2]));
                assert_eq!(e.game().players[1].deck.len(), if draw { 2 } else { 1 });
            }
            assert_eq!(tails[0], tails[1]);
        }
    }

    #[test]
    fn real_reveal_return_preserves_the_public_play_before_the_question() {
        let registry = card_registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].hand = vec!["BT1-010".into()];
        g.players[0].deck = (["ST1-02", "ST1-04", "ST1-02", "BT1-085", "BT1-087"]
            .map(str::to_owned)
            .to_vec())
        .into_iter()
        .map(Into::into)
        .collect();
        let mut e = Engine::new(g, &registry);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let before = e.game().clone();
        let mut observations = Vec::new();
        e.probe_choice_warnings_inner(Some(&mut observations));
        assert_eq!(observations.len(), 2);
        for o in observations {
            assert_eq!(
                o.pause.as_deref(),
                Some("Your deck bottom: order top to bottom")
            );
            assert_eq!(o.game.players[0].deck, before.players[0].deck);
            assert!(o.game.players[0].battle == before.players[0].battle);
            assert_eq!(o.game.memory, before.memory);
            assert!(
                o.events
                    .iter()
                    .all(|e| !matches!(e, ClientEvent::Revealed { .. } | ClientEvent::Drew { .. }))
            );
        }
        let _ = crate::cards::common::resume_with_reveal_order(&mut e, Answer::Indices(vec![0]));
        assert_eq!(e.game().players[0].deck.len(), 4);
        assert_eq!(e.game().players[0].hand.len(), 1);
        assert!(
            e.events
                .iter()
                .any(|e| matches!(e, ClientEvent::Revealed { cards, .. } if cards.len() == 5))
        );
        assert!(e.events.iter().any(|e| matches!(e, ClientEvent::Moved { from: Zone::DeckTop, to: Zone::DeckBottom, cards, .. } if cards.len() == 4)));
    }
}

#[cfg(test)]
mod direct_action_preview_tests {
    use super::*;
    const BASE: CardDef = CardDef {
        number: "T-ACTION-BASE",
        name: "T-ACTION-BASE",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = BASE;
    static SMALL: CardDef = CardDef {
        number: "T-ACTION-SMALL",
        ..BASE
    };
    const LINES: &[DigivolveReq] = &[
        DigivolveReq {
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ];
    fn play_and_delete(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Trash,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            },
            crate::OpData::Delete {
                iid: ctx.game.test_reference(10),
            },
        ]))
    }
    const EFFECT: Effect = Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_and_delete(ctx),
        },
    );
    static CAUSAL: CardDef = CardDef {
        number: "T-ACTION-CAUSAL",
        digivolve: LINES,
        effects: &[EFFECT],
        ..BASE
    };
    static TAIL: CardDef = CardDef {
        number: "T-ACTION-TAIL",
        digivolve: LINES,
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                ..(EFFECT).definition()
            },
        )],
        ..BASE
    };
    fn board(into: &CardDef) -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![SOURCE.number.into()]));
        g.players[0].hand.push(into.number.into());
        g.players[0].trash.push(SMALL.number.into());
        g
    }
    fn cost_scope(causal: bool) {
        let into = if causal { &CAUSAL } else { &TAIL };
        let reg = Registry::new(vec![&SOURCE, &SMALL, &CAUSAL, &TAIL]);
        let mut e = Engine::new(board(into), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        let mut observations = Vec::new();
        let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
        assert_eq!(observations.len(), 2);
        assert_eq!(
            warnings
                .iter()
                .filter(|w| w.kind == WarningKind::EnteredDies)
                .count(),
            if causal { 2 } else { 0 },
            "public cost warnings: {warnings:?}"
        );
        for (option, o) in observations.iter().enumerate() {
            assert_eq!(
                warnings
                    .iter()
                    .any(|w| w.option == Some(option) && w.kind == WarningKind::EnteredDies),
                causal,
                "option={option}: {warnings:?}"
            );
            assert_eq!(
                o.events
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::Played { .. })),
                causal
            );
            assert_eq!(o.game.turn, 0);
            assert_eq!(o.game.turn_count, 0);
            assert!(!o.committed);
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused after resolving the effect")
            );
        }
        // The real action still settles its turn-end processing.
        let _ = e.answer_choice(Answer::Number(1));
        assert!(
            e.whole_run(|c| &c.events, &e.events)
                .into_iter()
                .any(|ev| matches!(ev, ClientEvent::Played { .. }))
        );
    }
    #[test]
    fn direct_action_a_excludes_turn_tail() {
        cost_scope(false);
    }
    #[test]
    fn direct_action_b_keeps_causal_entry_death() {
        cost_scope(true);
    }

    #[test]
    fn direct_action_c_stops_at_bonus_draw() {
        let reg = Registry::new(vec![&SOURCE, &SMALL, &CAUSAL]);
        let mut g = board(&CAUSAL);
        g.players[0].deck.push(SMALL.number.into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        let mut observations = Vec::new();
        assert!(
            e.probe_choice_warnings_inner(Some(&mut observations))
                .is_empty()
        );
        for o in observations {
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused before unknown information")
            );
            assert_eq!(o.game.players[0].deck, [SMALL.number]);
            assert_eq!(
                o.game.players[0].battle[0].stack_top().unwrap(),
                CAUSAL.number
            );
            assert!(
                !o.events
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::Played { .. }))
            );
        }
    }
    #[test]
    fn direct_action_d_keeps_the_child_question_scope() {
        static PICK: PromptRef = PromptRef::new("Continue?", "続行?", "繼續？", "继续？");
        static CHILD: CardDef = CardDef {
            number: "T-ACTION-CHILD",
            digivolve: LINES,
            effects: &[
                Effect::new(
                    (EFFECT).timing(),
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        run: |c| {
                            if c.pick_yesno_prompt(&PICK)? {
                                play_and_delete(c)
                            } else {
                                Ok(crate::OutcomeData::Nothing)
                            }
                        },
                        ..(EFFECT).definition()
                    },
                ),
                Effect::new(
                    When::EndOfTurn,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        run: |_| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 6,
                                },
                            ]))
                        },
                        ..(EFFECT).definition()
                    },
                ),
            ],
            ..BASE
        };
        let reg = Registry::new(vec![&SOURCE, &SMALL, &CHILD]);
        let mut e = Engine::new(board(&CHILD), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        let cost_scope = e.asking_read_scope;
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        );
        assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
        assert_ne!(e.asking_read_scope.map(|s| s.0), cost_scope.map(|s| s.0));
        let mut observations = Vec::new();
        let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
        assert!(warnings.iter().any(|w| w.kind == WarningKind::EnteredDies));
        assert_eq!(observations.len(), 1);
        let o = &observations[0];
        assert_eq!(
            o.game.memory, -2,
            "never continue from child to turn-tail +6"
        );
        assert_eq!(o.game.turn, 0);
        assert_eq!(
            o.pause.as_deref(),
            Some("Preview paused after resolving the effect")
        );
    }

    #[test]
    fn direct_action_prices_capture_hidden_preflight_before_answer() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static IDS: AtomicUsize = AtomicUsize::new(0);
        fn hidden(c: &PersistentCtx) {
            for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
                IDS.fetch_add(1, Ordering::SeqCst);
            }
        }
        static PRICE: CardDef = CardDef {
            number: "T-ACTION-PRICE",
            digivolve: LINES,
            dynamic_line_cost: Some(|_, c| {
                hidden(c);
                None
            }),
            ..BASE
        };
        static PUBLIC: CardDef = CardDef {
            number: "T-ACTION-PUBLIC",
            digivolve: LINES,
            ..BASE
        };
        static LOCK: CardDef = CardDef {
            number: "T-ACTION-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::OwnDigivolveWhileBreeding,
                condition: Some(|c| {
                    hidden(c);
                    false
                }),
            }],
            ..BASE
        };
        let registry = Registry::new(vec![&SOURCE, &SMALL, &PRICE, &PUBLIC, &LOCK]);
        for (into, from) in [(&PRICE, &SOURCE), (&PUBLIC, &LOCK)] {
            let mut g = board(into);
            *g.players[0].battle[0].stack_mut() = vec![from.number.into()];
            g.players[0]
                .security
                .push(SecCard::down(SMALL.number.into()));
            let mut e = Engine::new(g, &registry);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            IDS.store(0, Ordering::SeqCst);
            let mut observations = Vec::new();
            assert!(
                e.probe_choice_warnings_inner(Some(&mut observations))
                    .is_empty()
            );
            assert_eq!(IDS.load(Ordering::SeqCst), 0);
            assert_eq!(observations.len(), 2);
            for o in observations {
                assert_eq!(
                    o.pause.as_deref(),
                    Some("Preview paused before unknown information")
                );
                assert_eq!(o.game.players[0].hand, [into.number]);
                assert_eq!(o.game.memory, 1);
                assert!(o.events.is_empty() && o.refusals.is_empty() && o.notes.is_empty());
            }
        }
    }

    #[test]
    fn public_security_check_keeps_source_leaves_warning() {
        static PICK: PromptRef = PromptRef::new("Attack?", "攻撃?", "攻擊？", "攻击？");
        static ATTACKER: CardDef = CardDef {
            number: "T-ACTION-ATTACKER",
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |c| {
                        if !c.activation_gate(&PICK)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ForceAttack {
                                attacker: c.game.test_reference(1),
                                end_of_turn: false,
                                suspend: true,
                                digimon_only: false,
                            },
                        ]))
                    },
                    ..(EFFECT).definition()
                },
            )],
            ..BASE
        };
        let reg = Registry::new(vec![&ATTACKER, &SMALL]);
        for public in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 4;
            g.players[0]
                .battle
                .push(Instance::new(1, vec![ATTACKER.number.into()]));
            g.players[1].security.push(SecCard {
                card: SMALL.number.into(),
                faceup: public,
            });
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let mut observations = Vec::new();
            let warnings = e.probe_choice_warnings_inner(Some(&mut observations));
            assert_eq!(observations.len(), 1);
            assert_eq!(
                observations[0]
                    .events
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::SecurityChecked { .. })),
                public
            );
            assert_eq!(
                warnings.iter().any(|w| w.kind == WarningKind::SourceLeaves),
                public,
                "{warnings:?}"
            );
        }
    }
}

#[cfg(test)]
mod direct_assembly_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const BASE: CardDef = CardDef {
        number: "T-DIRECT-BASE",
        name: "T-DIRECT-BASE",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = BASE;
    static HIDDEN: CardDef = CardDef {
        number: "T-DIRECT-HIDDEN",
        ..BASE
    };

    // Synthetic saved-position records, not naturally queued effects: MATERIAL/INTO have no
    // effect zero. These isolate anchor restoration alongside the real Engine question replay.
    fn anchor(g: &mut Game, source: &str, zone: ZoneId, ix: usize) {
        g.next_pending_sequence += 1;
        g.pending.push(PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: g.next_pending_sequence,
            iid: None,
            source: source.into(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
            generation: 0,
            owned_scan: true,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: Some(ZoneAnchor::at(zone, ix)),
            kind: PendingKind::Effect,
        });
    }

    fn assert_unchanged_candidates(e: &Engine, identities: &AtomicUsize) {
        let before = serde_json::to_value(e.game()).unwrap();
        let mut observations = Vec::new();
        assert!(
            e.probe_choice_warnings_inner(Some(&mut observations))
                .is_empty()
        );
        assert_eq!(identities.load(Ordering::SeqCst), 0);
        assert_eq!(observations.len(), 2);
        for o in observations {
            assert_eq!(
                o.pause.as_deref(),
                Some("Preview paused before unknown information")
            );
            assert!(!o.committed);
            assert!(o.events.is_empty() && o.refusals.is_empty() && o.notes.is_empty());
            assert_eq!(
                serde_json::to_value(&o.game).unwrap(),
                before,
                "unfinished sources and their pending anchors must survive post-removal pricing"
            );
        }
        assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
    }

    #[test]
    fn direct_assembly_question_keeps_detached_sources() {
        static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
        static MATERIAL: CardDef = CardDef {
            number: "T-DIRECT-MATERIAL",
            card_type: CardType::Tamer,
            traits: &[crate::TypeTrait::TS],
            ..BASE
        };
        static LOCK: CardDef = CardDef {
            number: "T-DIRECT-PLAY-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: Some(|c| {
                    // Synthetic stage gate: declaration removes a selectable slot, not its count.
                    c.game.runtime().raw().players[0].hand.is_empty()
                        && c.game
                            .own_security_matching(c.registry, CardFilter::any())
                            .inspect(|_| {
                                IDENTITIES.fetch_add(1, Ordering::SeqCst);
                            })
                            .next()
                            .is_some()
                }),
            }],
            ..BASE
        };
        let cards = card_registry();
        let into = cards.get("BT24-062").unwrap();
        let reg = Registry::new(vec![into, &MATERIAL, &LOCK, &HIDDEN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand.push(into.number.into());
        g.players[0].trash = vec![MATERIAL.number.into(); 2];
        g.players[1]
            .battle
            .push(Instance::new(2, vec![LOCK.number.into()]));
        g.players[1]
            .security
            .push(SecCard::down(HIDDEN.number.into()));
        anchor(&mut g, into.number, ZoneId::Hand(0), 0);
        anchor(&mut g, MATERIAL.number, ZoneId::Trash(0), 0);
        anchor(&mut g, MATERIAL.number, ZoneId::Trash(0), 1);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![]
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMaterials { options, min: 1, .. } if options.len() == 2));
        IDENTITIES.store(0, Ordering::SeqCst);
        assert_unchanged_candidates(&e, &IDENTITIES);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(IDENTITIES.load(Ordering::SeqCst) > 0);
        assert!(e.game().players[0].hand.is_empty());
        assert_eq!(e.game().players[0].trash, [MATERIAL.number]);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            [MATERIAL.number, into.number]
        );
        assert_eq!(
            e.game().memory,
            10 - into.play_cost.raw().unwrap(),
            "the synthetic lock sees the reserved hand slot; hoisting pricing would give the Assembly discount"
        );
        assert!(
            e.events
                .iter()
                .any(|e| matches!(e, ClientEvent::Played { .. }))
        );
    }

    #[test]
    fn direct_digivolve_question_keeps_detached_hand() {
        static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
        static INTO: CardDef = CardDef {
            number: "T-DIRECT-INTO",
            level: CardNumber::new(4),
            digivolve: &[
                DigivolveReq {
                    cost: 1,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..BASE
        };
        static LOCK: CardDef = CardDef {
            number: "T-DIRECT-DIGIVOLVE-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::OpponentDigivolveCostReduction,
                condition: Some(|c| {
                    // Synthetic stage gate: declaration removes a selectable slot, not its count.
                    c.game.runtime().raw().players[0].hand.is_empty()
                        && c.game
                            .own_security_matching(c.registry, CardFilter::any())
                            .inspect(|_| {
                                IDENTITIES.fetch_add(1, Ordering::SeqCst);
                            })
                            .next()
                            .is_some()
                }),
            }],
            ..BASE
        };
        let reg = Registry::new(vec![&SOURCE, &INTO, &LOCK, &HIDDEN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.next_digivolve_discount_cond = Some(DigivolveDiscountCond {
            color: None,
            from_level: None,
            to_level: None,
            to_traits: vec![],
            delta: 0,
            return_at_eot: false,
        });
        let conditional = g.next_digivolve_discount_cond.clone();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![SOURCE.number.into()]));
        g.players[0].hand.push(INTO.number.into());
        g.players[1]
            .battle
            .push(Instance::new(2, vec![LOCK.number.into()]));
        g.players[1]
            .security
            .push(SecCard::down(HIDDEN.number.into()));
        anchor(&mut g, INTO.number, ZoneId::Hand(0), 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. } if labels.len() == 2 && labels[0].en.ends_with("→ Cost 1") && labels[1].en.ends_with("→ Cost 3")));
        IDENTITIES.store(0, Ordering::SeqCst);
        assert_unchanged_candidates(&e, &IDENTITIES);
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert!(IDENTITIES.load(Ordering::SeqCst) > 0);
        assert!(e.game().players[0].hand.is_empty());
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            [SOURCE.number, INTO.number]
        );
        assert_eq!(e.game().memory, 9);
        assert_eq!(
            e.game().next_digivolve_discount_cond,
            conditional,
            "post-removal lock prevents burning the conditional one-shot; a hoisted burns query would consume it"
        );
    }

    #[test]
    fn ctx_cloned_reader_preserves_observer() {
        static IDENTITIES: AtomicUsize = AtomicUsize::new(0);
        static PICK: PromptRef = PromptRef::new("Continue?", "続行?", "繼續？", "继续？");
        static ATTACKER: CardDef = CardDef {
            number: "T-CLONED-ATTACKER",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::TurnEndConditionOppMemory3,
                condition: Some(|c| {
                    c.game
                        .instance(&c.game.test_reference(1))
                        .is_some_and(|i| !i.suspended())
                        && c.game
                            .own_security_matching(c.registry, CardFilter::any())
                            .inspect(|_| {
                                IDENTITIES.fetch_add(1, Ordering::SeqCst);
                            })
                            .next()
                            .is_some()
                }),
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |c| {
                        if !c.activation_gate(&PICK)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        // The production forecast helper is gone. Keep this test-local clone
                        // to verify that an explicitly cloned Reader preserves its observer.
                        let mut probe = c.runtime_board().raw().clone();
                        probe.players[0].battle[0].suspended = false;
                        let mut board = crate::Board::full(&probe, c.runtime_board().viewer());
                        board = board.with_probe_reads(c.runtime_board().probe_reads());
                        let legal = crate::sim::Reader::on(board, c.registry.raw())
                            .can_attack(1, crate::AttackTargetData::Player);
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: if legal { 1 } else { 9 },
                            },
                        ]))
                    },
                },
            )],
            ..BASE
        };
        let reg = Registry::new(vec![&ATTACKER, &HIDDEN]);
        for faceup in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 6;
            let mut attacker = Instance::new(1, vec![ATTACKER.number.into()]);
            attacker.suspended = true;
            g.players[0].battle.push(attacker);
            g.players[0].security.push(SecCard {
                card: HIDDEN.number.into(),
                faceup,
            });
            IDENTITIES.store(0, Ordering::SeqCst);
            assert!(
                !crate::sim::Reader::new(&g, &reg).can_attack(1, crate::AttackTargetData::Player)
            );
            assert_eq!(
                IDENTITIES.load(Ordering::SeqCst),
                0,
                "the original suspended board never reaches the rule"
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let before = serde_json::to_value(e.game()).unwrap();
            IDENTITIES.store(0, Ordering::SeqCst);
            let mut observations = Vec::new();
            assert!(
                e.probe_choice_warnings_inner(Some(&mut observations))
                    .is_empty()
            );
            assert_eq!(observations.len(), 1);
            let o = &observations[0];
            assert_eq!(IDENTITIES.load(Ordering::SeqCst) > 0, faceup);
            assert!(!o.committed);
            assert!(o.refusals.is_empty() && o.notes.is_empty());
            let mut expected = before.clone();
            if faceup {
                expected["memory"] = 7.into();
                assert_eq!(
                    o.pause.as_deref(),
                    Some("Preview paused after resolving the effect")
                );
            } else {
                assert_eq!(
                    o.pause.as_deref(),
                    Some("Preview paused before unknown information")
                );
                assert!(
                    o.events.is_empty(),
                    "run must stop before adopting the placeholder's memory op"
                );
            }
            assert_eq!(serde_json::to_value(&o.game).unwrap(), expected);
            assert_eq!(
                serde_json::to_value(e.game()).unwrap(),
                before,
                "cloning never unsuspends the live attacker"
            );
            IDENTITIES.store(0, Ordering::SeqCst);
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert!(IDENTITIES.load(Ordering::SeqCst) > 0);
            expected["memory"] = 7.into();
            assert_eq!(serde_json::to_value(e.game()).unwrap(), expected);
        }
    }
}

#[cfg(test)]
mod source_departure_tests {
    use crate::*;

    #[test]
    fn breeding_departure_names_the_pre_choice_area_without_mutating_the_game() {
        let reg = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0]
            .breeding
            .push(Instance::new(1, vec!["EX9-005".into()]));
        game.players[0].hand = vec!["EX9-047".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );

        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseCards { .. }
        ));
        let before = serde_json::to_value(engine.game()).unwrap();
        assert_eq!(
            engine.probe_choice_warnings(),
            vec![ChoiceWarning {
                blocked: None,
                source_zone: Some(Zone::Breeding),
                option: Some(0),
                kind: WarningKind::SourceLeaves,
                card: Some("EX9-005".into()),
            }]
        );
        assert_eq!(before, serde_json::to_value(engine.game()).unwrap());
        engine.answer_choice(Answer::Indices(vec![0]));
        assert!(engine.game().players[0].breeding.is_empty());
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|host| host.stack().iter().any(|card| card == "EX9-005"))
        );
    }

    #[test]
    fn a_granted_delete_only_marks_the_answer_that_removes_its_recipient() {
        let reg = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT1-010".into()]),
            Instance::new(2, vec!["BT1-010".into()]),
        ];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 5];
        }
        game.players[0].battle[0].installed.push(Installed {
            display_origin: None,
            id: 0,
            source: "EX10-058".into(),
            effect_idx: 4,
            expires: crate::DurationData::ThisTurn,
            granter: Some(1),
            granted_source: None,
        });
        let mut engine = Engine::new(game, &reg);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        assert!(
            matches!(&engine.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &vec![1,2])
        );
        assert_eq!(
            engine.probe_choice_warnings(),
            vec![ChoiceWarning {
                blocked: None,
                source_zone: Some(Zone::BattleArea),
                option: Some(0),
                kind: WarningKind::SourceLeaves,
                card: Some("BT1-010".into()),
            }]
        );
        engine.answer_choice(Answer::Iids(vec![2]));
        assert!(engine.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!engine.game().players[0].battle.iter().any(|i| i.iid == 2));
    }

    #[test]
    fn a_warning_without_an_area_does_not_invent_one() {
        let warning: ChoiceWarning =
            serde_json::from_str(r#"{"kind":"SourceLeaves","card":"EX9-005","option":0}"#).unwrap();
        assert_eq!(warning.source_zone, None);
    }
}

#[cfg(test)]
mod blocking_warning_tests {
    use crate::*;

    #[test]
    fn one_payment_with_two_blockers_does_not_blame_only_the_last_source() {
        static GATE: PromptRef = PromptRef::new("Pay?", "支払う？", "支付？", "支付？");
        static PAYER: CardDef = CardDef {
            number: "T-TWO-BLOCKERS",
            name: "Payer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::Suspend {
                                iid: ctx.game.test_reference(1),
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::then_sequence(
                                    vec![crate::OpData::PlayCardFromZone {
                                        player: 0,
                                        zone: Zone::Trash,
                                        index: 0,
                                        payment: Payment::WithoutPaying,
                                        trigger_on_play: true,
                                        then_grant: None,
                                        enters_suspended: false,
                                    }],
                                    |_, _| {
                                        Ok(crate::OutcomeData::Prevent(
                                            crate::PendingReplacementData {
                                                cost_sequence: vec![],
                                                replace: crate::ReplaceData::ReduceDigivolveCost(1),
                                            },
                                        ))
                                    },
                                ))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut cards = cards::all_cards();
        cards.push(&PAYER);
        let reg = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0].battle = vec![
            Instance::new(1, vec![PAYER.number.into()]),
            Instance::new(2, vec!["ST4-08".into()]),
        ];
        game.players[1].battle = vec![
            Instance::new(3, vec!["BT9-047".into()]),
            Instance::new(4, vec!["BT5-033".into()]),
        ];
        game.players[0].hand = vec!["ST4-09".into()];
        game.players[0].trash = vec!["ST1-02".into()];
        game.players[0].deck = vec!["ST1-02".into(); 5];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::AwaitDecision
        );
        let warnings = engine.probe_choice_warnings();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert_eq!(
            warnings[0].kind,
            WarningKind::NoEffect(NoEffectReason::PaidForNothing)
        );
        assert_eq!(warnings[0].blocked, None, "{warnings:?}");
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(engine.game().players[0].battle[0].suspended);
        assert_eq!(engine.game().memory, 3);
    }

    #[test]
    fn removing_the_lock_as_payment_does_not_warn_about_the_old_source() {
        static GATE: PromptRef = PromptRef::new("Pay?", "支払う？", "支付？", "支付？");
        static PAYER: CardDef = CardDef {
            number: "T-BLOCK-PAYER",
            name: "Payer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::PlayCardFromZone {
                                        player: 0,
                                        zone: Zone::Trash,
                                        index: 0,
                                        payment: Payment::WithoutPaying,
                                        trigger_on_play: true,
                                        then_grant: None,
                                        enters_suspended: false,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut cards = cards::all_cards();
        cards.push(&PAYER);
        let reg = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0].battle = vec![
            Instance::new(1, vec![PAYER.number.into()]),
            Instance::new(2, vec!["BT9-047".into()]),
        ];
        game.players[0].trash = vec!["ST1-02".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert!(engine.probe_choice_warnings().is_empty());
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|c| c == "ST1-02"))
        );
        assert!(
            !engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::PaidForNothing { .. }))
        );
    }

    #[test]
    fn effect_play_warning_carries_the_live_rule_source_and_survives_restore() {
        let reg = Registry::new(cards::all_cards());
        for mode in [0, 1, 2, 3] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 10;
            game.next_iid = 10;
            for side in &mut game.players {
                side.deck = vec!["ST1-02".into(); 10];
            }
            game.players[0].hand = vec!["BT23-069".into()];
            game.players[0].trash = vec!["BT23-061".into(), "BT23-064".into()];
            match mode {
                0 => game.players[1]
                    .battle
                    .push(Instance::new(1, vec!["BT9-047".into()])),
                1 => game.cant_play_digimon_by_effect = Some(0),
                2 => game.players[1]
                    .battle
                    .push(Instance::new(1, vec!["BT9-047".into(), "ST1-07".into()])),
                _ => {}
            }
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );

            let before = serde_json::to_value(engine.game()).unwrap();
            let warnings = engine.probe_choice_warnings();
            if mode < 2 {
                assert_eq!(warnings.len(), 2, "{warnings:?}");
                for (i, warning) in warnings.iter().enumerate() {
                    assert_eq!(warning.option, Some(i));
                    assert_eq!(
                        warning.blocked,
                        Some(BlockedProcessing {
                            action: BlockedAction::EffectPlay,
                            source: (mode == 0).then(|| BlockingSource {
                                controller: Some(1),
                                card: "BT9-047".into(),
                                turn: TurnScope::Always
                            }),
                        })
                    );
                }
                let wire = serde_json::to_value(&warnings).unwrap();
                assert_eq!(wire[0]["blocked"]["action"], "EffectPlay");
            } else {
                assert!(warnings.is_empty(), "{warnings:?}");
            }
            assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
            let restored = Engine::restore(engine.snapshot(), &reg);
            assert_eq!(restored.probe_choice_warnings(), warnings);
            engine.answer_choice(Answer::Indices(vec![0]));
            assert_eq!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .any(|c| c == "BT23-061"),
                mode < 2
            );
        }
    }
}

#[cfg(test)]
mod initialization_tests {
    use super::*;

    #[test]
    fn persistent_dependency_initial_source_scan_preserves_unverified_history() {
        static CARD: CardDef = CardDef {
            number: "T-INITIAL-SOURCE-CYCLE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpAndKeyword(|ctx| {
                        let suspended = ctx
                            .game
                            .instance(ctx.self_iid.as_ref().unwrap())
                            .is_some_and(|card| card.suspended());
                        if !suspended
                            || ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                        {
                            vec![Modifier::base_dp(3000)]
                        } else {
                            vec![]
                        }
                    }),
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0]
            .battle
            .push(Instance::new(80, vec![CARD.number.into()]));
        let stable = Engine::new(game, &registry);
        assert_eq!(
            crate::query_board(stable.committed(), 0, |board| board.dp(&registry, 80).raw()),
            Ok(Some(3000))
        );
        let mut game = stable.snapshot().committed;
        assert_ne!(game.persistent_order, Default::default());
        game.players[0].battle[0].suspended = true;
        assert!(matches!(
            crate::query_board(&game, 0, |board| {
                crate::state::persistent_source_observations(board, &registry, None)
            }),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        ));
        let before = game.persistent_order.clone();
        let initialized = Engine::new(game, &registry);
        assert_eq!(
            initialized.committed().persistent_order,
            before,
            "an unverified source condition must not erase its recorded start time"
        );
        let snapshot = initialized.snapshot();
        let restored = Engine::restore_without_frames(snapshot.clone(), &registry);
        assert_eq!(
            serde_json::to_value(restored.snapshot()).unwrap(),
            serde_json::to_value(snapshot).unwrap()
        );
        assert!(matches!(
            crate::query_board(restored.committed(), 0, |board| {
                crate::state::persistent_source_observations(board, &registry, None)
            }),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        ));
    }
}
