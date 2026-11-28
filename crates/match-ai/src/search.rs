//! [`SearchBot`] (hard) — Level-1 lookahead.
//!
//! Clones the engine, **determinizes** the hidden zones (see `determinize` — the fairness
//! foundation), then runs a depth-limited own-turn DFS: the bot's choices maximise, the
//! opponent's in-turn choices (block, counter windows) minimise, and leaves score with the
//! shared [`evaluate`](crate::evaluate). Combos *emerge* from simulation — the bot never
//! memorises cards. The opponent's own turn is not searched (Level 3 / ISMCTS territory).
//!
//! **Level 2 (expert)**: the same search sampled over [`SearchBot::samples`] independent
//! determinized worlds, aggregating each candidate's value across worlds (average via
//! cross-multiplied compares — no floats). One world treats its guess of the hidden zones
//! as fact; several worlds vote that variance away. `samples = 1` IS the hard difficulty,
//! bit-for-bit.
//!
//! Robustness: every failure path (pre-game in flight, consistency-gate miss, exhausted
//! budget, nothing expandable) falls back to the inner [`HeuristicBot`], so the drive-loop
//! guarantees — a legal choice or `None`, never a hang — are exactly medium's.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use engine_core::{
    Action, Answer, ChoiceWarning, Continuation, Decision, DecisionKind, Iid, Pid, PlayerView,
    Registry, player_view,
};

use crate::answer::{Scorer, construct_answer};
use crate::brain::{BotBrain, BotChoice, BotInput};
use crate::determinize::determinize;
use crate::heuristic::{DpScorer, HeuristicBot, action_value, score_action};
use crate::rng::SplitMix64;
use crate::sim::{BotSim, NodeKind, SimEdge, SimNode};

/// Replay budget for one decision and one hidden world.
const BUDGET_PER_DECIDE: u32 = 400;
/// Replay budget shared by every decision in one automatic response.
const DRIVE_TOTAL_BUDGET: u32 = 4000;
/// Below this there is no room to expand even one line — go straight to the heuristic.
const MIN_SEARCH_BUDGET: u32 = 8;
/// How many of MY committed actions to look ahead (answer edges don't consume depth).
const DEPTH: u32 = 3;
/// Action candidates at the root / at deeper act nodes.
const K_ROOT: usize = 8;
const K_ACT: usize = 4;
/// Answer candidates at the root decision / at deeper decision nodes.
const K_ANSWER_ROOT: usize = 6;
const K_ANSWER: usize = 3;
/// Determinize re-draws before conceding the mid-action consistency gate.
const DETERMINIZE_RETRIES: u32 = 3;
/// Hard recursion ceiling — belt-and-suspenders; the budget runs out far earlier.
const MAX_PLY: u32 = 64;
/// Level-2 (expert): independent determinized worlds sampled per decide. Budgets scale
/// linearly with it so each world keeps hard's search depth (~4× hard's latency).
const EXPERT_SAMPLES: u32 = 4;

/// Cooperative search deadline for a whole automatic response.
/// Engine execution and projection can finish after the last expansion starts.
pub(crate) const DRIVE_TIME_LIMIT: Duration = Duration::from_secs(30);
/// Leave time for resolution and projection within an ordinary five-second response.
pub(crate) const EXPERT_TIME_LIMIT: Duration = Duration::from_secs(4);
/// Complex responses reserve two seconds for engine execution and projection.
pub(crate) const EXPERT_COMPLEX_TIME_LIMIT: Duration = Duration::from_secs(8);

/// Work, sampling, depth and deadline for one decision.
#[derive(Clone, Copy)]
struct Limits {
    /// Replays this decide may charge (already clamped against the drive-wide remainder).
    budget: u32,
    /// Determinized worlds to sample (1 = hard's single-world search).
    samples: u32,
    depth: u32,
    /// Drive-wide wall-clock stop, or `None` for budget-only (tests).
    deadline: Option<Instant>,
}

/// Hard (`samples` = 1) and expert (`samples` > 1) difficulties. Holds the heuristic
/// fallback, the drive-wide budget, and the determinized-world sample count.
pub struct SearchBot {
    fallback: HeuristicBot,
    /// Remaining drive-wide replay budget. `AtomicU32` only because `BotBrain: Sync`; a
    /// drive steps one brain sequentially, so plain loads/stores are enough.
    drive_budget: AtomicU32,
    /// Determinized worlds sampled per decide (1 = hard's single-world search).
    samples: u32,
    depth: u32,
    /// Drive-wide stop; untimed tests use replay-count budgets only.
    deadline: Option<Instant>,
}

impl SearchBot {
    pub fn new() -> Self {
        Self::with_config(DRIVE_TOTAL_BUDGET, 1)
    }

    /// Level-2 expert: multi-world sampling with linearly scaled budgets.
    pub fn expert() -> Self {
        Self::with_config(DRIVE_TOTAL_BUDGET * EXPERT_SAMPLES, EXPERT_SAMPLES)
    }

    /// Set one deadline for this complete response; create a fresh brain for the next response.
    pub fn with_time_limit(mut self, limit: Duration) -> Self {
        self.deadline = Instant::now().checked_add(limit);
        self
    }

    #[cfg(test)]
    pub(crate) fn with_benchmark_depth(mut self, depth: u32) -> Self {
        self.depth = depth;
        self
    }

    pub(crate) fn with_config(budget: u32, samples: u32) -> Self {
        SearchBot {
            fallback: HeuristicBot,
            drive_budget: AtomicU32::new(budget),
            samples: samples.max(1),
            depth: DEPTH,
            deadline: None,
        }
    }
}

impl Default for SearchBot {
    fn default() -> Self {
        Self::new()
    }
}

impl BotBrain for SearchBot {
    /// Without a continuation there is nothing to simulate on — play like medium.
    fn decide(
        &self,
        input: BotInput<'_>,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        self.fallback.decide(input, registry, rng)
    }

    fn decide_with_cont(
        &self,
        input: BotInput<'_>,
        cont: Option<&Continuation>,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        if let Some(cont) = cont
            && let Some(choice) = self.search(input, cont, registry, rng)
        {
            return Some(choice);
        }
        self.fallback.decide(input, registry, rng)
    }
}

impl SearchBot {
    fn search(
        &self,
        input: BotInput<'_>,
        cont: &Continuation,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        // The §5-2 pre-game replays from its true seed — simulating there would peek at
        // the real deal. Mulligan / opening choices go to the heuristic.
        if cont.pregame.is_some() {
            return None;
        }
        let remaining = self.drive_budget.load(Ordering::Relaxed);
        let budget = remaining.min(BUDGET_PER_DECIDE.saturating_mul(self.samples));
        if budget < MIN_SEARCH_BUDGET {
            return None;
        }
        // Already out of time: skip the determinize/candidate setup too, not just the replays.
        // `BotSim` would refuse every expansion anyway, so this only avoids paying for the
        // scaffolding of a search that can no longer explore anything.
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            return None;
        }
        let limits = Limits {
            budget,
            samples: self.samples,
            depth: self.depth,
            deadline: self.deadline,
        };
        let (used, choice) = match input {
            BotInput::Act { view, legal } => search_act(view, legal, cont, registry, rng, limits),
            BotInput::Answer { view, decision } => {
                search_answer(view, decision, cont, registry, rng, limits)
            }
        };
        #[cfg(test)]
        crate::performance_tests::record_search(used, choice.is_some());
        self.drive_budget
            .store(remaining.saturating_sub(used), Ordering::Relaxed);
        choice
    }
}

/// Root of the Act form: sample `samples` determinized worlds, value the SAME
/// heuristic-ranked candidates in each, and keep the best cross-world average. Returns
/// `(replays used, choice)`. One shared `BotSim` = one budget choke across all worlds
/// (budget death mid-sample just stops voting; collected votes still count).
fn search_act(
    view: &PlayerView,
    legal: &[Action],
    cont: &Continuation,
    registry: &Registry,
    rng: &mut SplitMix64,
    limits: Limits,
) -> (u32, Option<BotChoice>) {
    let me = view.viewer;
    let mut sim = BotSim::new(registry, me, limits.budget, limits.deadline);
    // The candidate list is view-derived (identical in every world) — the vote key.
    let candidates = pick_actions(legal, view, me, registry, K_ROOT);
    let mut votes: Vec<Vote> = vec![Vote::default(); candidates.len()];
    for _ in 0..limits.samples {
        #[cfg(test)]
        let before_world = sim.used();
        let mut root = cont.clone();
        // Act mode is idle, but stay defensive: each edge installs its own action anyway.
        root.in_flight = None;
        root.answers.clear();
        determinize(&mut root.committed, me, rng);
        for (i, a) in candidates.iter().enumerate() {
            let Some(node) = sim.step(&root, SimEdge::Act(a.clone())) else {
                break;
            };
            let v = value(&mut sim, &node, limits.depth.saturating_sub(1), 1, rng);
            if let Some(vote) = votes.get_mut(i) {
                vote.add(v);
            }
        }
        #[cfg(test)]
        if sim.used() > before_world {
            crate::performance_tests::record_world();
        }
    }
    let best = best_average(&votes).and_then(|i| candidates.get(i));
    (sim.used(), best.map(|a| BotChoice::Act(a.clone())))
}

/// One candidate's accumulated cross-world result.
#[derive(Clone, Copy, Default)]
struct Vote {
    sum: i64,
    n: u32,
}

impl Vote {
    fn add(&mut self, v: i32) {
        self.sum += i64::from(v);
        self.n += 1;
    }
}

/// Index of the best average vote — averages compared by cross-multiplication (no floats),
/// strictly-greater-to-replace so ties keep the FIRST candidate (hard's `samples = 1`
/// semantics, where this degenerates to a plain value compare). Zero-vote candidates
/// (budget died before they were ever valued) don't compete.
fn best_average(votes: &[Vote]) -> Option<usize> {
    let mut best: Option<(usize, Vote)> = None;
    for (i, v) in votes.iter().enumerate() {
        if v.n == 0 {
            continue;
        }
        let better = match &best {
            None => true,
            Some((_, b)) => v.sum * i64::from(b.n) > b.sum * i64::from(v.n),
        };
        if better {
            best = Some((i, *v));
        }
    }
    best.map(|(i, _)| i)
}

/// Root of the Answer form: sample `samples` determinized worlds — each behind its own
/// consistency gate — and compare the candidate answers by cross-world average. Returns
/// `(replays used, choice)`. Every world rejected ⇒ `None` (the caller falls back).
fn search_answer(
    view: &PlayerView,
    decision: &Decision,
    cont: &Continuation,
    registry: &Registry,
    rng: &mut SplitMix64,
    limits: Limits,
) -> (u32, Option<BotChoice>) {
    let me = view.viewer;
    if decision.chooser != me {
        return (0, None);
    }
    let mut sim = BotSim::new(registry, me, limits.budget, limits.deadline);
    let scorer = DpScorer::from_view(view);
    // Answers aggregate by VALUE equality (`Answer: PartialEq`) in first-seen order, so
    // ties keep the earliest-enumerated candidate — hard's `samples = 1` semantics.
    let mut answers: Vec<Answer> = Vec::new();
    let mut votes: Vec<Vote> = Vec::new();
    for _ in 0..limits.samples {
        #[cfg(test)]
        let before_world = sim.used();
        // Consistency gate, per world: the determinized replay must re-derive the SAME
        // pending decision, else the action's prefix consumed hidden info the shuffle
        // rewrote (e.g. "reveal top 3") and answering in that world would answer a
        // different question. NOTE equality is necessary, not sufficient — info revealed
        // but not carried by the `Decision` (a security card flipped before a yes/no) can
        // still differ; that is a fair-but-degraded world, not a leak.
        let mut root = None;
        for _ in 0..DETERMINIZE_RETRIES {
            let mut c = cont.clone();
            determinize(&mut c.committed, me, rng);
            let Some(node) = sim.read(c) else {
                break;
            };
            if matches!(&node.kind, NodeKind::Decision(d) if same_question(d, decision)) {
                root = Some(node);
                break;
            }
        }
        #[cfg(test)]
        if sim.used() > before_world {
            crate::performance_tests::record_world();
        }
        let Some(root) = root else {
            continue;
        };
        for ans in enumerate_decision_answers(decision, &scorer, rng, K_ANSWER_ROOT) {
            let Some(node) = sim.step(&root.cont, SimEdge::Answer(ans.clone())) else {
                break;
            };
            // The engine re-raises the same decision on an invalid answer — drop that branch.
            if matches!(&node.kind, NodeKind::Decision(d) if same_question(d, decision)) {
                continue;
            }
            let v = value(&mut sim, &node, limits.depth, 1, rng);
            match answers.iter().position(|a| *a == ans) {
                Some(i) => {
                    if let Some(vote) = votes.get_mut(i) {
                        vote.add(v);
                    }
                }
                None => {
                    answers.push(ans);
                    let mut vote = Vote::default();
                    vote.add(v);
                    votes.push(vote);
                }
            }
        }
    }
    let best = best_average(&votes).and_then(|i| answers.get(i));
    (sim.used(), best.map(|a| BotChoice::Answer(a.clone())))
}

/// The consistency gate's equality: the same QUESTION, ignoring display-advisory metadata.
/// The delivery layer stamps trap warnings onto the projected decision by probing each
/// option AFTER the engine pause; a raw replay legitimately re-derives the decision without
/// them. Comparing them verbatim rejected every world whose decision carried a warning —
/// which silently reduced the whole answer-mode search to the heuristic fallback.
fn same_question(a: &Decision, b: &Decision) -> bool {
    if a.chooser != b.chooser || a.kind != b.kind {
        return false;
    }
    let mut ap = a.prompt.clone();
    let mut bp = b.prompt.clone();
    ap.warnings = Vec::new();
    bp.warnings = Vec::new();
    ap == bp
}

/// The DFS value of `node` in the determinized world. `depth` counts the bot's committed
/// actions only; answer edges ride the replay budget. Every expansion goes through
/// `sim.step` (the budget choke point) — a `None` there freezes the frontier at the node's
/// own evaluation.
fn value(sim: &mut BotSim, node: &SimNode, depth: u32, ply: u32, rng: &mut SplitMix64) -> i32 {
    if ply >= MAX_PLY {
        return node.score;
    }
    match &node.kind {
        NodeKind::Leaf => node.score,
        NodeKind::MyAct(legal) => {
            if depth == 0 || legal.is_empty() {
                return node.score;
            }
            let Ok(view) = player_view(&node.cont.committed, sim.me, sim.registry) else {
                return node.score;
            };
            // Floor at the node's own eval: Pass/AdvancePhase are always candidates, whose
            // leaves sit near it anyway, and it is the honest frontier value on budget death.
            let mut best = node.score;
            for a in pick_actions(legal, &view, sim.me, sim.registry, K_ACT) {
                let Some(child) = sim.step(&node.cont, SimEdge::Act(a)) else {
                    break;
                };
                best = best.max(value(sim, &child, depth - 1, ply + 1, rng));
            }
            best
        }
        NodeKind::Decision(d) => {
            let Ok(view) = player_view(&node.cont.committed, sim.me, sim.registry) else {
                return node.score;
            };
            let scorer = DpScorer::from_view(&view);
            let maximizing = d.chooser == sim.me;
            let mut best: Option<i32> = None;
            for ans in enumerate_decision_answers(d, &scorer, rng, K_ANSWER) {
                let Some(child) = sim.step(&node.cont, SimEdge::Answer(ans)) else {
                    break;
                };
                if matches!(&child.kind, NodeKind::Decision(cd) if cd == d) {
                    continue; // rejected answer (or an identical repeat — conservatively drop)
                }
                let v = value(sim, &child, depth, ply + 1, rng);
                best = Some(match best {
                    None => v,
                    Some(b) if maximizing => b.max(v),
                    Some(b) => b.min(v),
                });
            }
            best.unwrap_or(node.score)
        }
    }
}

/// Heuristic-ordered top-`k` of `legal`, always keeping Pass / AdvancePhase — the "stop
/// here" lines must never be pruned away, or the search could only compare bad lines — and
/// always keeping the best line by RAW board value.
///
/// That last guarantee is what keeps memory penalty a re-RANKING and not a hiding:
/// the penalty can sink an expensive play below every filler play (by design — medium must
/// decline it), but `evaluate`'s `WIN` term can only surface for an action the search actually
/// simulates. Without this, a board with more than `k` legal actions could prune away the one
/// costly line that wins the game outright.
fn pick_actions(
    legal: &[Action],
    view: &PlayerView,
    me: Pid,
    registry: &Registry,
    k: usize,
) -> Vec<Action> {
    let mut scored: Vec<(i64, &Action)> = legal
        .iter()
        .map(|a| (score_action(a, view, me, registry), a))
        .collect();
    scored.sort_by_key(|s| std::cmp::Reverse(s.0)); // stable ⇒ deterministic for a given legal order
    let mut out: Vec<Action> = scored.iter().take(k).map(|(_, a)| (*a).clone()).collect();
    if let Some(best_value) = legal
        .iter()
        .max_by_key(|a| action_value(a, view, me, registry))
        && !out.contains(best_value)
    {
        out.push(best_value.clone());
    }
    for stop in [Action::Pass, Action::AdvancePhase] {
        if legal.contains(&stop) && !out.contains(&stop) {
            out.push(stop);
        }
    }
    out
}

/// Bounded candidate answers for `kind` — the heuristic's guaranteed-legal answer first,
/// then value-shaped variants. Candidates need not ALL be legal (the engine re-validates;
/// an invalid one just wastes its replay and gets dropped), but the first one is.
fn enumerate_decision_answers(
    decision: &engine_core::Decision,
    scorer: &dyn Scorer,
    rng: &mut SplitMix64,
    cap: usize,
) -> Vec<Answer> {
    let mut answers =
        enumerate_answers(&decision.kind, &decision.prompt.warnings, scorer, rng, cap);
    answers.retain(|answer| {
        if matches!(answer, Answer::Optional(None)) && decision.prompt.unavailable_bool_answer == Some(false)
            || matches!(answer, Answer::Bool(value) if decision.prompt.unavailable_bool_answer == Some(*value))
        {
            return false;
        }
        let answer = match answer {
            Answer::Optional(Some(selected)) => selected.as_ref(),
            answer => answer,
        };
        !matches!(answer, Answer::Indices(indices)
        if indices.iter().any(|i| decision.prompt.untrashable_options.contains(i)))
    });
    if let Some(base) = crate::answer::construct_decision_answer(decision, rng, Some(scorer))
        && !answers.contains(&base)
    {
        answers.insert(0, base);
    }
    answers.truncate(cap);
    answers
}

fn enumerate_answers(
    kind: &DecisionKind,
    warnings: &[ChoiceWarning],
    scorer: &dyn Scorer,
    rng: &mut SplitMix64,
    cap: usize,
) -> Vec<Answer> {
    let mut out: Vec<Answer> = Vec::new();
    let push = |out: &mut Vec<Answer>, a: Answer| {
        if out.len() < cap && !out.contains(&a) {
            out.push(a);
        }
    };
    if let Some(base) = construct_answer(kind, warnings, rng, Some(scorer)) {
        push(&mut out, base);
    }
    match kind {
        DecisionKind::Optional { selection } => {
            push(&mut out, Answer::Optional(None));
            for answer in enumerate_answers(selection, warnings, scorer, rng, cap) {
                push(&mut out, Answer::Optional(Some(Box::new(answer))));
            }
        }
        DecisionKind::Confirm => push(&mut out, Answer::Bool(true)),
        DecisionKind::YesNo => {
            push(&mut out, Answer::Bool(false));
            push(&mut out, Answer::Bool(true));
        }
        DecisionKind::ChooseMode { labels, .. } => {
            for i in 0..labels.len() {
                push(&mut out, Answer::Number(i as i32));
            }
        }
        // Both ends regardless of `NumberSense` — the search evaluates the trade instead of
        // trusting the hint (the hint already produced the first candidate via `construct_answer`).
        DecisionKind::ChooseNumber { min, max, .. } => {
            push(&mut out, Answer::Number(*min));
            push(&mut out, Answer::Number(*max));
        }
        DecisionKind::DeclareLoopCount => push(&mut out, Answer::LoopCount("0".into())),
        DecisionKind::ChooseDigimon {
            options,
            min,
            max,
            allow_none,
        } => {
            let ranked = rank_iids(options, scorer);
            if *allow_none || *min == 0 {
                push(&mut out, Answer::Iids(Vec::new()));
            }
            if *min <= 1 && *max >= 1 {
                for &iid in &ranked {
                    push(&mut out, Answer::Iids(vec![iid]));
                }
            }
            // "up to N": grabbing the maximum is often right (mass buff / mass removal).
            let take = (*max as usize).min(ranked.len());
            if take > 1 {
                push(
                    &mut out,
                    Answer::Iids(ranked.iter().take(take).copied().collect()),
                );
            }
        }
        DecisionKind::ChooseDigimonSumCapped {
            options,
            values,
            dp_cap,
            ..
        } => {
            let mut sum = 0i64;
            let mut take: Vec<Iid> = Vec::new();
            for iid in rank_iids(options, scorer) {
                let Some(value) = options
                    .iter()
                    .position(|&option| option == iid)
                    .and_then(|index| values.get(index))
                else {
                    continue;
                };
                let value = i64::from(*value);
                if sum + value <= i64::from(*dp_cap) {
                    sum += value;
                    take.push(iid);
                }
            }
            if !take.is_empty() {
                push(&mut out, Answer::Iids(take));
            }
        }
        DecisionKind::ChooseCards {
            options,
            min,
            max,
            allow_none,
            ..
        } => {
            if *allow_none || *min == 0 {
                push(&mut out, Answer::Indices(Vec::new()));
            }
            // No card-level scorer, so the one shaped variant is "take the maximum".
            let take = (*max as usize).min(options.len());
            if take > *min as usize {
                push(&mut out, Answer::Indices((0..take).collect()));
            }
        }
        DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            min_total,
            min_count,
            max_count,
            cap: sum_cap,
            ..
        } => {
            if options.len() != values.len() {
                return out;
            }
            if engine_core::card_sum_count_accepts(
                values,
                &[],
                *min_total,
                *sum_cap,
                *min_count,
                *max_count,
            ) {
                push(&mut out, Answer::Indices(Vec::new()));
            }
            // Keep the greedy alternative only when it satisfies both bounds.
            let mut idx: Vec<usize> = (0..options.len()).collect();
            idx.sort_by(|&a, &b| values.get(b).cmp(&values.get(a)));
            let mut sum = 0i32;
            let mut take: Vec<usize> = Vec::new();
            for i in idx {
                if max_count.is_some_and(|max| take.len() >= max) {
                    break;
                }
                let v = values.get(i).copied().unwrap_or(0);
                if let Some(next) = sum.checked_add(v).filter(|&next| next <= *sum_cap) {
                    sum = next;
                    take.push(i);
                }
            }
            if !take.is_empty()
                && engine_core::card_sum_count_accepts(
                    values, &take, *min_total, *sum_cap, *min_count, *max_count,
                )
            {
                take.sort_unstable();
                push(&mut out, Answer::Indices(take));
            }
        }
        // The forced/greedy base distribution is the one candidate — enumerating every way to
        // split N trashes across Tamers explodes for little search value.
        DecisionKind::ChooseDigimonMulti { .. } => {}
        // The heuristic base is the one candidate — grouped constraint combos explode.
        DecisionKind::ChooseGrouped {
            allow_none, combos, ..
        } => {
            if *allow_none || combos.iter().any(Vec::is_empty) {
                push(&mut out, Answer::Indices(Vec::new()));
            }
        }
        DecisionKind::ChooseMaterials { .. } | DecisionKind::OrderCards { .. } => {}
        // The base "ask each" sentinel is the one candidate — it reproduces the
        // pre-picker resolution order exactly. Enumerating individual picks is backlog.
        DecisionKind::ChoosePendingEffect { .. } => {}
        // Every reaction option + "activate none" is a distinct search branch.
        DecisionKind::ChooseReaction { options } => {
            for i in 0..=options.len() {
                push(&mut out, Answer::Number(i as i32));
            }
        }
        // The heuristic base (greedy role fill) is the one candidate — role
        // combinations explode like grouped constraints.
        DecisionKind::ChooseRevealedRoles { .. } => {}
    }
    out
}

fn rank_iids(options: &[Iid], scorer: &dyn Scorer) -> Vec<Iid> {
    let mut v: Vec<Iid> = options.to_vec();
    v.sort_by_key(|&iid| std::cmp::Reverse(scorer.iid_score(iid)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::{
        AttackTarget, CardDef, CardIdentities, CardNumber, CardOutcome as Outcome, CardType, Color,
        Deck, Effect, EffectBox, EffectLocation, Engine, Game, Instance, OpData, Phase, PromptRef,
        Property, Registry, SecCard, StepResult, SumAxis, When, card_registry, legal_actions,
    };

    type Op = OpData<CardIdentities>;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static BIG_VANILLA: CardDef = CardDef {
        number: "T-BIG",
        name: "Big",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static RUSHER: CardDef = CardDef {
        number: "T-RUSH",
        name: "Rusher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        properties: &[Property::Rush],
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Wall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    /// A 10-cost board wipe: `[On Play]` delete every opponent Digimon. The prior
    /// penalty sinks it below every filler play (it does concede the turn), but against a wide
    /// enemy board the swing dwarfs the memory — the archetypal "expensive line that is still
    /// right", and the one the candidate cap must not hide.
    static WIPE: CardDef = CardDef {
        number: "T-WIPE",
        name: "Wiper",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(
                        ctx.all_digimons(engine_core::InstanceFilter::opponent_digimon())
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Fodder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    /// A Tamer whose `[Main]` asks "you may draw 2" — the yes branch is strictly better
    /// under `evaluate` (hand cards score), while the heuristic baseline always declines
    /// a YesNo. Distinguishes the Answer-mode search from its fallback.
    static FREE_DRAW: CardDef = CardDef {
        number: "T-GIFT",
        name: "Gift",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if ctx.pick_yesno_prompt(&PromptRef::position(1))? {
                        Ok(Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    } else {
                        Ok(Outcome::Nothing)
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    /// A Tamer whose `[Main]` reveals the deck top into a pick — the pending decision then
    /// carries hidden info, so a determinized replay re-derives different options and the
    /// consistency gate must reject the world.
    static PEEKER: CardDef = CardDef {
        number: "T-PEEK",
        name: "Peeker",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::reveal(
                        ctx.controller,
                        1,
                        engine_core::RevealRemainder::DeckTop,
                        |ctx, batch| {
                            let revealed = ctx.revealed(&batch);
                            let _pick = engine_core::cards::common::pick_cards_from_revealed_where(
                                ctx,
                                &revealed,
                                |_| true,
                                1,
                                1,
                                &PromptRef::position(1),
                            )?;
                            Ok(Outcome::Nothing)
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// A BT4-075-shaped attacker: `[When Attacking]` the DEFENDER may pick 1 of their own
    /// unsuspended Digimon and switch the attack onto it (a min-0 optional pick — the
    /// answer-mode redirect fixture).
    static BULLY: CardDef = CardDef {
        number: "T-BULLY",
        name: "Bully",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: engine_core::TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    let opts = ctx.all_digimons(
                        engine_core::InstanceFilter::opponent_digimon().suspended(false),
                    );
                    if opts.is_empty() {
                        return Ok(Outcome::Nothing);
                    }
                    let chosen =
                        ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &PromptRef::position(1))?;
                    match chosen.first().cloned() {
                        Some(iid) => Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                            target: engine_core::AttackTargetData::Digimon(iid),
                        }])),
                        None => Ok(Outcome::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    /// Bigger than BULLY: redirecting onto it wins the battle outright.
    static WALL: CardDef = CardDef {
        number: "T-WALL",
        name: "BigWall",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn test_registry() -> Registry {
        Registry::new(vec![
            &ATTACKER,
            &BIG_VANILLA,
            &RUSHER,
            &WIPE,
            &BLOCKER,
            &FODDER,
            &PEEKER,
            &FREE_DRAW,
            &BULLY,
            &WALL,
        ])
    }

    #[test]
    fn card_sum_search_keeps_only_complete_counted_selections() {
        let mut kind = DecisionKind::ChooseCardsSumCapped {
            options: vec!["A".into(), "B".into(), "C".into()],
            values: vec![3, 0, 5],
            min_total: 8,
            cap: 8,
            min_count: 3,
            max_count: Some(3),
            axis: SumAxis::PrintedPlayCost,
            zones: vec![],
            owners: vec![],
            locations: vec![],
            piles: vec![],
            positions: vec![],
        };
        assert_eq!(
            enumerate_answers(&kind, &[], &FixedScorer, &mut SplitMix64::seeded(0), 6),
            vec![Answer::Indices(vec![0, 1, 2])]
        );
        if let DecisionKind::ChooseCardsSumCapped {
            values,
            min_total,
            cap,
            min_count,
            max_count,
            ..
        } = &mut kind
        {
            *values = vec![0, 0, 0];
            *min_total = 0;
            *cap = 0;
            *min_count = 1;
            *max_count = Some(1);
        }
        let answers = enumerate_answers(&kind, &[], &FixedScorer, &mut SplitMix64::seeded(0), 6);
        assert!(!answers.is_empty());
        assert!(
            answers
                .iter()
                .all(|answer| matches!(answer, Answer::Indices(selected) if selected.len() == 1))
        );
    }

    #[test]
    fn exact_card_sum_search_offers_only_complete_payments() {
        let mut kind = DecisionKind::ChooseCardsSumCapped {
            options: vec!["A".into(), "B".into(), "C".into()],
            values: vec![8, 6, 3],
            min_total: 9,
            cap: 9,
            min_count: 0,
            max_count: None,
            owners: Vec::new(),
            locations: Vec::new(),
            axis: SumAxis::Level,
            piles: vec![],
            positions: vec![],
            zones: vec![],
        };
        let candidates = enumerate_answers(&kind, &[], &FixedScorer, &mut SplitMix64::seeded(0), 6);
        assert_eq!(candidates, vec![Answer::Indices(vec![1, 2])]);
        if let DecisionKind::ChooseCardsSumCapped { values, .. } = &mut kind {
            *values = vec![8, 6, 4];
        }
        assert!(
            enumerate_answers(&kind, &[], &FixedScorer, &mut SplitMix64::seeded(0), 6).is_empty()
        );
    }

    #[test]
    fn required_armageddemon_reduction_never_offers_bot_decline() {
        let reg = card_registry();
        let mut game = base_game();
        game.memory = 0;
        crate::edit_players(&mut game, |players| {
            players[0].hand = vec!["BT5-085".into()];
            players[0].battle = vec![inst(1, "BT2-082")];
        });
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.prompt.unavailable_bool_answer, Some(false));
        struct First;
        impl Scorer for First {
            fn iid_score(&self, _: Iid) -> i64 {
                0
            }
        }
        for seed in 0..32 {
            let mut rng = SplitMix64::seeded(seed);
            let random =
                crate::answer::construct_decision_answer(decision, &mut rng, None).unwrap();
            let candidates = enumerate_decision_answers(decision, &First, &mut rng, 8);
            assert!(!candidates.is_empty());
            for answer in std::iter::once(random).chain(candidates) {
                assert!(
                    !matches!(answer, Answer::Optional(None)),
                    "required reduction cannot be declined"
                );
                let mut restored = Engine::restore(engine.snapshot(), &reg);
                let step = restored.resume(answer);
                if step == StepResult::AwaitDecision {
                    assert_eq!(
                        restored.decision().unwrap().prompt.intent,
                        engine_core::PickIntent::Breeding
                    );
                } else {
                    assert_eq!(step, StepResult::Idle);
                }
                assert!(restored.committed().players[0].hand.is_empty());
                assert_eq!(restored.committed().players[0].battle.len(), 1);
                assert!(
                    restored.committed().players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == "BT2-082")
                );
                assert_eq!(restored.committed().memory, -3);
            }
        }
        let mut empty = decision.clone();
        empty.kind = DecisionKind::Optional {
            selection: Box::new(DecisionKind::ChooseDigimon {
                options: vec![],
                min: 1,
                max: 1,
                allow_none: false,
            }),
        };
        assert_eq!(
            crate::answer::construct_decision_answer(
                &empty,
                &mut SplitMix64::seeded(0),
                Some(&First)
            ),
            None
        );
        assert!(
            enumerate_decision_answers(&empty, &First, &mut SplitMix64::seeded(0), 8).is_empty()
        );
    }

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }

    /// Player 0 (the bot seat in these tests) mid-Main with memory on its side.
    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        crate::edit_players(&mut g, |players| {
            players[0].deck = vec!["T-FOD".into(); 10];
        });
        crate::edit_players(&mut g, |players| {
            players[1].deck = vec!["T-FOD".into(); 10];
        });
        g
    }

    fn act_root(g: &Game, reg: &Registry) -> (Continuation, PlayerView, Vec<Action>) {
        let view = player_view(g, g.turn, reg).expect("board query settles");
        let legal = legal_actions(g, reg).expect("board query settles");
        let cont = Continuation {
            committed: g.clone(),
            in_flight: None,
            answers: vec![],
            pregame: None,
        };
        (cont, view, legal)
    }

    fn decide_act(bot: &SearchBot, g: &Game, reg: &Registry, seed: u64) -> Option<BotChoice> {
        let (cont, view, legal) = act_root(g, reg);
        let mut rng = SplitMix64::seeded(seed);
        bot.decide_with_cont(
            BotInput::Act {
                view: &view,
                legal: &legal,
            },
            Some(&cont),
            reg,
            &mut rng,
        )
    }

    #[test]
    fn search_finds_immediate_lethal() {
        // Opp security is empty: attacking the player wins outright — the search must take
        // it over Pass / AdvancePhase. Sanity check, NOT search-discriminating: the
        // heuristic fallback would also attack here (Player target is its top score). The
        // search-specific regressions are the rush-lethal and blocker tests below.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        let (_, _, legal) = act_root(&g, &reg);
        assert!(
            legal.iter().any(|a| matches!(
                a,
                Action::Attack {
                    target: AttackTarget::Player,
                    ..
                }
            )),
            "precondition: the lethal attack must be offered"
        );
        let choice = decide_act(&SearchBot::new(), &g, &reg, 1);
        assert!(
            matches!(
                choice,
                Some(BotChoice::Act(Action::Attack {
                    target: AttackTarget::Player,
                    ..
                }))
            ),
            "must take the lethal attack, got {choice:?}"
        );
    }

    #[test]
    fn search_finds_two_step_lethal_via_rush() {
        // Opp security 0, empty board, hand = [5000-DP vanilla, 1000-DP <Rush>], memory 1.
        // Playing the vanilla first drains the memory to 0, and the follow-up Rush play
        // hands the turn over before it can swing — only play-Rush-then-attack wins THIS
        // turn, which needs the second ply (the heuristic and a depth-1 search both prefer
        // the bigger vanilla).
        let reg = test_registry();
        let mut g = base_game();
        g.memory = 1;
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-BIG".into(), "T-RUSH".into()];
        });
        let choice = decide_act(&SearchBot::new(), &g, &reg, 2);
        match choice {
            Some(BotChoice::Act(Action::PlayFromHand { idx, .. })) => {
                assert_eq!(
                    idx, 1,
                    "must play the <Rush> (idx 1), not the bigger vanilla"
                );
            }
            other => panic!("expected PlayFromHand of the <Rush>, got {other:?}"),
        }
    }

    /// The ONLY card in hand is the 12-cost 15000-DP vanilla WALL, memory 3, nothing on either
    /// board: playing it concedes 9 memory — a free opponent turn — for DP that can't attack this
    /// turn, so ending the turn (§6-5 concedes only 3) is strictly better. A two-card hand does
    /// NOT test this: the legacy search also opened with the cheap body and then dumped the
    /// mega on its second action, so only a hand where the hard-play is the sole play makes the
    /// choice binary. Revert the `evaluate` weights → the mega comes back.
    fn hard_play_is_declined_by(bot: &SearchBot, seed: u64) {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-WALL".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("T-FOD".into()); 3];
        });
        let (_, _, legal) = act_root(&g, &reg);
        assert!(
            legal.contains(&Action::PlayFromHand { player: 0, idx: 0 }),
            "precondition: the 12-cost hard-play must be on offer"
        );
        assert!(
            legal.iter().any(|a| matches!(a, Action::Pass)),
            "precondition: ending the turn must be the alternative"
        );
        let choice = decide_act(bot, &g, &reg, seed);
        assert!(
            !matches!(choice, Some(BotChoice::Act(Action::PlayFromHand { .. }))),
            "must end the turn rather than dump 12 memory on a vanilla body, got {choice:?}"
        );
    }

    #[test]
    fn an_expensive_but_correct_line_survives_candidate_pruning() {
        // The other side of coin: the prior may RE-RANK a costly line, but it must
        // never HIDE one. Facing four 9000-DP bodies, the 10-cost wipe is plainly right — yet its
        // prior score (60 + 11 − 4×30 = −49) sits below every 1-cost filler (61), and with 9
        // plays on offer the K_ROOT cut drops it. A pruned action is never simulated, so
        // `evaluate` never gets to price the swing against the memory. `pick_actions` therefore
        // keeps the best line by RAW board value, exactly as it keeps Pass / AdvancePhase.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-WIPE".into()];
        });
        for _ in 0..8 {
            crate::edit_players(&mut g, |players| {
                players[0].hand.push("T-FOD".into());
            });
        }
        for iid in 20..24 {
            crate::edit_players(&mut g, |players| {
                players[1].battle.push(inst(iid, "T-BLK"));
            });
        }
        let (_, _, legal) = act_root(&g, &reg);
        assert!(
            legal.len() > K_ROOT,
            "precondition: more legal actions ({}) than the candidate cap ({K_ROOT})",
            legal.len()
        );
        assert!(
            legal.contains(&Action::PlayFromHand { player: 0, idx: 0 }),
            "precondition: the wipe must be on offer"
        );
        let choice = decide_act(&SearchBot::new(), &g, &reg, 31);
        assert!(
            matches!(
                choice,
                Some(BotChoice::Act(Action::PlayFromHand { idx: 0, .. }))
            ),
            "the expensive board wipe must not be pruned away, got {choice:?}"
        );
    }

    #[test]
    fn search_declines_the_memory_dumping_hard_play() {
        hard_play_is_declined_by(&SearchBot::new(), 21);
    }

    #[test]
    fn expert_declines_the_memory_dumping_hard_play() {
        hard_play_is_declined_by(&SearchBot::expert(), 21);
    }

    #[test]
    fn search_respects_blocker() {
        // Attacking into an unsuspended 9000-DP <Blocker> just feeds it the 3000 attacker.
        // The heuristic charges anyway (Player target = flat 90); the MIN node at the
        // opponent's block window is what sees it coming — remove the min handling and
        // this fails.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BLK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security =
                vec![SecCard::down("T-FOD".into()), SecCard::down("T-FOD".into())];
        });
        let (_, view, legal) = act_root(&g, &reg);
        let mut rng = SplitMix64::seeded(3);
        let h = HeuristicBot.decide(
            BotInput::Act {
                view: &view,
                legal: &legal,
            },
            &reg,
            &mut rng,
        );
        assert!(
            matches!(h, Some(BotChoice::Act(Action::Attack { .. }))),
            "precondition: the heuristic walks into the blocker"
        );
        let choice = decide_act(&SearchBot::new(), &g, &reg, 3);
        assert!(choice.is_some());
        assert!(
            !matches!(choice, Some(BotChoice::Act(Action::Attack { .. }))),
            "the search must not attack into a lethal block, got {choice:?}"
        );
    }

    #[test]
    fn search_answers_beneficial_yesno() {
        // Answer-mode happy path: the pending YesNo carries no hidden info, so the
        // consistency gate passes and the search simulates BOTH branches — a free "draw 2"
        // beats declining. The heuristic baseline always declines a YesNo, so this locks
        // "the search path actually ran", not just the fallback.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-GIFT"));
        });
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::ActivateMain { iid: 7 }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let d = engine.decision().expect("yesno pending").clone();
        assert!(matches!(d.kind, DecisionKind::YesNo));
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        let mut rng = SplitMix64::seeded(6);
        let h = HeuristicBot.decide(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            &reg,
            &mut rng,
        );
        assert!(
            matches!(h, Some(BotChoice::Answer(Answer::Bool(false)))),
            "precondition: the heuristic declines every YesNo"
        );
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(6);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(
            matches!(choice, Some(BotChoice::Answer(Answer::Bool(true)))),
            "the search must take the free draw, got {choice:?}"
        );
    }

    #[test]
    fn search_takes_a_clearly_favorable_redirect() {
        // The opponent's 13000 BULLY attacks the bot player; the bot (seat 0) holds the
        // defender-side min-0 redirect pick with a 15000 WALL on its field. Redirecting wins
        // the battle outright (BULLY deleted, security untouched); declining eats two
        // security checks. The search must pick the redirect over the always-decline
        // baseline (`construct_answer` min-take).
        //
        // STRATEGY-QUALITY test (raw engine decision, no warnings): the `same_question`
        // gate regression lives in api's `hard_bot_takes_..._via_the_drive` (projected
        // decision WITH warnings) and in `warned_decision_still_passes_the_gate` below.
        let reg = test_registry();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT (seat 1) is the turn player / attacker
        g.memory = -3;
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-WALL"));
        });
        crate::edit_players(&mut g, |players| {
            players[0].security =
                vec![SecCard::down("T-FOD".into()), SecCard::down("T-FOD".into())];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BULLY"));
        });
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::Attack {
                attacker: 8,
                target: AttackTarget::Player,
            }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let d = engine.decision().expect("redirect pick pending").clone();
        assert!(
            matches!(&d.kind, DecisionKind::ChooseDigimon { options, min: 0, max: 1 , ..} if options == &vec![7]),
            "precondition: the defender-side min-0 redirect pick, got {:?}",
            d.kind
        );
        assert_eq!(
            d.chooser, 0,
            "precondition: the BOT (defender) is the chooser"
        );
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(3);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(
            matches!(choice, Some(BotChoice::Answer(Answer::Iids(ref ids))) if ids == &vec![7]),
            "the search must take the winning redirect, got {choice:?}"
        );
    }

    // The gate-fix regression at unit level: the DELIVERED decision carries delivery-layer
    // trap warnings the raw replay never re-derives — `same_question` must still accept the
    // world. (Revert `same_question` to verbatim `Decision` equality → every world is
    // rejected → heuristic fallback declines → fails.)
    #[test]
    fn warned_decision_still_passes_the_gate() {
        let reg = test_registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-WALL"));
        });
        crate::edit_players(&mut g, |players| {
            players[0].security =
                vec![SecCard::down("T-FOD".into()), SecCard::down("T-FOD".into())];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BULLY"));
        });
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::Attack {
                attacker: 8,
                target: AttackTarget::Player,
            }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let mut d = engine.decision().expect("redirect pick pending").clone();
        // What the delivery layer does post-pause: stamp a probe warning onto the prompt.
        d.prompt.warnings = vec![engine_core::ChoiceWarning {
            blocked: None,
            source_zone: None,
            option: Some(0),
            kind: engine_core::WarningKind::SourceLeaves,
            card: Some("T-BULLY".into()),
        }];
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(3);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(
            matches!(choice, Some(BotChoice::Answer(Answer::Iids(ref ids))) if ids == &vec![7]),
            "the warned decision must still be searchable, got {choice:?}"
        );
    }

    #[test]
    fn search_takes_a_clearly_favorable_redirect_as_seat_one() {
        // The SEAT-1 mirror of the redirect fixture (the production playground repro had the
        // bot on seat 1 and it declined) — catches any seat asymmetry in
        // determinize/evaluate/search_answer.
        let reg = test_registry();
        let mut g = base_game();
        g.turn = 0; // the OPPONENT (seat 0) is the turn player / attacker
        g.memory = 3;
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(7, "T-WALL"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security =
                vec![SecCard::down("T-FOD".into()), SecCard::down("T-FOD".into())];
        });
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(8, "T-BULLY"));
        });
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::Attack {
                attacker: 8,
                target: AttackTarget::Player,
            }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let d = engine.decision().expect("redirect pick pending").clone();
        assert!(
            matches!(&d.kind, DecisionKind::ChooseDigimon { options, min: 0, max: 1 , ..} if options == &vec![7]),
            "precondition: the defender-side min-0 redirect pick, got {:?}",
            d.kind
        );
        assert_eq!(
            d.chooser, 1,
            "precondition: the BOT (seat 1, defender) is the chooser"
        );
        let view = player_view(engine.game(), 1, &reg).expect("board query settles");
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(3);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(
            matches!(choice, Some(BotChoice::Answer(Answer::Iids(ref ids))) if ids == &vec![7]),
            "the search must take the winning redirect, got {choice:?}"
        );
    }

    #[test]
    fn gate_divergence_never_stalls() {
        // Mid-action answer whose pending decision carries the revealed deck top: after
        // determinize the replay re-derives different options, so the consistency gate
        // rejects the world (possibly all retries) — the bot must still answer legally via
        // the fallback, never `None` (which would end the drive) and never hang.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-PEEK"));
        });
        // A unique top over a wide distinct pool makes re-derivation near-impossible.
        crate::edit_players(&mut g, |players| {
            players[0].deck = (0..40).map(|i| format!("X{i:02}").into()).collect();
        });
        crate::edit_players(&mut g, |players| {
            players[0].deck.push("T-BIG".into());
        }); // tail = top = the revealed card
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::ActivateMain { iid: 7 }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let d = engine.decision().expect("peek pick pending").clone();
        assert!(
            matches!(&d.kind, DecisionKind::ChooseCards { options, .. } if options == &vec!["T-BIG".to_string()]),
            "precondition: the decision must carry the true revealed top"
        );
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(5);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(
            matches!(choice, Some(BotChoice::Answer(Answer::Indices(ref idx))) if idx == &vec![0]),
            "must still produce the one legal answer, got {choice:?}"
        );
    }

    #[test]
    fn budget_exhausted_falls_back() {
        // With a zero budget the search can't expand anything — the bot must still return
        // a choice on non-empty legal (preserving the drive loop's guard-③ semantics).
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        let choice = decide_act(&SearchBot::with_config(0, 1), &g, &reg, 4);
        assert!(
            choice.is_some(),
            "zero budget must fall back, not go silent"
        );
    }

    #[test]
    fn expired_deadline_stops_searching_but_still_plays() {
        // The wall clock is a SECOND stop condition, independent of the replay budget: with a
        // generous budget but an already-elapsed deadline the search must spend nothing and
        // still return a legal choice (the drive then finishes on the heuristic). A zero
        // limit is `now + 0`, so this is deterministic — no sleeping, no host-speed guess.
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });

        let live = SearchBot::with_config(10_000, 1);
        assert!(decide_act(&live, &g, &reg, 4).is_some());
        let spent_searching = 10_000 - live.drive_budget.load(Ordering::Relaxed);
        assert!(
            spent_searching > 0,
            "precondition: without a deadline this position IS searched ({spent_searching} replays)"
        );

        let expired = SearchBot::with_config(10_000, 1).with_time_limit(Duration::ZERO);
        let choice = decide_act(&expired, &g, &reg, 4);
        assert!(
            choice.is_some(),
            "out of time must fall back, not go silent"
        );
        assert_eq!(
            expired.drive_budget.load(Ordering::Relaxed),
            10_000,
            "an expired deadline must stop the search before it burns any budget"
        );

        // …and pin the CHOKE POINT itself, not just the early-out above it. This is the check
        // that stops a search already in progress (the real case: the clock runs out mid-drive),
        // and it is the only one a `SearchBot`-level test can't distinguish — both read the same
        // deadline, so removing this one alone would still leave the assertions above passing.
        let (cont, _view, legal) = act_root(&g, &reg);
        let edge = || SimEdge::Act(legal.first().expect("a legal action to expand").clone());
        let mut past = BotSim::new(
            &reg,
            0,
            100,
            Instant::now().checked_sub(Duration::from_secs(1)),
        );
        assert!(
            past.step(&cont, edge()).is_none(),
            "an elapsed deadline must refuse the expansion even with budget to spare"
        );
        assert_eq!(past.used(), 0, "a refused expansion must not be charged");
        let mut live = BotSim::new(&reg, 0, 100, None);
        assert!(
            live.step(&cont, edge()).is_some(),
            "control: the same expansion succeeds with no deadline"
        );
    }

    #[test]
    fn pregame_falls_back_to_heuristic() {
        // While the §5-2 pre-game is in flight the committed game is a placeholder and a
        // replay would re-deal from the TRUE seed — the search must not touch it.
        let reg = card_registry();
        let deck = Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        };
        let (engine, res) = Engine::begin(deck.clone(), deck, 0, 1, &reg);
        assert!(matches!(res, StepResult::AwaitDecision));
        let cont = engine.snapshot();
        assert!(cont.pregame.is_some());
        let d = engine.decision().expect("mulligan").clone();
        let view = player_view(engine.game(), d.chooser, &reg).expect("board query settles");
        let bot = SearchBot::new();
        let mut rng = SplitMix64::seeded(1);
        let choice = bot.decide_with_cont(
            BotInput::Answer {
                view: &view,
                decision: &d,
            },
            Some(&cont),
            &reg,
            &mut rng,
        );
        assert!(matches!(choice, Some(BotChoice::Answer(_))));
    }

    #[test]
    fn search_is_deterministic_for_a_seed() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BLK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("T-FOD".into())];
        });
        let a = decide_act(&SearchBot::new(), &g, &reg, 9);
        let b = decide_act(&SearchBot::new(), &g, &reg, 9);
        match (a, b) {
            (Some(BotChoice::Act(x)), Some(BotChoice::Act(y))) => {
                assert_eq!(x, y, "same seed must reproduce the same choice");
            }
            other => panic!("expected two Act choices, got {other:?}"),
        }
    }

    struct FixedScorer;
    impl Scorer for FixedScorer {
        fn iid_score(&self, iid: Iid) -> i64 {
            i64::from(iid) * 1000
        }
    }

    #[test]
    fn enumerate_answers_covers_yesno_and_sum_capped_greedy() {
        let mut rng = SplitMix64::seeded(1);
        let yn = enumerate_answers(&DecisionKind::YesNo, &[], &FixedScorer, &mut rng, 6);
        assert!(yn.contains(&Answer::Bool(false)) && yn.contains(&Answer::Bool(true)));

        // Greedy under the cap: iids 3,2,1 score 3000/2000/1000 — cap 5000 takes [3, 2].
        let kind = DecisionKind::ChooseDigimonSumCapped {
            options: vec![1, 2, 3],
            values: vec![1000, 2000, 3000],
            dp_cap: 5000,
            axis: SumAxis::Dp,
        };
        let out = enumerate_answers(&kind, &[], &FixedScorer, &mut rng, 6);
        assert!(
            out.contains(&Answer::Iids(vec![3, 2])),
            "greedy-under-cap candidate missing: {out:?}"
        );
        assert!(
            !out.contains(&Answer::Iids(vec![])),
            "mandatory selection cannot decline"
        );
        for axis in [SumAxis::PrintedPlayCost, SumAxis::Level] {
            let kind = DecisionKind::ChooseDigimonSumCapped {
                options: vec![1, 2, 3],
                values: vec![3, 4, 5],
                dp_cap: 7,
                axis,
            };
            let out = enumerate_answers(&kind, &[], &FixedScorer, &mut rng, 6);
            assert!(
                out.contains(&Answer::Iids(vec![3])),
                "uses shipped values: {out:?}"
            );
            assert!(!out.contains(&Answer::Iids(vec![])));
        }
    }

    #[test]
    fn enumerate_answers_covers_remaining_kinds() {
        let mut rng = SplitMix64::seeded(2);
        let n = enumerate_answers(
            &DecisionKind::ChooseNumber {
                min: 1,
                max: 4,
                sense: engine_core::NumberSense::Tradeoff,
            },
            &[],
            &FixedScorer,
            &mut rng,
            6,
        );
        assert!(
            n.contains(&Answer::Number(1)) && n.contains(&Answer::Number(4)),
            "both range ends must be candidates: {n:?}"
        );

        let m = enumerate_answers(
            &DecisionKind::ChooseMode {
                labels: ["nothing", "hatch", "move"]
                    .map(engine_core::PromptText::uniform)
                    .to_vec(),
                target_iids: Vec::new(),
                decline: None,
            },
            &[],
            &FixedScorer,
            &mut rng,
            6,
        );
        for i in 0..3 {
            assert!(m.contains(&Answer::Number(i)), "mode {i} missing: {m:?}");
        }

        let c = enumerate_answers(
            &DecisionKind::ChooseCards {
                locations: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                options: vec!["A".into(), "B".into(), "C".into()],
                min: 0,
                max: 2,
                zones: Vec::new(),
                name_keys: Vec::new(),
                allow_none: false,
            },
            &[],
            &FixedScorer,
            &mut rng,
            6,
        );
        assert!(c.contains(&Answer::Indices(vec![])), "decline: {c:?}");
        assert!(
            c.contains(&Answer::Indices(vec![0, 1])),
            "take-max prefix: {c:?}"
        );

        // values [3, 5, 2], cap 5 — greedy biggest-first takes only index 1.
        let cs = enumerate_answers(
            &DecisionKind::ChooseCardsSumCapped {
                piles: Vec::new(),
                positions: Vec::new(),
                zones: vec![],
                options: vec!["A".into(), "B".into(), "C".into()],
                values: vec![3, 5, 2],
                cap: 5,
                min_total: 0,
                min_count: 0,
                max_count: None,
                owners: Vec::new(),
                locations: Vec::new(),
                axis: SumAxis::PrintedPlayCost,
            },
            &[],
            &FixedScorer,
            &mut rng,
            6,
        );
        assert!(cs.contains(&Answer::Indices(vec![])), "decline: {cs:?}");
        assert!(
            cs.contains(&Answer::Indices(vec![1])),
            "greedy-under-cap: {cs:?}"
        );
    }

    #[test]
    fn expert_finds_immediate_lethal() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        let choice = decide_act(&SearchBot::expert(), &g, &reg, 1);
        assert!(
            matches!(
                choice,
                Some(BotChoice::Act(Action::Attack {
                    target: AttackTarget::Player,
                    ..
                }))
            ),
            "expert must take the lethal attack, got {choice:?}"
        );
    }

    #[test]
    fn expert_is_deterministic_for_a_seed() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BLK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("T-FOD".into())];
        });
        let a = decide_act(&SearchBot::expert(), &g, &reg, 9);
        let b = decide_act(&SearchBot::expert(), &g, &reg, 9);
        match (a, b) {
            (Some(BotChoice::Act(x)), Some(BotChoice::Act(y))) => {
                assert_eq!(x, y, "same seed must reproduce the same expert choice");
            }
            other => panic!("expected two Act choices, got {other:?}"),
        }
    }

    // The Level-2 sampling loop is real work, not a facade: with the SAME generous budget,
    // a 3-world bot must burn well over what the single-world bot does on an identical
    // board (each world re-values every candidate). Revert the `for _ in 0..samples` loop
    // (or collapse it to one world) → both consume the same → this fails.
    #[test]
    fn expert_samples_consume_proportional_budget() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-BIG".into(), "T-RUSH".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("T-FOD".into())];
        });
        let used_of = |samples: u32| {
            let bot = SearchBot::with_config(100_000, samples);
            let _ = decide_act(&bot, &g, &reg, 11);
            100_000 - bot.drive_budget.load(Ordering::Relaxed)
        };
        let one = used_of(1);
        let three = used_of(3);
        assert!(one > 0, "the single-world search must expand something");
        assert!(
            three >= one * 2,
            "3 worlds must cost well over 1 world (one={one}, three={three})"
        );
    }

    // Answer-mode twin of the budget-proportionality proof: the per-world consistency
    // gate + enumeration must run once PER world. Collapse `search_answer`'s sample loop
    // to a single world → both consume the same → this fails.
    #[test]
    fn expert_answer_samples_consume_proportional_budget() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-GIFT"));
        });
        let cont = Continuation {
            committed: g,
            in_flight: Some(Action::ActivateMain { iid: 7 }),
            answers: vec![],
            pregame: None,
        };
        let engine = Engine::restore(cont.clone(), &reg);
        let d = engine.decision().expect("yesno pending").clone();
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        let used_of = |samples: u32| {
            let bot = SearchBot::with_config(100_000, samples);
            let mut rng = SplitMix64::seeded(13);
            let _ = bot.decide_with_cont(
                BotInput::Answer {
                    view: &view,
                    decision: &d,
                },
                Some(&cont),
                &reg,
                &mut rng,
            );
            100_000 - bot.drive_budget.load(Ordering::Relaxed)
        };
        let one = used_of(1);
        let three = used_of(3);
        assert!(
            one > 0,
            "the single-world answer search must expand something"
        );
        assert!(
            three >= one * 2,
            "3 worlds must cost well over 1 world (one={one}, three={three})"
        );
    }

    // The aggregation itself (not just the loop): votes must ACCUMULATE across worlds.
    // A consistent avg-40 candidate must beat a candidate whose LAST world spiked to 50
    // but whose average ties at 40 (tie keeps the first). Replace `Vote::add`'s `+=` with
    // an overwrite (last-world-wins) → B's spike wins → this fails.
    #[test]
    fn best_average_accumulates_across_worlds_and_keeps_first_on_ties() {
        let mut votes = vec![Vote::default(), Vote::default()];
        for _ in 0..3 {
            votes[0].add(40); // A: 40, 40, 40 → avg 40
        }
        for v in [35, 35, 50] {
            votes[1].add(v); // B: avg 40 too — but last-world overwrite would read 50
        }
        assert_eq!(
            best_average(&votes),
            Some(0),
            "tie on averages keeps the first"
        );

        // Negative sums: cross-multiplied compares must still order correctly.
        let mut votes = vec![Vote::default(), Vote::default()];
        votes[0].add(-3); // avg -3
        votes[1].add(-10);
        votes[1].add(0); // avg -5
        assert_eq!(best_average(&votes), Some(0), "-3 beats -5");

        // Zero-vote candidates (budget death before valuation) never compete.
        let votes = vec![Vote::default(), {
            let mut v = Vote::default();
            v.add(-100);
            v
        }];
        assert_eq!(
            best_average(&votes),
            Some(1),
            "unvalued candidate must not win"
        );
        assert_eq!(
            best_average(&[Vote::default()]),
            None,
            "no votes ⇒ no choice"
        );
    }

    #[test]
    #[ignore] // calibration: run with -- --ignored --nocapture to (re)measure the budget constants
    fn timing_calibration() {
        let reg = test_registry();
        let mut g = base_game();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(7, "T-ATK"));
        });
        crate::edit_players(&mut g, |players| {
            players[0].hand = vec!["T-BIG".into(), "T-RUSH".into(), "T-FOD".into()];
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(8, "T-BLK"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security =
                vec![SecCard::down("T-FOD".into()), SecCard::down("T-FOD".into())];
        });
        let start = std::time::Instant::now();
        let mut decides = 0u32;
        for seed in 0..20u64 {
            let _ = decide_act(&SearchBot::new(), &g, &reg, seed);
            decides += 1;
        }
        let per = start.elapsed() / decides;
        println!("avg decide (budget {BUDGET_PER_DECIDE}): {per:?}");
    }
}
