//! [`BotSim`] — the budgeted engine-stepping harness the search explores with.
//!
//! Every explored node funnels through the single [`BotSim::run`] choke point, which debits
//! the replay budget before touching the engine — so "total engine replays ≤ budget" is a
//! structural guarantee (the search has no loop that can bypass it), which is what keeps
//! this crate clear of the unbounded-drive bug class.
//!
//! A node's state is a [`Continuation`]; expanding one edge is exactly one
//! `Engine::restore` replay. The search never holds a live `Engine` across resumes: an
//! invalid answer would stay lodged in `answers` and stall it forever — clone-per-edge
//! throws the poisoned continuation away with the branch.

use std::time::Instant;

use engine_core::{
    Action, Answer, Continuation, Decision, Engine, Pid, Registry, legal_actions, player_view,
};

use crate::evaluation::evaluate;

/// One explored edge: take a top-level action, or answer the pending decision.
pub(crate) enum SimEdge {
    Act(Action),
    Answer(Answer),
}

/// How a reached state continues — the same chooser semantics as api's drive loop.
pub(crate) enum NodeKind {
    /// Paused on a decision. `chooser == me` maximises; the opponent (block / counter
    /// windows inside the bot's own turn) minimises. Boxed: a `Decision` is ~280 bytes and
    /// would dominate every node (clippy::large_enum_variant).
    Decision(Box<Decision>),
    /// Committed and still the bot's turn: expand its legal actions.
    MyAct(Vec<Action>),
    /// Game over, or the turn passed to the opponent (Level 1 does not search there).
    Leaf,
}

pub(crate) struct SimNode {
    pub cont: Continuation,
    pub kind: NodeKind,
    /// The masked-view evaluation of this state — the leaf value, and the frontier
    /// fallback when the budget dies before the node can be expanded.
    pub score: i32,
}

pub(crate) struct BotSim<'r> {
    pub registry: &'r Registry,
    pub me: Pid,
    budget: u32,
    initial: u32,
    /// Wall-clock stop, or `None` for a purely budget-bounded search. The replay budget
    /// bounds WORK, which only bounds latency if a replay costs what it cost when the
    /// constant was calibrated — on a real board it costs far more, so a budget the spec
    /// sized at ~1.6s can run for ten seconds. Production sets this; tests leave it `None`
    /// so their results stay bit-deterministic instead of depending on the host's speed.
    deadline: Option<Instant>,
}

impl<'r> BotSim<'r> {
    pub fn new(registry: &'r Registry, me: Pid, budget: u32, deadline: Option<Instant>) -> Self {
        BotSim {
            registry,
            me,
            budget,
            initial: budget,
            deadline,
        }
    }

    /// Replays consumed so far — charged against the drive-wide budget by the caller.
    pub fn used(&self) -> u32 {
        self.initial.saturating_sub(self.budget)
    }

    /// Restore-and-classify `cont` as a node (one replay). Used for the Answer-mode root,
    /// where the consistency gate needs the re-derived decision.
    pub fn read(&mut self, cont: Continuation) -> Option<SimNode> {
        self.run(cont)
    }

    /// Expand one edge out of `cont` (one replay). `None` = budget exhausted; the caller
    /// treats the frontier as a leaf.
    pub fn step(&mut self, cont: &Continuation, edge: SimEdge) -> Option<SimNode> {
        let mut c = cont.clone();
        match edge {
            SimEdge::Act(a) => {
                c.in_flight = Some(a);
                c.answers.clear();
            }
            SimEdge::Answer(a) => c.answers.push(a),
        }
        self.run(c)
    }

    /// The single budget choke point — every explored node passes through here once.
    fn run(&mut self, cont: Continuation) -> Option<SimNode> {
        if self.budget == 0 {
            return None;
        }
        // Out of time reads exactly like out of budget: the frontier freezes at this node and
        // the caller values it as a leaf. Checked HERE and nowhere else for the same reason the
        // budget is — this is the one path every replay takes, so "the drive stops within the
        // limit" is structural rather than a promise each call site has to keep.
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            return None;
        }
        self.budget -= 1;
        // Search replays are read-only probes: nobody consumes intermediate-board frames,
        // so skip their capture cost (identical resolution either way).
        let engine = Engine::restore_without_frames(cont, self.registry);
        // `game()` is the mid-action preview while paused — the freshest board to score.
        let view = player_view(engine.game(), self.me, self.registry).ok()?;
        let score = evaluate(&view, self.me);
        let kind = if engine.game().result.is_some() {
            NodeKind::Leaf
        } else if let Some(d) = engine.decision() {
            NodeKind::Decision(Box::new(d.clone()))
        } else if engine.committed().turn != self.me {
            NodeKind::Leaf
        } else {
            NodeKind::MyAct(legal_actions(engine.committed(), self.registry).ok()?)
        };
        Some(SimNode {
            cont: engine.snapshot(),
            kind,
            score,
        })
    }
}
