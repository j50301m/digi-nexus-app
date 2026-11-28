//! The DB-free, panic-guarded engine-driving core. A match is a serialized
//! [`engine_core::Continuation`]; [`run_step`] restores it, runs one engine step, and
//! projects a [`StepProjection`] (the step facts + a masked [`SeatView`] for EACH seat) plus
//! the continuation to persist. [`advance_record`] wraps that with the game-log + replay-tape
//! bookkeeping against a [`MatchRecord`].
//!
//! `api` (delivery) and the online server both drive matches through here, so the
//! "what the engine did this step" logic lives in exactly one place. The hotseat path consumes
//! the acting seat's view (`views[to_act]`); the online path pushes each seat its own view.
//!
//! Every rule decision comes from `engine-core` ([`legal_actions`] / [`player_view`]); this
//! module re-derives no rules. All engine calls run under [`std::panic::catch_unwind`] so a
//! buggy card can never take the server down.

use std::collections::HashSet;

use engine_core::{
    Action, ActionCost, Answer, CardRef, CardType, ClientEvent, Continuation, Decision,
    DecisionKind, Deck, Engine, EngineFault, EventLog, EventViewer, FrameKind, HandView, LinksView,
    Pid, PlayerView, Registry, StackView, StepResult, action_costs, legal_actions, omniscient_view,
    player_view,
};
use serde::{Deserialize, Serialize};

use crate::board_delta::{BoardDelta, JsonDelta, board_hash, diff};
use crate::record::{LogEntry, MatchInput, MatchRecord};

/// An engine step failed because a card panicked. The server's last-resort backstop: the
/// engine is designed never to panic, this converts the rare breach into a recoverable error
/// instead of crashing the process.
#[derive(Debug, thiserror::Error)]
pub enum StepError {
    #[error("replay capture failed: {0}")]
    Recording(#[source] Box<crate::ReplayError>),
    #[error("engine panicked while resolving the step")]
    Panicked,
    /// The engine ABANDONED the step: it could not finish resolving, so nothing committed.
    /// Surfaced rather than projected, because the projection of an abandoned step is the board
    /// the caller already had — indistinguishable from an action that legally did nothing.
    #[error("engine could not resolve the step: {0:?}")]
    Faulted(EngineFault),
}

// ── Per-seat projection ──────────────────────────────────────────────────────

/// The seat-agnostic facts of one engine step. `decision`/`legal_actions` are the raw engine
/// values (the open decision and, when idle, the legal top-level actions); per-seat gating
/// (decision only to its chooser, legal only to the acting seat) is the online delivery layer's
/// job — the hotseat seat IS the acting seat, so it consumes them as-is.
/// Serializable so the online bus can carry a step across instances.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepOutput {
    /// The seat whose input is expected: the decision's `chooser` while paused, else the turn
    /// player.
    pub to_act: Pid,
    pub decision: Option<Decision>,
    /// Legal top-level actions — empty while a decision is pending (answer it first).
    pub legal_actions: Vec<Action>,
    /// The engine-computed cost preview per legal action, index-aligned with
    /// `legal_actions` (`None` = the action pays no memory). `default` keeps a
    /// legacy serialized step readable off the online bus.
    #[serde(default)]
    pub action_costs: Vec<Option<ActionCost>>,
    #[serde(default, alias = "winner")]
    pub result: Option<engine_core::GameResult>,
    /// Recorded public and private facts; delivery must project for its authorized viewer.
    /// Straight from [`run_step`] this is the whole step's list — the committed actions'
    /// events (in commit order) followed by the current in-flight run's;
    /// [`advance_record`] trims it to the NEW suffix for this push (incremental
    /// delivery), and read/snapshot paths must blank it (a reconnect must not re-animate).
    pub events: EventLog,
    /// Full current action history for seat changes and snapshots, never animated again.
    #[serde(default)]
    pub in_flight_events: EventLog,
    /// The actions COMMITTED during this step, in commit order — a turn-ending
    /// action followed by the chained `OpenTurn` system step(s). Each slices its own event
    /// run out of `events` by `events_len` (no payload duplication on the bus);
    /// [`advance_record`] writes one log entry per element.
    #[serde(default)]
    pub completed: Vec<CompletedStep>,
    /// After [`advance_record`]'s trim — the index in `events` where the CURRENT
    /// (uncommitted) action's tail starts. Everything before it belongs to committed log
    /// entries; the client's "in progress" buffer takes only `events[in_flight_from..]`.
    #[serde(default)]
    pub in_flight_from: usize,
    /// How many log entries this push appended (`completed.len`); the client
    /// clears its "in progress" buffer whenever this is non-zero — an explicit signal, so
    /// a zero-event commit still clears it.
    #[serde(default)]
    pub steps_committed: u32,
    /// Whether the §5-2 opening has committed (i.e. no pregame is in flight). Before
    /// it does, `committed` is the empty placeholder the pregame holds the real deal for, so
    /// there is no game to concede — the delivery layers refuse a concede and the client offers
    /// "leave" instead. A projection FACT rather than something each transport re-derives, so
    /// the hotseat and online paths can't disagree. `default` = false is the safe read for a
    /// pre-field payload in flight across an upgrade (it only hides a concede button).
    /// NOT to be confused with api's `StepDelivery::started` ("is this the opening push").
    #[serde(default)]
    pub opening_committed: bool,
    /// The board-stream position of THIS push's final board (the one `view` carries).
    /// Monotone per match. `0` on paths that deliver no board stream (a bare read before any
    /// step has been recorded).
    #[serde(default)]
    pub board_seq: u64,
    /// The board seq the client is expected to be holding when this push arrives —
    /// the previous push's `board_seq`. A client whose held seq differs has missed a push: its
    /// board, its log and its animation queue are all short, so it must re-fetch a full snapshot
    /// rather than animate this push onto a board that never existed. `0` = no claim (a
    /// snapshot/read, which RE-BASES the client instead of continuing from it).
    #[serde(default)]
    pub board_base_seq: u64,
}

/// One action committed within a step (see [`StepOutput::completed`]). The event
/// payload itself lives in `StepOutput::events`; `events_len` is this action's run length
/// within that concatenation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedStep {
    /// `None` for the pre-game setup commit (the "game start" entry).
    pub action: Option<Action>,
    pub actor: Pid,
    pub turn_count: u32,
    pub events_len: usize,
}

/// One seat's masked board view plus the distinct card numbers it needs enriched for display.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeatView {
    /// The board as this seat may see it (the OTHER seat's hidden info already masked).
    pub view: PlayerView,
    /// Distinct visible card numbers to enrich for display (this seat's view + the public
    /// event cards + — only when this seat is the chooser — the pending pick's option/prompt
    /// cards).
    pub card_ids: HashSet<String>,
    /// Board/animation display only; excludes private events and pending decisions.
    #[serde(default)]
    pub board_card_ids: HashSet<String>,
    /// The INTERMEDIATE boards this step passed through, each as a patch on `view`
    /// (see [`crate::BoardDelta`]). Empty on read/snapshot paths and on any step that settled
    /// only once — then `view` is the only board there was. Filled by [`advance_record`], which
    /// owns the match's board-sequence counter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deltas: Vec<BoardDelta>,
}

/// One settled intermediate board — the raw material a delta is computed from. Never serialized:
/// projection happens inside the panic guard, diffing happens on the way out, and only the diff
/// reaches a bus, a socket or a frozen replay.
#[derive(Debug)]
pub struct FrameView {
    /// How many events had landed on this board, indexed into the same list the frame rides next
    /// to: the step's UNTRIMMED event concatenation for [`StepProjection::frames`], the commit's
    /// OWN event run for [`StepProjection::replay_frames`].
    pub events_len: usize,
    pub kind: FrameKind,
    pub view: PlayerView,
}

/// Choose live and server-private projections without mixing their delivery paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameProjection {
    /// Live delivery: one board per seat, each already masked for that seat. The board
    /// diff is computed on the masked result, so the SHAPE of a patch can never leak hidden
    /// information (see [`crate::board_delta`]).
    PerSeat,
    /// Masked live delivery plus server-private committed replay boards.
    Recorded,
    /// Replay materialization: ONE full-information board per frame, oriented at the
    /// given perspective. A replay is finished, public data — both hands and decks are
    /// revealed in the frame itself, so there is nothing to mask and no seat to mask it for.
    Omniscient(Pid),
}

/// One engine step's full projection: the seat-agnostic [`StepOutput`] plus a masked
/// [`SeatView`] for each seat (indexed by `Pid`). Built once per step inside the panic guard.
#[derive(Debug)]
pub struct StepProjection {
    pub output: StepOutput,
    pub views: [SeatView; 2],
    /// The step's intermediate boards, masked per seat. Consumed (and cleared) by
    /// [`advance_record`]; a bare [`run_step`] caller sees them unconsumed and ignores them.
    /// Empty under [`FrameProjection::Omniscient`].
    pub frames: [Vec<FrameView>; 2],
    /// Server-private full-information boards grouped by committed action, with event offsets
    /// relative to that action. Filled by recorded-live and omniscient projection modes.
    pub replay_frames: Vec<Vec<FrameView>>,
    /// Whether the step's very last frame — the FINAL commit's last settle point — is
    /// state-identical to the committed board this step delivers as `view`. The engine's own
    /// commit-time verdict ([`engine_core::CompletedAction::final_frame_is_committed`]), guarded
    /// on that commit actually HAVING frames (with none, the flat list's last frame belongs to an
    /// EARLIER commit and is never a drop candidate). `false` while nothing committed. Drives the
    /// one legitimate frame drop, in [`intermediate_frames`] and `replay::freeze_boards` alike.
    pub final_frame_is_committed: bool,
    /// Set when execution or projection abandoned this step. The projection beside it is
    /// the recovered committed board, taken after the engine
    /// dropped the action and its answers — which is the whole reason this is a field and not an
    /// `Err`. Raising instead threw that recovery away, so the caller stored nothing and the
    /// record kept the in-flight action: every retry re-ran the same chain into the same fault,
    /// and the match could not be played on.
    ///
    /// The caller MUST persist the record it comes back with, and MAY then report the fault.
    pub fault: Option<EngineFault>,
}

impl StepProjection {
    /// Turn a bare READ into the snapshot every delivery layer must send for one: no events to
    /// animate, and therefore no board stream to step through.
    ///
    /// It still reports where the match's board stream stands, with `board_base_seq = 0` — "I
    /// claim no predecessor". That is precisely what re-bases a client that fell out of step:
    /// it adopts this seq, drops whatever it had queued, and the next push continues from here.
    ///  rule that a (re)load must not re-animate delivered facts is the same rule.
    pub fn as_snapshot(&mut self, board_seq: u64) {
        self.output.events.clear();
        self.output.board_seq = board_seq;
        self.output.board_base_seq = 0;
        for v in self.views.iter_mut() {
            v.deltas.clear();
        }
        self.frames = [Vec::new(), Vec::new()];
        self.replay_frames = Vec::new();
        self.final_frame_is_committed = false;
    }
}

/// Project the seat-agnostic step facts from the paused/idle engine.
pub fn step_output(engine: &Engine, registry: &Registry) -> Result<StepOutput, EngineFault> {
    let game = engine.game();
    let mut decision = engine.decision().cloned();
    // APPEND the probed warnings on the surfaced copy only — display data the engine computes
    // on demand (never part of the stored continuation). Appended, not assigned:
    // the engine also stamps warnings the probe cannot reach (the §11-3 counter window's and the
    // §15-4-3 picker's inert options, the futile prevents), and overwriting would drop
    // exactly those.
    if let Some(d) = &mut decision {
        d.prompt.warnings.extend(engine.probe_choice_warnings());
    }
    // While paused the chooser acts; otherwise it is the turn player. Clamp defensively.
    let to_act = decision.as_ref().map(|d| d.chooser).unwrap_or(game.turn);
    let to_act = if to_act < 2 { to_act } else { 0 };
    // Top-level actions only make sense when no decision is pending; enumerate over the
    // committed game (legal_actions assumes a committed, decision-free board).
    let (legal_actions, action_costs) = if decision.is_none() {
        let actions = legal_actions(engine.committed(), registry)?;
        let costs = action_costs(engine.committed(), registry, &actions)?;
        (actions, costs)
    } else {
        (Vec::new(), Vec::new())
    };
    // The step's event list is the committed actions' runs (in commit order)
    // followed by the current in-flight run. At Idle the engine's own `events()` already
    // equals the committed concatenation, so the in-flight part is added only while paused.
    let mut events = EventLog::default();
    let mut completed: Vec<CompletedStep> = Vec::new();
    for c in engine.completed_steps() {
        completed.push(CompletedStep {
            action: c.action.clone(),
            actor: c.actor,
            turn_count: c.turn_count,
            events_len: c.events.len(),
        });
        events.append(&c.events);
    }
    if decision.is_some() {
        events.append(engine.event_log());
    }
    let in_flight_events = if decision.is_some() {
        engine.event_log().clone()
    } else {
        EventLog::default()
    };
    Ok(StepOutput {
        to_act,
        decision,
        legal_actions,
        action_costs,
        result: game.result,
        in_flight_events,
        events,
        completed,
        in_flight_from: 0,
        steps_committed: 0,
        opening_committed: !engine.in_pregame(),
        board_seq: 0,
        board_base_seq: 0,
    })
}

impl StepOutput {
    pub fn winner(&self) -> Option<Pid> {
        self.result.and_then(engine_core::GameResult::winner)
    }

    /// Only the chooser receives effect intent; simultaneous mulligan status is public.
    /// Even an intent without card IDs can reveal private eligibility.
    pub fn pending_intent_for_seat(&self, seat: Pid) -> Option<engine_core::PickIntent> {
        self.decision
            .as_ref()
            .filter(|decision| {
                decision.chooser == seat
                    || decision.prompt.intent == engine_core::PickIntent::Mulligan
            })
            .map(|decision| decision.prompt.intent)
    }

    /// The per-seat gate every online delivery MUST apply before a `StepOutput` reaches a
    /// client: the pending decision goes only to its chooser, and legal actions (with their
    /// aligned cost previews) only to the acting seat (with no decision pending). One
    /// implementation, shared by the live deliverer and the reconnect snapshot, so the two
    /// paths can never drift.
    pub fn gate_for_seat(
        &self,
        seat: Pid,
    ) -> (Option<Decision>, Vec<Action>, Vec<Option<ActionCost>>) {
        let decision = self
            .decision
            .clone()
            .filter(|_| self.result.is_none())
            .filter(|d| d.chooser == seat);
        let (legal, costs) = self.actions_for_seat(seat);
        (decision, legal, costs)
    }

    /// The actions half of [`Self::gate_for_seat`]: `legal_actions` (with their aligned cost
    /// previews) describe the acting seat and nobody else. Delivery uses `gate_for_seat`
    /// for both payloads; stranded-bot heal relies on public pending metadata.
    pub fn actions_for_seat(&self, seat: Pid) -> (Vec<Action>, Vec<Option<ActionCost>>) {
        if self.result.is_none() && self.decision.is_none() && self.to_act == seat {
            (self.legal_actions.clone(), self.action_costs.clone())
        } else {
            (Vec::new(), Vec::new())
        }
    }
}

/// Project the masked board view for `seat` plus the card ids it must enrich.
///
/// Board cards, authorized events and the chooser's private decision are enriched separately.
pub fn seat_view(engine: &Engine, seat: Pid, registry: &Registry) -> Result<SeatView, EngineFault> {
    let view = player_view(engine.game(), seat, registry)?;
    let mut card_ids = HashSet::new();
    collect_view_ids(&view, &mut card_ids);
    let board_card_ids = card_ids.clone();
    collect_event_ids(
        &engine.event_log().project(EventViewer::Seat(seat)),
        &mut card_ids,
    );
    // The committed actions' events also need display enrichment — while paused
    // mid-chain, `engine.events()` carries only the current in-flight run.
    for c in engine.completed_steps() {
        collect_event_ids(&c.events.project(EventViewer::Seat(seat)), &mut card_ids);
    }
    if let Some(decision) = engine.decision()
        && decision.chooser == seat
    {
        if let DecisionKind::ChooseCards { options, .. }
        | DecisionKind::ChooseGrouped { options, .. }
        | DecisionKind::ChooseMaterials { options, .. }
        | DecisionKind::OrderCards { options, .. }
        | DecisionKind::ChooseCardsSumCapped { options, .. }
        | DecisionKind::ChooseRevealedRoles { options, .. } = decision.kind.selection_kind()
        {
            // A masked pile pick lists a placeholder, not a card, for a face-down slot.
            card_ids.extend(
                options
                    .iter()
                    .filter(|o| o.as_str() != engine_core::HIDDEN_OPTION)
                    .cloned(),
            );
        }
        // The pending-effect picker's option faces (+ the under-card an
        // inherited box is printed on) — public info (the triggers already streamed).
        if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
            for o in options {
                card_ids.insert(o.card.clone());
                card_ids.extend(o.effect_ref.iter().map(|reference| reference.card.clone()));
                if let Some(from) = &o.inherited_from {
                    card_ids.insert(from.clone());
                }
            }
        }
        // The leave-reaction menu's option faces — public info (the leaver
        // and the responders are all on the board / face-up).
        if let DecisionKind::ChooseReaction { options } = &decision.kind {
            for o in options {
                card_ids.insert(o.card.clone());
                card_ids.extend(o.effect_ref.iter().map(|reference| reference.card.clone()));
                if let Some(from) = &o.inherited_from {
                    card_ids.insert(from.clone());
                }
            }
        }
        if let Some(src) = &decision.prompt.source {
            card_ids.insert(src.clone());
        }
        card_ids.extend(
            decision
                .prompt
                .effect_ref
                .iter()
                .chain(&decision.prompt.cause_effect_ref)
                .map(|reference| reference.card.clone()),
        );
        card_ids.extend(decision.prompt.invoked_from.iter().cloned());
        card_ids.extend(decision.prompt.cause_invoked_from.iter().cloned());
        if let Some(prevention) = &decision.prompt.prevention {
            card_ids.extend(prevention.payer.card.iter().cloned());
            card_ids.extend(
                prevention
                    .targets
                    .iter()
                    .filter_map(|target| target.card.clone()),
            );
        }
        // The "caused by" card (an opponent effect that made this decision
        // happen) — public info (its activation already streamed), needed for the name.
        if let Some(c) = &decision.prompt.cause {
            card_ids.insert(c.clone());
        }
        // The same for the zero-DP reducers — with several of them the dialog
        // lists every card, so every one of them needs its display data.
        collect_dp_ids(&decision.prompt.dp_explanations, &mut card_ids);
        for c in &decision.prompt.cause_cards {
            card_ids.insert(c.clone());
        }
        // The revealed cards the player is NOT being offered still have to be
        // drawn — they are the whole point of showing the reveal. Only the options come
        // from `kind`, so without this the passed-over cards arrive with no name or art.
        for r in &decision.prompt.revealed {
            card_ids.insert(r.card.clone());
        }
        if let Some(inspection) = &decision.prompt.inspection {
            card_ids.extend(inspection.cards.iter().map(|card| card.card.clone()));
        }
    }
    Ok(SeatView {
        view,
        card_ids,
        board_card_ids,
        deltas: Vec::new(),
    })
}

/// The step's settled intermediate boards, masked for `seat`, in resolution order.
///
/// The engine reports frames per COMMITTED action (indexed into that action's own event run)
/// plus, while paused, the current run's frames; `step_output` concatenates the same event runs
/// in the same order, so re-basing each frame's `events_len` by the running offset lines them
/// up with the delivered event list. Masking happens HERE, before anything is diffed — the
/// board-diff codec must never see an unmasked board (see `board_delta`'s module docs).
fn frame_views(
    engine: &Engine,
    seat: Pid,
    registry: &Registry,
) -> Result<Vec<FrameView>, EngineFault> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for c in engine.completed_steps() {
        for f in &c.frames {
            out.push(FrameView {
                events_len: offset + f.events_len,
                kind: f.kind,
                view: player_view(&f.board, seat, registry)?,
            });
        }
        offset += c.events.len();
    }
    // While paused the in-flight run's events are appended after the committed ones (see
    // `step_output`), so its frames continue the same numbering. A run that committed has no
    // separate in-flight tail.
    if engine.decision().is_some() {
        for f in engine.frames() {
            out.push(FrameView {
                events_len: offset + f.events_len,
                kind: f.kind,
                view: player_view(&f.board, seat, registry)?,
            });
        }
    }
    Ok(out)
}

/// Each COMMITTED action's frames as FULL-INFORMATION boards, grouped per commit.
///
/// Deliberately NOT the live path's flattened, re-based list: a frozen replay frame owns one
/// commit and carries that commit's whole event run, so its boards index into that run directly.
/// The in-flight (paused) run is skipped — it commits nothing, and when it eventually does the
/// engine re-derives its frames from the start of the action (replay determinism), so nothing is
/// lost by ignoring the pause here.
fn replay_frame_views(
    engine: &Engine,
    perspective: Pid,
    registry: &Registry,
) -> Result<Vec<Vec<FrameView>>, EngineFault> {
    engine
        .completed_steps()
        .iter()
        .map(|c| {
            c.frames
                .iter()
                .map(|f| {
                    Ok(FrameView {
                        events_len: f.events_len,
                        kind: f.kind,
                        view: omniscient_view(&f.board, perspective, registry)?,
                    })
                })
                .collect::<Result<Vec<_>, EngineFault>>()
        })
        .collect()
}

/// Project both seats at once (one [`step_output`] + a [`seat_view`] per seat), with the
/// intermediate boards projected the way `frames` asks for.
fn project(
    engine: &Engine,
    registry: &Registry,
    frames: FrameProjection,
) -> Result<StepProjection, EngineFault> {
    let per_seat = if matches!(frames, FrameProjection::Omniscient(_)) {
        [Vec::new(), Vec::new()]
    } else {
        [
            frame_views(engine, 0, registry)?,
            frame_views(engine, 1, registry)?,
        ]
    };
    let replay_frames = match frames {
        FrameProjection::PerSeat => Vec::new(),
        FrameProjection::Recorded => replay_frame_views(engine, 0, registry)?,
        FrameProjection::Omniscient(p) => replay_frame_views(engine, p, registry)?,
    };
    // The drop-a-duplicate-final-frame verdict, taken from the engine's final commit.
    // Guarded on that commit HAVING frames: with none, the flat list's last frame belongs to an
    // EARLIER commit and must never be dropped.
    let final_frame_is_committed = engine
        .completed_steps()
        .last()
        .is_some_and(|c| !c.frames.is_empty() && c.final_frame_is_committed);
    Ok(StepProjection {
        output: step_output(engine, registry)?,
        views: [
            seat_view(engine, 0, registry)?,
            seat_view(engine, 1, registry)?,
        ],
        frames: per_seat,
        replay_frames,
        final_frame_is_committed,
        fault: None,
    })
}

// ── Engine driving (DB-independent, panic-guarded) ───────────────────────────

/// What to do with the engine this step.
pub enum EngineInput {
    Begin {
        d0: Deck,
        d1: Deck,
        first: Pid,
        seed: u64,
    },
    Step {
        // Boxed: a `Continuation` embeds a whole `Game`, far larger than the `Begin`
        // variant — boxing keeps this single-use dispatch enum small.
        cont: Box<Continuation>,
        op: StepOp,
    },
}

impl EngineInput {
    pub fn step(cont: Continuation, op: StepOp) -> Self {
        EngineInput::Step {
            cont: Box::new(cont),
            op,
        }
    }
}

#[derive(Clone, Debug)]
pub enum StepOp {
    /// Restore + re-derive the pending decision, without taking an action.
    Read,
    Act(Action),
    Resume(Answer),
}

/// Run `f` under `catch_unwind`, converting any panic into [`StepError::Panicked`]. The engine
/// is designed never to panic; this is the last-resort backstop so a buggy card can never take
/// the whole process down. Extracted (and unit-tested in `catch_converts_panic_to_error`) so
/// the panic boundary is verifiable on its own.
fn catch<T>(f: impl FnOnce() -> T) -> Result<T, StepError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| StepError::Panicked)
}

/// Run one engine step under the panic guard and project a [`StepProjection`] (both seats) +
/// the continuation to persist. Live delivery: the intermediate boards come out masked per seat.
#[tracing::instrument(skip_all, name = "engine.run_step")]
pub fn run_step(
    registry: &Registry,
    input: EngineInput,
) -> Result<(Continuation, StepProjection), StepError> {
    run_step_with(registry, input, FrameProjection::PerSeat)
}

/// [`run_step`] with an explicit [`FrameProjection`] — the seam replay materialization uses to
/// ask for full-information boards instead of per-seat masked ones.
#[tracing::instrument(skip_all, name = "engine.run_step")]
pub fn run_step_with(
    registry: &Registry,
    input: EngineInput,
    frames: FrameProjection,
) -> Result<(Continuation, StepProjection), StepError> {
    catch(|| {
        let committed = match &input {
            EngineInput::Begin { .. } => engine_core::Game::new(),
            EngineInput::Step { cont, .. } => cont.committed.clone(),
        };
        let (engine, result) = match input {
            EngineInput::Begin {
                d0,
                d1,
                first,
                seed,
            } => Engine::begin(d0, d1, first, seed, registry),
            EngineInput::Step { cont, op } => {
                // A bare read re-derives the pending decision and delivers no events,
                // so it delivers no board stream either — recording frames would clone a board
                // per settle point only to drop them all.
                let mut e = match op {
                    StepOp::Read => Engine::restore_without_frames(*cont, registry),
                    _ => Engine::restore(*cont, registry),
                };
                let result = match op {
                    StepOp::Read => StepResult::Idle,
                    StepOp::Act(a) => e.act(a),
                    StepOp::Resume(ans) => e.resume(ans),
                };
                (e, result)
            }
        };
        let mut proj = match project(&engine, registry, frames) {
            Ok(proj) => proj,
            Err(fault) => {
                // A failed projection must not persist its draft or its pending question.
                let recovered = Engine::restore_without_frames(
                    Continuation {
                        committed,
                        in_flight: None,
                        answers: Vec::new(),
                        pregame: None,
                    },
                    registry,
                );
                let mut proj = project(&recovered, registry, frames).map_err(StepError::Faulted)?;
                proj.fault = Some(fault);
                return Ok((recovered.snapshot(), proj));
            }
        };
        // An abandoned step is projected and snapshotted like any other: the engine has already
        // dropped the action and its answers, so this is the board the player is owed back. The
        // fault rides along as a fact instead of throwing it away — see [`StepProjection::fault`].
        // Read off BOTH inputs at one site: the pre-game opening chains the same `OpenTurn` every
        // later turn does, so it can reach the same bound.
        if let StepResult::Failed(f) = result {
            proj.fault = Some(f);
        }
        Ok((engine.snapshot(), proj))
    })?
}

/// Keep public source text available after the causing card leaves.
fn collect_effect_origin_ids(origin: &engine_core::FieldEffectOrigin, out: &mut HashSet<String>) {
    let mut origins = vec![origin];
    while let Some(origin) = origins.pop() {
        out.insert(origin.card.clone());
        out.extend(
            origin
                .effect_ref
                .iter()
                .map(|reference| reference.card.clone()),
        );
        out.extend(origin.invoked_from.iter().cloned());
        origins.extend(&origin.granted_by);
    }
}

/// Gather public references and the viewer's own visible cards for display enrichment.
fn collect_view_ids(view: &PlayerView, out: &mut HashSet<String>) {
    for effect in &view.field_effects {
        if let Some(origin) = &effect.origin {
            collect_effect_origin_ids(origin, out);
        }
        if let Some(reference) = &effect.granted_effect {
            out.insert(reference.card.clone());
        }
    }
    for side in &view.players {
        out.extend(side.declared_cards.iter().map(|held| held.card.clone()));
        out.extend(side.trash.iter().cloned());
        // M8: face-up security cards are public to both seats (§3-7 "A face-up card placed here
        // becomes public info.").
        out.extend(side.security_faceup.iter().map(|f| f.card.clone()));
        if let HandView::Owned(hand) = &side.hand {
            out.extend(hand.iter().cloned());
        }
        for inst in side.battle.iter().chain(side.breeding.iter()) {
            for effect in &inst.lasting_effects {
                if let Some(origin) = &effect.origin {
                    collect_effect_origin_ids(origin, out);
                }
                out.extend(
                    effect
                        .granted_effect
                        .iter()
                        .map(|reference| reference.card.clone()),
                );
            }
            // A field stack and its link cards are public in every projection (U3:
            // the single-variant enums keep the wire shape; there is no hidden arm).
            let StackView::Visible { stack } = &inst.stack;
            // A face-down slot carries its id only in a view allowed to see it (§4-7-10: the
            // owner), so this enriches that seat and adds nothing for the opponent.
            out.extend(stack.iter().filter_map(|slot| slot.card.clone()));
            let LinksView::Visible(links) = &inst.links;
            out.extend(links.iter().cloned());
        }
    }
}

/// The public card ids named by a step's [`ClientEvent`]s — the only ids a game-log /
/// match-state response needs beyond the visible board. All are public facts (an effect's
/// source, a deleted/bounced field card's top, a revealed security card); bulk moves carry
/// only a count, never the hidden card. Shared by [`seat_view`] and the log endpoint so the
/// "what to enrich" rule lives in one place.
fn collect_dp_ids<'a>(
    explanations: impl IntoIterator<Item = &'a engine_core::DpExplanation>,
    out: &mut HashSet<String>,
) {
    for explanation in explanations {
        out.extend(explanation.card.card.iter().cloned());
        for source in &explanation.reductions {
            out.insert(source.source.clone());
            out.extend(source.effect_ref.iter().map(|r| r.card.clone()));
            out.extend(source.invoked_from.iter().cloned());
        }
    }
}

pub fn collect_event_ids(events: &[ClientEvent], out: &mut HashSet<String>) {
    // Every card a log event names is a `CardRef`; pull the id out of each. Free fns (not
    // closures) so they don't hold a borrow of `out` across the match arms.
    fn add(out: &mut HashSet<String>, r: &CardRef) {
        if let Some(c) = &r.card {
            out.insert(c.clone());
        }
    }
    fn add_id(out: &mut HashSet<String>, c: &Option<String>) {
        if let Some(c) = c {
            out.insert(c.clone());
        }
    }
    // Exhaustive on purpose (no `_`): a new ClientEvent variant must consciously declare which
    // cards it names, so display enrichment is never silently forgotten.
    for ev in events {
        match ev {
            ClientEvent::CardDeclared { card, .. } => {
                out.insert(card.clone());
            }
            ClientEvent::CardsInspected { cards, .. } => {
                out.extend(cards.iter().flatten().cloned())
            }
            ClientEvent::EffectActivated {
                source,
                inherited_from,
                invoked_from,
                effect_ref,
                ..
            } => {
                out.extend(effect_ref.iter().map(|reference| reference.card.clone()));
                add(out, source);
                if let Some(r) = inherited_from {
                    add(out, r);
                }
                if let Some(r) = invoked_from {
                    add(out, r);
                }
            }
            ClientEvent::EffectUnaffected { card, source } => {
                add(out, card);
                add(out, source);
            }
            ClientEvent::ProcessingConditionUnmet { source, .. }
            | ClientEvent::PaidForNothing { source, .. } => add(out, source),
            // Both halves are named: the effect that tried, and the card that went back.
            ClientEvent::DigivolutionRequirementLost {
                source, from, card, ..
            } => {
                add(out, source);
                add(out, from);
                add(out, card);
            }
            ClientEvent::Played { card, .. } => add(out, card),
            // The deletion names its causing card too — enrich it or the log shows a bare id.
            ClientEvent::Deleted {
                card,
                by,
                by_cards,
                dp_explanation,
                ..
            } => {
                collect_dp_ids(dp_explanation, out);
                add(out, card);
                if let Some(b) = by {
                    out.insert(b.clone());
                }
                // The cards blamed for a 0-DP deletion are named in the spotlight, so
                // they need their display data too — otherwise the note shows a bare card id.
                for b in by_cards {
                    out.insert(b.clone());
                }
            }
            ClientEvent::DpChanged { card, .. } | ClientEvent::SuspendChanged { card, .. } => {
                add(out, card)
            }
            ClientEvent::LeftField { card, .. }
            | ClientEvent::KeywordChanged { card, .. }
            | ClientEvent::CardInfoChanged { card, .. }
            | ClientEvent::Restricted { card, .. } => add(out, card),
            // An inherited keyword (＜Decode＞) also names its carrier — enrich it too, else the
            // "(inherited under <carrier>)" log line resolves the carrier's name to "?".
            ClientEvent::KeywordActivated {
                card,
                inherited_from,
                ..
            } => {
                add(out, card);
                if let Some(r) = inherited_from {
                    add(out, r);
                }
            }
            ClientEvent::SecurityChecked { revealed, .. } => add(out, revealed),
            ClientEvent::SecurityCardPubliclyRevealed { card, source, .. }
            | ClientEvent::RevealedSecurityReturnedFaceDown { card, source, .. } => {
                add(out, card);
                if let Some(source) = source {
                    add(out, source);
                }
            }
            ClientEvent::AttackReady {
                attacker, target, ..
            } => {
                add(out, attacker);
                if let Some(target) = target {
                    add(out, target);
                }
            }
            // P2-2: the flipped-face-up security card is now PUBLIC — name it.
            ClientEvent::SecurityCardFlippedFaceUp { card, .. } => add(out, card),
            // N1: the flipped-face-down card WAS public — the hide event names it.
            ClientEvent::SecurityCardFlippedFaceDown { card, .. } => add(out, card),
            ClientEvent::Revealed { cards, .. } => {
                for c in cards {
                    out.insert(c.clone());
                }
            }
            // M6 (BT10-086): the whole revealed security stack is public — name them all.
            ClientEvent::SecurityRevealedAll { cards, .. } => {
                for c in cards {
                    out.insert(c.clone());
                }
            }
            ClientEvent::StackTrashed { card, cards, .. } => {
                add(out, card);
                for c in cards {
                    out.insert(c.clone());
                }
            }
            ClientEvent::DeDigivolveNoEffect { card } => add(out, card),
            ClientEvent::Digivolved { card, from } => {
                add(out, card);
                add_id(out, from);
            }
            ClientEvent::DigivolutionAdded { host, card, from } => {
                add(out, host);
                add(out, card);
                if let Some(from) = from {
                    add(out, from);
                }
            }
            ClientEvent::LinkAdded { host, card } => {
                add(out, host);
                add(out, card);
            }
            ClientEvent::AttackDeclared {
                attacker, target, ..
            } => {
                add(out, attacker);
                if let Some(r) = target {
                    add(out, r);
                }
            }
            ClientEvent::Blocked {
                attacker, blocker, ..
            } => {
                add(out, attacker);
                add(out, blocker);
            }
            // C1: an effect-initiated battle names both battlers (public field cards).
            ClientEvent::BattleByEffect {
                attacker, target, ..
            } => {
                add(out, attacker);
                add(out, target);
            }
            ClientEvent::Moved { cards, .. } => {
                for c in cards.iter().flatten() {
                    out.insert(c.clone());
                }
            }
            ClientEvent::SecurityCardMoved { card, .. } => {
                out.insert(card.clone());
            }
            ClientEvent::Drew { .. }
            | ClientEvent::LoopStopped { .. }
            | ClientEvent::MemoryChanged { .. }
            | ClientEvent::TurnEndBeforeUnsuspend { .. }
            | ClientEvent::TurnEndPostponed { .. }
            | ClientEvent::SecurityDpModified { .. }
            | ClientEvent::SecurityShuffled { .. } => {} // no card ids named
        }
    }
}

// ── Game log + replay tape ────────────────────────────────────────────────────

/// The log entry for one action committed within a step. The engine stamps the
/// attribution on the [`CompletedStep`] itself (a turn-ending action is credited to the
/// turn it was taken in; `OpenTurn`/the opening to the turn it opens), so no before/after
/// board guessing remains. `events` is this action's full run, sliced out of the step's
/// concatenated list by the caller.
fn completed_log_entry(c: &CompletedStep, seq: u32, events: EventLog) -> LogEntry {
    LogEntry {
        seq,
        turn_count: c.turn_count,
        actor: c.actor,
        action: c.action.clone(),
        events,
    }
}

/// Turn one seat's settled intermediate boards into wire [`BoardDelta`]s.
///
/// Each delta is an INDEPENDENT patch on the push's final board (`final_view`, which every
/// delivery carries in full), not a link in a chain: one lost or mangled delta then costs one
/// intermediate board instead of poisoning the rest, and there is no cross-push base to get
/// wrong when the hot-seat viewer swaps seats at a handover.
///
/// `base` is how many leading events this push does NOT deliver (already streamed on an earlier
/// pause — see `advance_record`): frames that only settle those are boards the client already
/// stepped through, and the survivors' `events_len` re-base onto the delivered list.
///
/// `first_seq` is the seq of the FIRST intermediate board; the caller assigns `final_seq` to
/// `final_view` itself. Seats share the numbering because they share the frames.
fn seat_deltas(
    frames: &[FrameView],
    final_view: &PlayerView,
    base: usize,
    paused: bool,
    final_frame_is_committed: bool,
    first_seq: u64,
    final_seq: u64,
) -> Vec<BoardDelta> {
    let Ok(target) = serde_json::to_value(final_view) else {
        // Display data that failed to serialize is not worth failing a step over: the client
        // still gets the authoritative `view` and simply shows no intermediate boards.
        return Vec::new();
    };
    let mut out = Vec::new();
    for frame in intermediate_frames(frames, base, paused, final_frame_is_committed) {
        let Ok(board) = serde_json::to_value(&frame.view) else {
            return Vec::new();
        };
        let patch = diff(&target, &board).unwrap_or_else(|| JsonDelta::Obj(Default::default()));
        out.push(BoardDelta {
            seq: first_seq + out.len() as u64,
            base_seq: final_seq,
            events_len: frame.events_len.saturating_sub(base),
            kind: frame.kind,
            patch,
            board_hash: board_hash(&board),
        });
    }
    out
}

/// The frames of a step that are INTERMEDIATE boards (i.e. neither already delivered nor the
/// push's final board).
///
/// - `events_len <= base` ⇒ the frame only settles events an earlier pause already streamed;
///   the client stepped through that board then.
/// - A committed run's LAST frame is its last SETTLE POINT, which is NOT always the committed
///   board (a run can keep resolving without settling again — `OpenTurn`'s last frame
///   is the Draw phase, and walking on to Main emits no event and marks no frame). The engine
///   judges the two boards at commit (`final_frame_is_committed`): only a true verdict drops the
///   frame (`view` already carries that board in full — a patch on itself says nothing); a false
///   one keeps it, because it is a real board the player would otherwise never see. A PAUSED run
///   stops at its last settle point and its final board is the mid-action preview, so every
///   frame it kept is intermediate.
///
/// Decided from the step's shape plus the engine's seat-independent verdict rather than by
/// comparing per-seat views, so both seats always agree on the numbering. (`events_len` is
/// monotone across a step's frames, so when the final frame is base-filtered every frame is —
/// the drop can never land on an earlier frame.)
fn intermediate_frames(
    frames: &[FrameView],
    base: usize,
    paused: bool,
    final_frame_is_committed: bool,
) -> impl Iterator<Item = &FrameView> {
    let kept = frames.iter().filter(move |f| f.events_len > base).count();
    let take = if paused || !final_frame_is_committed {
        kept
    } else {
        kept.saturating_sub(1)
    };
    frames
        .iter()
        .filter(move |f| f.events_len > base)
        .take(take)
}

/// Append one log entry per action committed in `output`, slicing each action's
/// full event run out of the step's concatenated (untrimmed) `events` list. Returns the
/// advanced `next_seq`. Shared by [`advance_record`] and the match-creation path (whose
/// degenerate no-decision opening commits outside `advance_record`).
pub fn append_completed_entries(
    output: &StepOutput,
    log: &mut Vec<LogEntry>,
    mut next_seq: u32,
) -> u32 {
    let mut offset = 0usize;
    for c in &output.completed {
        let events = output.events.slice(offset..offset + c.events_len);
        offset += c.events_len;
        log.push(completed_log_entry(c, next_seq, events));
        next_seq += 1;
    }
    next_seq
}

pub fn record_opening(
    registry: &Registry,
    cont: Continuation,
    projection: &mut StepProjection,
    origin: crate::MatchOrigin,
    recording: Option<crate::Recording>,
) -> Result<MatchRecord, StepError> {
    let mut record = MatchRecord {
        cont,
        log: Vec::new(),
        next_seq: 0,
        inputs: Vec::new(),
        origin,
        recording,
        replay_id: None,
        events_delivered: 0,
        board_seq: 0,
    };
    record.next_seq = append_completed_entries(&projection.output, &mut record.log, 0);
    record.capture_commits(registry, projection, 0)?;
    Ok(record)
}

/// Drive one Act/Resume step against a [`MatchRecord`]: run the engine, record the raw input
/// on the replay tape (every step), and append one [`LogEntry`] iff the step committed (via
/// [`completed_log_entry`], one per committed action —). Returns the advanced record + the step's [`StepProjection`] (for the
/// response). DB-free, so the whole load→step→log→tape wiring is unit-testable without a
/// store; the handlers add only `enrich` + persist around it. (Not for `Read` — read-only
/// state neither logs nor records, so it drives [`run_step`] directly.)
pub fn advance_record(
    registry: &Registry,
    record: MatchRecord,
    op: StepOp,
) -> Result<(MatchRecord, StepProjection), StepError> {
    let frames = if record.recording.is_some() {
        FrameProjection::Recorded
    } else {
        FrameProjection::PerSeat
    };
    advance_record_with(registry, record, op, frames)
}

/// [`advance_record`] with an explicit [`FrameProjection`]. Replay materialization drives the
/// tape through this with [`FrameProjection::Omniscient`]: it wants the same log/tape bookkeeping
/// but full-information boards, and none of the per-seat board deltas (which stay empty).
pub fn advance_record_with(
    registry: &Registry,
    record: MatchRecord,
    op: StepOp,
    frames: FrameProjection,
) -> Result<(MatchRecord, StepProjection), StepError> {
    let MatchRecord {
        cont: mut prev_cont,
        mut log,
        mut next_seq,
        mut inputs,
        origin,
        replay_id,
        recording,
        events_delivered,
        board_seq,
    } = record;
    let first_entry = log.len();
    let frames = if recording.is_some() {
        FrameProjection::Recorded
    } else {
        frames
    };
    // Re-assert the match's breeding-skip policy on `committed` before EVERY step. The
    // pregame commit rebuilds the `Game` via `Game::new()` (dropping per-`Game` flags), so a flag
    // set once at create would be lost; sourcing it from the durable `origin` each step is robust
    // and makes a tape replay (same origin) reproduce the same breeding pauses. Default origins
    // (human-vs-human core / tests) carry false → unchanged turn flow.
    prev_cont.committed.manual_breeding_skip = origin.manual_breeding_skip;
    let (cont, mut proj) =
        run_step_with(registry, EngineInput::step(prev_cont, op.clone()), frames)?;
    // An abandoned step is not always an EMPTY one. `Engine::fail` drops the in-flight run only:
    // an action that already committed — and chained the system `OpenTurn` into the fault — keeps
    // that commit on the board, so it is bookkept like any other step, tape input included. That
    // input re-runs into the same commits and the same fault, so the log and the tape stay in
    // step and `materialize_replay` still reproduces the entries.
    // A failed answer still cancels the action already on the tape.
    match &op {
        StepOp::Act(a) if proj.fault.is_none() || !proj.output.completed.is_empty() => {
            inputs.push(MatchInput::Act(a.clone()));
        }
        StepOp::Resume(a) => inputs.push(MatchInput::Resume(a.clone())),
        StepOp::Act(_) | StepOp::Read => {}
    }
    if proj.fault.is_some() && proj.output.completed.is_empty() {
        proj.as_snapshot(board_seq);
        return Ok((
            MatchRecord {
                cont,
                log,
                next_seq,
                inputs,
                origin,
                events_delivered: 0,
                replay_id,
                recording,
                board_seq,
            },
            proj,
        ));
    }
    // The game log keeps the COMMIT view: one entry per action COMMITTED this step
    // (a turn-ending action and its chained `OpenTurn` opening are SEPARATE
    // entries), each carrying that action's full event run sliced out of the step's
    // concatenated list.
    let committed_total: usize = proj.output.completed.iter().map(|c| c.events_len).sum();
    next_seq = append_completed_entries(&proj.output, &mut log, next_seq);
    // The live push streams the SUFFIX: within one in-flight action the engine's event list
    // is a stable prefix across runs (replay determinism — see `Engine::events`), and a
    // chained commit only ever EXTENDS the concatenation, so the client's cursor stays a
    // valid prefix index. An `Act` starts a fresh stream; the stored cursor tracks the
    // CURRENT in-flight action only (everything committed is in its log entry).
    let base = if matches!(op, StepOp::Act(_)) {
        0
    } else {
        events_delivered.min(proj.output.events.len())
    };
    proj.output.events.skip_prefix(base);
    let paused = cont.in_flight.is_some() || cont.pregame.is_some();
    // Where the CURRENT (uncommitted) action's tail starts within this push's delivery —
    // the client's "in progress" buffer takes only events[in_flight_from..].
    proj.output.in_flight_from = committed_total
        .saturating_sub(base)
        .min(proj.output.events.len());
    proj.output.steps_committed = proj.output.completed.len() as u32;
    // The single per-step debug tap (`RUST_LOG=debug`): the raw input, how many actions
    // committed, the open decision, the step's NEW public facts, and the winner.
    // `api` wraps each request in a span carrying the match id for correlation.
    tracing::debug!(
        op = ?op,
        steps_committed = proj.output.steps_committed,
        result = ?proj.output.result,
        decision = ?proj.output.decision,
        events = ?proj.output.events,
        "engine step"
    );
    let events_delivered = if paused {
        (proj.output.events.len() + base).saturating_sub(committed_total)
    } else {
        0
    };
    // The step's intermediate boards become per-seat patches on the final board, and
    // the match's board counter advances by one per board delivered (the intermediates plus the
    // final one). Both seats share the numbering — they share the frames, only the masking
    // differs. `advance_record` owns this because it is the one place that knows the record.
    let intermediates =
        intermediate_frames(&proj.frames[0], base, paused, proj.final_frame_is_committed).count()
            as u64;
    let next_board_seq = board_seq + intermediates + 1;
    for seat in 0..2 {
        let deltas = seat_deltas(
            &proj.frames[seat],
            &proj.views[seat].view,
            base,
            paused,
            proj.final_frame_is_committed,
            board_seq + 1,
            next_board_seq,
        );
        if let Some(v) = proj.views.get_mut(seat) {
            for frame in &proj.frames[seat] {
                collect_view_ids(&frame.view, &mut v.board_card_ids);
            }
            v.card_ids.extend(v.board_card_ids.iter().cloned());
            v.deltas = deltas;
        }
    }
    proj.frames = [Vec::new(), Vec::new()];
    proj.output.board_seq = next_board_seq;
    proj.output.board_base_seq = board_seq;
    let mut record = MatchRecord {
        cont,
        log,
        next_seq,
        inputs,
        origin,
        events_delivered,
        replay_id,
        recording,
        board_seq: next_board_seq,
    };
    record.capture_commits(registry, &mut proj, first_entry)?;
    Ok((record, proj))
}

/// The entries newer than `since` (exclusive — the highest `seq` the client already holds),
/// or the whole log when `since` is `None`. Extracted so the cursor rule is unit-testable.
pub fn entries_since(log: &[LogEntry], since: Option<u32>) -> Vec<LogEntry> {
    log.iter()
        .filter(|e| since.is_none_or(|cursor| e.seq > cursor))
        .cloned()
        .collect()
}

// ── Deck-code → engine deck ──────────────────────────────────────────────────

/// Flatten `(number, count)` deck entries into one card-number per copy.
fn flatten(cards: &[deck_codec::Card]) -> Vec<String> {
    let mut out = Vec::new();
    for c in cards {
        for _ in 0..c.count {
            out.push(c.number.clone());
        }
    }
    out
}

/// Convert a decoded DCG deck into the engine's flat `Deck` (one card-number per copy).
pub fn to_engine_deck(d: &deck_codec::Deck) -> Deck {
    Deck {
        main: flatten(&d.deck),
        eggs: flatten(&d.digi_eggs),
    }
}

/// §1-4-1-2 / §1-4-1-3's default per-card-number copy cap, the one a card must PRINT a rule to
/// escape.
const DEFAULT_COPY_LIMIT: u32 = 4;

/// How many copies of `number` one pile may hold: [`DEFAULT_COPY_LIMIT`], unless the card itself
/// prints the §2-3-4-6 rule — `(Rule) A player can include up to X copies of cards with this card's
/// card number in their deck.`, i.e. the deck-building copy limit BECOMES X — which is how a card
/// escapes the §1-4-1-2 / §1-4-1-3 default of 4 (`CardDef::deck_copy_limit`). the cap is
/// a property of the CARD, so each exempt number lives in its own card file and this gate stays
/// free of a hard-coded list.
///
/// The implemented pool is SIX numbers, all at X = 50: BT6-085 Eosmon, BT11-061 Vemmon, BT22-079
/// Eater (Species Form), EX2-046 ADR-02 Searcher, EX9-048 Eyesmon: Scatter Mode, EX11-027
/// Maquinamon. (triage 3 fixed this doc: it used to name the first three as "the whole
/// pool", which was the 2026-04-17 official conversion list — the other three were PRINTED with
/// `(Rule)` and so never appeared on it. `engine_core::cards::guard`'s
/// `a_card_printing_the_deck_copy_rule_declares_its_cap` now keeps the two halves in step, so this
/// list is documentation, not the gate.)
///
/// A number the registry doesn't know keeps the default — fail-closed, and `unsupported_cards`
/// refuses such a deck a moment later anyway.
///
/// PILE-AGNOSTIC on purpose: §1-4-1-3 (Digi-Egg deck) carries the SAME "unless a rule lets you
/// include more" escape as §1-4-1-2, so restricting the exemption to the main deck would claim a
/// limit the rulebook does not state. Unobservable for today's pool, and doubly so since
/// None of the six is a Digi-Egg card, and [`pile_violation`] now refuses a
/// non-Digi-Egg card in the Digi-Egg pile (§2-2-6) before the count is ever reached.
fn copy_limit(registry: &Registry, number: &str) -> u32 {
    registry
        .get(number)
        .and_then(|def| def.deck_copy_limit)
        .unwrap_or(DEFAULT_COPY_LIMIT)
}

/// §2-2-3…2-2-6: the top-edge label decides which pile a card builds — `DIGI-EGG` cards build the
/// Digi-Egg deck, `DIGIMON` / `TAMER` / `OPTION` cards build the main deck. The first card in
/// `pile` on the wrong side of that line, as a human-readable message.
///
/// A number the registry does not know is SKIPPED, not refused: it has no printed label to read, so
/// deciding either way would be a guess — and `unsupported_cards`, which every caller of
/// [`construction_violation`] runs next, refuses the whole deck for it a moment later. Refusing it
/// here would only change which message the player sees, while making the gate lie about why.
fn pile_violation(registry: &Registry, pile: &[String], is_egg_pile: bool) -> Option<String> {
    let number = pile.iter().find(|number| {
        registry
            .get(number)
            .is_some_and(|def| (def.card_type == CardType::DigiEgg) != is_egg_pile)
    })?;
    Some(if is_egg_pile {
        format!("{number} is not a Digi-Egg card, so it cannot be in the Digi-Egg deck")
    } else {
        format!("{number} is a Digi-Egg card, so it belongs in the Digi-Egg deck")
    })
}

/// Construction legality (Comprehensive Rules 1-4-1-2 / 1-4-1-3 / 2-2-3…2-2-6) — an
/// exactly-50-card main deck, a 0-5 card Digi-Egg deck, each pile holding only the CATEGORY that
/// builds it ([`pile_violation`]), and at most [`DEFAULT_COPY_LIMIT`] copies per card number in
/// each pile (unless that card prints the exemption — see [`copy_limit`], which is why
/// this takes the `registry`). Returns the first violation as a human-readable message. Pure and
/// transport-free so BOTH deck gates (online pick/begin in `service`, hot-seat create in `api`)
/// share the one rule.
///
/// The official restriction list is a SEPARATE, stricter gate run alongside this one
/// (`service::validate_deck` → `restriction::check_numbers`): a printed copy exemption raises the
/// comprehensive-rules cap only, it never buys a card off that list.
///
/// The battle PLAYGROUND (`api`'s `/internal/playground/matches`) deliberately does not come
/// through here: it builds its board from a hand-authored `Scenario` via `scenario_record`, never
/// from a deck code, so no deck gate runs on it. That is intended — the playground exists to set up
/// boards the construction rules would forbid — so do NOT "unify" the two paths by calling this
/// from `playground_create`.
pub fn construction_violation(registry: &Registry, deck: &Deck) -> Option<String> {
    if deck.main.len() != 50 {
        return Some(format!(
            "main deck has {} cards (must be exactly 50)",
            deck.main.len()
        ));
    }
    if deck.eggs.len() > 5 {
        return Some(format!(
            "Digi-Egg deck has {} cards (must be 5 or fewer)",
            deck.eggs.len()
        ));
    }
    for (pile, is_egg_pile) in [(&deck.main, false), (&deck.eggs, true)] {
        if let Some(violation) = pile_violation(registry, pile, is_egg_pile) {
            return Some(violation);
        }
        let counts = registry.rule_number_counts(pile.iter().map(String::as_str));
        if let Some((number, count, limit)) = counts
            .iter()
            .map(|(number, &count)| (number.as_str(), count, copy_limit(registry, number)))
            .find(|&(_, count, limit)| count > limit)
        {
            let prints: std::collections::BTreeSet<_> = std::iter::once(number)
                .chain(
                    pile.iter()
                        .map(String::as_str)
                        .filter(|print| registry.rule_numbers(print).any(|n| n == number)),
                )
                .collect();
            let numbers = prints.into_iter().collect::<Vec<_>>().join(" / ");
            return Some(format!(
                "{numbers} appears {count} times (up to {limit} copies per card number)"
            ));
        }
    }
    None
}

/// The distinct card numbers across `decks` that the engine registry doesn't implement (so the
/// caller can reject the match loudly). Sorted + deduped. The engine only knows the per-card
/// files under `engine-core/src/cards/`; an unknown card would silently play as a cost-0,
/// effect-less placeholder, so a deck containing one must be refused.
pub fn unsupported_cards(registry: &Registry, decks: &[&Deck]) -> Vec<String> {
    let mut out: Vec<String> = decks
        .iter()
        .flat_map(|d| d.main.iter().chain(&d.eggs))
        .filter(|n| registry.get(n).is_none())
        .cloned()
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    //! These drive `run_step` directly (no DB, no HTTP) to cover the server's job: the
    //! mulligan/decision flow, `to_act`, hidden-info filtering, action listing, out-of-range
    //! no-ops, the `catch` panic boundary, and the game-log attribution policy. Deep per-action
    //! legality is the engine's own concern (engine-core `tests/`); here we only verify the
    //! server plumbing around it.
    use super::*;
    use crate::test_cards::{CHAIN_FAULT, CHAIN_FAULT_ON_TURN, CHAIN_PLAIN};
    use engine_core::{Action, AttackTarget, Game, Instance, Phase, card_registry};

    #[test]
    fn a_restored_draw_is_terminal_for_both_seats_and_the_bus() {
        let registry = engine_core::Registry::new(vec![]);
        let mut game = engine_core::Game::new();
        game.result = Some(engine_core::GameResult::Draw);
        let engine = engine_core::Engine::new(game, &registry);
        let (_, projection) = run_step(
            &registry,
            EngineInput::step(engine.snapshot(), StepOp::Read),
        )
        .unwrap();
        assert_eq!(
            projection.output.result,
            Some(engine_core::GameResult::Draw)
        );
        assert_eq!(projection.output.winner(), None);
        assert!(projection.fault.is_none());
        for seat in [0, 1] {
            let (decision, legal, costs) = projection.output.gate_for_seat(seat);
            assert!(decision.is_none() && legal.is_empty() && costs.is_empty());
            assert_eq!(projection.views[seat].view.result, projection.output.result);
        }
        let wire = serde_json::to_value(&projection.output).unwrap();
        assert!(wire.get("winner").is_none());
        let restored: StepOutput = serde_json::from_value(wire).unwrap();
        assert_eq!(restored.result, projection.output.result);
    }

    #[test]
    fn persistent_dependency_projection_failure_cancels_the_saved_action() {
        let registry = crate::test_cards::registry_with_fault_cards();
        let engine = Engine::new(crate::test_cards::query_cycle_board(0), &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let initial = engine.snapshot();
        let (record, first) = advance_record(
            &registry,
            record_of(initial.clone()),
            StepOp::Act(Action::ActivateMain { iid: 81 }),
        )
        .unwrap();
        assert!(first.output.decision.is_some());
        let paused_board_seq = record.board_seq;
        assert!(paused_board_seq > 0);
        let record: MatchRecord =
            serde_json::from_slice(&serde_json::to_vec(&record).unwrap()).unwrap();
        let mut candidate = Engine::restore(record.cont.clone(), &registry);
        assert_eq!(
            candidate.resume(Answer::Bool(true)),
            engine_core::StepResult::AwaitDecision
        );
        assert_eq!(
            engine_core::query_board(candidate.game(), 0, |board| board
                .live_top(&registry, 80)
                .is_some_and(|top| engine_core::CardFacts::dp(&top).equal_to(5000))),
            Ok(true)
        );
        assert!(matches!(
            player_view(candidate.game(), 0, &registry),
            Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        ));
        let (record, recovery) =
            advance_record(&registry, record, StepOp::Resume(Answer::Bool(true)))
                .expect("failed projection returns the committed recovery");
        assert_eq!(
            recovery.fault,
            Some(EngineFault::PersistentReadDidNotSettle { iid: 80 })
        );
        assert_eq!(
            serde_json::to_value(&record.cont.committed).unwrap(),
            before
        );
        assert!(record.cont.in_flight.is_none());
        assert!(record.cont.answers.is_empty());
        assert!(recovery.output.decision.is_none());
        assert!(recovery.output.completed.is_empty());
        assert!(recovery.output.events.is_empty());
        assert!(record.log.is_empty());
        assert_eq!(record.events_delivered, 0);
        assert_eq!(record.board_seq, paused_board_seq);
        assert_eq!(recovery.output.board_seq, paused_board_seq);
        assert_eq!(recovery.output.board_base_seq, 0);
        assert!(recovery.views.iter().all(|view| view.deltas.is_empty()));
        assert!(recovery.frames.iter().all(Vec::is_empty));
        assert!(recovery.replay_frames.is_empty());
        assert_eq!(record.inputs.len(), 2);
        let mut replayed = record_of(initial);
        for input in &record.inputs {
            let op = match input {
                MatchInput::Act(action) => StepOp::Act(action.clone()),
                MatchInput::Resume(answer) => StepOp::Resume(answer.clone()),
            };
            (replayed, _) =
                advance_record_with(&registry, replayed, op, FrameProjection::Omniscient(0))
                    .unwrap();
        }
        assert_eq!(
            serde_json::to_value(&replayed.cont).unwrap(),
            serde_json::to_value(&record.cont).unwrap()
        );
        assert!(replayed.log.is_empty());
        let (_, restored) =
            run_step(&registry, EngineInput::step(record.cont, StepOp::Read)).unwrap();
        assert!(restored.output.decision.is_none());
        assert!(restored.fault.is_none());
    }

    #[test]
    fn persistent_dependency_failed_view_is_not_delivered_as_a_printed_board() {
        use engine_core::{
            ActiveAt, CardDef, CardNumber, NonKeywordModifier, Persistent, PersistentApply,
            Property, Scope, TurnScope,
        };
        static OSC: CardDef = CardDef {
            number: "T-UNSETTLED-VIEW",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::RecipientConditional {
                        condition: |ctx| {
                            ctx.self_iid
                                .as_ref()
                                .is_some_and(|iid| ctx.has_keyword(iid, Property::Blocker))
                        },
                        grants: &[NonKeywordModifier::Dp(-2000)],
                    },
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OSC]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        let empty = Engine::new(game.clone(), &registry);
        assert!(run_step(&registry, EngineInput::step(empty.snapshot(), StepOp::Read)).is_ok());
        let mut players = game.players.clone();
        players[0].battle = vec![Instance::new(80, vec![OSC.number.into()])];
        game = game.with_players(players);
        let engine = Engine::new(game, &registry);
        let continuation = engine.snapshot();
        let before = serde_json::to_value(&continuation).unwrap();
        assert!(matches!(
            run_step(
                &registry,
                EngineInput::step(continuation.clone(), StepOp::Read)
            ),
            Err(StepError::Faulted(
                EngineFault::PersistentReadDidNotSettle { iid: 80 }
            ))
        ));
        for seat in [0, 1] {
            assert!(matches!(
                seat_view(&engine, seat, &registry),
                Err(EngineFault::PersistentReadDidNotSettle { iid: 80 })
            ));
        }
        assert_eq!(serde_json::to_value(&continuation).unwrap(), before);
    }

    #[test]
    fn private_inspection_survives_pause_rejection_storage_and_log_projection() {
        let registry = reg();
        let scenario: crate::Scenario = serde_json::from_value(serde_json::json!({
            "turn": 0, "memory": 10, "players": [
                {"hand": ["BT1-087"], "security": ["ST2-03", "ST1-03"]}, {}
            ]
        }))
        .unwrap();
        let record = crate::scenario_record(&registry, &scenario).unwrap();
        let (record, first) = advance_record(
            &registry,
            record,
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .unwrap();
        assert!(first.output.decision.is_some());
        let inspected = |events: &[ClientEvent]| {
            events
                .iter()
                .find(|event| matches!(event, ClientEvent::CardsInspected { .. }))
                .cloned()
        };
        let own = first.output.events.project(EventViewer::Seat(0));
        let opponent = first.output.events.project(EventViewer::Seat(1));
        assert!(inspected(&own).is_some());
        assert_eq!(own.len(), opponent.len());
        assert!(
            serde_json::to_string(&inspected(&own))
                .unwrap()
                .contains("ST2-03")
        );
        assert!(!serde_json::to_string(&opponent).unwrap().contains("ST2-03"));
        assert!(first.views[0].card_ids.contains("ST2-03"));
        assert!(!first.views[1].card_ids.contains("ST2-03"));
        let delivered = record.events_delivered;
        let stored = serde_json::to_vec(&record).unwrap();
        let record = serde_json::from_slice(&stored).unwrap();
        let (record, rejected) = advance_record(
            &registry,
            record,
            StepOp::Resume(Answer::Indices(vec![999])),
        )
        .unwrap();
        assert!(rejected.output.decision.is_some());
        assert!(
            rejected.output.events.is_empty(),
            "rejection never repeats an already streamed private inspection"
        );
        assert_eq!(record.events_delivered, delivered);
        let restored = Engine::restore(record.cont.clone(), &registry);
        assert_eq!(restored.event_log().project(EventViewer::Seat(0)), own);
        assert_eq!(restored.event_log().project(EventViewer::Seat(1)), opponent);
        let (record, finished) =
            advance_record(&registry, record, StepOp::Resume(Answer::Indices(vec![1]))).unwrap();
        assert!(finished.output.decision.is_none());
        let entry = record.log.last().unwrap();
        assert!(
            serde_json::to_string(&inspected(&entry.project(EventViewer::Seat(0)).events))
                .unwrap()
                .contains("ST2-03")
        );
        assert!(
            !serde_json::to_string(&entry.project(EventViewer::Seat(1)))
                .unwrap()
                .contains("ST2-03")
        );
        assert_eq!(
            entry.project(EventViewer::Public).events,
            entry.project(EventViewer::Seat(1)).events
        );
        assert!(
            serde_json::to_string(&entry.project(EventViewer::FinishedReplay))
                .unwrap()
                .contains("ST2-03")
        );
        assert!(entry.project(EventViewer::Seat(1)).events.iter().any(|event| matches!(event, ClientEvent::SecurityChecked { revealed, .. } if revealed.card.as_deref() == Some("ST1-03"))), "the chosen card's public reveal is visible to both seats");
        assert_eq!(
            finished.views[0]
                .deltas
                .iter()
                .map(|d| d.events_len)
                .collect::<Vec<_>>(),
            finished.views[1]
                .deltas
                .iter()
                .map(|d| d.events_len)
                .collect::<Vec<_>>()
        );
    }

    fn reg() -> Registry {
        card_registry()
    }

    /// A legal-size deck (50 main + 5 eggs) of real card numbers for the §5-2 flow.
    fn deck() -> Deck {
        Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        }
    }

    fn vanilla(iid: u32, number: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![number.to_string()]).with_suspended(suspended)
    }

    fn cont_of(game: Game) -> Continuation {
        Continuation {
            committed: game,
            in_flight: None,
            answers: vec![],
            pregame: None,
        }
    }

    /// A fresh [`MatchRecord`] wrapping `cont` with an empty log/tape (origin is irrelevant
    /// to the log/tape wiring under test).
    fn record_of(cont: Continuation) -> MatchRecord {
        MatchRecord {
            cont,
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            events_delivered: 0,
            replay_id: None,
            recording: None,
            board_seq: 0,
            origin: crate::record::MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 0,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
        }
    }

    /// The acting-seat slice of a [`StepProjection`]: the seat whose input is expected (the
    /// chooser while paused, else the turn player). This is exactly what the legacy
    /// single-view `StateCore` exposed, so these server-plumbing tests read unchanged. The
    /// online path consumes BOTH `proj.views` instead.
    struct ActingCore {
        to_act: Pid,
        view: PlayerView,
        decision: Option<Decision>,
        legal_actions: Vec<Action>,
        winner: Option<Pid>,
        card_ids: HashSet<String>,
        events: Vec<ClientEvent>,
        completed: Vec<CompletedStep>,
    }

    fn acting(proj: &StepProjection) -> ActingCore {
        let seat = proj.output.to_act;
        ActingCore {
            to_act: seat,
            view: proj.views[seat].view.clone(),
            decision: proj.output.decision.clone(),
            legal_actions: proj.output.legal_actions.clone(),
            winner: proj.output.winner(),
            card_ids: proj.views[seat].card_ids.clone(),
            events: proj.output.events.project(EventViewer::Seat(seat)),
            completed: proj.output.completed.clone(),
        }
    }

    /// Run one step and project the acting seat's core — a thin wrapper over [`run_step`] so the
    /// server-plumbing tests below read against the acting seat (the hotseat semantics).
    fn run_engine(
        registry: &Registry,
        input: EngineInput,
    ) -> Result<(Continuation, ActingCore), StepError> {
        let (cont, proj) = run_step(registry, input)?;
        let core = acting(&proj);
        Ok((cont, core))
    }

    #[test]
    fn flatten_repeats_by_count() {
        let cards = vec![
            deck_codec::Card {
                number: "ST1-03".into(),
                count: 2,
                parallel_id: 0,
            },
            deck_codec::Card {
                number: "ST1-06".into(),
                count: 1,
                parallel_id: 0,
            },
        ];
        assert_eq!(flatten(&cards), vec!["ST1-03", "ST1-03", "ST1-06"]);
    }

    #[test]
    fn unsupported_cards_flags_unknown_numbers() {
        let registry = reg();
        assert!(
            unsupported_cards(&registry, &[&deck()]).is_empty(),
            "a deck of real cards has nothing unsupported"
        );
        let bad = Deck {
            main: vec!["ZZ9-999".into(), "ST1-03".into(), "ZZ9-999".into()],
            eggs: vec!["YY0-000".into()],
        };
        // Sorted + deduped across BOTH supplied decks' main + eggs.
        assert_eq!(
            unsupported_cards(&registry, &[&deck(), &bad]),
            vec!["YY0-000", "ZZ9-999"]
        );
    }

    // Regression: the pregame commit rebuilds the `Game` via `Game::new` (dropping
    // per-`Game` flags), so `manual_breeding_skip` must be re-asserted from the durable `origin`
    // each step — not set once on `committed`. Here `committed` carries the flag FALSE (as a
    // rebuilt game would) while `origin` carries it TRUE; `advance_record` must restore it so an
    // empty breeding ("nothing" only) PAUSES. Reverting the re-assert in `advance_record` leaves it
    // false → breeding auto-skips → `decision.is_none()` → this fails.
    #[test]
    fn advance_record_reasserts_breeding_skip_from_origin() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into(); 5];
        });
        // committed flag deliberately FALSE — the post-pregame rebuild would have cleared it.
        assert!(!g.manual_breeding_skip);
        let mut rec = record_of(cont_of(g));
        rec.origin.manual_breeding_skip = true; // production policy lives on the durable origin
        // Draw → Breeding (no decision yet).
        let (rec, _) = advance_record(&registry, rec, StepOp::Act(Action::AdvancePhase)).unwrap();
        // Breeding → Main: empty breeding must PAUSE because advance_record re-asserted the flag.
        let (_rec, proj) =
            advance_record(&registry, rec, StepOp::Act(Action::AdvancePhase)).unwrap();
        assert!(
            proj.output.decision.is_some(),
            "advance_record must re-assert manual_breeding_skip from origin → empty breeding pauses"
        );
    }

    /// The `Begin` arm reads the [`StepResult`] `Engine::begin` hands back, so a set-up fault
    /// would reach [`StepProjection::fault`] the way every later step's does. It is not
    /// reachable today — begin always pauses on the section 5-2 mulligan before any effect runs
    /// — so the assertion is against `Engine::begin`'s own verdict rather than a board that
    /// faults; it starts biting the day one can.
    #[test]
    fn begin_reports_the_result_the_engine_handed_back() {
        let registry = reg();
        let (_engine, result) = Engine::begin(deck(), deck(), 0, 42, &registry);
        let (_cont, proj) = run_step(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        assert_eq!(
            proj.fault,
            match result {
                StepResult::Failed(f) => Some(f),
                _ => None,
            },
            "the projection carries begin's result, mapped — not dropped"
        );
    }

    #[test]
    fn begin_pauses_on_first_player_mulligan() {
        let registry = reg();
        let (_cont, core) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        assert_eq!(core.to_act, 0);
        let d = core.decision.expect("a mulligan decision");
        assert_eq!(d.chooser, 0);
        assert!(matches!(d.kind, DecisionKind::YesNo));
        // No top-level actions while a decision is pending.
        assert!(core.legal_actions.is_empty());
        assert!(core.winner.is_none());
    }

    #[test]
    fn opening_hand_visible_during_mulligan() {
        // Regression: while the §5-2 mulligan flow is paused, the view handed to the
        // deciding seat must show its freshly-dealt 5-card opening hand and the phase the
        // first turn opens at — not the empty placeholder `committed` game.
        let registry = reg();
        let (cont, core) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        assert_eq!(core.to_act, 0);
        match &core.view.players[0].hand {
            HandView::Owned(h) => assert_eq!(h.len(), 5, "decider sees a 5-card opening hand"),
            HandView::Hidden { .. } => panic!("the decider's own hand must be visible"),
        }
        // The opponent's hand stays count-only mid-mulligan (hidden info unchanged).
        assert!(matches!(
            core.view.players[1].hand,
            HandView::Hidden { count: 5 }
        ));
        assert_eq!(core.view.phase, Phase::Unsuspend);

        // After the first player decides, the OPPONENT's mulligan view shows THEIR hand.
        let (_cont, core1) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("p0 mulligan");
        assert_eq!(core1.to_act, 1);
        match &core1.view.players[1].hand {
            HandView::Owned(h) => assert_eq!(h.len(), 5),
            HandView::Hidden { .. } => panic!("the decider's own hand must be visible"),
        }
    }

    #[test]
    fn mulligan_then_game_opens_at_breeding_choice() {
        // After both mulligans the engine opens the first turn: it auto-advances the empty
        // Unsuspend/Draw phases and pauses at the Breeding hatch choice (these decks have
        // Digi-Eggs). Answering the choice reaches the Main phase.
        let registry = reg();
        let (cont, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        let (cont, core1) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("p0 mulligan");
        assert_eq!(core1.to_act, 1);
        assert!(matches!(
            core1.decision.as_ref().map(|d| &d.kind),
            Some(DecisionKind::YesNo)
        ));
        let (cont, core2) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("p1 mulligan");
        assert_eq!(core2.to_act, 0);
        let d = core2.decision.expect("a Breeding-phase choice");
        assert!(matches!(d.kind, DecisionKind::ChooseMode { .. }));
        assert!(core2.legal_actions.is_empty()); // a decision is pending
        assert!(core2.winner.is_none());
        let (_cont, core3) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Number(0))),
        )
        .expect("breeding choice");
        assert!(core3.decision.is_none());
        assert_eq!(core3.to_act, 0);
        // Main offers Pass as the sole turn-ending control (no AdvancePhase).
        assert!(!core3.legal_actions.contains(&Action::AdvancePhase));
        assert!(core3.legal_actions.contains(&Action::Pass)); // Pass ⇒ we're at Main
    }

    #[test]
    fn opponent_hand_is_hidden_in_view() {
        let registry = reg();
        let (cont, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 7,
            },
        )
        .expect("begin");
        let (cont, _) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m0");
        let (_cont, core) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m1");
        match &core.view.players[0].hand {
            HandView::Owned(h) => assert_eq!(h.len(), 5),
            HandView::Hidden { .. } => panic!("own hand should be visible"),
        }
        match core.view.players[1].hand {
            HandView::Hidden { count } => assert_eq!(count, 5),
            HandView::Owned(_) => panic!("opponent hand must be hidden"),
        }
    }

    #[test]
    fn run_step_projects_independent_masked_view_per_seat() {
        // The core change: one engine step yields a masked SeatView for EACH seat
        // (not just `to_act`). Every seat sees its OWN hand; the opponent's stays count-only —
        // the invariant the online path relies on to push each client only its own view.
        // (Decision-option gating to the chooser only is structurally the same `chooser == seat`
        // guard; ST1 has no reachable card-pick decision, so the online path covers
        // that arm end-to-end.)
        let registry = reg();
        let (c, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 9,
            },
        )
        .expect("begin");
        let (c, _) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m0");
        let (c, _) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m1");
        // Paused at p0's breeding choice; project BOTH seats from the same engine state.
        let (_c, proj) = run_step(&registry, EngineInput::step(c, StepOp::Read)).expect("read");
        assert_eq!(proj.output.to_act, 0);
        // Seat 0's view: own hand visible, opponent count-only.
        assert!(matches!(
            &proj.views[0].view.players[0].hand,
            HandView::Owned(h) if h.len() == 5
        ));
        assert!(matches!(
            proj.views[0].view.players[1].hand,
            HandView::Hidden { .. }
        ));
        // Seat 1's view: the mirror — own hand visible, opponent count-only.
        assert!(matches!(
            &proj.views[1].view.players[1].hand,
            HandView::Owned(h) if h.len() == 5
        ));
        assert!(matches!(
            proj.views[1].view.players[0].hand,
            HandView::Hidden { .. }
        ));
        // Each seat's enrich set names its own hand cards (so its own hand can render).
        assert!(proj.views[0].card_ids.contains("ST1-03"));
        assert!(proj.views[1].card_ids.contains("ST1-03"));
    }

    #[test]
    fn gate_for_seat_routes_decision_and_legal_to_the_right_seat() {
        // The single per-seat gate used by every online delivery: with a decision pending,
        // only the chooser receives it (and NOBODY receives legal actions); when idle, only
        // the acting seat receives the legal actions. (Revert gate_for_seat → fails.)
        let registry = reg();
        let (cont, _) = run_step(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 11,
            },
        )
        .expect("begin");
        // Paused on p0's mulligan: chooser=0.
        let (_c, proj) = run_step(&registry, EngineInput::step(cont, StepOp::Read)).expect("read");
        let (d0, l0, c0) = proj.output.gate_for_seat(0);
        let (d1, l1, c1) = proj.output.gate_for_seat(1);
        assert!(
            d0.is_some() && l0.is_empty() && c0.is_empty(),
            "chooser gets the decision only"
        );
        assert!(
            d1.is_none() && l1.is_empty() && c1.is_empty(),
            "the other seat gets neither"
        );

        // An idle Main-phase board: only the turn seat gets legal actions (+ aligned costs).
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        let (_c, proj) =
            run_step(&registry, EngineInput::step(cont_of(g), StepOp::Read)).expect("read idle");
        let (d0, l0, c0) = proj.output.gate_for_seat(0);
        let (d1, l1, c1) = proj.output.gate_for_seat(1);
        assert!(
            d0.is_none() && !l0.is_empty(),
            "acting seat gets legal actions"
        );
        assert_eq!(
            l0.len(),
            c0.len(),
            "cost previews stay index-aligned through the gate"
        );
        assert!(
            d1.is_none() && l1.is_empty() && c1.is_empty(),
            "watching seat gets none"
        );
    }

    #[test]
    fn private_inspection_enriches_ineligible_identity_for_chooser_only() {
        let registry = reg();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        crate::edit_players(&mut game, |players| {
            players[0].battle = vec![Instance::new(1, vec!["ST3-04".into()])];
        });
        crate::edit_players(&mut game, |players| {
            players[0].hand = vec!["BT18-037".into()];
        });
        crate::edit_players(&mut game, |players| {
            players[0].deck = vec!["ST1-02".into(); 3];
        });
        // The ineligible identity appears nowhere in a public event, deck or hand.
        crate::edit_players(&mut game, |players| {
            players[0].security = vec!["BT18-037".into(), "ST2-13".into()];
        });
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            engine_core::StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert!(decision.prompt.revealed.is_empty());
        let inspection = decision.prompt.inspection.as_ref().unwrap();
        assert!(
            inspection
                .cards
                .iter()
                .any(|c| c.card == "ST2-13" && c.option_index.is_none())
        );
        assert!(
            seat_view(&engine, 0, &registry)
                .expect("board query settles")
                .card_ids
                .contains("ST2-13"),
            "inspection-only identity needs fulltext enrichment"
        );
        assert!(
            !seat_view(&engine, 1, &registry)
                .expect("board query settles")
                .card_ids
                .contains("ST2-13"),
            "no identity enrichment for the other seat"
        );
        assert!(
            !serde_json::to_string(engine.events())
                .unwrap()
                .contains("ST2-13")
        );
        let expected = engine.decision().unwrap().clone();
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(restored.decision(), Some(&expected));
        assert!(
            seat_view(&restored, 0, &registry)
                .expect("board query settles")
                .card_ids
                .contains("ST2-13")
        );
        assert!(
            !seat_view(&restored, 1, &registry)
                .expect("board query settles")
                .card_ids
                .contains("ST2-13")
        );
        assert_eq!(
            restored.resume(Answer::Indices(vec![])),
            engine_core::StepResult::Idle
        );
        assert_eq!(
            engine.resume(Answer::Indices(vec![])),
            engine_core::StepResult::Idle
        );
        assert_eq!(
            serde_json::to_value(restored.committed()).unwrap(),
            serde_json::to_value(engine.committed()).unwrap()
        );
        assert!(
            !serde_json::to_string(restored.events())
                .unwrap()
                .contains("ST2-13")
        );
        assert!(
            !seat_view(&restored, 1, &registry)
                .expect("board query settles")
                .card_ids
                .contains("ST2-13")
        );
    }

    #[test]
    fn non_chooser_seat_excluded_from_decision_option_cards() {
        // The chooser-gating arm of `seat_view`: when a card-pick decision is open, ONLY the
        // chooser's `card_ids` includes the pick's option cards. ST6-03 Gabumon's inherited
        // [When Attacking] "draw 1, then trash 1 from hand" pauses on a ChooseCards whose
        // options are the attacker-controller's HAND + DECK-TOP — both hidden from the
        // opponent. The opponent's SeatView must NOT name them. (Revert the `chooser == seat`
        // guard in `seat_view` → the opponent leaks the chooser's deck-top/hand cards → fails.)
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // p0 attacker: a plain top Digimon (ST1-04) with Gabumon (ST6-03) inherited beneath.
        crate::edit_players(&mut g, |players| {
            players[0].battle = vec![Instance::new(
                1,
                vec!["ST6-03".to_string(), "ST1-04".to_string()],
            )];
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-05".into()];
        }); // a hand card to trash
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into()];
        }); // deck top = the <Draw 1> card
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-02".into()];
        }); // so the attack is a normal hit
        let cont = cont_of(g);
        let (_c, proj) = run_step(
            &registry,
            EngineInput::step(
                cont,
                StepOp::Act(Action::Attack {
                    attacker: 1,
                    target: AttackTarget::Player,
                }),
            ),
        )
        .expect("attack fires Gabumon's when-attacking choice");

        let d = proj
            .output
            .decision
            .as_ref()
            .expect("a ChooseCards is pending");
        assert_eq!(d.chooser, 0, "the attacking player chooses what to trash");
        assert!(matches!(d.kind, DecisionKind::ChooseCards { .. }));
        // The deck-top option (ST1-03) reaches the chooser ONLY via the pick options — the deck
        // is hidden even to its own owner's board view — so it pins the gating precisely.
        assert!(
            proj.views[0].card_ids.contains("ST1-03"),
            "chooser is given the pick's option cards"
        );
        assert!(
            !proj.views[1].card_ids.contains("ST1-03"),
            "opponent must NOT be told the chooser's deck-top pick option"
        );
        assert!(
            !proj.views[1].card_ids.contains("ST1-05"),
            "opponent must NOT be told the chooser's hand pick option"
        );
    }

    #[test]
    fn play_from_hand_is_listed_and_moves_card_to_battle() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 10; // well on p0's side so paying a cost does not end the turn
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-03".into()];
        });
        let cont = cont_of(g);

        let (_c, core) =
            run_engine(&registry, EngineInput::step(cont.clone(), StepOp::Read)).expect("read");
        assert_eq!(core.to_act, 0);
        assert!(
            core.legal_actions
                .contains(&Action::PlayFromHand { player: 0, idx: 0 })
        );
        assert!(core.card_ids.contains("ST1-03"));

        let (_c2, core2) = run_engine(
            &registry,
            EngineInput::step(
                cont,
                StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
            ),
        )
        .expect("play");
        match &core2.view.players[0].hand {
            HandView::Owned(h) => assert!(h.is_empty()),
            HandView::Hidden { .. } => panic!("own hand visible"),
        }
        assert_eq!(core2.view.players[0].battle.len(), 1);
    }

    #[test]
    fn attack_on_suspended_opponent_is_listed_and_ids_collected() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        crate::edit_players(&mut g, |players| {
            players[0].battle = vec![vanilla(1, "ST1-06", false)];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle = vec![vanilla(2, "ST1-02", true)];
        });
        let cont = cont_of(g);

        let (_c, core) =
            run_engine(&registry, EngineInput::step(cont, StepOp::Read)).expect("read");
        assert!(core.legal_actions.contains(&Action::Attack {
            attacker: 1,
            target: AttackTarget::Player,
        }));
        assert!(core.legal_actions.contains(&Action::Attack {
            attacker: 1,
            target: AttackTarget::Digimon(2),
        }));
        assert!(core.card_ids.contains("ST1-06"));
        assert!(core.card_ids.contains("ST1-02"));
    }

    #[test]
    fn out_of_range_action_is_a_noop() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-03".into()];
        });
        let cont = cont_of(g);
        let (_c, core) = run_engine(
            &registry,
            EngineInput::step(cont, StepOp::Act(Action::ActivateMain { iid: 9999 })),
        )
        .expect("out-of-range action handled");
        assert_eq!(core.to_act, 0);
        match &core.view.players[0].hand {
            HandView::Owned(h) => assert_eq!(h.len(), 1),
            HandView::Hidden { .. } => panic!("own hand visible"),
        }
        assert!(core.view.players[0].battle.is_empty());
    }

    #[test]
    fn catch_converts_panic_to_error() {
        // A panic inside the guarded closure becomes an `Err`, never an unwinding crash.
        // Silence the default panic hook so the deliberate panic does not spam test output.
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let panicked: Result<(), StepError> = catch(|| panic!("deliberate boom"));
        std::panic::set_hook(prev);
        assert!(panicked.is_err());
        assert_eq!(catch(|| 7).ok(), Some(7));
    }

    // ── Game log (the per-step → LogEntry rule + the `since` cursor + id enrichment) ──

    fn log_entry(seq: u32) -> LogEntry {
        LogEntry {
            seq,
            turn_count: 0,
            actor: 0,
            action: None,
            events: EventLog::default(),
        }
    }

    #[test]
    fn play_action_logs_one_entry() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 10;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-03".into()];
        });
        let before = cont_of(g);
        let op = StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 });
        let (after, core) = run_engine(&registry, EngineInput::step(before.clone(), op.clone()))
            .expect("play commits");
        assert!(core.decision.is_none(), "a plain play commits immediately");
        let _ = (before, after);
        assert_eq!(core.completed.len(), 1, "one committed action this step");
        let entry = completed_log_entry(&core.completed[0], 7, core.events.clone().into());
        assert_eq!(entry.seq, 7);
        assert_eq!(entry.actor, 0);
        assert_eq!(
            entry.action,
            Some(Action::PlayFromHand { player: 0, idx: 0 })
        );
    }

    #[test]
    fn read_never_logs() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-03".into()];
        });
        let before = cont_of(g);
        let (after, core) =
            run_engine(&registry, EngineInput::step(before.clone(), StepOp::Read)).expect("read");
        let _ = after;
        assert!(
            core.completed.is_empty(),
            "a read-only step commits nothing — nothing to log"
        );
    }

    #[test]
    fn paused_step_does_not_log() {
        let registry = reg();
        let (before, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        let op = StepOp::Resume(Answer::Bool(false));
        let (after, core) = run_engine(&registry, EngineInput::step(before.clone(), op.clone()))
            .expect("p0 mulligan");
        assert!(
            core.decision.is_some(),
            "opponent's mulligan is still pending"
        );
        let _ = (op, after);
        assert!(
            core.completed.is_empty(),
            "a paused (non-committing) step defers logging to its eventual commit"
        );
    }

    #[test]
    fn opening_logs_game_start_entry() {
        let registry = reg();
        let (c, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        let (c, _) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m0");
        let (before, c2) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("m1");
        assert!(c2.decision.is_some(), "paused at the breeding choice");
        // The mulligans' end already committed the SET-UP game ("Game start",
        // no top-level action) and chained into the OpenTurn pause above.
        assert_eq!(c2.completed.len(), 1, "the set-up game committed");
        assert_eq!(
            c2.completed[0].action, None,
            "the opening has no top-level action"
        );
        let op = StepOp::Resume(Answer::Number(0));
        let (after, core) = run_engine(&registry, EngineInput::step(before.clone(), op.clone()))
            .expect("breeding → Main");
        let _ = after;
        assert!(core.decision.is_none(), "the opening commits to Main");
        assert_eq!(core.completed.len(), 1);
        assert_eq!(
            core.completed[0].action,
            Some(Action::OpenTurn),
            "the first turn's opening is the system OpenTurn step"
        );
    }

    #[test]
    fn resume_attributes_to_in_flight_action() {
        // A resume must credit the ORIGINAL in-flight step, never the answer. In a
        // manual-breeding game a pass commits at the handover and pauses inside the chained
        // OpenTurn (the opponent's breeding choice); answering that choice commits the
        // OpenTurn step itself, attributed to the opened turn's player.
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.manual_breeding_skip = true;
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 2];
        });
        let before = cont_of(g);
        let (mid, c1) = run_engine(
            &registry,
            EngineInput::step(before, StepOp::Act(Action::Pass)),
        )
        .expect("pass");
        assert!(
            c1.decision.is_some(),
            "paused at the opponent's manual breeding choice"
        );
        assert_eq!(c1.completed.len(), 1, "the pass committed at the handover");
        assert_eq!(c1.completed[0].action, Some(Action::Pass));
        let (_, core) = run_engine(
            &registry,
            EngineInput::step(mid, StepOp::Resume(Answer::Number(0))),
        )
        .expect("breeding answer");
        assert_eq!(core.completed.len(), 1);
        assert_eq!(
            core.completed[0].action,
            Some(Action::OpenTurn),
            "credited to the in-flight system step, not the answer"
        );
        assert_eq!(core.completed[0].actor, 1);
    }

    #[test]
    fn turn_ending_pass_attributes_to_actor_not_next_player() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        let before = cont_of(g);
        let op = StepOp::Act(Action::Pass);
        let (after, core) =
            run_engine(&registry, EngineInput::step(before.clone(), op.clone())).expect("pass");
        assert!(core.decision.is_none(), "pass on an empty board commits");
        assert_eq!(
            after.committed.turn, 1,
            "the turn flipped to the opponent during the commit"
        );
        // The pass commits at the handover and the chained OpenTurn commits the
        // opponent's opening — two completed steps, each attributed to its own side.
        assert_eq!(core.completed.len(), 2);
        assert_eq!(core.completed[0].action, Some(Action::Pass));
        assert_eq!(
            core.completed[0].actor, 0,
            "attributed to the player who passed, not the new turn player"
        );
        assert_eq!(core.completed[1].action, Some(Action::OpenTurn));
        assert_eq!(
            core.completed[1].actor, 1,
            "the opening is attributed to the turn it opens"
        );
    }

    #[test]
    fn noop_action_still_logs() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        let before = cont_of(g);
        let op = StepOp::Act(Action::ActivateMain { iid: 9999 });
        let (after, core) =
            run_engine(&registry, EngineInput::step(before.clone(), op.clone())).expect("noop");
        assert!(core.decision.is_none());
        let _ = after;
        assert_eq!(core.completed.len(), 1, "a no-op still commits and logs");
        assert_eq!(
            core.completed[0].action,
            Some(Action::ActivateMain { iid: 9999 })
        );
        assert_eq!(
            core.completed[0].events_len, 0,
            "an out-of-range no-op produces no facts"
        );
    }

    #[test]
    fn since_filter_returns_only_newer() {
        let log: Vec<LogEntry> = (0..=3).map(log_entry).collect();
        assert_eq!(
            entries_since(&log, Some(1))
                .iter()
                .map(|e| e.seq)
                .collect::<Vec<_>>(),
            vec![2, 3],
            "since is exclusive"
        );
        assert_eq!(entries_since(&log, None).len(), 4, "no cursor → whole log");
        assert!(
            entries_since(&log, Some(3)).is_empty(),
            "cursor at the tail → nothing new"
        );
    }

    #[test]
    fn field_effect_sources_are_enriched_after_the_source_has_left_every_visible_zone() {
        use engine_core::{Engine, FieldEffectView, player_view};
        let registry = reg();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        crate::edit_players(&mut g, |players| {
            players[0]
                .battle
                .push(Instance::new(1, vec!["ST2-12".into()]));
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand.push("EX1-068".into());
        });
        let mut engine = Engine::new(g, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            engine_core::StepResult::Idle
        );
        let mut g = engine.committed().clone();
        crate::edit_players(&mut g, |players| {
            players[0].battle.clear();
        });
        crate::edit_players(&mut g, |players| {
            players[0].trash.clear();
        });
        for seat in [0, 1] {
            let view = player_view(&g, seat, &registry).expect("board query settles");
            assert!(matches!(
                view.field_effects.as_slice(),
                [FieldEffectView {
                    granted_effect: Some(_),
                    ..
                }]
            ));
            let mut ids = HashSet::new();
            collect_view_ids(&view, &mut ids);
            assert!(ids.contains("EX1-068"));
        }
    }

    // M8: a FACE-UP security card is public to both seats — its id must be collected for
    // display enrichment (else the UI falls back to the bare number); face-down ids never are.
    #[test]
    fn lasting_effect_sources_are_enriched_after_departure_without_revealing_private_piles() {
        use engine_core::{
            FieldEffectOrigin, Instance, InstanceEffectKind, InstanceEffectState,
            InstanceEffectView,
        };
        let registry = reg();
        let mut game = Game::new();
        crate::edit_players(&mut game, |players| {
            players[0].battle.push(
                Instance::new(1, vec!["ST1-03".into()]).with_stored_facedown(vec!["ST1-05".into()]),
            );
            players[1].hand.push("ST1-06".into());
            players[1].deck.push("ST1-07".into());
        });
        for seat in 0..2 {
            let mut view = player_view(&game, seat, &registry).unwrap();
            view.players[0].battle[0]
                .lasting_effects
                .push(InstanceEffectView {
                    kind: InstanceEffectKind::GrantedEffect,
                    state: InstanceEffectState::Active,
                    origin: Some(FieldEffectOrigin {
                        card: "P-052".into(),
                        controller: Some(0),
                        effect_ref: Some(engine_core::EffectRef {
                            card: "P-056".into(),
                            id: "main-2".into(),
                        }),
                        invoked_from: Some("P-029".into()),
                        granted_by: vec![FieldEffectOrigin {
                            card: "P-031".into(),
                            effect_ref: Some(engine_core::EffectRef {
                                card: "P-032".into(),
                                id: "main-1".into(),
                            }),
                            ..FieldEffectOrigin::default()
                        }],
                        ..FieldEffectOrigin::default()
                    }),
                    expiry: None,
                    repeated: false,
                    modifiers: vec![],
                    granted_effect: Some(engine_core::EffectRef {
                        card: "P-030".into(),
                        id: "main-1".into(),
                    }),
                });
            let mut ids = HashSet::new();
            collect_view_ids(&view, &mut ids);
            for source in ["P-052", "P-056", "P-029", "P-030", "P-031", "P-032"] {
                assert!(ids.contains(source));
            }
            assert_eq!(ids.contains("ST1-05"), seat == 0);
            assert_eq!(ids.contains("ST1-06"), seat == 1);
            assert!(!ids.contains("ST1-07"));
        }
    }

    #[test]
    fn collect_view_ids_includes_faceup_security() {
        use engine_core::{SecCard, player_view};
        let registry = reg();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].security =
                vec![SecCard::down("ST1-01".into()), SecCard::up("ST1-02".into())];
        });
        for seat in 0..2 {
            let view = player_view(&g, seat, &registry).expect("board query settles");
            let mut ids = HashSet::new();
            collect_view_ids(&view, &mut ids);
            assert!(ids.contains("ST1-02"), "face-up id enriched (seat {seat})");
            assert!(
                !ids.contains("ST1-01"),
                "face-down id never leaves the engine"
            );
        }
    }

    // A1 (ST23): the stored-under-Tamer ids are `Some` only in the OWNER's view —
    // enrichment must include them for the owner's seat and exclude them for the opponent
    // (who only receives `stored_count`).
    #[test]
    fn collect_view_ids_includes_stored_facedown_for_owner_only() {
        use engine_core::{Instance, player_view};
        let registry = reg();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(
                Instance::new(3, vec!["ST1-12".into()]).with_stored_facedown(vec!["ST1-05".into()]),
            );
        });
        for seat in 0..2 {
            let view = player_view(&g, seat, &registry).expect("board query settles");
            let mut ids = HashSet::new();
            collect_view_ids(&view, &mut ids);
            assert_eq!(
                ids.contains("ST1-05"),
                seat == 0,
                "stored ids enrich the owner's seat only (seat {seat})"
            );
        }
    }

    // The face-down digivolution pile rides the same §4-7-10 owner-only contract as
    // the stored pile — the owner's seat gets its ids enriched (the inspector's peek needs the
    // card's name/art), the opponent's seat gets nothing beyond the public count.
    #[test]
    fn collect_view_ids_includes_facedown_dv_for_owner_only() {
        use engine_core::{Instance, player_view};
        let registry = reg();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(
                Instance::new(3, vec!["ST1-12".into()])
                    .with_facedown_digivolution(vec!["ST1-05".into()]),
            );
        });
        for seat in 0..2 {
            let view = player_view(&g, seat, &registry).expect("board query settles");
            let mut ids = HashSet::new();
            collect_view_ids(&view, &mut ids);
            assert_eq!(
                ids.contains("ST1-05"),
                seat == 0,
                "face-down dv ids enrich the owner's seat only (seat {seat})"
            );
        }
    }

    #[test]
    fn dp_explanation_event_enriches_identities_absent_from_legacy_fields() {
        let event = ClientEvent::Deleted {
            attack_id: None,
            card: CardRef::named("ordinary-target".into()),
            cause: engine_core::Cause::DpZero,
            by: None,
            by_cards: vec![],
            dp_explanation: Some(engine_core::DpExplanation {
                card: CardRef::named("explanation-target".into()),
                before: 8000,
                after: 0,
                reductions: vec![engine_core::DpReduction {
                    source: "explanation-source".into(),
                    effect_ref: Some(engine_core::EffectRef {
                        card: "explanation-reference".into(),
                        id: "box".into(),
                    }),
                    invoked_from: Some("explanation-invoked".into()),
                    delta: -8000,
                    count: 1,
                    ..Default::default()
                }],
            }),
        };
        let mut ids = HashSet::new();
        collect_event_ids(&[event], &mut ids);
        assert_eq!(
            ids,
            HashSet::from(
                [
                    "ordinary-target",
                    "explanation-target",
                    "explanation-source",
                    "explanation-reference",
                    "explanation-invoked"
                ]
                .map(String::from)
            )
        );
    }

    #[test]
    fn dp_explanation_prompt_enriches_borrowed_ids_for_chooser() {
        static ARMOR: engine_core::CardDef = engine_core::CardDef {
            number: "ARMOR-ENRICH",
            name: "Armor",
            card_type: engine_core::CardType::Digimon,
            dp: engine_core::CardNumber::new(8000),
            level: engine_core::CardNumber::new(5),
            properties: &[engine_core::Property::ArmorPurge],
            ..engine_core::CardDef::EMPTY
        };
        let registry = Registry::new(vec![&ARMOR]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        crate::edit_players(&mut game, |players| {
            players[1].battle.push(
            Instance::new(10, vec!["ARMOR-ENRICH".into(), "ARMOR-ENRICH".into()]).with_buffs(vec![
                serde_json::from_value(serde_json::json!({
                    "keyword_id": 0, "kind": {"Dp": -8000}, "duration": "Permanent", "by_effect": null
                })).unwrap(),
            ]),
        );
        });
        crate::edit_players(&mut game, |players| {
            players[1].deck = vec!["ARMOR-ENRICH".into(); 3];
        });
        let mut save = serde_json::to_value(game).unwrap();
        save["dp_attribution"] = serde_json::json!([
            {"iid":10,"source":"source-a","source_owner":0,"delta":-4000,"expires":"Permanent","effect_ref":{"card":"reference-only-a","id":"box"},"invoked_from":"invoked-only-a"},
            {"iid":10,"source":"source-b","source_owner":0,"delta":-4000,"expires":"Permanent","effect_ref":{"card":"reference-only-b","id":"box"},"invoked_from":"invoked-only-b"}
        ]);
        let mut engine = Engine::new(serde_json::from_value(save).unwrap(), &registry);
        assert_eq!(
            engine.act(Action::Pass),
            engine_core::StepResult::AwaitDecision
        );
        assert!(engine.decision().unwrap().prompt.cause_effect_ref.is_none());
        assert!(
            engine
                .decision()
                .unwrap()
                .prompt
                .cause_invoked_from
                .is_none()
        );
        let chooser = engine.decision().unwrap().chooser;
        let ids = seat_view(&engine, chooser, &registry)
            .expect("board query settles")
            .card_ids;
        let other_ids = seat_view(&engine, 1 - chooser, &registry)
            .expect("board query settles")
            .card_ids;
        for id in [
            "reference-only-a",
            "invoked-only-a",
            "reference-only-b",
            "invoked-only-b",
        ] {
            assert!(ids.contains(id), "missing explanation-only identity {id}");
            assert!(
                !other_ids.contains(id),
                "pending explanation belongs to its chooser"
            );
        }
    }

    #[test]
    fn public_security_events_collect_both_public_card_and_causing_source() {
        for returned in [false, true] {
            let card = CardRef::named("ST1-03".into());
            let source = Some(CardRef::named("P-078".into()));
            let event = if returned {
                ClientEvent::RevealedSecurityReturnedFaceDown {
                    player: 1,
                    card,
                    source,
                    controller: 0,
                    effect_ref: None,
                }
            } else {
                ClientEvent::SecurityCardPubliclyRevealed {
                    player: 1,
                    card,
                    source,
                    controller: 0,
                    effect_ref: None,
                }
            };
            let mut ids = HashSet::new();
            collect_event_ids(&[event], &mut ids);
            assert_eq!(
                ids,
                HashSet::from(["ST1-03".to_owned(), "P-078".to_owned()])
            );
        }
    }

    #[test]
    fn collect_event_ids_gathers_named_public_cards() {
        // One of EVERY variant — a regression on any arm (e.g. dropping a CardRef) is caught.
        let events = vec![
            ClientEvent::EffectActivated {
                processing_label: None,
                effect_ref: Some(engine_core::EffectRef {
                    card: "ST2-06".into(),
                    id: "draw".into(),
                }),
                source: CardRef::named("ST1-03".into()),
                owner: 0,
                timing: None,
                inherited_from: Some(CardRef::named("ST1-04".into())),
                invoked_from: None,
                granted: false,
                link: false,
                prevent_kw: None,
            },
            ClientEvent::EffectActivated {
                processing_label: None,
                effect_ref: Some(engine_core::EffectRef {
                    card: "ST2-06".into(),
                    id: "draw".into(),
                }),
                source: CardRef::named("ST1-03".into()),
                owner: 0,
                timing: None,
                inherited_from: None,
                invoked_from: Some(CardRef::named("ST2-05".into())),
                granted: false,
                link: false,
                prevent_kw: None,
            },
            ClientEvent::Played {
                player: 0,
                card: CardRef::named("ST1-09".into()),
            },
            ClientEvent::Digivolved {
                card: CardRef::named("ST1-07".into()),
                from: Some("ST1-08".into()),
            },
            ClientEvent::DigivolutionAdded {
                from: Some(CardRef::named("P-096-SOURCE-ONLY".into())),
                host: CardRef::named("ST1-14".into()),
                card: CardRef::named("ST1-15".into()),
            },
            ClientEvent::Deleted {
                attack_id: None,
                card: CardRef::named("ST1-18".into()),
                cause: engine_core::Cause::Effect,
                // The causing card must be collected too, or its log line shows a bare id.
                // A number no OTHER event names, so dropping the `by` arm fails this test.
                by: Some("ST2-01".into()),
                // The 0-DP blame list is collected on the same footing. ST2-04
                // appears in NO other event here, so dropping its arm fails this test.
                by_cards: vec!["ST2-04".into()],
                dp_explanation: None,
            },
            ClientEvent::DpChanged {
                card: CardRef::named("ST1-16".into()),
                to: Some(0),
            },
            ClientEvent::SuspendChanged {
                card: CardRef::named("ST1-17".into()),
                suspended: true,
            },
            ClientEvent::LeftField {
                reason: None,
                attack_id: None,
                card: CardRef::named("ST1-06".into()),
                to: engine_core::Zone::Hand,
            },
            ClientEvent::KeywordChanged {
                card: CardRef::named("ST1-20".into()),
                keyword: engine_core::Kw::Blocker,
            },
            ClientEvent::KeywordActivated {
                card: CardRef::named("ST1-27".into()),
                keyword: engine_core::Kw::Decode,
                // The carrier of an inherited keyword must be collected too — a number no other
                // event names, so dropping the `inherited_from` arm fails this test.
                inherited_from: Some(CardRef::named("ST2-02".into())),
                attack_id: None,
            },
            ClientEvent::Restricted {
                card: CardRef::named("ST1-21".into()),
                restriction: engine_core::Restriction::Attack,
            },
            ClientEvent::Revealed {
                player: 0,
                cards: vec!["ST1-22".into(), "ST1-23".into()],
            },
            ClientEvent::StackTrashed {
                card: CardRef::named("ST1-24".into()),
                cards: vec!["ST1-25".into()],
                de_digivolve: false,
            },
            ClientEvent::DeDigivolveNoEffect {
                card: CardRef::named("ST1-26".into()),
            },
            ClientEvent::AttackDeclared {
                attack_id: None,
                owner: None,
                attacker: CardRef::named("ST1-10".into()),
                target: Some(CardRef::named("ST1-11".into())),
                switched: false,
                by_blitz: false,
            },
            ClientEvent::Blocked {
                attack_id: None,
                attacker: CardRef::named("ST1-12".into()),
                blocker: CardRef::named("ST1-13".into()),
            },
            ClientEvent::SecurityChecked {
                attack_id: None,
                player: 0,
                revealed: CardRef::named("ST1-02".into()),
            },
            ClientEvent::SecurityCardMoved {
                attack_id: None,
                player: 0,
                card: "ST2-03".into(),
                to: engine_core::Zone::Trash,
                to_iid: None,
            },
            ClientEvent::Moved {
                player: 0,
                from: engine_core::Zone::DeckTop,
                to: engine_core::Zone::Trash,
                cards: vec![Some("ST1-19".into()), None], // None (face-down) is skipped
                from_iid: None,
            },
            ClientEvent::Drew { player: 0, n: 1 }, // no id named
            ClientEvent::MemoryChanged { to: 5 },  // no id named
        ];
        let mut ids = HashSet::new();
        collect_event_ids(&events, &mut ids);
        assert_eq!(
            ids,
            HashSet::from(
                [
                    "ST1-03",
                    "ST1-04",
                    "ST1-09",
                    "ST1-07",
                    "ST1-08",
                    "ST1-14",
                    "ST1-15",
                    "P-096-SOURCE-ONLY",
                    "ST1-18",
                    "ST1-16",
                    "ST1-17",
                    "ST1-06",
                    "ST1-10",
                    "ST1-11",
                    "ST1-12",
                    "ST1-13",
                    "ST1-02",
                    "ST1-19",
                    "ST1-20",
                    "ST1-21",
                    "ST1-22",
                    "ST1-23",
                    "ST1-24",
                    "ST1-25",
                    "ST1-26",
                    "ST1-27",
                    "ST2-01",
                    "ST2-02",
                    "ST2-03",
                    "ST2-04",
                    "ST2-05",
                    "ST2-06",
                ]
                .map(String::from)
            )
        );
    }

    #[test]
    fn advance_record_appends_log_and_tape_on_commit() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 10;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-03".into()];
        });
        let (record, proj) = advance_record(
            &registry,
            record_of(cont_of(g)),
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .expect("advance");
        assert!(proj.output.decision.is_none());
        assert_eq!(record.log.len(), 1, "a committing step appends one entry");
        assert_eq!(record.next_seq, 1);
        assert_eq!(record.log[0].seq, 0);
        assert_eq!(
            record.log[0].action,
            Some(Action::PlayFromHand { player: 0, idx: 0 })
        );
        assert_eq!(record.inputs.len(), 1, "the replay tape records the step");
        assert!(matches!(
            record.inputs[0],
            MatchInput::Act(Action::PlayFromHand { player: 0, idx: 0 })
        ));
    }

    /// A Main-phase board where digivolving ST1-07 → ST1-08 pauses on the effect's DP pick:
    /// pre-pause facts (Memory/Digivolved/Drew), then post-answer facts (EffectActivated/
    /// DpChanged) — the canonical multi-push action for the suffix tests.
    fn digivolve_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into(); 10];
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 10];
        });
        crate::edit_players(&mut g, |players| {
            players[0].battle = vec![vanilla(1, "ST1-07", false)];
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-08".into()];
        });
        g
    }

    #[test]
    fn advance_record_streams_each_push_a_disjoint_event_suffix() {
        // Incremental delivery: the pause push carries the facts so far, the commit
        // push ONLY what the answer added — never a replay of what the client already
        // animated — and together they are exactly the action's full event list (which the
        // game-log entry keeps whole). (Revert the suffix logic in advance_record → fails.)
        let registry = reg();
        let (rec, p1) = advance_record(
            &registry,
            record_of(cont_of(digivolve_board())),
            StepOp::Act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        )
        .expect("digivolve pauses on the DP pick");
        assert!(p1.output.decision.is_some());
        let pause_events = p1.output.events.clone();
        assert!(
            pause_events
                .iter()
                .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
            "the pause push must already show the digivolve; got {pause_events:?}"
        );
        assert_eq!(rec.events_delivered, pause_events.len());

        let (rec, p2) = advance_record(&registry, rec, StepOp::Resume(Answer::Iids(vec![1])))
            .expect("answer commits");
        assert!(p2.output.decision.is_none());
        assert!(
            !p2.output
                .events
                .iter()
                .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
            "the commit push must NOT replay the already-delivered digivolve; got {:?}",
            p2.output.events
        );
        assert!(
            p2.output
                .events
                .iter()
                .any(|e| matches!(e, ClientEvent::EffectActivated { .. })),
            "the commit push carries the answer's new facts; got {:?}",
            p2.output.events
        );
        assert_eq!(rec.events_delivered, 0, "commit resets the cursor");

        // The durable game log keeps the WHOLE action in one entry = pause + commit pushes.
        let logged = &rec.log.last().expect("one committed entry").events;
        let mut streamed = pause_events;
        streamed.append(&p2.output.events);
        assert_eq!(
            logged, &streamed,
            "log = exactly the streamed pushes, in order"
        );
    }

    #[test]
    fn suffix_cursor_survives_a_store_round_trip_and_act_resets_it() {
        // Cross-node continuity: the pause push happens on node A, the record (with its
        // non-zero `events_delivered`) round-trips through the store, and node B resumes —
        // the second push must still be the disjoint suffix. Also pins the defensive
        // `Act`-resets-the-cursor branch (a fresh action is a fresh event stream).
        let registry = reg();
        let (rec, p1) = advance_record(
            &registry,
            record_of(cont_of(digivolve_board())),
            StepOp::Act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        )
        .expect("digivolve pauses");
        assert!(rec.events_delivered > 0);
        let json = serde_json::to_string(&rec).expect("record serializes");
        let rec: MatchRecord = serde_json::from_str(&json).expect("record round-trips");
        let (_rec, p2) = advance_record(&registry, rec, StepOp::Resume(Answer::Iids(vec![1])))
            .expect("resume on the restored record commits");
        for ev in &p2.output.events {
            assert!(
                !p1.output.events.contains(ev),
                "restored cursor must not re-deliver {ev:?}"
            );
        }
        // Defensive: a (hypothetical) leftover cursor never truncates a NEW action's stream.
        let mut stale = record_of(cont_of(digivolve_board()));
        stale.events_delivered = 99;
        let (_rec, p3) = advance_record(
            &registry,
            stale,
            StepOp::Act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        )
        .expect("act with a stale cursor");
        assert!(
            p3.output
                .events
                .iter()
                .any(|e| matches!(e, ClientEvent::Digivolved { .. })),
            "Act starts a fresh stream from 0; got {:?}",
            p3.output.events
        );
    }

    #[test]
    fn advance_record_paused_step_records_tape_but_not_log() {
        let registry = reg();
        let (cont, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 0,
                seed: 42,
            },
        )
        .expect("begin");
        let (record, proj) = advance_record(
            &registry,
            record_of(cont),
            StepOp::Resume(Answer::Bool(false)),
        )
        .expect("p0 mulligan");
        assert!(
            proj.output.decision.is_some(),
            "opponent's mulligan still pending"
        );
        assert!(record.log.is_empty(), "a paused step does not log");
        assert_eq!(record.next_seq, 0);
        assert_eq!(record.inputs.len(), 1, "but the tape records it for replay");
    }

    #[test]
    fn advance_record_splits_turn_ending_step_and_routes_delivery() {
        // Delivery math through the real record path: a manual-breeding pass
        // commits the Pass (one entry, its events sliced out) and pauses inside the chained
        // OpenTurn — the push's `in_flight_from` marks where the uncommitted tail starts and
        // the stored cursor counts ONLY the in-flight stream; the breeding answer then
        // commits the OpenTurn entry and resets everything.
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 2];
        });
        let mut rec = record_of(cont_of(g));
        rec.origin.manual_breeding_skip = true;
        let (rec, proj) = advance_record(&registry, rec, StepOp::Act(Action::Pass)).expect("pass");
        assert!(
            proj.output.decision.is_some(),
            "paused at p1's breeding choice"
        );
        assert_eq!(
            rec.log.len(),
            1,
            "the pass committed its entry at the handover"
        );
        assert_eq!(rec.log[0].action, Some(Action::Pass));
        assert_eq!(rec.log[0].actor, 0);
        assert_eq!(proj.output.steps_committed, 1);
        // The delivered list = the pass's events followed by the OpenTurn tail; the boundary
        // equals the entry's event count, and the cursor tracks only the in-flight stream.
        assert_eq!(proj.output.in_flight_from, rec.log[0].events.len());
        let tail = proj.output.events.len() - proj.output.in_flight_from;
        assert_eq!(
            rec.events_delivered, tail,
            "cursor counts the OpenTurn stream only"
        );
        assert!(
            tail > 0,
            "the opening delivered facts (unsuspend trigger / draw) before the pause"
        );
        // Answering the breeding choice commits the OpenTurn step itself.
        let (rec, proj) =
            advance_record(&registry, rec, StepOp::Resume(Answer::Number(0))).expect("answer");
        assert!(proj.output.decision.is_none());
        assert_eq!(rec.log.len(), 2);
        assert_eq!(rec.log[1].action, Some(Action::OpenTurn));
        assert_eq!(
            rec.log[1].actor, 1,
            "the opening credits the opened turn's player"
        );
        assert_eq!(rec.events_delivered, 0, "commit resets the cursor");
        assert_eq!(
            proj.output.in_flight_from,
            proj.output.events.len(),
            "nothing in flight after the commit"
        );
    }

    #[test]
    fn advance_record_double_commit_without_breeding_pause() {
        // With no manual breeding pause (engine-default flag), a pass commits BOTH its own
        // entry and the chained OpenTurn in ONE step: two entries, cursor reset, nothing in
        // flight. This is the steps_committed=2 shape the replay materializer must also
        // handle frame-for-frame.
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 2];
        });
        let rec = record_of(cont_of(g));
        let (rec, proj) = advance_record(&registry, rec, StepOp::Act(Action::Pass)).expect("pass");
        assert!(
            proj.output.decision.is_none(),
            "no breeding pause in default mode"
        );
        assert_eq!(proj.output.steps_committed, 2);
        assert_eq!(rec.log.len(), 2);
        assert_eq!(rec.log[0].action, Some(Action::Pass));
        assert_eq!(rec.log[1].action, Some(Action::OpenTurn));
        assert_eq!(rec.events_delivered, 0, "commit resets the cursor");
        assert_eq!(
            proj.output.in_flight_from,
            proj.output.events.len(),
            "nothing in flight"
        );
        // The two entries partition the delivered list exactly.
        assert_eq!(
            rec.log[0].events.len() + rec.log[1].events.len(),
            proj.output.events.len()
        );
    }

    #[test]
    fn opening_attributes_to_first_player() {
        let registry = reg();
        let (c, _) = run_engine(
            &registry,
            EngineInput::Begin {
                d0: deck(),
                d1: deck(),
                first: 1,
                seed: 42,
            },
        )
        .expect("begin");
        let (c, _) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("first player's mulligan");
        let (before, c2) = run_engine(
            &registry,
            EngineInput::step(c, StepOp::Resume(Answer::Bool(false))),
        )
        .expect("opponent's mulligan");
        assert!(c2.decision.is_some(), "paused at the breeding choice");
        // The set-up commit rides the mulligans' end — attributed to the FIRST
        // player (the built board's turn), not the pregame placeholder.
        assert_eq!(c2.completed.len(), 1);
        assert_eq!(c2.completed[0].action, None);
        assert_eq!(
            c2.completed[0].actor, 1,
            "opening attributed to the first player, not the placeholder"
        );
        let op = StepOp::Resume(Answer::Number(0));
        let (after, core) = run_engine(&registry, EngineInput::step(before.clone(), op.clone()))
            .expect("breeding → Main");
        let _ = after;
        assert!(core.decision.is_none());
        assert_eq!(core.completed.len(), 1);
        assert_eq!(core.completed[0].action, Some(Action::OpenTurn));
        assert_eq!(core.completed[0].actor, 1, "the opening turn's player");
    }

    // ── : the board stream ───────────────────────────────────────────

    /// A board with p0's attacker facing a p1 Digimon it will destroy, plus a distinctive card
    /// in p1's hand that p0 must never learn about.
    fn attack_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        g.turn_count = 1;
        crate::edit_players(&mut g, |players| {
            players[0].battle = vec![vanilla(1, "ST1-06", false)];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle = vec![vanilla(2, "ST1-02", true)];
        });
        // A number that appears NOWHERE else in this game — see the leak test below.
        crate::edit_players(&mut g, |players| {
            players[1].hand = vec!["ST1-16".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-02".into()];
        });
        g
    }

    /// Rebuild the board a delta describes: the push's authoritative `view` with the patch on
    /// top — exactly what the client does.
    fn rebuilt(view: &PlayerView, delta: &BoardDelta) -> serde_json::Value {
        let mut board = serde_json::to_value(view).expect("view serializes");
        crate::board_delta::apply(&mut board, &delta.patch);
        board
    }

    #[test]
    fn an_attack_delivers_the_board_it_passed_through_not_only_the_outcome() {
        let registry = reg();
        let (rec, proj) = advance_record(
            &registry,
            record_of(cont_of(attack_board())),
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Digimon(2),
            }),
        )
        .expect("the attack resolves");

        let seat = 0usize;
        let deltas = &proj.views[seat].deltas;
        assert!(
            !deltas.is_empty(),
            "an attack settles more than once — the boards between are the whole point"
        );
        // The outcome: the defender is gone from the final board.
        assert!(
            proj.views[seat].view.players[1].battle.is_empty(),
            "the defender should be destroyed by the end of the push"
        );
        // The board the player passes THROUGH still has it standing (§11-2 declaration settles
        // before the battle does), which is the state the attack animation is drawn on.
        let first = rebuilt(&proj.views[seat].view, &deltas[0]);
        let defenders = first["players"][1]["battle"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0);
        assert_eq!(
            defenders, 1,
            "the first intermediate board is the declaration, before the battle resolved"
        );
        // Every delta must reproduce a board the SERVER hashed — that is the client's proof.
        for d in deltas {
            assert_eq!(
                crate::board_delta::board_hash(&rebuilt(&proj.views[seat].view, d)),
                d.board_hash,
                "delta seq {} did not rebuild the board the server projected",
                d.seq
            );
            assert_eq!(d.base_seq, proj.output.board_seq, "deltas patch `view`");
            assert!(
                d.seq < proj.output.board_seq,
                "an intermediate precedes `view`"
            );
        }
        assert_eq!(rec.board_seq, proj.output.board_seq);
    }

    /// The leak boundary: diffs and hashes are computed on the ALREADY-MASKED per-seat view, so
    /// the shape of a patch can never carry hidden information. Diffing unmasked boards would
    /// pass every functional test and still put the opponent's hand on the wire.
    #[test]
    fn the_board_stream_is_masked_before_it_is_diffed() {
        let registry = reg();
        let (_rec, proj) = advance_record(
            &registry,
            record_of(cont_of(attack_board())),
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Digimon(2),
            }),
        )
        .expect("the attack resolves");

        let opponent_hand_card = "ST1-16";
        let p0 = serde_json::to_string(&proj.views[0].deltas).expect("serialize");
        assert!(
            !p0.contains(opponent_hand_card),
            "p0's board stream named a card in p1's hand: {p0}"
        );
        // Teeth: the same card IS in p1's own stream, so the assertion above is not passing
        // merely because the stream is empty or the card never moved.
        let p1 = serde_json::to_string(&proj.views[1]).expect("serialize");
        assert!(
            p1.contains(opponent_hand_card),
            "p1 should see its own hand — otherwise the leak test proves nothing"
        );
    }

    #[test]
    fn the_board_cursor_chains_across_pushes_and_a_read_re_bases() {
        let registry = reg();
        let (rec, first) = advance_record(
            &registry,
            record_of(cont_of(attack_board())),
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Digimon(2),
            }),
        )
        .expect("attack");
        assert_eq!(first.output.board_base_seq, 0, "the first push starts at 0");
        assert!(first.output.board_seq > 0);

        let before = rec.board_seq;
        let (_rec2, second) =
            advance_record(&registry, rec, StepOp::Act(Action::Pass)).expect("pass the turn");
        assert_eq!(
            second.output.board_base_seq, before,
            "a push claims the board the client is holding as its base"
        );
        assert!(second.output.board_seq > before, "the cursor advances");

        // A read is a snapshot: it re-bases the client instead of continuing from it.
        let (_c, mut read) = run_step(
            &registry,
            EngineInput::step(cont_of(attack_board()), StepOp::Read),
        )
        .expect("read");
        read.as_snapshot(before);
        assert_eq!(read.output.board_base_seq, 0, "a snapshot claims no base");
        assert_eq!(read.output.board_seq, before);
        assert!(
            read.views[0].deltas.is_empty(),
            "a read has nothing to animate"
        );
    }

    /// A multi-answer action delivers its events as a suffix; its boards must follow
    /// the same rule, or answering a pick re-plays every board the pause already streamed.
    #[test]
    fn an_answered_pause_does_not_redeliver_boards_already_streamed() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        g.turn_count = 1;
        // ST6-03's inherited [When Attacking] "draw 1, then trash 1" pauses on a choice, so
        // the action spans two pushes (see `non_chooser_seat_excluded_from_decision_option_cards`).
        crate::edit_players(&mut g, |players| {
            players[0].battle = vec![Instance::new(
                1,
                vec!["ST6-03".to_string(), "ST1-04".to_string()],
            )];
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["ST1-05".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["ST1-03".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec!["ST1-02".into()];
        });
        let (rec, paused) = advance_record(
            &registry,
            record_of(cont_of(g)),
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Player,
            }),
        )
        .expect("attack");
        let Some(decision) = paused.output.decision.clone() else {
            panic!("expected a pending decision to split the action across two pushes");
        };
        let delivered_events = paused.output.events.len();
        assert!(delivered_events > 0, "the pause streamed its events so far");

        let answer = match &decision.kind {
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            other => panic!("unexpected decision kind: {other:?}"),
        };
        let (_rec2, resumed) =
            advance_record(&registry, rec, StepOp::Resume(answer)).expect("resume");
        for d in &resumed.views[0].deltas {
            assert!(
                d.events_len > 0,
                "a re-delivered board would index into events this push did not send"
            );
            assert!(
                d.events_len <= resumed.output.events.len(),
                "a board must not claim more events than the push delivered"
            );
        }
    }

    // ── : the final settle point vs the committed board ──────────────

    /// Positive: a run can keep resolving past its last settle point — a pass chains
    /// `OpenTurn`, whose last frame is the post-draw board (walking on to Main emits no event
    /// and marks no frame). That board is a REAL intermediate the player never otherwise sees;
    /// the push must deliver it. The old unconditional `kept - 1` crop dropped it on the
    /// falsified assumption that a committed run's last frame IS the committed board.
    #[test]
    fn a_push_keeps_the_final_settle_point_the_run_resolved_past() {
        let registry = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["ST1-03".into(); 2];
        });
        let (_rec, proj) =
            advance_record(&registry, record_of(cont_of(g)), StepOp::Act(Action::Pass))
                .expect("pass");
        assert!(
            proj.output.decision.is_none(),
            "precondition: one push commits both the pass and the chained opening"
        );
        let seat = 0usize;
        let last = proj.views[seat]
            .deltas
            .last()
            .expect("the push carries boards");
        assert_eq!(
            last.events_len,
            proj.output.events.len(),
            "the final settle point lands after the push's last event"
        );
        // It is a REAL intermediate board, not the final board re-sent: rebuilt, it differs
        // from `view` (the game was still at the Draw phase there).
        let final_board = serde_json::to_value(&proj.views[seat].view).expect("serialize");
        assert_ne!(
            crate::board_delta::board_hash(&rebuilt(&proj.views[seat].view, last)),
            crate::board_delta::board_hash(&final_board),
            "the kept frame must show a board the push's own board does not"
        );
    }

    /// Reverse: an attack settles exactly at its end (the post-battle sweep), so its
    /// last frame IS the committed board — modulo the in-flight attack bookkeeping no view
    /// projects (`Game::board_equals`) — and is still dropped: the fix must not start
    /// re-sending the push's own board as a do-nothing patch on itself.
    #[test]
    fn a_push_still_drops_a_final_frame_that_is_the_committed_board() {
        let registry = reg();
        let (_rec, proj) = advance_record(
            &registry,
            record_of(cont_of(attack_board())),
            StepOp::Act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Digimon(2),
            }),
        )
        .expect("attack");
        assert!(
            proj.output.decision.is_none(),
            "precondition: the attack resolves in a single committed push"
        );
        let seat = 0usize;
        let deltas = &proj.views[seat].deltas;
        // The legacy count: declaration + battle. The final settle point is the
        // committed board and stays dropped.
        assert_eq!(
            deltas.len(),
            2,
            "an attack's delta count must not grow — its final settle IS the committed board"
        );
        let final_board = serde_json::to_value(&proj.views[seat].view).expect("serialize");
        let final_hash = crate::board_delta::board_hash(&final_board);
        for d in deltas {
            assert_ne!(
                crate::board_delta::board_hash(&rebuilt(&proj.views[seat].view, d)),
                final_hash,
                "no delta may re-send the board the push already carries in full"
            );
        }
    }

    /// Backlog (3-lens L2): the deepest composition — an action PAUSES for an answer,
    /// and the RESUME push itself chains multiple commits (the resumed digivolve commits at the
    /// memory handover, then the chained `OpenTurn` commits too). The fix's induction says the
    /// per-commit verdict and the flat-coordinate monotonicity are commit-count independent;
    /// this pins that induction end to end through `advance_record`.
    #[test]
    fn a_resume_push_that_chains_commits_keeps_the_final_settle_point() {
        let registry = reg();
        let mut g = digivolve_board();
        // Paying the digivolve cost (3) crosses memory to the opponent, so the RESUMED action
        // ends the turn and chains the opponent's `OpenTurn` into the same push.
        g.memory = 2;
        let act = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        let (rec, first) = advance_record(&registry, record_of(cont_of(g)), StepOp::Act(act))
            .expect("digivolve pauses on the DP pick");
        assert!(
            first.output.decision.is_some(),
            "precondition: the action pauses mid-run, before anything commits"
        );
        assert_eq!(first.output.steps_committed, 0);
        let streamed = rec.events_delivered;
        assert!(streamed > 0, "the pause push streamed the pre-pause facts");

        // The engine's own per-commit verdicts for this resume, read through the same pub
        // restore/resume path `run_step` drives: the non-final commit settled exactly at the
        // §6-6 handover (its last frame IS its board — the `commit_board` invariant), while
        // the final `OpenTurn` resolved past its last settle point (Draw → Main marks no
        // frame). The chain must not blur the two verdicts into one.
        let mut engine = Engine::restore(rec.cont.clone(), &registry);
        engine.resume(Answer::Iids(vec![1]));
        let commits = engine.completed_steps();
        assert_eq!(
            commits.iter().map(|c| c.action.clone()).collect::<Vec<_>>(),
            vec![
                Some(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
                Some(Action::OpenTurn),
            ],
            "the resume chains two commits"
        );
        assert!(
            commits.iter().all(|c| !c.frames.is_empty()),
            "both commits settled at least once, so both verdicts are non-vacuous"
        );
        assert_eq!(
            commits
                .iter()
                .map(|c| c.final_frame_is_committed)
                .collect::<Vec<_>>(),
            vec![true, false],
            "per-commit verdicts stay distinct: the handover commit ends ON its board, the opening resolves past its settle"
        );

        let (rec, second) = advance_record(&registry, rec, StepOp::Resume(Answer::Iids(vec![1])))
            .expect("the answer commits the digivolve and the chained opening");
        assert!(second.output.decision.is_none());
        assert_eq!(
            second.output.steps_committed, 2,
            "the resume push itself chains two commits"
        );
        assert_eq!(rec.log.len(), 2);
        assert_eq!(rec.log[1].action, Some(Action::OpenTurn));
        assert!(
            !second.final_frame_is_committed,
            "the projection carries the FINAL commit's verdict"
        );

        let seat = 0usize;
        let deltas = &second.views[seat].deltas;
        // The final settle point (the post-draw board) survives the drop logic, at the very
        // last event boundary of the push — the shape the unconditional `kept - 1` crop lost.
        let last = deltas.last().expect("the resume push carries boards");
        assert_eq!(
            last.events_len,
            second.output.events.len(),
            "the kept frame is the final commit's last settle point"
        );
        // The handover board — the non-final commit's own board — is walked through too, at
        // that commit's last event boundary (rebased past what the pause already streamed).
        assert!(
            deltas
                .iter()
                .any(|d| d.events_len == rec.log[0].events.len() - streamed),
            "the walk steps through the non-final commit's boundary board"
        );
        // And none of them re-sends the push's own board as a do-nothing patch.
        let final_board = serde_json::to_value(&second.views[seat].view).expect("serialize");
        let final_hash = crate::board_delta::board_hash(&final_board);
        for d in deltas {
            assert_ne!(
                crate::board_delta::board_hash(&rebuilt(&second.views[seat].view, d)),
                final_hash,
                "no delta may re-send the board the push already carries in full"
            );
        }
        // Flat-coordinate monotonicity across the whole two-push walk: rebased into one
        // numbering, every board lands at or after the previous one — so the base filter and
        // the final-frame drop can never misfire onto an earlier commit's frame.
        let mut walk: Vec<usize> = first.views[seat]
            .deltas
            .iter()
            .map(|d| d.events_len)
            .collect();
        walk.push(streamed); // the pause push's own board (the mid-action preview)
        walk.extend(deltas.iter().map(|d| streamed + d.events_len));
        walk.push(streamed + second.output.events.len()); // the push's own (committed) board
        assert!(
            walk.windows(2).all(|w| w[0] <= w[1]),
            "the walk's event coordinates must be monotone: {walk:?}"
        );
    }

    #[test]
    fn rb_and_p_prints_share_the_deck_cap_but_remain_supported_distinct_prints() {
        let registry = engine_core::card_registry();
        for (rb, p) in [
            ("RB1-004", "P-009"),
            ("RB1-006", "P-058"),
            ("RB1-007", "P-010"),
        ] {
            for rb_count in 0..=5 {
                let mut deck = main_deck_of(p, 5 - rb_count);
                deck.main = std::iter::repeat_n(p.to_owned(), 5 - rb_count)
                    .chain(std::iter::repeat_n(rb.to_owned(), rb_count))
                    .chain((5..50).map(|i| format!("FILLER-{i:03}")))
                    .collect();
                let violation = construction_violation(&registry, &deck).unwrap();
                assert!(
                    violation.contains(p) && violation.contains("5 times"),
                    "{violation}"
                );
                if rb_count > 0 {
                    assert!(violation.contains(rb), "{violation}");
                }
                deck.main.remove(0);
                deck.main.push("FILLER-050".into());
                assert_eq!(construction_violation(&registry, &deck), None);
            }
            let supported = Deck {
                main: vec![rb.into(), p.into()],
                eggs: Vec::new(),
            };
            assert!(unsupported_cards(&registry, &[&supported]).is_empty());
        }
    }

    #[test]
    fn alias_numbers_cannot_bypass_banned_limited_or_pair_policies() {
        // Synthetic policy interaction: none of the three RB/P pairs is currently restricted.
        static ALIAS: engine_core::CardDef = engine_core::CardDef {
            number: "T-POLICY-ALIAS",
            also_card_numbers: &["BT5-109", "ST2-13", "EX2-007"],
            ..engine_core::CardDef::EMPTY
        };
        let registry = Registry::new(vec![&ALIAS]);
        let counts = registry.rule_number_counts([ALIAS.number, ALIAS.number, "EX7-064"]);
        let violations = restriction::check_counts(&counts);
        assert!(violations.iter().any(|v| matches!(v, restriction::Violation::Banned { number, count: 2 } if number == "BT5-109")));
        assert!(violations.iter().any(|v| matches!(v, restriction::Violation::OverLimit { number, count: 2, .. } if number == "ST2-13")));
        assert!(
            violations
                .iter()
                .any(|v| matches!(v, restriction::Violation::BannedPair { .. }))
        );
    }

    // ── : the Deck-copy Rule ────────────────────────────────────────────────────
    // Six implemented numbers print `(Rule) You can include up to 50 copies of cards with this
    // card's card number in your deck.` (§2-3-4-6: the deck-building copy limit BECOMES 50):
    // BT6-085 Eosmon, BT11-061 Vemmon, BT22-079 Eater (Species Form), EX2-046 ADR-02 Searcher,
    // EX9-048 Eyesmon: Scatter Mode, EX11-027 Maquinamon. this gate capped EVERY
    // number at 4, so a legal 5x-Eosmon deck could not start a match on either path (online
    // `service::validate_deck`, hot-seat `api` create).
    //
    // The list below is the ONE place these tests spell the pool out; the source of truth is the
    // card files, kept in step by `engine_core::cards::guard`'s
    // `a_card_printing_the_deck_copy_rule_declares_its_cap` (a card whose header quotes the rule
    // must declare the cap). triage 3: the first pass only found three of the six,
    // because it worked from the official 2026-04-17 effect-to-`(Rule)` conversion list and the
    // other three were PRINTED with `(Rule)`.
    const DECK_COPY_RULE_NUMBERS: [&str; 6] = [
        "BT6-085", "BT11-061", "BT22-079", "EX2-046", "EX9-048", "EX11-027",
    ];

    /// A 50-card main deck: `copies` of `number`, padded to 50 with distinct filler numbers the
    /// registry does not know (one copy each, so the filler can never trip a copy cap itself).
    fn main_deck_of(number: &str, copies: usize) -> Deck {
        let mut main = vec![number.to_string(); copies];
        main.extend((copies..50).map(|i| format!("FILLER-{i:03}")));
        Deck {
            main,
            eggs: Vec::new(),
        }
    }

    /// The exemption is real: 5 copies pass, and so does a main deck that is nothing BUT the
    /// exempt number (the printed 50 is exactly the legal main-deck size). Revert `copy_limit`
    /// to a flat 4 and both asserts fail.
    #[test]
    fn deck_copy_rule_admits_more_than_four_copies() {
        for number in DECK_COPY_RULE_NUMBERS {
            assert_eq!(
                construction_violation(&reg(), &main_deck_of(number, 5)),
                None,
                "{number} prints the 50-copy rule: 5 copies is legal"
            );
            assert_eq!(
                construction_violation(&reg(), &main_deck_of(number, 50)),
                None,
                "{number} prints the 50-copy rule: a whole deck of it is legal"
            );
        }
    }

    /// The exemption does NOT leak: an ordinary card, and a number the registry has never heard
    /// of, both stay at the §1-4-1-2 default of 4 (the unknown case matters because `api`'s
    /// hot-seat gate runs this BEFORE `unsupported_cards`).
    #[test]
    fn an_ordinary_card_is_still_capped_at_four() {
        for number in ["ST1-03", "NOPE-999"] {
            assert_eq!(
                construction_violation(&reg(), &main_deck_of(number, 4)),
                None
            );
            let violation = construction_violation(&reg(), &main_deck_of(number, 5))
                .unwrap_or_else(|| panic!("{number} at 5 copies must be refused"));
            assert!(
                violation.contains(number) && violation.contains("up to 4 copies"),
                "names the offender and its cap: {violation}"
            );
        }
    }

    /// Boundary 1 — the printed cap is transcribed LITERALLY as 50, not as "no limit".
    /// 51 copies is unobservable through this gate (the §1-4-1-2 exactly-50 size check fires
    /// first), so the claim lives in the number itself; a later rules change to the deck size
    /// would then find a faithful cap here rather than an unbounded one.
    #[test]
    fn the_printed_cap_is_the_literal_fifty() {
        let registry = reg();
        for number in DECK_COPY_RULE_NUMBERS {
            let def = registry.get(number).expect("card is implemented");
            assert_eq!(def.deck_copy_limit, Some(50), "{number}");
        }
    }

    /// Boundary 2 — widening the main-deck cap left the Digi-Egg pile's own §1-4-1-3
    /// default of 4 exactly where it was. ST1-01 Koromon is a REAL Digi-Egg card, so this is a
    /// legal egg deck to begin with: 4 copies pass, the 5th is refused and the message names the
    /// offender and its cap.
    ///
    /// [`copy_limit`] is deliberately PILE-AGNOSTIC (§1-4-1-3 carries the SAME "unless a rule lets
    /// you include more" escape as §1-4-1-2, so scoping the exemption to the main deck would
    /// assert a limit the rulebook does not state) — but that choice is unobservable and is
    /// recorded as a comment, NOT as an assertion: none of [`DECK_COPY_RULE_NUMBERS`] is a
    /// Digi-Egg card, and [`pile_violation`] refuses a non-Digi-Egg card in the
    /// Digi-Egg pile (§2-2-6) before any count is taken. triage 3 removed the old
    /// `5x BT6-085 as a whole egg deck => None` assert for exactly this reason: pinning a
    /// rules-illegal board as GREEN would have turned red the day §2-2-6 was enforced — which is
    /// now — and would have coached the next reader into keeping the hole open.
    #[test]
    fn the_digi_egg_pile_keeps_its_default_cap_of_four() {
        let filler: Vec<String> = (0..50).map(|i| format!("FILLER-{i:03}")).collect();
        let eggs_of = |number: &str, copies: usize| Deck {
            main: filler.clone(),
            eggs: vec![number.to_string(); copies],
        };
        let egg = "ST1-01"; // Koromon — CardType::DigiEgg, so the pile itself is legal.
        assert_eq!(construction_violation(&reg(), &eggs_of(egg, 4)), None);
        let violation = construction_violation(&reg(), &eggs_of(egg, 5))
            .expect("a Digi-Egg card is still capped at 4 in the Digi-Egg deck");
        assert!(
            violation.contains(egg) && violation.contains("up to 4 copies"),
            "{violation}"
        );
    }

    /// §2-2-3…2-2-6: the top-edge label decides the pile, and the gate now asks.
    /// ST1-01 Koromon is a `DIGI-EGG` card and ST1-03 Agumon is a `DIGIMON` card, so each in the
    /// other's pile is refused with a message naming it. Both sizes and every copy count here are
    /// legal, so nothing but the category check can be producing the refusal.
    #[test]
    fn a_card_may_only_build_the_pile_its_label_names() {
        let filler: Vec<String> = (0..46).map(|i| format!("FILLER-{i:03}")).collect();
        let sorted_right = Deck {
            main: [vec!["ST1-03".to_string(); 4], filler.clone()].concat(),
            eggs: vec!["ST1-01".to_string(); 4],
        };
        let egg_in_the_main_deck = Deck {
            main: [vec!["ST1-01".to_string(); 4], filler.clone()].concat(),
            eggs: vec!["ST1-01".to_string(); 4],
        };
        let violation = construction_violation(&reg(), &egg_in_the_main_deck)
            .expect("a Digi-Egg card cannot build the main deck (§2-2-6)");
        assert!(
            violation.contains("ST1-01") && violation.contains("Digi-Egg deck"),
            "{violation}"
        );
        let digimon_in_the_egg_pile = Deck {
            main: [vec!["ST1-03".to_string(); 4], filler].concat(),
            eggs: vec!["ST1-03".to_string(); 4],
        };
        let violation = construction_violation(&reg(), &digimon_in_the_egg_pile)
            .expect("a Digimon card cannot build the Digi-Egg deck (§2-2-6)");
        assert!(
            violation.contains("ST1-03") && violation.contains("Digi-Egg deck"),
            "{violation}"
        );
        // …and the correctly sorted deck of those same two cards still passes, so the check is
        // reading the category rather than refusing whatever it is shown.
        assert_eq!(construction_violation(&reg(), &sorted_right), None);
    }

    /// The category check SKIPS numbers the registry does not know — it has no printed label to
    /// read, so refusing would be a guess, and `unsupported_cards` refuses the deck for it a moment
    /// later anyway. This is what keeps `api`'s construction-gate tests (which build decks out of
    /// `X-000` / `E-000` placeholders) measuring the SIZE rule they were written for.
    #[test]
    fn an_unknown_card_number_has_no_pile_to_be_wrong_about() {
        let placeholders = Deck {
            main: (0..50).map(|i| format!("X-{i:03}")).collect(),
            eggs: (0..5).map(|i| format!("E-{i:03}")).collect(),
        };
        assert_eq!(construction_violation(&reg(), &placeholders), None);
    }

    // ── An abandoned step is recoverable ─────────────────────────────────────

    fn fault_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-LMPLAIN".into(); 40];
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-LMFAULT".into(), "T-LMPLAIN".into()];
        });
        g
    }

    /// The abandoned step comes back as a RECORD, not only as an error: the engine dropped the
    /// action and its answers, and that recovery is what the caller has to store.
    ///
    /// REVERT-PROOF: return `Err(StepError::Faulted(..))` from `run_step_with` before the
    /// snapshot and this cannot compile its first assertion — there is no record to inspect.
    #[test]
    fn an_abandoned_step_hands_back_the_board_without_the_action() {
        let reg = Registry::new(vec![&CHAIN_FAULT, &CHAIN_PLAIN]);
        let before = fault_board();
        let (rec, proj) = advance_record(
            &reg,
            record_of(cont_of(before.clone())),
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .expect("an abandoned step is projected, not raised");
        assert!(proj.fault.is_some(), "the fault is reported");
        assert!(
            rec.cont.in_flight.is_none() && rec.cont.answers.is_empty(),
            "the abandoned action is gone from the continuation"
        );
        assert_eq!(
            rec.cont.committed.players[0].hand, before.players[0].hand,
            "nothing the chain did committed"
        );
        assert!(
            rec.log.is_empty(),
            "nothing committed, so nothing is logged"
        );
        assert!(
            rec.inputs.is_empty(),
            "the input stays off the tape — a replay that re-fed it would abandon again"
        );
    }

    /// The point of storing that recovery: the same player can act again. With the pre-step
    /// record kept instead, the continuation still carried the overflowing action and every
    /// later request re-ran it into the same fault.
    ///
    /// REVERT-PROOF: feed the SECOND step `record_of(cont_of(before))` (the pre-fault record)
    /// instead of `rec` and it faults again.
    #[test]
    fn a_player_can_act_again_after_an_abandoned_step() {
        let reg = Registry::new(vec![&CHAIN_FAULT, &CHAIN_PLAIN]);
        let (rec, _) = advance_record(
            &reg,
            record_of(cont_of(fault_board())),
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 0 }),
        )
        .expect("abandoned");
        // The OTHER hand card — a plain Digimon with no effects at all.
        let (rec2, proj2) = advance_record(
            &reg,
            rec,
            StepOp::Act(Action::PlayFromHand { player: 0, idx: 1 }),
        )
        .expect("the next action steps");
        assert!(proj2.fault.is_none(), "the next action resolves");
        assert_eq!(
            rec2.cont.committed.players[0].battle.len(),
            1,
            "it really played"
        );
        assert_eq!(
            rec2.cont.committed.players[0].hand.len(),
            1,
            "and left the hand"
        );
    }

    /// A step can be abandoned AFTER committing something. A turn-ending action commits, the
    /// engine chains the system `OpenTurn`, and a `[Start of Your Turn]` box overflows in there:
    /// `Engine::fail` drops only the IN-FLIGHT run, so the pass stays on the board. The log and
    /// the tape must keep it too — without the tape input a replay re-run is one action short of
    /// the log (`ReplayError::Diverged`), and without the log entry the match's own history is
    /// missing the action the board plainly took.
    ///
    /// REVERT-PROOF: drop the `&& proj.output.completed.is_empty()` guard on `advance_record`'s
    /// fault exit and the log/tape assertions read empty.
    #[test]
    fn an_abandoned_step_keeps_what_it_committed_before_faulting() {
        let reg = Registry::new(vec![&CHAIN_FAULT_ON_TURN, &CHAIN_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        // The seat about to RECEIVE the turn holds the overflowing box, with deck enough for the
        // chain to keep drawing until it reaches the bound.
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-LMPLAIN".into(); 200];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(vanilla(7, "T-LMTURNFAULT", false));
        });
        let start = record_of(cont_of(g));
        let (rec, proj) = advance_record(&reg, start.clone(), StepOp::Act(Action::Pass))
            .expect("an abandoned step is projected, not raised");
        assert!(proj.fault.is_some(), "the chained opening faulted");
        assert_eq!(
            rec.cont.committed.turn, 1,
            "precondition: the pass itself committed before the fault"
        );
        assert_eq!(
            rec.log.iter().map(|e| e.action.clone()).collect::<Vec<_>>(),
            vec![Some(Action::Pass)],
            "the committed action keeps its log entry"
        );
        assert!(
            matches!(rec.inputs.as_slice(), [MatchInput::Act(Action::Pass)]),
            "and its tape input"
        );
        assert_eq!(
            proj.output.steps_committed, 1,
            "the push reports the commit, so a delivery layer can still send it"
        );

        // What `materialize_replay` verifies, minus the deck-code `Begin` a synthetic card cannot
        // have: re-feeding the tape from the same starting record reproduces the log entry for
        // entry. A tape missing the input yields fewer frames than log entries — `Diverged`.
        let mut work = start;
        for input in &rec.inputs {
            let op = match input {
                MatchInput::Act(a) => StepOp::Act(a.clone()),
                MatchInput::Resume(a) => StepOp::Resume(a.clone()),
            };
            work = advance_record(&reg, work, op).expect("the tape re-runs").0;
        }
        assert_eq!(
            work.log.len(),
            rec.log.len(),
            "the tape re-run reproduces the log"
        );
    }
}
