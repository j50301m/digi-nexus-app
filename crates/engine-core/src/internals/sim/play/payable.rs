//! Explore actual payment preparation, stopping before the target's payment or entry.

use super::*;
#[cfg(test)]
use crate::decision::candidates::sets;
use crate::decision::candidates::visit_answers;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[cfg(test)]
thread_local! { static PREPARATION_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
thread_local! { static PREPARATION_ROOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

type PaymentCache = Rc<RefCell<HashMap<Vec<u8>, Payability>>>;

#[derive(Clone)]
pub(in crate::internals::sim) struct PaymentProbe {
    cache: PaymentCache,
    visited: Vec<Vec<u8>>,
    hit: Option<Payability>,
    checkpoint: Option<Rc<PaymentCheckpoint>>,
}

// Proof-only state at a complete responder boundary. No closure, Applied frame or
// source reservation is replayed: the reserved card is only read by the suffix.
struct PaymentCheckpoint {
    game: Game,
    decisions: DecisionState,
    used: usize,
    next_frame: u64,
    read_invocations: usize,
    asking_read_scope: Option<(usize, usize)>,
    rule_attacks: Vec<(Option<usize>, attack::AttackContinuation)>,
    probe: ProbeRun,
    responders: Vec<PlayResponder>,
    position: usize,
    window: PlayWindow,
    declined: [bool; 2],
    player: Pid,
    card: CardId,
    generation: u32,
}

impl PaymentCheckpoint {
    fn restore(&self, sim: &mut Sim<'_>) {
        sim.decisions = self.decisions.clone();
        sim.used = self.used;
        sim.next_frame = self.next_frame;
        sim.read_invocations = self.read_invocations;
        sim.asking_read_scope = self.asking_read_scope;
        sim.pending_effect_attacks = self.rule_attacks.clone();
        sim.probe = Some(self.probe.clone());
    }

    fn run(&self, sim: &mut Sim<'_>) -> Result<Option<Option<i32>>, NeedDecision> {
        let window = sim.poll_play_responders(
            self.player,
            &self.card,
            &self.responders,
            self.position,
            self.window,
            self.declined,
            self.generation,
        )?;
        if sim.game.result.is_some() {
            return Ok(None);
        }
        let cost = sim.read_op_query(|r| r.effective_play_cost(self.player, &self.card))?;
        Ok(Some(cost.map(|cost| (cost - window.reduction).max(0))))
    }
}

impl Sim<'_> {
    // All remaining programs only detach under-cards. They neither remove a Top lock,
    // change memory, nor run the pending triggers their moves create. With no opaque
    // pricing callback, a currently unaffordable fixed amount cannot become affordable.
    fn locked_native_suffix(
        &self,
        player: Pid,
        card: &CardId,
        responders: &[PlayResponder],
        reduction: i32,
    ) -> Option<Payability> {
        if !responders.iter().all(|program| {
            program.stage.is_some()
                && program
                    .effect
                    .is_some_and(|effect| effect.condition.is_none())
        }) {
            return None;
        }
        let def = self.registry.get(card)?;
        let price = def.play_cost.raw()?;
        if !def.play_cost_mods.is_empty()
            || (price - reduction).max(0) <= 10 + crate::memory_from(&*self.game, player)
        {
            return None;
        }
        crate::state::rule_lock_source_matching_on(
            self.board(player),
            self.registry,
            |lock, _| matches!(lock, RuleLock::PlayCostReduction),
            |rule| rule.active_at == ActiveAt::Top && rule.condition.is_none(),
        )
        .map(|_| Payability::Unpayable)
    }

    // Cache only between complete responders: no Then captures or unfinished Applied frames.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn payment_boundary(
        &mut self,
        player: Pid,
        card: &CardId,
        responders: &[PlayResponder],
        position: usize,
        window: PlayWindow,
        declined: [bool; 2],
        generation: u32,
    ) -> Option<NeedDecision> {
        let probe = self.probe.as_ref()?;
        if probe.payment.is_none()
            || self.applying_read_root.is_some()
            || self
                .pending_effect_attacks
                .iter()
                .any(|(root, _)| root.is_some())
            || !self.apply_frames.is_empty()
            || self
                .immediate_window
                .as_ref()
                .is_some_and(|window| window.has_pending_state())
            || self.redirect_depth != 0
        {
            return None;
        }
        if probe.after_answer(self.used)
            && self.used >= self.answers.len()
            && !probe.hidden_exit
            && !probe.ordering_stop
            && let Some(hit) =
                self.locked_native_suffix(player, card, &responders[position..], window.reduction)
        {
            let stop = probe.pause(&PROBE_UNKNOWN);
            self.probe.as_mut().unwrap().payment.as_mut().unwrap().hit = Some(hit);
            return Some(stop);
        }
        // Saving a complete responder entrance does not prove any answer. In particular,
        // at_question must retain the entrance before its later known answers are replayed.
        // Existence-cache lookup remains forbidden until that entire prefix is consumed.
        let key = if probe.after_answer(self.used) && self.used >= self.answers.len() {
            // Only completed staging is preparation output: the earlier picker order
            // still supplies the placement question's default and cannot be collapsed.
            // Only this proof key forgets order; execution and checkpoints keep it.
            let mut key_board = self.game.clone();
            key_board
                .pending_play_under_cards
                .sort_by_key(|card| card.identity);
            serde_json::to_vec(&(
                &key_board,
                &self.decisions,
                &self.pending_effect_attacks,
                self.next_frame,
                self.read_invocations,
                position,
                window,
                declined,
                generation,
                responders
                    .iter()
                    .map(|program| {
                        (
                            &program.responder.source,
                            program.responder.effect_idx,
                            program.responder.origin.clone(),
                            &program.event,
                            program.member,
                        )
                    })
                    .collect::<Vec<_>>(),
                probe.asking_read_scope,
                probe.baseline_sequence,
            ))
            .ok()
        } else {
            None
        };
        if let Some(key) = key.as_ref() {
            let hit = probe
                .payment
                .as_ref()
                .and_then(|p| p.cache.borrow().get(key).copied());
            if let Some(hit) = hit {
                let stop = probe.pause(&PROBE_UNKNOWN);
                self.probe.as_mut().unwrap().payment.as_mut().unwrap().hit = Some(hit);
                return Some(stop);
            }
        }
        let mut saved_probe = probe.clone();
        // Avoid retaining prior checkpoints/cache ownership recursively.
        saved_probe.payment = None;
        let checkpoint = Rc::new(PaymentCheckpoint {
            game: self.game.clone(),
            decisions: self.decisions.clone(),
            used: self.used,
            next_frame: self.next_frame,
            read_invocations: self.read_invocations,
            asking_read_scope: self.asking_read_scope,
            rule_attacks: self.pending_effect_attacks.clone(),
            probe: saved_probe,
            responders: responders.to_vec(),
            position,
            window,
            declined,
            player,
            card: card.clone(),
            generation,
        });
        let payment = self.probe.as_mut().and_then(|p| p.payment.as_mut())?;
        payment.checkpoint = Some(checkpoint);
        if let Some(key) = key {
            payment.visited.push(key);
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::internals::sim) enum Payability {
    Payable,
    Unpayable,
    Unknown,
    /// The candidate tape was rejected by the real parser, not by its payment.
    InvalidAnswer,
}

pub(super) fn hand_play(
    game: &Game,
    registry: &Registry,
    player: Pid,
    index: usize,
    prefix: &[Answer],
) -> Payability {
    #[cfg(test)]
    let _quiet = crate::trace::suppress();
    explore(
        game,
        registry,
        player,
        index,
        &mut prefix.to_vec(),
        prefix.len(),
        &Rc::default(),
        None,
    )
}

/// The current question's preceding disclosures have already happened. Only future
/// reads after its answer are speculative; do not classify that history as unknown.
pub(super) fn at_question(
    game: &Game,
    registry: &Registry,
    player: Pid,
    index: usize,
    prefix: &[Answer],
) -> Payability {
    #[cfg(test)]
    let _quiet = crate::trace::suppress();
    explore(
        game,
        registry,
        player,
        index,
        &mut prefix.to_vec(),
        prefix.len() + 1,
        &Rc::default(),
        None,
    )
}

// Replay inputs and the optional responder checkpoint belong to the same search.
#[allow(clippy::too_many_arguments)]
fn explore(
    game: &Game,
    registry: &Registry,
    player: Pid,
    index: usize,
    answers: &mut Vec<Answer>,
    known_prefix: usize,
    cache: &PaymentCache,
    checkpoint: Option<&PaymentCheckpoint>,
) -> Payability {
    #[cfg(test)]
    PREPARATION_VISITS.with(|visits| {
        visits.set(visits.get() + 1);
        if visits.get() == 20_000 {
            let cache = cache.borrow();
            let mut positions = std::collections::BTreeMap::new();
            for key in cache.keys() {
                let value: serde_json::Value = serde_json::from_slice(key).unwrap();
                *positions
                    .entry(value[5].as_u64().unwrap())
                    .or_insert(0usize) += 1;
            }
            eprintln!(
                "preparation visits=20000 cached boundaries={} by_position={positions:?}",
                cache.len()
            );
        }
    });
    let mut draft = checkpoint.map_or_else(|| game.clone(), |c| c.game.clone());
    let mut sim = Sim::new(&mut draft, registry, answers);
    if let Some(checkpoint) = checkpoint {
        checkpoint.restore(&mut sim);
    } else {
        let mut probe = ProbeRun::new(player, known_prefix.saturating_sub(1));
        probe.deep = known_prefix == 0;
        probe.effect_stop = false;
        probe.hidden_stop = true;
        probe.read_stop = true;
        sim.probe = Some(probe);
    }
    sim.probe.as_mut().unwrap().payment = Some(PaymentProbe {
        cache: cache.clone(),
        visited: Vec::new(),
        hit: None,
        checkpoint: None,
    });
    let prepared = if let Some(checkpoint) = checkpoint {
        checkpoint.run(&mut sim)
    } else {
        #[cfg(test)]
        PREPARATION_ROOTS.with(|roots| roots.set(roots.get() + 1));
        sim.prepare_hand_play(player, index, 0)
            .map(|p| p.map(|p| p.amount))
    };
    let payment = sim.probe.as_mut().and_then(|p| p.payment.take());
    if let Some(hit) = payment.as_ref().and_then(|p| p.hit) {
        return hit;
    }
    let faulted = sim.take_fault().is_some();
    let stopped = sim
        .probe
        .as_ref()
        .is_some_and(|p| p.hidden_exit || p.ordering_stop);
    let consumed = sim.answers_consumed();
    let unordered = sim.decisions.is_unordered(consumed);
    let capacity = 10 + crate::memory_from(&*sim.game, player);
    drop(sim);
    let result = (|| {
        if faulted || stopped {
            return Payability::Unknown;
        }
        match prepared {
            Ok(Some(prepared)) => {
                if prepared.is_none_or(|amount| amount <= capacity) {
                    Payability::Payable
                } else {
                    Payability::Unpayable
                }
            }
            Ok(None) => Payability::Unpayable,
            Err(pause) => {
                let decision = pause.0;
                if consumed < answers.len() {
                    return Payability::InvalidAnswer; // Keep parser rejection separate from payment.
                }
                // Another player's decision cannot be committed on behalf of this payer.
                if decision.chooser != player {
                    return Payability::Unknown;
                }
                let mut result = Payability::Unpayable;
                let supported = visit_answers(&decision.kind, unordered, &mut |answer| {
                    answers.push(answer);
                    let branch = explore(
                        game,
                        registry,
                        player,
                        index,
                        answers,
                        known_prefix,
                        cache,
                        payment
                            .as_ref()
                            .and_then(|p| p.checkpoint.as_deref())
                            .or(checkpoint),
                    );
                    answers.pop();
                    match branch {
                        Payability::Payable => {
                            result = branch;
                            true
                        }
                        Payability::Unknown => {
                            result = branch;
                            true
                        }
                        Payability::Unpayable | Payability::InvalidAnswer => false,
                    }
                });
                if supported {
                    result
                } else {
                    Payability::Unknown
                }
            }
        }
    })();
    if result != Payability::InvalidAnswer
        && let Some(payment) = payment
    {
        let mut cache = cache.borrow_mut();
        for key in payment.visited {
            cache.insert(key, result);
        }
    }
    result
}

impl Sim<'_> {
    /// Keep the pending ancestry only while preparing; entry/draw and the parent's
    /// independent continuation run after this scope has left the stack.
    pub(in crate::internals::sim) fn with_payment_preparation<T>(
        &mut self,
        payer: Pid,
        prepare: impl FnOnce(&mut Self) -> Result<Option<T>, NeedDecision>,
        amount: impl FnOnce(&T) -> Option<i32>,
    ) -> Result<Option<T>, NeedDecision> {
        let scope = PaymentScope {
            ordinal: self.payments.next,
            payer,
        };
        self.payments.next += 1;
        self.payments.active.push(scope);
        let parent_insufficient = std::mem::take(&mut self.payments.insufficient_memory);
        let result = prepare(self);
        let insufficient =
            std::mem::replace(&mut self.payments.insufficient_memory, parent_insufficient);
        if result.is_err() && self.payments.question.is_empty() {
            self.payments.question = self.payments.active.clone();
        }
        self.payments.active.pop();
        if self.game.result.is_some() {
            return Ok(None);
        }
        if self.payments.target == Some(scope)
            && let Ok(prepared) = &result
            && let Some(probe) = self.probe.as_ref()
        {
            self.payments.result = Some(match prepared {
                Some(prepared)
                    if amount(prepared).is_none_or(|amount| {
                        amount <= 10 + crate::memory_from(&*self.game, payer)
                    }) =>
                {
                    Payability::Payable
                }
                None if !insufficient => Payability::Unknown, // Aborted; no payable price exists.
                _ => Payability::Unpayable,
            });
            // Proof stops before paying or entering this target. A nested preparation
            // is not the target and therefore still pays before its parent can finish.
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        result
    }

    /// Record only an actual memory shortfall, not source loss or failed requirements.
    /// This flag belongs to the innermost preparation and is restored on return.
    pub(in crate::internals::sim) fn preparation_can_pay(&mut self, payer: Pid, cost: i32) -> bool {
        let enough = cost <= 10 + crate::memory_from(&*self.game, payer);
        if !enough {
            self.payments.insufficient_memory = true;
        }
        enough
    }

    pub(crate) fn payment_question(&self) -> Vec<PaymentScope> {
        self.payments.question.clone()
    }
}

fn root_payment(
    game: &Game,
    registry: &Registry,
    action: &Action,
    target: PaymentScope,
    answers: &mut Vec<Answer>,
    known_prefix: usize,
) -> Payability {
    root_preparation(
        game,
        registry,
        PaymentRoot::Action(action),
        target,
        answers,
        known_prefix,
    )
}

#[derive(Clone, Copy)]
enum PaymentRoot<'a> {
    Action(&'a Action),
    HandEffect {
        player: Pid,
        hand_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&'a crate::decision::gateway::DecisionState>,
    },
    PrintedHandEffect {
        player: Pid,
        hand_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&'a crate::decision::gateway::DecisionState>,
    },
    TrashEffect {
        player: Pid,
        trash_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&'a crate::decision::gateway::DecisionState>,
    },
    AppFusionEffect {
        player: Pid,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
        prefix: Option<&'a crate::decision::gateway::DecisionState>,
    },
}

fn root_preparation(
    game: &Game,
    registry: &Registry,
    root: PaymentRoot<'_>,
    target: PaymentScope,
    answers: &mut Vec<Answer>,
    known_prefix: usize,
) -> Payability {
    let mut draft = game.clone();
    let mut sim = Sim::new(&mut draft, registry, answers);
    let mut probe = ProbeRun::new(target.payer, known_prefix.saturating_sub(1));
    probe.deep = known_prefix == 0;
    probe.effect_stop = false;
    probe.hidden_stop = true;
    probe.read_stop = true;
    sim.probe = Some(probe);
    sim.payments.target = Some(target);
    let outcome = match root {
        PaymentRoot::Action(action) => sim.run_action(action),
        PaymentRoot::HandEffect {
            player,
            hand_index,
            target,
            payment,
            prefix,
        } => {
            // Preserve acquired knowledge; old answer positions do not belong to this suffix.
            if let Some(prefix) = prefix {
                sim.decisions.information = prefix.information.clone();
            }
            sim.digivolve_with_payment(
                player,
                hand_index,
                target,
                true,
                payment,
                crate::sim::LineQuery::PLAIN,
                0,
            )
            .map(|_| ())
        }
        PaymentRoot::PrintedHandEffect {
            player,
            hand_index,
            target,
            payment,
            prefix,
        } => {
            if let Some(prefix) = prefix {
                sim.decisions.information = prefix.information.clone();
            }
            sim.digivolve_from_hand_printed_with_payment(player, target, hand_index, payment, 0)
                .map(|_| ())
        }
        PaymentRoot::TrashEffect {
            player,
            trash_index,
            target,
            payment,
            prefix,
        } => {
            if let Some(prefix) = prefix {
                sim.decisions.information = prefix.information.clone();
            }
            sim.digivolve_from_trash_with_payment(player, target, trash_index, payment, 0)
                .map(|_| ())
        }
        PaymentRoot::AppFusionEffect {
            player,
            source,
            target,
            link_from,
            prefix,
        } => {
            if let Some(prefix) = prefix {
                sim.decisions.information = prefix.information.clone();
            }
            sim.app_fusion_by_effect(player, source, target, link_from, 0)
                .map(|_| ())
        }
    };
    let faulted = sim.take_fault().is_some();
    let stopped = sim
        .probe
        .as_ref()
        .is_some_and(|p| p.hidden_exit || p.ordering_stop);
    let consumed = sim.answers_consumed();
    let unordered = sim.decisions.is_unordered(consumed);
    let hit = sim.payments.result;
    drop(sim);
    if faulted || stopped {
        return Payability::Unknown;
    }
    if consumed < answers.len() {
        return Payability::InvalidAnswer;
    }
    if let Some(hit) = hit {
        return hit;
    }
    let Err(pause) = outcome else {
        return Payability::Unknown; // The designated preparation was never reached.
    };
    let decision = pause.0;
    if decision.chooser != target.payer {
        return Payability::Unknown;
    }
    let mut result = Payability::Unpayable;
    let supported = visit_answers(&decision.kind, unordered, &mut |answer| {
        answers.push(answer);
        let branch = root_preparation(game, registry, root, target, answers, known_prefix);
        answers.pop();
        match branch {
            Payability::Unpayable | Payability::InvalidAnswer => false,
            _ => {
                result = branch;
                true
            }
        }
    });
    if supported {
        result
    } else {
        Payability::Unknown
    }
}

impl Sim<'_> {
    /// Explore only this effect's proposed payment on its already-executed prefix board.
    pub(in crate::internals) fn effect_hand_digivolution_allows(
        board: Board<'_>,
        registry: &Registry,
        hand_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&crate::decision::gateway::DecisionState>,
    ) -> bool {
        let player = board.viewer();
        let reader = Reader::on(board, registry);
        if reader
            .digivolve_line_costs(player, hand_index, target, crate::sim::LineQuery::PLAIN)
            .is_empty()
        {
            return false;
        }
        // A speculative suffix executes this child in its enclosing payment proof.
        // Historical selections must keep their actual payable candidate set: adding
        // an unaffordable source would change the meaning of their saved indices.
        // A historical check starts a deep probe, whose suffix takes this early exit.
        if board
            .probe_reads()
            .is_some_and(|reads| reads.is_speculative())
        {
            return true;
        }
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        root_preparation(
            board.raw(),
            registry,
            PaymentRoot::HandEffect {
                player,
                hand_index,
                target,
                payment,
                prefix,
            },
            PaymentScope {
                ordinal: 0,
                payer: player,
            },
            &mut Vec::new(),
            0,
        ) != Payability::Unpayable
    }

    /// Keep printed-source qualification and execution identical for this Hand slot.
    pub(in crate::internals) fn effect_printed_hand_digivolution_allows(
        board: Board<'_>,
        registry: &Registry,
        hand_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&crate::decision::gateway::DecisionState>,
    ) -> bool {
        let player = board.viewer();
        if !Reader::on(board, registry)
            .printed_hand_digivolution_qualified(player, hand_index, target)
        {
            return false;
        }
        if board
            .probe_reads()
            .is_some_and(|reads| reads.is_speculative())
        {
            return true; // The enclosing preparation executes this child on its own prefix.
        }
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        root_preparation(
            board.raw(),
            registry,
            PaymentRoot::PrintedHandEffect {
                player,
                hand_index,
                target,
                payment,
                prefix,
            },
            PaymentScope {
                ordinal: 0,
                payer: player,
            },
            &mut Vec::new(),
            0,
        ) != Payability::Unpayable
    }

    /// Reuse the same search, but execute the printed trash-source preparation.
    pub(in crate::internals) fn effect_trash_digivolution_allows(
        board: Board<'_>,
        registry: &Registry,
        trash_index: usize,
        target: Iid,
        payment: DigivolvePayment,
        prefix: Option<&crate::decision::gateway::DecisionState>,
    ) -> bool {
        let player = board.viewer();
        if !Reader::on(board, registry).trash_digivolution_qualified(player, trash_index, target) {
            return false;
        }
        // An enclosing real search will execute this child on its own prefix.
        if board
            .probe_reads()
            .is_some_and(|reads| reads.is_speculative())
        {
            return true;
        }
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        root_preparation(
            board.raw(),
            registry,
            PaymentRoot::TrashEffect {
                player,
                trash_index,
                target,
                payment,
                prefix,
            },
            PaymentScope {
                ordinal: 0,
                payer: player,
            },
            &mut Vec::new(),
            0,
        ) != Payability::Unpayable
    }

    /// Explore the native AppFusion preparation on the effect's current prefix board.
    pub(in crate::internals) fn effect_app_fusion_allows(
        board: Board<'_>,
        registry: &Registry,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
        prefix: Option<&crate::decision::gateway::DecisionState>,
    ) -> bool {
        let player = board.viewer();
        if Reader::on(board, registry)
            .app_fusion_match_from(player, source, target, link_from)
            .is_none()
        {
            return false;
        }
        if board
            .probe_reads()
            .is_some_and(|reads| reads.is_speculative())
        {
            return true; // The enclosing real preparation will execute this child.
        }
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        root_preparation(
            board.raw(),
            registry,
            PaymentRoot::AppFusionEffect {
                player,
                source,
                target,
                link_from,
                prefix,
            },
            PaymentScope {
                ordinal: 0,
                payer: player,
            },
            &mut Vec::new(),
            0,
        ) != Payability::Unpayable
    }

    /// Qualification remains with Reader. This only excludes declarations whose real
    /// preparation has no payable path; hidden/opponent decisions and legal aborts stay unknown.
    pub(crate) fn declaration_payment_allows(
        game: &Game,
        registry: &Registry,
        action: &Action,
    ) -> bool {
        let payer = match action {
            Action::UseOption { player, .. }
            | Action::Digivolve { player, .. }
            | Action::DnaDigivolve { player, .. }
            | Action::BurstDigivolve { player, .. }
            | Action::Link { player, .. }
            | Action::AppFusion { player, .. } => *player,
            _ => return true,
        };
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        root_payment(
            game,
            registry,
            action,
            PaymentScope { ordinal: 0, payer },
            &mut Vec::new(),
            0,
        ) != Payability::Unpayable
    }

    fn question_payment_result(
        game: &Game,
        registry: &Registry,
        action: &Action,
        target: PaymentScope,
        answers: &[Answer],
        at_question: bool,
    ) -> Payability {
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        // Preserve the certified Play responder checkpoints. They describe the root
        // Play preparation only, never an incidental child of a different payment.
        if target.ordinal == 0
            && let Action::PlayFromHand { player, idx } = action
            && *player == target.payer
        {
            return if at_question {
                super::payable::at_question(game, registry, *player, *idx, answers)
            } else {
                hand_play(game, registry, *player, *idx, answers)
            };
        }
        root_payment(
            game,
            registry,
            action,
            target,
            &mut answers.to_vec(),
            answers.len() + usize::from(at_question),
        )
    }

    pub(crate) fn preparation_answer_allowed(
        game: &Game,
        registry: &Registry,
        action: &Action,
        scopes: &[PaymentScope],
        chooser: Pid,
        answers: &[Answer],
        answer: &Answer,
    ) -> bool {
        let Some(target) = scopes.iter().find(|scope| scope.payer == chooser).copied() else {
            return true;
        };
        let mut prefix = answers.to_vec();
        prefix.push(answer.clone());
        Self::question_payment_result(game, registry, action, target, &prefix, false)
            != Payability::Unpayable
            || Self::question_payment_result(game, registry, action, target, answers, true)
                == Payability::Unpayable
    }

    pub(crate) fn preparation_gate(
        game: &Game,
        registry: &Registry,
        action: &Action,
        scopes: &[PaymentScope],
        answers: &[Answer],
        decision: &Decision,
    ) -> (Option<bool>, Option<bool>) {
        if !matches!(
            decision.kind,
            DecisionKind::YesNo | DecisionKind::Optional { .. }
        ) {
            return (None, None);
        }
        let Some(target) = scopes
            .iter()
            .find(|scope| scope.payer == decision.chooser)
            .copied()
        else {
            return (None, None);
        };
        if matches!(decision.kind, DecisionKind::Optional { .. }) {
            let mut prefix = answers.to_vec();
            prefix.push(Answer::Optional(None));
            let declined =
                Self::question_payment_result(game, registry, action, target, &prefix, false);
            let available =
                Self::question_payment_result(game, registry, action, target, answers, true);
            return (
                None,
                (declined == Payability::Unpayable && available != Payability::Unpayable)
                    .then_some(false),
            );
        }
        let mut prefix = answers.to_vec();
        prefix.push(Answer::Bool(false));
        let no = Self::question_payment_result(game, registry, action, target, &prefix, false);
        prefix.pop();
        prefix.push(Answer::Bool(true));
        let yes = Self::question_payment_result(game, registry, action, target, &prefix, false);
        use Payability::{Payable, Unpayable};
        match (no, yes) {
            (Unpayable, Unpayable) => (None, None),
            (Unpayable, Payable) => (Some(true), Some(false)),
            (Payable, Unpayable) => (Some(false), Some(true)),
            (Unpayable, _) => (None, Some(false)),
            (_, Unpayable) => (None, Some(true)),
            _ => (None, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_card_sum_probe_preserves_all_legal_payments_and_orders() {
        let kind = DecisionKind::ChooseCardsSumCapped {
            options: vec!["A".into(), "B".into(), "C".into(), "D".into()],
            values: vec![8, 6, 3, 3],
            min_total: 9,
            min_count: 0,
            max_count: None,
            owners: Vec::new(),
            locations: Vec::new(),
            cap: 9,
            axis: SumAxis::Level,
            piles: vec![],
            positions: vec![],
            zones: vec![],
        };
        for (unordered, expected) in [
            (true, vec![vec![1, 2], vec![1, 3]]),
            (false, vec![vec![1, 2], vec![1, 3], vec![2, 1], vec![3, 1]]),
        ] {
            let mut got = Vec::new();
            assert!(visit_answers(&kind, unordered, &mut |answer| {
                let Answer::Indices(indices) = answer else {
                    panic!("expected indices")
                };
                got.push(indices);
                false
            }));
            got.sort();
            assert_eq!(got, expected);
        }
    }

    #[test]
    fn material_payment_search_prunes_invalid_prefixes_without_merging_copies() {
        let c = MaterialConstraints {
            eligible: vec![vec![0]; 32],
            capacities: vec![8],
            wildcards: vec![],
            limits: vec![],
            conflicts: (0..32)
                .flat_map(|i| {
                    (i + 1..32)
                        .filter(move |j| i / 4 == j / 4)
                        .map(move |j| [i, j])
                })
                .collect(),
        };
        let mut checked = 0;
        let mut first = vec![];
        assert!(sets(
            32,
            8,
            8,
            &mut |ix| {
                checked += 1;
                c.accepts(ix)
            },
            &mut |ix| {
                first = ix.to_vec();
                true
            }
        ));
        assert_eq!(first, vec![0, 4, 8, 12, 16, 20, 24, 28]);
        assert!(checked < 100);
        let mut copies = vec![];
        assert!(!sets(3, 1, 1, &mut |_| true, &mut |ix| {
            copies.push(ix.to_vec());
            false
        }));
        assert_eq!(copies, vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn grouped_payment_search_never_replays_over_cap_answers() {
        let kind = DecisionKind::ChooseGrouped {
            options: vec!["U1".into(), "U2".into(), "T".into()],
            groups: vec![PickGroup {
                label: GroupLabel::Text(PromptText::uniform("material")),
                eligible: vec![0, 1, 2],
                min: 0,
                max: 2,
            }],
            zones: vec![CardZone::UnderTamer, CardZone::UnderTamer, CardZone::Trash],
            locations: Vec::new(),
            zone_limits: vec![
                crate::PickZoneLimit {
                    zone: CardZone::UnderTamer,
                    max: 1,
                },
                crate::PickZoneLimit {
                    zone: CardZone::Trash,
                    max: 1,
                },
            ],
            min_total: 1,
            combos: Vec::new(),
            color_sets: Vec::new(),
            headings_always: false,
            allow_none: false,
        };
        let mut answers = Vec::new();
        assert!(visit_answers(&kind, false, &mut |answer| {
            answers.push(answer);
            false
        }));
        assert!(answers.contains(&Answer::Indices(vec![0, 2])));
        assert!(answers.contains(&Answer::Indices(vec![2, 0])));
        assert!(!answers.iter().any(|answer| matches!(answer, Answer::Indices(indices) if indices.contains(&0) && indices.contains(&1))));
    }

    static DECLARATION75_BASE: CardDef = CardDef {
        number: "T-DECLARATION75-BASE",
        name: "Declaration base",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.event.subject() == ctx.self_iid.clone()
                })),
                run: |ctx| {
                    Ok(if ctx.pick_yesno_prompt(&GATE)? {
                        crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::Suspend {
                                iid: ctx.self_iid.clone().unwrap(),
                            }],
                            replace: crate::ReplaceData::ReduceDigivolveCost(2),
                        })
                    } else {
                        crate::OutcomeData::Nothing
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DECLARATION75_OTHER: CardDef = CardDef {
        number: "T-DECLARATION75-OTHER",
        name: "Other source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static DECLARATION75_TAMER: CardDef = CardDef {
        number: "T-DECLARATION75-TAMER",
        name: "Declaration tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static DECLARATION75_INTO: CardDef = CardDef {
        number: "T-DECLARATION75-INTO",
        name: "Declaration result",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 12,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(3),
            },
            cost: 12,
        }],
        burst: Some(BurstReq {
            from_name: "Declaration base",
            return_tamer: "Declaration tamer",
            cost: 12,
        }),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| panic!("initial payment exploration reached the result effect"),
            },
        )],
        ..CardDef::EMPTY
    };

    fn declaration75_game(suspended: bool) -> (Game, Registry, [Action; 3]) {
        let registry = Registry::new(vec![
            &DECLARATION75_BASE,
            &DECLARATION75_OTHER,
            &DECLARATION75_TAMER,
            &DECLARATION75_INTO,
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 0;
        game.turn_count = 1;
        game.players[0].hand = vec![DECLARATION75_INTO.number.into()];
        game.players[0].battle = vec![
            Instance::new(1, vec![DECLARATION75_BASE.number.into()]),
            Instance::new(2, vec![DECLARATION75_OTHER.number.into()]),
            Instance::new(3, vec![DECLARATION75_TAMER.number.into()]),
        ];
        game.players[0].battle[0].suspended = suspended;
        game.next_iid = 4;
        let actions = [
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            Action::BurstDigivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
                tamer: 3,
            },
        ];
        (game, registry, actions)
    }

    static EFFECT_SESSION_GATE: PromptRef =
        PromptRef::new("Digivolve now?", "今進化する？", "現在進化？", "现在进化？");
    static EFFECT_SESSION_PICK: PromptRef =
        PromptRef::new("Choose a hand card", "手札を選ぶ", "選擇手牌", "选择手牌");
    static EFFECT_SESSION_TAIL: PromptRef = PromptRef::new(
        "Gain 1 memory afterwards?",
        "その後メモリー+1する？",
        "之後記憶體 +1？",
        "之后内存值 +1？",
    );
    static EFFECT_SESSION_INTO: CardDef = CardDef {
        number: "T-EFFECT-SESSION-INTO",
        name: "Session result",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 12,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EFFECT_SESSION_ACTOR: CardDef = CardDef {
        number: "T-EFFECT-SESSION-ACTOR",
        name: "Session actor",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }],
                        |ctx, _| {
                            let cands = crate::cards::common::normal_hand_digivolution_candidates(
                                ctx,
                                ctx.game.test_reference(1),
                                Payment::FULL,
                                |_| true,
                            );
                            if cands.is_empty() || !ctx.pick_yesno_prompt(&EFFECT_SESSION_GATE)? {
                                return Ok(crate::OutcomeData::Nothing);
                            }
                            let Some(&pick) = ctx
                                .pick_from_cards_prompt(
                                    cands.iter().map(|(_, c)| c.clone()).collect(),
                                    0,
                                    1,
                                    &EFFECT_SESSION_PICK,
                                )?
                                .first()
                            else {
                                return Ok(crate::OutcomeData::Nothing);
                            };
                            let Some(&(hand_index, _)) = cands.get(pick) else {
                                return Ok(crate::OutcomeData::Nothing);
                            };
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::EffectDigivolveFromHand {
                                    controller: ctx.controller,
                                    target: ctx.game.test_reference(1),
                                    hand_index,
                                    payment: Payment::FULL,
                                    requirements: RequirementMode::RESPECT,
                                    lines: LineScope::StandardActionRoutes,
                                    line_cost_cap: None,
                                }],
                                |ctx, _| {
                                    Ok(if ctx.pick_yesno_prompt(&EFFECT_SESSION_TAIL)? {
                                        crate::OutcomeData::Sequence(vec![
                                            crate::OpData::GainMemory {
                                                player: ctx.controller,
                                                delta: 1,
                                            },
                                        ])
                                    } else {
                                        crate::OutcomeData::Nothing
                                    })
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn effect_session_game(suspended: bool) -> (Game, Registry) {
        let (mut g, _, _) = declaration75_game(suspended);
        g.players[0].hand.clear();
        g.players[0].deck = vec![EFFECT_SESSION_INTO.number.into()];
        g.players[1].deck = vec![DECLARATION75_OTHER.number.into(); 3];
        g.players[0]
            .battle
            .push(Instance::new(4, vec![EFFECT_SESSION_ACTOR.number.into()]));
        g.next_iid = 5;
        (
            g,
            Registry::new(vec![
                &DECLARATION75_BASE,
                &DECLARATION75_OTHER,
                &DECLARATION75_TAMER,
                &EFFECT_SESSION_ACTOR,
                &EFFECT_SESSION_INTO,
            ]),
        )
    }

    #[test]
    fn effect_initial_session_uses_fresh_draw_and_keeps_parent_may_optional() {
        for suspended in [false, true] {
            let (g, reg) = effect_session_game(suspended);
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::ActivateMain { iid: 4 });
            if suspended {
                assert_eq!(step, StepResult::Idle);
            } else {
                assert_eq!(step, StepResult::AwaitDecision);
                assert_eq!(
                    e.decision().unwrap().prompt.label.as_ref(),
                    Some(EFFECT_SESSION_GATE.text())
                );
                assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
                assert!(!e.game().players[0].battle[0].suspended);
                assert_eq!(e.game().memory, 0);
                assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
            }
            assert_eq!(e.committed().players[0].hand, [EFFECT_SESSION_INTO.number]);
            assert!(e.committed().players[0].deck.is_empty());
            assert_eq!(
                e.committed().players[0].battle[0].stack(),
                &[DECLARATION75_BASE.number]
            );
            assert_eq!(e.committed().players[0].battle[0].suspended, suspended);
        }
    }

    #[test]
    fn effect_initial_session_restore_requires_actual_reduction_then_releases_parent_tail() {
        let (mut g, reg) = effect_session_game(false);
        g.next_digivolve_discount = 1;
        let action = Action::ActivateMain { iid: 4 };
        let scope = PaymentScope {
            ordinal: 0,
            payer: 0,
        };
        let prefix = vec![Answer::Bool(true), Answer::Indices(vec![0])];
        assert!(!Sim::preparation_answer_allowed(
            &g,
            &reg,
            &action,
            &[scope],
            0,
            &prefix,
            &Answer::Bool(false)
        ));
        assert!(Sim::preparation_answer_allowed(
            &g,
            &reg,
            &action,
            &[scope],
            0,
            &prefix,
            &Answer::Bool(true)
        ));
        let mut draft = g.clone();
        let mut sim = Sim::new(&mut draft, &reg, &prefix);
        let Err(NeedDecision(needed)) = sim.run_action(&action) else {
            panic!("raw preparation must reach the reducer before Engine collapse");
        };
        assert_eq!(needed.prompt.label.as_ref(), Some(GATE.text()));
        assert_eq!(
            Sim::preparation_gate(&g, &reg, &action, &[scope], &prefix, &needed),
            (Some(true), Some(false))
        );
        drop(sim);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 4 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().next_digivolve_discount, 1);
        let saved = e.snapshot();
        let mut restored = Engine::restore(saved, &reg);
        for engine in [&mut e, &mut restored] {
            assert_eq!(
                engine.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            // The only payable answer executes automatically; the independent parent tail pauses.
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(EFFECT_SESSION_TAIL.text())
            );
            assert_eq!(
                engine.decision().unwrap().prompt.unavailable_bool_answer,
                None
            );
            assert_eq!(engine.game().memory, -9);
            assert_eq!(engine.game().next_digivolve_discount, 0);
            assert!(engine.game().players[0].battle[0].suspended);
            assert_eq!(
                engine.game().players[0].battle[0]
                    .stack()
                    .last()
                    .map(String::as_str),
                Some(EFFECT_SESSION_INTO.number)
            );
            let mut tail_restored = Engine::restore(engine.snapshot(), &reg);
            assert_eq!(tail_restored.game().memory, -9);
            assert_eq!(
                tail_restored.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(tail_restored.committed()).unwrap()
            );
        }
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }

    #[test]
    fn effect_initial_session_full_price_allows_declining_reduction() {
        let (mut g, reg) = effect_session_game(false);
        g.memory = 2;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 4 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().memory, -10);
        assert!(!e.game().players[0].battle[0].suspended);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    }

    #[test]
    fn normal_hand_candidate_helper_keeps_real_slot_and_excludes_unqualified_cards() {
        let (mut g, reg) = effect_session_game(false);
        g.memory = 2;
        g.players[0].hand = vec![DECLARATION75_OTHER.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 4 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, .. } = &e.decision().unwrap().kind else {
            panic!("expected filtered hand pick");
        };
        assert_eq!(options, &vec![EFFECT_SESSION_INTO.number.to_string()]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(EFFECT_SESSION_INTO.number)
        );
        assert!(
            e.game().players[0]
                .hand
                .iter()
                .any(|card| card.number() == DECLARATION75_OTHER.number)
        );
        assert_eq!(e.game().memory, -10);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    }

    #[test]
    fn normal_hand_initial_discount_does_not_waive_incoming_requirements() {
        let (mut g, reg, _) = declaration75_game(true);
        assert!(!Sim::effect_hand_digivolution_allows(
            crate::Board::full(&g, 0),
            &reg,
            0,
            1,
            Payment::PrintedCost { discount: 1 },
            None
        ));
        assert!(Sim::effect_hand_digivolution_allows(
            crate::Board::full(&g, 0),
            &reg,
            0,
            1,
            Payment::PrintedCost { discount: 2 },
            None
        ));
        static WRONG: CardDef = CardDef {
            number: "T-NORMAL-HAND-WRONG",
            name: "Wrong requirement",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(3),
                cost: 12,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: Vec::new(),
                        replace: crate::ReplaceData::ReduceDigivolveCost(20),
                    }))
                },
            })],
            ..CardDef::EMPTY
        };
        g.players[0].hand = vec![WRONG.number.into()];
        let reg = Registry::new(vec![
            &DECLARATION75_BASE,
            &DECLARATION75_OTHER,
            &DECLARATION75_TAMER,
            &WRONG,
        ]);
        for payment in [Payment::FULL, Payment::WithoutPaying] {
            assert!(!Sim::effect_hand_digivolution_allows(
                crate::Board::full(&g, 0),
                &reg,
                0,
                1,
                payment,
                None
            ));
        }
    }

    #[test]
    fn effect_initial_candidates_use_the_same_payment_and_stop_before_target_entry() {
        let (mut g, reg, _) = declaration75_game(true);
        g.ensure_card_ids();
        let before = serde_json::to_value(&g).unwrap();
        for (payment, expected) in [
            (Payment::FULL, false),
            (Payment::Specified(0), true),
            (Payment::WithoutPaying, true),
        ] {
            assert_eq!(
                Sim::effect_hand_digivolution_allows(
                    crate::Board::full(&g, 0),
                    &reg,
                    0,
                    1,
                    payment,
                    None
                ),
                expected
            );
        }
        assert_eq!(serde_json::to_value(&g).unwrap(), before);
        // The result's When Digivolving panic sentinel must never execute in a proof.
        g.players[0].battle[0].suspended = false;
        assert!(Sim::effect_hand_digivolution_allows(
            crate::Board::full(&g, 0),
            &reg,
            0,
            1,
            Payment::FULL,
            None
        ));
    }

    #[test]
    fn effect_initial_candidates_preserve_hidden_and_opponent_unknown_paths() {
        static HIDDEN: CardDef = CardDef {
            number: "T-EFFECT-SESSION-HIDDEN",
            name: "Hidden source",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == ctx.self_iid.clone()
                    })),
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }],
                            |ctx, _| {
                                Ok(if ctx.pick_yesno_prompt(&GATE)? {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 2,
                                    }])
                                } else {
                                    crate::OutcomeData::Nothing
                                })
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OPPONENT: CardDef = CardDef {
            number: "T-EFFECT-SESSION-OPPONENT",
            name: "Opponent choice",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_for_prompt(1 - ctx.controller, &GATE)? {
                            crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 2,
                            }])
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for hidden in [false, true] {
            let (mut g, _, _) = declaration75_game(true);
            g.players[0].hand = vec![EFFECT_SESSION_INTO.number.into()];
            if hidden {
                g.players[0].battle[0] = Instance::new(1, vec![HIDDEN.number.into()]);
                g.players[0].deck = vec![DECLARATION75_OTHER.number.into()];
            } else {
                g.players[0]
                    .battle
                    .push(Instance::new(10, vec![OPPONENT.number.into()]));
            }
            let reg = Registry::new(vec![
                &DECLARATION75_BASE,
                &DECLARATION75_OTHER,
                &DECLARATION75_TAMER,
                &EFFECT_SESSION_INTO,
                &HIDDEN,
                &OPPONENT,
            ]);
            g.ensure_card_ids();
            let before = serde_json::to_value(&g).unwrap();
            assert_eq!(
                root_preparation(
                    &g,
                    &reg,
                    PaymentRoot::HandEffect {
                        player: 0,
                        hand_index: 0,
                        target: 1,
                        payment: Payment::FULL,
                        prefix: None
                    },
                    PaymentScope {
                        ordinal: 0,
                        payer: 0
                    },
                    &mut Vec::new(),
                    0
                ),
                Payability::Unknown,
                "hidden/opponent uncertainty must not become a payment receipt"
            );
            assert_eq!(
                root_preparation(
                    &g,
                    &reg,
                    PaymentRoot::PrintedHandEffect {
                        player: 0,
                        hand_index: 0,
                        target: 1,
                        payment: Payment::FULL,
                        prefix: None
                    },
                    PaymentScope {
                        ordinal: 0,
                        payer: 0
                    },
                    &mut Vec::new(),
                    0
                ),
                Payability::Unknown
            );
            assert!(Sim::effect_printed_hand_digivolution_allows(
                crate::Board::full(&g, 0),
                &reg,
                0,
                1,
                Payment::FULL,
                None
            ));
            assert!(Sim::effect_hand_digivolution_allows(
                crate::Board::full(&g, 0),
                &reg,
                0,
                1,
                Payment::FULL,
                None
            ));
            assert_eq!(serde_json::to_value(&g).unwrap(), before);
        }
    }

    #[test]
    fn real_bt12_090_paid_suspend_preserves_cost_when_no_initial_payable_card_remains() {
        static SOURCE: CardDef = CardDef {
            number: "T-EFFECT-SESSION-BG",
            name: "Dual source",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == ctx.self_iid.clone()
                    })),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(3),
                                }],
                                replace: crate::ReplaceData::ReduceDigivolveCost(2),
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static IMPERIAL: CardDef = CardDef {
            number: "T-EFFECT-SESSION-IMPERIAL",
            name: "インペリアルドラモン Session",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 12,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static SECURITY: CardDef = CardDef {
            number: "T-EFFECT-SESSION-SECURITY",
            name: "Security",
            card_type: CardType::Option,
            ..CardDef::EMPTY
        };
        let tamer = &crate::cards::card_bt12_090::CARD;
        let reg = Registry::new(vec![
            tamer,
            &SOURCE,
            &IMPERIAL,
            &DECLARATION75_OTHER,
            &SECURITY,
        ]);
        for available in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 0;
            g.next_iid = 20;
            g.players[0].battle = vec![
                Instance::new(1, vec![tamer.number.into()]),
                Instance::new(2, vec![SOURCE.number.into()]),
                Instance::new(3, vec![DECLARATION75_OTHER.number.into()]),
            ];
            g.players[0].battle[2].suspended = !available;
            g.players[0].hand = vec![IMPERIAL.number.into()];
            g.players[0].deck = vec![DECLARATION75_OTHER.number.into(); 3];
            g.players[1].security = vec![SECURITY.number.into()];
            if available {
                let action = Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                };
                let prefix = [
                    Answer::Optional(Some(Box::new(Answer::Bool(true)))),
                    Answer::Indices(vec![0]),
                ];
                let scope = PaymentScope {
                    ordinal: 0,
                    payer: 0,
                };
                assert!(!Sim::preparation_answer_allowed(
                    &g,
                    &reg,
                    &action,
                    &[scope],
                    0,
                    &prefix,
                    &Answer::Bool(false)
                ));
                assert!(Sim::preparation_answer_allowed(
                    &g,
                    &reg,
                    &action,
                    &[scope],
                    0,
                    &prefix,
                    &Answer::Bool(true)
                ));
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            let step = e.answer_choice(Answer::Bool(true));
            if available {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(e.game().players[0].battle[0].suspended);
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { min: 0, .. }
                ));
                // The failed No has no payable continuation; Engine executes the sole Yes.
                assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
                assert!(e.committed().players[0].battle[2].suspended);
            } else {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().players[0].hand, [IMPERIAL.number]);
            }
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(
                e.committed().players[0].battle[1]
                    .stack()
                    .last()
                    .map(String::as_str),
                Some(if available {
                    IMPERIAL.number
                } else {
                    SOURCE.number
                })
            );
            assert_eq!(e.committed().memory, if available { -10 } else { 0 });
        }
    }

    #[test]
    fn effect_initial_session_keeps_granted_and_conditional_requirement_groups() {
        static SOURCE: CardDef = CardDef {
            number: "T-EFFECT-SESSION-GRANT",
            name: "Granted source",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            digivolve_grants: &[DigivolveGrant {
                active_at: ActiveAt::Top,
                turn: TurnScope::YourTurn,
                into_name: "Session result",
                into_pred: None,
                cost: 0,
                condition: |_| true,
            }],
            ..CardDef::EMPTY
        };
        static CONDITIONAL: CardDef = CardDef {
            number: "T-EFFECT-SESSION-CONDITIONAL",
            name: "Conditional result",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            conditional_digivolve_from: &[ConditionalDigivolveFrom {
                from_name: Some("Granted source"),
                cost: 0,
                condition: |_| true,
                ..ConditionalDigivolveFrom::EFFECT_BOX
            }],
            ..CardDef::EMPTY
        };
        for conditional in [false, true] {
            let (mut g, _) = effect_session_game(false);
            let into = if conditional {
                &CONDITIONAL
            } else {
                &EFFECT_SESSION_INTO
            };
            g.players[0].battle[0] = Instance::new(1, vec![SOURCE.number.into()]);
            g.players[0].deck = vec![into.number.into()];
            let reg = Registry::new(vec![
                &SOURCE,
                into,
                &DECLARATION75_OTHER,
                &DECLARATION75_TAMER,
                &EFFECT_SESSION_ACTOR,
            ]);
            assert!(!crate::sim::digivolve_line_accepts(
                crate::Board::full(&g, g.turn),
                &reg,
                1,
                into.number
            ));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 4 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(EFFECT_SESSION_GATE.text())
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(EFFECT_SESSION_TAIL.text())
            );
            assert_eq!(
                e.game().players[0].battle[0].stack(),
                &[SOURCE.number, into.number]
            );
            assert_eq!(e.game().memory, 0);
            assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        }
    }

    #[test]
    fn initial_digivolution_list_requires_an_actual_payable_would_path() {
        for suspended in [false, true] {
            let (mut game, registry, actions) = declaration75_game(suspended);
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            let legal = crate::legal_actions(&game, &registry).expect("board query settles");
            for action in actions {
                assert_eq!(legal.contains(&action), !suspended, "{action:?}");
            }
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
        }
    }

    #[test]
    fn initial_unpayable_digivolution_action_does_not_declare_or_consume_answers() {
        let (game, registry, actions) = declaration75_game(true);
        for action in actions {
            let mut engine = Engine::new(game.clone(), &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            assert_eq!(engine.act(action.clone()), StepResult::Idle, "{action:?}");
            assert!(engine.decision().is_none());
            assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            let restored = Engine::restore(engine.snapshot(), &registry);
            assert_eq!(serde_json::to_value(restored.committed()).unwrap(), before);
        }
    }

    #[test]
    fn root_payment_stops_at_its_target_and_charges_completed_children() {
        static INTO: CardDef = CardDef {
            number: "T-PAY-NESTED-INTO",
            name: "Child",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 4,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            }],
            ..CardDef::EMPTY
        };
        static BASE: CardDef = CardDef {
            number: "T-PAY-NESTED-BASE",
            name: "Base",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[
                Effect::new(
                    When::WouldBePlayed,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::EffectDigivolveFromHand {
                                    controller: ctx.controller,
                                    target: ctx.self_iid.clone().unwrap(),
                                    hand_index: 0,
                                    payment: Payment::FULL,
                                    requirements: RequirementMode::RESPECT,
                                    lines: LineScope::StandardActionRoutes,
                                    line_cost_cap: None,
                                },
                            ]))
                        },
                    },
                ),
                Effect::new(
                    When::WouldDigivolve,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: Some(EffectCondition::AtActivation(|ctx| ctx.controller == 1)),
                        run: |ctx| {
                            let _answer = ctx.pick_yesno_prompt(&GATE)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        static PARENT: CardDef = CardDef {
            number: "T-PAY-NESTED-PARENT",
            name: "Parent",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(8),
            dp: CardNumber::new(6000),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| panic!("payment proof executed the target entry"),
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &INTO, &PARENT]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 0;
        game.players[0].hand = vec![PARENT.number.into(), INTO.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![BASE.number.into()])];
        game.next_iid = 2;
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                PaymentScope {
                    ordinal: 1,
                    payer: 0
                },
                &mut vec![],
                1
            ),
            Payability::Payable,
            "the child costs four, and stops before its payment/draw"
        );
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                PaymentScope {
                    ordinal: 0,
                    payer: 0
                },
                &mut vec![],
                1
            ),
            Payability::Unpayable,
            "the parent must account for the child's actual payment: 0 - 4 cannot pay eight"
        );
        game.memory = 2;
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                PaymentScope {
                    ordinal: 0,
                    payer: 0
                },
                &mut vec![],
                1
            ),
            Payability::Payable,
            "the parent stops before entry even when affordable"
        );
        game.memory = 0;
        assert_eq!(serde_json::to_value(&game).unwrap(), before);
        game.players[0].battle.clear();
        game.players[0].hand = vec![PARENT.number.into()];
        game.players[1].battle = vec![Instance::new(1, vec![BASE.number.into()])];
        game.players[1].hand = vec![INTO.number.into()];
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                PaymentScope {
                    ordinal: 0,
                    payer: 0
                },
                &mut vec![],
                1
            ),
            Payability::Unknown,
            "the parent's payer cannot promise an answer inside the other payer's child"
        );
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                PaymentScope {
                    ordinal: 1,
                    payer: 1
                },
                &mut vec![Answer::Bool(false)],
                1
            ),
            Payability::Payable
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        assert_eq!(engine.decision().unwrap().chooser, 1);
        assert_eq!(
            engine.decision().unwrap().prompt.unavailable_bool_answer,
            None
        );
        let restored = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(
            serde_json::to_value(restored.decision()).unwrap(),
            serde_json::to_value(engine.decision()).unwrap()
        );
    }

    #[test]
    fn effect_digivolve_requires_its_payment_but_not_the_parent_tail_may() {
        static AFTER: PromptRef = PromptRef::new(
            "Parent tail?",
            "元の効果を続ける？",
            "繼續處理原效果？",
            "继续处理原效果？",
        );
        static BASE: CardDef = CardDef {
            number: "T-PAY-DIGI-BASE",
            name: "Base",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        let iid = ctx.self_iid.clone().unwrap();
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: -5,
                            }],
                            move |ctx, _| {
                                if !ctx.pick_yesno_prompt(&GATE)? {
                                    return Ok(crate::OutcomeData::Nothing);
                                }
                                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                    cost_sequence: vec![crate::OpData::Suspend { iid }],
                                    replace: crate::ReplaceData::ReduceDigivolveCost(2),
                                }))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-PAY-DIGI-INTO",
            name: "Into",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 6,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            }],
            ..CardDef::EMPTY
        };
        static ACTOR: CardDef = CardDef {
            number: "T-PAY-DIGI-ACTOR",
            name: "Actor",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::EffectDigivolveFromHand {
                                controller: ctx.controller,
                                target: ctx.game.test_reference(1),
                                hand_index: 0,
                                payment: Payment::FULL,
                                requirements: RequirementMode::RESPECT,
                                lines: LineScope::StandardActionRoutes,
                                line_cost_cap: None,
                            }],
                            |ctx, _| {
                                Ok(if ctx.pick_yesno_prompt(&AFTER)? {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: 1,
                                    }])
                                } else {
                                    crate::OutcomeData::Nothing
                                })
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static EXTRA: CardDef = CardDef {
            number: "T-PAY-DIGI-EXTRA",
            name: "Extra Would",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: -4,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &INTO, &ACTOR, &EXTRA]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 0;
        game.turn_count = 1;
        game.players[1].deck = vec![BASE.number.into(); 2];
        game.next_iid = 3;
        game.players[0].battle = vec![
            Instance::new(1, vec![BASE.number.into()]),
            Instance::new(2, vec![ACTOR.number.into()]),
        ];
        game.players[0].hand = vec![INTO.number.into()];
        let mut failed_game = game.clone();
        failed_game.players[0]
            .battle
            .push(Instance::new(3, vec![EXTRA.number.into()]));
        failed_game.next_iid = 4;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
            AFTER.en
        );
        assert_eq!(
            engine.game().memory,
            -9,
            "one completed Would -5 and actual digivolution cost 4"
        );
        assert_eq!(
            engine.game().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(INTO.number)
        );
        let continuation = engine.snapshot();
        let mut restored = Engine::restore(continuation, &registry);
        let before = serde_json::to_value(restored.game()).unwrap();
        assert_eq!(
            restored.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(restored.game()).unwrap(), before);
        assert_eq!(
            restored.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert_eq!(
            restored.committed().memory,
            -9,
            "ordinary parent may stays optional after payment"
        );
        let mut failed = Engine::new(failed_game, &registry);
        assert_eq!(
            failed.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            failed.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            failed.decision().unwrap().prompt.label.as_ref().unwrap().en,
            GATE.en
        );
        assert_eq!(
            failed.decision().unwrap().prompt.unavailable_bool_answer,
            None
        );
        assert_eq!(failed.game().memory, -5);
        let mut failed = Engine::restore(failed.snapshot(), &registry);
        assert_eq!(
            failed.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(failed.decision().unwrap().prompt.answer_rejection, None);
        assert_eq!(
            failed.decision().unwrap().prompt.label.as_ref().unwrap().en,
            AFTER.en
        );
        assert_eq!(
            failed.game().memory,
            -9,
            "keep both actual Would steps, but charge no failed digivolution"
        );
        assert_eq!(failed.game().players[0].hand, vec![INTO.number.to_string()]);
        assert_eq!(
            failed.game().players[0].battle[0].stack(),
            &[BASE.number.to_string()]
        );
        assert_eq!(failed.answer_choice(Answer::Bool(false)), StepResult::Idle);
    }

    static GATE: PromptRef = PromptRef::new(
        "Pay the shared suspend cost?",
        "レストするコストを支払う？",
        "支付休息成本？",
        "支付休息费用？",
    );
    const REDUCE: Effect = Effect::new(
        When::WouldBePlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Suspend {
                        iid: ctx.self_iid.clone().unwrap(),
                    }],
                    replace: crate::ReplaceData::ReducePlayCost(3),
                }))
            },
        },
    );
    const SHARED: CardDef = CardDef {
        number: "T-PAY-SHARED",
        name: "Shared Cost",
        card_type: CardType::Tamer,
        effects: &[REDUCE, REDUCE],
        ..CardDef::EMPTY
    };
    const COST14: CardDef = CardDef {
        number: "T-PAY-14",
        name: "Fourteen",
        card_type: CardType::Digimon,
        play_cost: CardNumber::new(14),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };

    fn board(memory: i32) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = memory;
        game.players[0].hand = vec![COST14.number.into()];
        game.players[0]
            .battle
            .push(Instance::new(1, vec![SHARED.number.into()]));
        game.next_iid = 10;
        game
    }

    #[test]
    fn two_reducers_cannot_spend_one_suspend_twice() {
        let registry = Registry::new(vec![&COST14, &SHARED]);
        let mut game = board(0);
        assert_eq!(
            hand_play(&game, &registry, 0, 0, &[]),
            Payability::Unpayable
        );
        assert!(
            !crate::legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&Action::PlayFromHand { player: 0, idx: 0 })
        );
        game.ensure_card_ids();
        let before = serde_json::to_value(&game).unwrap();
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
    }

    #[test]
    fn either_reducer_can_pay_without_forcing_both_gates() {
        let registry = Registry::new(vec![&COST14, &SHARED]);
        let game = board(1); // One actual reduction of 3 makes the payment fit at -10.
        assert_eq!(
            hand_play(&game, &registry, 0, 0, &[Answer::Number(0)]),
            Payability::Payable
        );
        assert_eq!(
            hand_play(&game, &registry, 0, 0, &[Answer::Number(2)]),
            Payability::Unpayable
        );
        assert_eq!(
            hand_play(
                &game,
                &registry,
                0,
                0,
                &[Answer::Number(1), Answer::Bool(false)]
            ),
            Payability::Payable
        );
    }
    #[test]
    fn actual_unknown_would_is_kept_when_the_final_price_cannot_be_paid() {
        static SPEND: CardDef = CardDef {
            number: "T-PAY-SPEND",
            name: "Spend After Draw",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: -8,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static FOUR: CardDef = CardDef {
            number: "T-PAY-FOUR",
            name: "Four",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(4),
            dp: CardNumber::new(4000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&FOUR, &SHARED, &SPEND]);
        let mut game = board(0);
        game.players[0].hand = vec![FOUR.number.into()];
        game.players[0].deck = vec![SHARED.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SPEND.number.into()])];
        game.players[1].deck = vec![SHARED.number.into(); 2];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().memory,
            -8,
            "Would spending stays, but failed play pays no memory"
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == FOUR.number)
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == SHARED.number)
        );
        assert_eq!(engine.committed().players[0].battle.len(), 1);
    }

    #[test]
    fn actual_disclosure_cannot_strand_a_later_ordinary_would_question() {
        static SPEND_ASK: CardDef = CardDef {
            number: "T-PAY-SPEND-ASK",
            name: "Spend Then Ask",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::then_sequence(
                                    vec![crate::OpData::GainMemory {
                                        player: ctx.controller,
                                        delta: -8,
                                    }],
                                    |ctx, _| {
                                        if ctx.pick_yesno_prompt(&GATE)? {
                                            Ok(crate::OutcomeData::Sequence(vec![
                                                crate::OpData::GainMemory {
                                                    player: ctx.controller,
                                                    delta: 1,
                                                },
                                            ]))
                                        } else {
                                            Ok(crate::OutcomeData::Nothing)
                                        }
                                    },
                                ))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&COST14, &SHARED, &SPEND_ASK]);
        for answer in [false, true] {
            let mut game = board(4);
            game.players[0].deck = vec![SHARED.number.into()];
            game.players[0].battle = vec![Instance::new(1, vec![SPEND_ASK.number.into()])];
            game.players[1].deck = vec![SHARED.number.into(); 2];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.unavailable_bool_answer,
                None
            );
            assert_eq!(engine.answer_choice(Answer::Bool(answer)), StepResult::Idle);
            assert_eq!(engine.committed().memory, if answer { -3 } else { -4 });
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            assert!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == COST14.number)
            );
        }
    }

    #[test]
    fn unknown_draw_does_not_decide_declaration_from_hidden_contents() {
        static DRAWER: CardDef = CardDef {
            number: "T-PAY-DRAW",
            name: "Draw Before Payment",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&COST14, &DRAWER, &SHARED]);
        for hidden in [COST14.number, SHARED.number] {
            let mut game = board(0);
            game.players[0].battle = vec![Instance::new(1, vec![DRAWER.number.into()])];
            game.players[0].deck = vec![hidden.into()];
            assert_eq!(hand_play(&game, &registry, 0, 0, &[]), Payability::Unknown);
            assert_eq!(
                root_payment(
                    &game,
                    &registry,
                    &Action::PlayFromHand { player: 0, idx: 0 },
                    PaymentScope {
                        ordinal: 0,
                        payer: 0
                    },
                    &mut vec![],
                    0
                ),
                Payability::Unknown,
                "root replay must not inspect a future hidden draw",
            );
        }
    }
    #[test]
    fn would_changes_the_board_before_the_printed_price_is_read() {
        static VARIABLE: CardDef = CardDef {
            number: "T-PAY-VARIABLE",
            name: "Variable",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(8),
            dp: CardNumber::new(4000),
            play_cost_mods: &[PlayCostMod {
                reduction: |ctx| {
                    if ctx
                        .game
                        .battle(ctx.controller)
                        .any(|instance| instance.suspended())
                    {
                        4
                    } else {
                        0
                    }
                },
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&VARIABLE, &SHARED]);
        let mut game = board(8);
        game.players[0].hand = vec![VARIABLE.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            engine.committed().memory,
            7,
            "8 - (8 - actual board discount 4 - actual Would reduction 3)"
        );
    }
    #[test]
    fn unknown_payable_branch_keeps_question_but_marks_the_impossible_no() {
        static DRAW_REDUCER: CardDef = CardDef {
            number: "T-PAY-UNKNOWN",
            name: "Unknown Reduction",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno_prompt(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }],
                            |_, _| {
                                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                    cost_sequence: vec![],
                                    replace: crate::ReplaceData::ReducePlayCost(12),
                                }))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&COST14, &SHARED, &DRAW_REDUCER]);
        let mut game = board(0);
        game.players[0].battle = vec![Instance::new(1, vec![DRAW_REDUCER.number.into()])];
        game.players[0].deck = vec![SHARED.number.into()];
        game.players[1].deck = vec![SHARED.number.into(); 2];
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        let scope = PaymentScope {
            ordinal: 0,
            payer: 0,
        };
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                scope,
                &mut vec![Answer::Bool(false)],
                1
            ),
            Payability::Unpayable
        );
        assert_eq!(
            root_payment(
                &game,
                &registry,
                &action,
                scope,
                &mut vec![Answer::Bool(true)],
                1
            ),
            Payability::Unknown,
            "known question history does not make the next draw public"
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.unavailable_bool_answer,
            Some(false)
        );
        let wire = serde_json::to_value(engine.decision().unwrap()).unwrap();
        assert_eq!(wire["prompt"]["unavailable_bool_answer"], false);
        let before = serde_json::to_value(engine.snapshot()).unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), before);
        let mut engine = Engine::restore(serde_json::from_value(before).unwrap(), &registry);
        assert_eq!(
            engine.decision().unwrap().prompt.unavailable_bool_answer,
            Some(false)
        );
        let mut legacy = wire;
        legacy["prompt"]
            .as_object_mut()
            .unwrap()
            .remove("unavailable_bool_answer");
        let legacy: Decision = serde_json::from_value(legacy).unwrap();
        assert_eq!(legacy.prompt.unavailable_bool_answer, None);
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().memory, -2);
    }

    #[test]
    fn opponent_answer_is_not_a_payment_commitment() {
        static ASK: CardDef = CardDef {
            number: "T-PAY-OPPONENT",
            name: "Opponent Chooses",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if ctx.pick_yesno_for_prompt(1 - ctx.controller, &GATE)? {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 1 - ctx.controller,
                                    delta: 8,
                                },
                            ]))
                        } else {
                            Ok(crate::OutcomeData::Nothing)
                        }
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&COST14, &ASK, &SHARED]);
        for answer in [false, true] {
            let mut game = board(4);
            game.players[0].battle = vec![Instance::new(1, vec![ASK.number.into()])];
            game.players[1].deck = vec![SHARED.number.into(); 3];
            assert_eq!(
                root_payment(
                    &game,
                    &registry,
                    &Action::PlayFromHand { player: 0, idx: 0 },
                    PaymentScope {
                        ordinal: 0,
                        payer: 0
                    },
                    &mut vec![],
                    1
                ),
                Payability::Unknown,
                "the payer cannot promise the opponent's future answer",
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision().unwrap().chooser, 1);
            let snapshot = serde_json::to_value(engine.snapshot()).unwrap();
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), snapshot);
            assert_eq!(engine.decision().unwrap().prompt.answer_rejection, None);
            let mut engine = Engine::restore(serde_json::from_value(snapshot).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(answer)), StepResult::Idle);
            assert_eq!(engine.committed().memory, if answer { -4 } else { -10 });
            assert_eq!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == COST14.number),
                answer
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                if answer { 1 } else { 2 }
            );
        }
    }

    #[test]
    fn rejected_non_bool_payment_has_feedback_and_preserves_the_question() {
        let registry = Registry::new(
            ["BT13-091", "BT13-103", "BT13-080", "BT13-083", "ST1-03"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 100;
        game.players[0].hand = vec!["BT13-091".into()];
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT13-103".into()]),
            Instance::new(2, vec!["BT13-080".into()]),
            Instance::new(3, vec!["BT13-083".into()]),
        ];
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 5];
            player.security = vec!["ST1-03".into(); 3];
        }
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let original = engine.decision().unwrap().clone();
        assert!(
            matches!(original.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[2, 3])
        );
        let snapshot = serde_json::to_value(engine.snapshot()).unwrap();
        let preview = serde_json::to_value(engine.game()).unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), Some(&original));
        assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), snapshot);
        assert_eq!(serde_json::to_value(engine.game()).unwrap(), preview);
        let continuation = engine.snapshot();
        let mut invalid = continuation.answers;
        invalid.push(original.kind.selected_answer(Answer::Iids(vec![999])));
        let known = invalid.len();
        let cache = Rc::default();
        assert_eq!(
            explore(
                &continuation.committed,
                &registry,
                0,
                0,
                &mut invalid,
                known,
                &cache,
                None
            ),
            Payability::InvalidAnswer
        );
        assert!(
            cache
                .borrow()
                .values()
                .all(|result| *result != Payability::InvalidAnswer)
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), snapshot);
        assert_eq!(serde_json::to_value(engine.game()).unwrap(), preview);
        let mut rejected = engine.decision().unwrap().clone();
        assert_eq!(
            rejected.prompt.answer_rejection.take(),
            Some(AnswerRejection::CannotCompletePayment)
        );
        assert_eq!(rejected, original);
        let wire = serde_json::to_value(engine.decision().unwrap()).unwrap();
        assert_eq!(wire["prompt"]["answer_rejection"], "CannotCompletePayment");
        let mut engine = Engine::restore(serde_json::from_value(snapshot).unwrap(), &registry);
        assert_eq!(engine.decision().unwrap().prompt.answer_rejection, None);
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![3])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, -8);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "BT13-083")
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == ["BT13-091"])
        );
    }

    const NATIVE_ONE: UnderTamerStage = UnderTamerStage {
        clause: CostClauseId::By(0),
        turn: TurnScope::Always,
        played: |_| true,
        material: |_| true,
        max: 1,
        reduction_per_card: 1,
        prompt: &GATE,
    };
    const NATIVE_TWO: UnderTamerStage = UnderTamerStage {
        reduction_per_card: 2,
        ..NATIVE_ONE
    };
    const NATIVE: CardDef = CardDef {
        number: "T-PAY-NATIVE",
        effects: &[
            Effect::under_tamer_play(TurnScope::Unmarked, &NATIVE_ONE, 1, None),
            Effect::under_tamer_play(TurnScope::Unmarked, &NATIVE_TWO, 1, None),
        ],
        ..SHARED
    };

    fn responder(source: &str, index: usize) -> Responder {
        Responder {
            display_grant: None,
            origin: None,
            source: source.into(),
            effect_idx: index,
            iid: Some(1),
            controller: 0,
            owned: true,
            granter: None,
            granted_source: None,
            anchor: None,
        }
    }

    #[test]
    fn native_stage_dispatch_uses_printed_index_and_one_runner() {
        let registry = Registry::new(vec![&NATIVE, &COST14]);
        let mut game = board(0);
        *game.players[0].battle[0].stack_mut() = vec![
            COST14.number.into(),
            COST14.number.into(),
            NATIVE.number.into(),
        ];
        let answers = [
            Answer::Number(0),
            Answer::Indices(vec![0]),
            Answer::Indices(vec![0]),
        ];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        assert_eq!(
            sim.poll_would_be_played(0, &COST14.number.into(), 0)
                .unwrap(),
            3
        );
        assert_eq!(sim.game.pending_play_under_cards.len(), 2);
        assert_eq!(sim.game.players[0].battle[0].stack(), [NATIVE.number]);
        // Every execution path runs the registered native body.
        let mut game = board(0);
        *game.players[0].battle[0].stack_mut() = vec![COST14.number.into(), NATIVE.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &answers[1..2]);
        let site = RunSite::new(
            &NATIVE.effects[1],
            Some(1),
            Some(NATIVE.number.into()),
            0,
            crate::LiveEvent::WouldBePlayed {
                members: vec![PlayDeclaration {
                    from_zone: Some(PlayedFrom::Hand),
                    player: 0,
                    card: COST14.number.into(),
                }],
            },
        );
        assert!(matches!(
            sim.run_at(&site).unwrap(),
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData { .. })
        ));
    }

    #[test]
    fn native_up_to_stage_reduces_only_for_actual_material() {
        static STAGE: UnderTamerStage = UnderTamerStage {
            max: 2,
            ..NATIVE_TWO
        };
        static CARD: CardDef = CardDef {
            number: "T-PAY-NATIVE-COUNTED",
            effects: &[Effect::under_tamer_play(
                TurnScope::Unmarked,
                &STAGE,
                1,
                None,
            )],
            ..SHARED
        };
        let registry = Registry::new(vec![&CARD, &COST14]);
        for actual in 0..=2 {
            let mut game = board(0);
            *game.players[0].battle[0].stack_mut() = vec![
                COST14.number.into(),
                COST14.number.into(),
                CARD.number.into(),
            ];
            let answers = [Answer::Indices(vec![0, 1])];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let site = RunSite::new(
                &CARD.effects[0],
                Some(1),
                Some(CARD.number.into()),
                0,
                crate::LiveEvent::WouldBePlayed {
                    members: vec![PlayDeclaration {
                        from_zone: Some(PlayedFrom::Hand),
                        player: 0,
                        card: COST14.number.into(),
                    }],
                },
            );
            let (run, _) = sim
                .run_activated_at(
                    &site,
                    None,
                    crate::sim::triggers::Activation::Responder {
                        source: CARD.number,
                        index: 0,
                        origin: None,
                    },
                    EffectSource::effect(CARD.number, BoxIdx::Effect(0)).acting_as(Some(1), None),
                )
                .unwrap();
            let (resolved, _) = sim
                .resolve_body(run, &site, |_, _| {
                    Ok(crate::AppliedData::from_reports(vec![
                        crate::OpReportData::counted(CountSubject::Cards, actual, actual == 2),
                    ]))
                })
                .unwrap();
            let accepted =
                resolved.accept(&mut sim, crate::sim::triggers::ReplacementWindow::PlayCost);
            if actual == 0 {
                assert!(accepted.is_none());
            } else {
                assert!(
                    matches!(accepted, Some(crate::PendingReplacementData { replace: crate::ReplaceData::ReducePlayCost(n), .. }) if n == 2 * actual as i32)
                );
            }
        }
    }

    #[test]
    fn native_stage_proof_requires_stable_top_lock_and_complete_native_tail() {
        const LOCK: RuleEffect = RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::PlayCostReduction,
            condition: None,
        };
        static TOP: CardDef = CardDef {
            number: "T-PAY-TOP-LOCK",
            rules: &[LOCK],
            ..COST14
        };
        static INHERITED: CardDef = CardDef {
            number: "T-PAY-INHERITED-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Inherited,
                ..LOCK
            }],
            ..COST14
        };
        static CONDITIONAL: CardDef = CardDef {
            number: "T-PAY-CONDITIONAL-LOCK",
            rules: &[RuleEffect {
                condition: Some(|_| true),
                ..LOCK
            }],
            ..COST14
        };
        static OPP_TURN: CardDef = CardDef {
            number: "T-PAY-OPP-TURN-LOCK",
            rules: &[RuleEffect {
                turn: TurnScope::YourTurn,
                ..LOCK
            }],
            ..COST14
        };
        static GAIN: CardDef = CardDef {
            number: "T-PAY-OFF-FIELD-GAIN",
            effects: &[Effect::new(
                (REDUCE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 8,
                            },
                        ]))
                    },
                    ..(REDUCE).definition()
                },
            )],
            ..COST14
        };
        static DYNAMIC: CardDef = CardDef {
            number: "T-PAY-DYNAMIC-PRICE",
            play_cost_mods: &[PlayCostMod { reduction: |_| 0 }],
            ..COST14
        };
        static GATED_NATIVE: CardDef = CardDef {
            number: "T-PAY-GATED-NATIVE",
            effects: &[Effect::under_tamer_play(
                TurnScope::Unmarked,
                &NATIVE_ONE,
                1,
                Some(EffectCondition::AtActivation(|_| true)),
            )],
            ..NATIVE
        };
        let registry = Registry::new(vec![
            &NATIVE,
            &COST14,
            &TOP,
            &INHERITED,
            &CONDITIONAL,
            &OPP_TURN,
            &GAIN,
            &DYNAMIC,
            &GATED_NATIVE,
        ]);
        for (lock, buried, expected) in [
            (&TOP, false, Some(Payability::Unpayable)),
            (&INHERITED, true, None),
            (&CONDITIONAL, false, None),
            (&OPP_TURN, false, None),
        ] {
            let mut game = board(0);
            *game.players[0].battle[0].stack_mut() =
                vec![COST14.number.into(), NATIVE.number.into()];
            let mut stack = vec![lock.number.into()];
            if buried {
                stack.push(COST14.number.into());
            }
            game.players[1].battle.push(Instance::new(2, stack));
            let sim = Sim::new(&mut game, &registry, &[]);
            let mut programs = vec![sim.play_responder(
                responder(NATIVE.number, 0),
                crate::LiveEvent::TurnEnded,
                Some(0),
            )];
            assert_eq!(
                sim.locked_native_suffix(0, &COST14.number.into(), &programs, 0),
                expected
            );
            assert_eq!(
                sim.locked_native_suffix(0, &DYNAMIC.number.into(), &programs, 0),
                None
            );
            let gated = [sim.play_responder(
                responder(GATED_NATIVE.number, 0),
                crate::LiveEvent::TurnEnded,
                Some(0),
            )];
            assert_eq!(
                sim.locked_native_suffix(0, &COST14.number.into(), &gated, 0),
                None
            );
            let mut off_field = responder(GAIN.number, 0);
            off_field.iid = None;
            programs.push(sim.play_responder(off_field, crate::LiveEvent::TurnEnded, Some(0)));
            assert_eq!(
                sim.locked_native_suffix(0, &COST14.number.into(), &programs, 0),
                None
            );
        }
    }

    #[test]
    fn partial_stage_keeps_actual_material_but_buys_no_reduction() {
        static PARTIAL: CardDef = CardDef {
            number: "T-PAY-PARTIAL",
            effects: &[Effect::new(
                (REDUCE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::StagePlayUnderTamerCards {
                                order: PlacementOrder::Choose,
                                player: 0,
                                sources: vec![(1, 0), (1, 9)]
                                    .into_iter()
                                    .map(|(host, position)| {
                                        crate::SelectedUnderCardData::test_selected(
                                            ctx.game.test_reference(host),
                                            position,
                                        )
                                    })
                                    .collect(),
                            }],
                            replace: crate::ReplaceData::ReducePlayCost(4),
                        }))
                    },
                    ..(REDUCE).definition()
                },
            )],
            ..SHARED
        };
        let registry = Registry::new(vec![&PARTIAL, &COST14]);
        let mut game = board(0);
        *game.players[0].battle[0].stack_mut() = vec![COST14.number.into(), PARTIAL.number.into()];
        let mut direct = game.clone();
        let mut sim = Sim::new(&mut direct, &registry, &[]);
        let report = sim
            .stage_play_under_tamer_cards(
                0,
                &[
                    crate::SelectedUnderCardData::test_selected(1, 0),
                    crate::SelectedUnderCardData::test_selected(1, 9),
                ],
                None,
                0,
                PlacementOrder::Choose,
            )
            .unwrap();
        assert_eq!(report.count(), 1);
        assert!(!report.took());
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert_eq!(
            sim.poll_would_be_played(0, &COST14.number.into(), 0)
                .unwrap(),
            0
        );
        assert_eq!(sim.game.pending_play_under_cards, [COST14.number]);
        assert_eq!(sim.game.players[0].battle[0].stack(), [PARTIAL.number]);
    }

    #[test]
    fn locked_stage_preparation_merges_equivalent_responder_states() {
        static CALLBACK_LOCK: CardDef = CardDef {
            number: "T-PAY-SMALL-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: Some(|_| true),
            }],
            ..COST14
        };
        let registry = Registry::new(
            [
                "BT10-093", "BT10-084", "BT10-070", "BT10-075", "BT10-078", "BT8-071",
            ]
            .into_iter()
            .map(|n| crate::cards::card(n).unwrap())
            .chain([&CALLBACK_LOCK])
            .collect(),
        );
        for sources in [1, 3] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.next_iid = 100;
            game.players[0].hand = vec!["BT10-084".into()];
            for iid in 1..=4 {
                let mut stack: Vec<CardId> = ["BT10-070", "BT10-075", "BT10-078"]
                    .into_iter()
                    .take(sources)
                    .map(str::to_owned)
                    .collect();
                stack.push("BT10-093".into());
                game.players[0].battle.push(Instance::new(iid, stack));
            }
            game.players[1]
                .battle
                .push(Instance::new(5, vec!["BT8-071".into()]));
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            PREPARATION_VISITS.with(|visits| visits.set(0));
            PREPARATION_ROOTS.with(|roots| roots.set(0));
            let cache = Rc::default();
            assert_eq!(
                explore(&game, &registry, 0, 0, &mut vec![], 0, &cache, None),
                Payability::Unpayable
            );
            let mut positions = std::collections::BTreeMap::new();
            for key in cache.borrow().keys() {
                let value: serde_json::Value = serde_json::from_slice(key).unwrap();
                *positions
                    .entry(value[5].as_u64().unwrap())
                    .or_insert(0usize) += 1;
            }
            eprintln!(
                "root preparations={} cached boundaries={positions:?}",
                PREPARATION_ROOTS.with(|roots| roots.get())
            );
            let visits = PREPARATION_VISITS.with(|visits| visits.get());
            eprintln!("stage sources={sources} preparation visits={visits}");
            assert!(
                visits < 100_000,
                "equivalent preparations must merge: {visits}"
            );
            assert_eq!(serde_json::to_value(&game).unwrap(), before);
            if sources == 1 {
                // Same small material pool through uncertified ordinary exploration.
                let mut fallback = game.clone();
                *fallback.players[1].battle[0].stack_mut() = vec![CALLBACK_LOCK.number.into()];
                PREPARATION_VISITS.with(|visits| visits.set(0));
                assert_eq!(
                    hand_play(&fallback, &registry, 0, 0, &[]),
                    Payability::Unpayable
                );
                assert!(PREPARATION_VISITS.with(|visits| visits.get()) > 1);
            }
        }
    }

    #[test]
    fn native_stage_preserves_click_order_through_payment_and_placement() {
        let registry = Registry::new(
            ["BT10-093", "BT10-084", "BT10-070", "BT10-075"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.next_iid = 100;
        game.players[0].hand = vec!["BT10-084".into()];
        game.players[0].battle = vec![Instance::new(
            1,
            vec!["BT10-070".into(), "BT10-075".into(), "BT10-093".into()],
        )];
        game.ensure_card_ids();

        // The real native picker must keep the ordered exploration contract.
        let mut draft = game.clone();
        let mut sim = Sim::new(&mut draft, &registry, &[]);
        let NeedDecision(question) = sim.prepare_hand_play(0, 0, 0).err().unwrap();
        let mut answers = vec![];
        assert!(visit_answers(
            &question.kind,
            sim.decisions.is_unordered(sim.answers_consumed()),
            &mut |answer| {
                answers.push(answer);
                false
            }
        ));
        assert!(answers.contains(&Answer::Indices(vec![0, 1])));
        assert!(answers.contains(&Answer::Indices(vec![1, 0])));

        let mut tight = game.clone();
        tight.memory = 0;
        assert_eq!(
            hand_play(&tight, &registry, 0, 0, &[Answer::Indices(vec![1, 0])]),
            Payability::Payable
        );
        assert_eq!(
            hand_play(&tight, &registry, 0, 0, &[Answer::Indices(vec![])]),
            Payability::Unpayable
        );

        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.selection_order,
            vec![0, 1]
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        let played = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "BT10-084"))
            .unwrap();
        assert_eq!(played.stack(), ["BT10-070", "BT10-075", "BT10-084"]);
        assert_eq!(engine.committed().memory, 1);
    }

    #[test]
    fn preparation_cache_does_not_reorder_the_actual_staged_stack() {
        let registry = Registry::new(
            ["BT10-093", "BT10-084", "BT10-070", "BT10-075"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for first in [0, 1] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0].hand = vec!["BT10-084".into()];
            game.players[0].battle = vec![
                Instance::new(
                    1,
                    vec!["BT10-070".into(), "BT10-075".into(), "BT10-093".into()],
                ),
                Instance::new(2, vec!["BT10-093".into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.answer_choice(Answer::Number(0)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![first])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0])),
                StepResult::Idle
            );
            let played = engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == "BT10-084"))
                .unwrap();
            let expected = if first == 0 {
                ["BT10-070", "BT10-075", "BT10-084"]
            } else {
                ["BT10-075", "BT10-070", "BT10-084"]
            };
            assert_eq!(played.stack(), expected);
            assert_eq!(engine.committed().memory, 1);
        }
    }
    #[test]
    fn an_ordered_payment_pick_still_explores_both_permutations() {
        static ORDERED: CardDef = CardDef {
            number: "T-PAY-ORDERED",
            name: "Ordered Selection",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let selected = ctx.pick_from_cards_prompt(
                            vec![COST14.number.into(), SHARED.number.into()],
                            2,
                            2,
                            &GATE,
                        )?;
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![],
                            replace: crate::ReplaceData::ReducePlayCost(
                                if selected.first() == Some(&1) { 10 } else { 0 },
                            ),
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&COST14, &SHARED, &ORDERED]);
        let mut game = board(0);
        game.players[0].battle = vec![Instance::new(1, vec![ORDERED.number.into()])];
        game.players[1].deck = vec![SHARED.number.into(); 3];
        assert_eq!(hand_play(&game, &registry, 0, 0, &[]), Payability::Payable);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.answer_rejection,
            Some(AnswerRejection::CannotCompletePayment)
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, -4);
    }
    #[test]
    fn proof_checkpoint_keeps_the_completed_prefix_and_reserved_source() {
        static FIRST: CardDef = CardDef {
            number: "T-PAY-FIRST",
            name: "First responder",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ForceAttack {
                                attacker: ctx.game.test_reference(3),
                                end_of_turn: true,
                                suspend: true,
                                digimon_only: false,
                            },
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-PAY-ATTACKER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&FIRST, &SHARED, &COST14, &ATTACKER]);
        for public_security in [false, true] {
            let mut game = board(0);
            game.players[0].hand.push(FIRST.number.into());
            game.players[0]
                .battle
                .insert(0, Instance::new(2, vec![FIRST.number.into()]));
            game.players[0]
                .battle
                .push(Instance::new(3, vec![ATTACKER.number.into()]));
            game.players[1].security = vec![FIRST.number.into(); 4];
            for card in &mut game.players[1].security {
                card.faceup = public_security;
            }
            let mut draft = game.clone();
            let mut sim = Sim::new(&mut draft, &registry, &[Answer::Number(0)]);
            let mut probe = ProbeRun::new(0, 0);
            probe.deep = true;
            probe.effect_stop = false;
            probe.payment = Some(PaymentProbe {
                cache: Rc::default(),
                visited: vec![],
                hit: None,
                checkpoint: None,
            });
            sim.probe = Some(probe);
            assert!(sim.prepare_hand_play(0, 0, 0).is_err());
            let checkpoint = sim
                .probe
                .as_ref()
                .unwrap()
                .payment
                .as_ref()
                .unwrap()
                .checkpoint
                .clone()
                .unwrap();
            assert!(!sim.probe.as_ref().unwrap().hidden_exit);
            assert_eq!(checkpoint.responders.len(), 2);
            assert!(
                checkpoint
                    .responders
                    .iter()
                    .all(|p| p.responder.source != FIRST.number)
            );
            assert_eq!(checkpoint.game.players[1].security.len(), 4);
            assert!(checkpoint.game.current_attack.is_some());
            assert_eq!(checkpoint.rule_attacks.len(), 1);
            assert!(checkpoint.rule_attacks[0].0.is_none());
            assert_eq!(checkpoint.game.next_attack_id, 2);
            assert_eq!(checkpoint.game.memory, 1);
            assert_eq!(checkpoint.game.players[0].hand, [FIRST.number]);
            // A suffix retains the declared attack without repeating the responder or its reservation.
            let answers = [Answer::Number(0), Answer::Number(0), Answer::Bool(false)];
            let mut suffix = checkpoint.game.clone();
            let mut sim = Sim::new(&mut suffix, &registry, &answers);
            checkpoint.restore(&mut sim);
            assert_eq!(checkpoint.run(&mut sim).unwrap(), Some(Some(11)));
            assert_eq!(sim.game.memory, 1);
            assert_eq!(sim.game.players[0].hand, [FIRST.number]);
            assert_eq!(sim.pending_effect_attacks.len(), 1);
            assert!(sim.game.current_attack.is_some());
            drop(sim);
            let mut root = game.clone();
            let mut sim = Sim::new(&mut root, &registry, &answers);
            assert_eq!(
                sim.prepare_hand_play(0, 0, 0).unwrap().unwrap().amount,
                Some(11)
            );
            assert_eq!(
                serde_json::to_value(&root).unwrap(),
                serde_json::to_value(&suffix).unwrap()
            );
            assert_eq!(hand_play(&game, &registry, 0, 0, &[]), Payability::Payable);
            // A late UI proof knows the preceding disclosures, but has not answered
            // this question yet. It must still reuse the complete responder entrance.
            PREPARATION_ROOTS.with(|roots| roots.set(0));
            assert_eq!(
                at_question(&game, &registry, 0, 0, &[]),
                Payability::Payable
            );
            assert_eq!(PREPARATION_ROOTS.with(|roots| roots.get()), 1);
            PREPARATION_ROOTS.with(|roots| roots.set(0));
            assert_eq!(
                at_question(&game, &registry, 0, 0, &[Answer::Number(0)]),
                Payability::Payable
            );
            assert_eq!(PREPARATION_ROOTS.with(|roots| roots.get()), 1);
        }
    }

    #[test]
    fn reversed_completed_stage_prefixes_share_the_same_proof_key() {
        // Keep this control on ordinary exploration: a callback lock deliberately
        // cannot certify the native fast path, even though this fixture returns true.
        static LOCK: CardDef = CardDef {
            number: "T-PAY-KEY-LOCK",
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: Some(|_| true),
            }],
            ..COST14
        };
        let registry = Registry::new(
            ["BT10-093", "BT10-084", "BT10-070", "BT10-075", "BT10-078"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .chain([&LOCK])
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].hand = vec!["BT10-084".into()];
        for iid in 1..=4 {
            game.players[0].battle.push(Instance::new(
                iid,
                vec![
                    "BT10-070".into(),
                    "BT10-075".into(),
                    "BT10-078".into(),
                    "BT10-093".into(),
                ],
            ));
        }
        game.players[1]
            .battle
            .push(Instance::new(5, vec![LOCK.number.into()]));
        let mut keys = vec![];
        for picks in [[0, 2], [3, 0]] {
            let answers: Vec<_> = picks
                .into_iter()
                .flat_map(|i| [Answer::Number(0), Answer::Indices(vec![i])])
                .collect();
            let mut draft = game.clone();
            let mut sim = Sim::new(&mut draft, &registry, &answers);
            let mut probe = ProbeRun::new(0, 0);
            probe.deep = true;
            probe.effect_stop = false;
            probe.payment = Some(PaymentProbe {
                cache: Rc::default(),
                visited: vec![],
                hit: None,
                checkpoint: None,
            });
            sim.probe = Some(probe);
            assert!(sim.prepare_hand_play(0, 0, 0).is_err());
            let payment = sim.probe.as_ref().unwrap().payment.as_ref().unwrap();
            assert_eq!(payment.checkpoint.as_ref().unwrap().responders.len(), 2);
            keys.push(
                serde_json::from_slice::<serde_json::Value>(payment.visited.last().unwrap())
                    .unwrap(),
            );
        }
        for (i, (a, b)) in keys[0]
            .as_array()
            .unwrap()
            .iter()
            .zip(keys[1].as_array().unwrap())
            .enumerate()
        {
            assert_eq!(a, b, "proof key component {i}");
        }
    }
    #[test]
    fn effect_trash_candidates_use_printed_executor_local_payment_and_payer_without_mutation() {
        static SOURCE: CardDef = CardDef {
            number: "T-TRASH-PROOF-SOURCE",
            name: "Trash proof source",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-TRASH-PROOF-TAMER",
            name: "Trash proof Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-TRASH-PROOF-INTO11",
            name: "Trash proof result",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 11,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static SPIRIT: CardDef = CardDef {
            number: "T-TRASH-PROOF-HAND-SPIRIT",
            name: "Hand-only Spirit",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve_onto_tamer: &[SpiritEvolution {
                method: TamerEvolutionMethod::Requirement {
                    printed_cost_level: 3,
                },
                color: Some(Color::Green),
                cost: SpiritCost::Memory(0),
                ..SpiritEvolution::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static SURCHARGE: CardDef = CardDef {
            number: "T-PRINTED-PROOF-SURCHARGE",
            card_type: CardType::Digimon,
            opponent_digivolve_surcharge: 1,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&SOURCE, &TAMER, &INTO, &SPIRIT, &SURCHARGE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.players[1].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![TAMER.number.into()]),
        ];
        g.players[1].trash = vec![INTO.number.into(), SPIRIT.number.into()];
        g.players[1].hand = vec![SPIRIT.number.into()];
        g.ensure_card_ids();
        let before = serde_json::to_value(&g).unwrap();
        assert!(!Sim::effect_trash_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            0,
            1,
            Payment::PrintedCost { discount: 0 },
            None
        ));
        assert!(Sim::effect_trash_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            0,
            1,
            Payment::PrintedCost { discount: 1 },
            None
        ));
        assert_eq!(
            root_preparation(
                &g,
                &reg,
                PaymentRoot::TrashEffect {
                    player: 1,
                    trash_index: 0,
                    target: 1,
                    payment: Payment::PrintedCost { discount: 1 },
                    prefix: None
                },
                PaymentScope {
                    ordinal: 0,
                    payer: 1
                },
                &mut Vec::new(),
                0
            ),
            Payability::Payable
        );
        assert!(!Sim::effect_trash_digivolution_allows(
            crate::Board::full(&g, 0),
            &reg,
            0,
            1,
            Payment::PrintedCost { discount: 1 },
            None
        ));
        assert!(Sim::effect_hand_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            0,
            2,
            Payment::PrintedCost { discount: 0 },
            None
        ));
        assert!(
            Sim::effect_printed_hand_digivolution_allows(
                crate::Board::full(&g, 1),
                &reg,
                0,
                2,
                Payment::WithoutPaying,
                None
            ),
            "the Tamer-source row is printed on this card's own requirement box, so the \
             printed-source scope offers it"
        );
        // The Tamer-source row carries no zone of its own, so the trash origin offers it too.
        assert!(Sim::effect_trash_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            1,
            2,
            Payment::PrintedCost { discount: 0 },
            None
        ));
        assert_eq!(serde_json::to_value(&g).unwrap(), before);
        g.players[1].hand.push(INTO.number.into());
        let moved = g.players[1].battle.remove(0);
        g.players[1].breeding.push(moved);
        g.memory = 10; // Player 1 has no payable memory beyond the -10 edge.
        let prefix = serde_json::to_value(&g).unwrap();
        assert!(!Sim::effect_printed_hand_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            1,
            1,
            Payment::FULL,
            None
        ));
        assert!(Sim::effect_printed_hand_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            1,
            1,
            Payment::WithoutPaying,
            None
        ));
        assert!(!Sim::effect_printed_hand_digivolution_allows(
            crate::Board::full(&g, 0),
            &reg,
            1,
            1,
            Payment::WithoutPaying,
            None
        ));
        for trash in [false, true] {
            let root = if trash {
                PaymentRoot::TrashEffect {
                    player: 1,
                    trash_index: 0,
                    target: 1,
                    payment: Payment::WithoutPaying,
                    prefix: None,
                }
            } else {
                PaymentRoot::PrintedHandEffect {
                    player: 1,
                    hand_index: 1,
                    target: 1,
                    payment: Payment::WithoutPaying,
                    prefix: None,
                }
            };
            assert_eq!(
                root_preparation(
                    &g,
                    &reg,
                    root,
                    PaymentScope {
                        ordinal: 0,
                        payer: 1
                    },
                    &mut Vec::new(),
                    0
                ),
                Payability::Payable
            );
            let mut actual = g.clone();
            actual.next_digivolve_discount = 4;
            let mut sim = Sim::new(&mut actual, &reg, &[]);
            let op = if trash {
                crate::OpData::EffectDigivolveFromTrash {
                    controller: 1,
                    target: 1,
                    trash_index: 0,
                    payment: Payment::WithoutPaying,
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            } else {
                crate::OpData::EffectDigivolveFromHand {
                    controller: 1,
                    target: 1,
                    hand_index: 1,
                    payment: Payment::WithoutPaying,
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::StandardActionRoutes,
                    line_cost_cap: None,
                }
            };
            assert!(
                sim.apply_sequence(vec![op], None, 1, 0)
                    .unwrap()
                    .cost_paid()
            );
            assert_eq!(sim.game.players[1].breeding[0].iid, 1);
            assert_eq!(
                sim.game.players[1].breeding[0].stack_top().unwrap(),
                INTO.number
            );
            assert_eq!(sim.game.memory, 10);
            assert_eq!(sim.game.next_digivolve_discount, 4);
            assert_eq!(
                sim.game.players[1]
                    .hand
                    .iter()
                    .any(|card| card.number() == INTO.number),
                trash
            );
            assert_eq!(
                sim.game.players[1]
                    .trash
                    .iter()
                    .any(|card| card.number() == INTO.number),
                !trash
            );
        }
        assert_eq!(serde_json::to_value(&g).unwrap(), prefix);
        let moved = g.players[1].breeding.remove(0);
        g.players[1].battle.insert(0, moved);
        g.players[0].battle.push(Instance::new(
            9,
            vec![SURCHARGE.number.into(), SOURCE.number.into()],
        ));
        assert!(
            !Sim::effect_printed_hand_digivolution_allows(
                crate::Board::full(&g, 1),
                &reg,
                1,
                1,
                Payment::Specified(0),
                None
            ),
            "specified zero still owes the battle surcharge"
        );
        assert!(
            Sim::effect_printed_hand_digivolution_allows(
                crate::Board::full(&g, 1),
                &reg,
                1,
                1,
                Payment::WithoutPaying,
                None
            ),
            "a waiver skips the whole price"
        );
        g.players[1].battle[0].buffs.push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.ensure_card_ids();
        let locked = serde_json::to_value(&g).unwrap();
        assert!(!Sim::effect_printed_hand_digivolution_allows(
            crate::Board::full(&g, 1),
            &reg,
            1,
            1,
            Payment::WithoutPaying,
            None
        ));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(
            !sim.apply_sequence(
                vec![crate::OpData::EffectDigivolveFromHand {
                    controller: 1,
                    target: 1,
                    hand_index: 1,
                    payment: Payment::WithoutPaying,
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }],
                None,
                1,
                0
            )
            .unwrap()
            .cost_paid()
        );
        drop(sim);
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            locked,
            "the candidate and actual executor both reject a locked source without spending"
        );
    }
}
