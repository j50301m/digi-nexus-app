//! Certificates for a compulsory cycle at a stable pending-effect boundary.

use super::Sim;
use super::loop_processing::{ProcessingResume, ProcessingStage};
use crate::Game;
use crate::decision::gateway::DecisionState;

pub(super) const PENDING_STEPS_CAP: usize = 4096;

#[cfg(test)]
pub(super) fn checkpoint(
    sim: &Sim<'_>,
    after: Option<u64>,
) -> Option<(Game, DecisionState, Option<usize>)> {
    checkpoint_at(sim, &ProcessingResume::pending(after))
        .map(|(game, decisions, boundary, _)| (game, decisions, boundary))
}

pub(super) fn checkpoint_at(
    sim: &Sim<'_>,
    resume: &ProcessingResume,
) -> Option<(Game, DecisionState, Option<usize>, ProcessingResume)> {
    let after = resume.after;
    let mut game = sim.game.clone();
    let mut sequences: Vec<u64> = game
        .pending
        .iter()
        .map(|pending| pending.sequence)
        .collect();
    sequences.sort_unstable();
    sequences.dedup();
    let boundary = after.map(|base| game.pending.iter().filter(|pe| pe.sequence <= base).count());
    let mut generations: Vec<u32> = game
        .pending
        .iter()
        .filter(|pending| after.is_none_or(|base| pending.sequence > base))
        .map(|pending| pending.generation)
        .chain(std::iter::once(0))
        .chain(resume.generations())
        .collect();
    generations.sort_unstable();
    generations.dedup();
    let mut bindings = Vec::new();
    for pending in &mut game.pending {
        let old = pending.sequence;
        pending.sequence = u64::try_from(sequences.binary_search(&old).ok()?).ok()?;
        bindings.push((pending.controller, old, pending.sequence));
        // Outside entries cannot activate in this window; their generation stays authoritative.
        if after.is_none_or(|base| old > base) {
            // Only the greatest eligible generation activates; descendants outrank that maximum.
            pending.generation =
                u32::try_from(generations.binary_search(&pending.generation).ok()?).ok()?;
        }
    }
    game.next_pending_sequence = u64::try_from(sequences.len()).ok()?;
    let mut normalized = resume.clone();
    normalized.after = boundary.map(u64::try_from).transpose().ok()?;
    normalized.stage = match resume.stage {
        ProcessingStage::Rules { generation } => ProcessingStage::Rules {
            generation: u32::try_from(generations.binary_search(&generation).ok()?).ok()?,
        },
        ProcessingStage::PrepareRules { generation } => ProcessingStage::PrepareRules {
            generation: u32::try_from(generations.binary_search(&generation).ok()?).ok()?,
        },
        stage => stage,
    };
    normalized.order = match &resume.order {
        Some((generation, chooser, ordered)) => {
            let ordered = ordered
                .iter()
                .filter_map(|sequence| sequences.binary_search(sequence).ok())
                .map(u64::try_from)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            if ordered.is_empty() {
                None
            } else {
                Some((
                    u32::try_from(generations.binary_search(generation).ok()?).ok()?,
                    *chooser,
                    ordered,
                ))
            }
        }
        None => None,
    };
    Some((
        game,
        sim.decisions.checkpoint(sim.used, &bindings),
        boundary,
        normalized,
    ))
}

pub(super) fn processing_state(
    sim: &Sim<'_>,
    after: Option<u64>,
    checked: Option<&super::security::CheckedSecurity<'_>>,
) -> Option<Vec<u8>> {
    processing_checkpoint(sim, after, checked).map(|state| state.key)
}

pub(super) fn processing_checkpoint(
    sim: &Sim<'_>,
    after: Option<u64>,
    checked: Option<&super::security::CheckedSecurity<'_>>,
) -> Option<super::loop_certificate::LoopSnapshot> {
    super::loop_certificate::capture_processing(sim, after, checked, false).ok()
}

pub(super) fn processing_checkpoint_at(
    sim: &Sim<'_>,
    resume: &ProcessingResume,
    checked: Option<&super::security::CheckedSecurity<'_>>,
) -> Option<super::loop_certificate::LoopSnapshot> {
    super::loop_certificate::capture_processing_at(sim, resume, checked, false).ok()
}

#[derive(Clone)]
pub(super) struct CycleProbe {
    pub target: super::loop_certificate::LoopSnapshot,
    pub returned: bool,
    pub exhausted: bool,
    pub budget: std::rc::Rc<std::cell::Cell<usize>>,
}

#[derive(Default)]
pub(super) struct CompulsoryCycle {
    barrier: ChoiceBarrier,
    questions: usize,
    state: Option<super::loop_certificate::LoopSnapshot>,
    power: usize,
    distance: usize,
}

#[derive(Default)]
enum ChoiceBarrier {
    #[default]
    AllQuestions,
    PlayerQuestions,
}

impl CompulsoryCycle {
    pub(super) fn forced() -> Self {
        Self {
            barrier: ChoiceBarrier::PlayerQuestions,
            ..Self::default()
        }
    }
    #[cfg(test)]
    pub(super) fn repeated(
        &mut self,
        sim: &Sim<'_>,
        after: Option<u64>,
        checked: Option<&super::security::CheckedSecurity<'_>>,
        eligible: bool,
    ) -> bool {
        self.repeated_at(sim, &ProcessingResume::pending(after), checked, eligible)
    }

    #[cfg(test)]
    pub(super) fn repeated_at(
        &mut self,
        sim: &Sim<'_>,
        resume: &ProcessingResume,
        checked: Option<&super::security::CheckedSecurity<'_>>,
        eligible: bool,
    ) -> bool {
        let state = eligible
            .then(|| {
                super::loop_certificate::capture_processing_at(sim, resume, checked, true).ok()
            })
            .flatten();
        self.repeated_state(sim, eligible, state)
    }

    pub(super) fn repeated_state(
        &mut self,
        sim: &Sim<'_>,
        eligible: bool,
        state: Option<super::loop_certificate::LoopSnapshot>,
    ) -> bool {
        let questions = match self.barrier {
            ChoiceBarrier::AllQuestions => sim.decisions.question_count(),
            ChoiceBarrier::PlayerQuestions => sim.decisions.manual_question_count(),
        };
        if !eligible || questions != self.questions {
            self.state = None;
            self.power = 0;
            self.distance = 0;
            self.questions = questions;
        }
        if !eligible {
            return false;
        }
        let Some(state) = state else {
            self.state = None;
            return false;
        };
        self.distance = self.distance.saturating_add(1);
        if self
            .state
            .as_ref()
            .is_some_and(|previous| previous.close(&state).ok().flatten().is_some())
        {
            return true;
        }
        // Brent's witness keeps one full state even when a long finite queue shrinks every step.
        if self.state.is_none() || self.distance >= self.power {
            self.state = Some(state);
            self.power = self.power.saturating_mul(2).max(1);
            self.distance = 0;
        }
        false
    }
}

impl Sim<'_> {
    #[cfg(test)]
    pub(super) fn compulsory_boundary(&self) -> bool {
        self.probe.is_none() && self.processing_boundary()
    }
    #[cfg(test)]
    pub(super) fn processing_boundary(&self) -> bool {
        !self.game.pending.is_empty() && self.closed_processing_boundary()
    }
    pub(super) fn closed_processing_boundary(&self) -> bool {
        self.game.placements.is_empty()
            && self.payments.active.is_empty()
            && self.payments.question.is_empty()
            && self.payments.target.is_none()
            && self.payments.result.is_none()
            && self.applying_read_root.is_none()
            && self.applying_completion_root.is_none()
            && self.asking_read_scope.is_none()
            && self.pending_effect_attacks.is_empty()
            && self.apply_frames.is_empty()
            && self.immediate_window.is_none()
            && self.redirect_depth == 0
            && self.game.current_security_battle.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    static CONTINUE: PromptRef = PromptRef::new(
        "Unsuspend this Digimon?",
        "このデジモンをアクティブにする？",
        "將這隻數碼寶貝置為活動狀態？",
        "将此数码宝贝转换为活跃状态？",
    );
    static SUSPEND_CONTINUE: PromptRef = PromptRef::new(
        "Suspend this Digimon?",
        "このデジモンをレストにする？",
        "休息這隻數碼寶貝？",
        "将此数码宝贝转换为休息状态？",
    );
    fn suspend(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
            iid: ctx.self_iid.clone().unwrap(),
        }]))
    }
    fn unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::Unsuspend {
                iid: ctx.self_iid.clone().unwrap(),
            },
        ]))
    }
    fn optional_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&CONTINUE)? {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn finite_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.game.deck_len(ctx.controller) == 0 {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            },
            crate::OpData::Unsuspend {
                iid: ctx.self_iid.clone().unwrap(),
            },
        ]))
    }
    fn gain_memory_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
            crate::OpData::Unsuspend {
                iid: ctx.self_iid.clone().unwrap(),
            },
        ]))
    }
    fn materials_order_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        let selected = ctx.pick_materials_prompt(
            vec!["A".into(), "B".into()],
            vec![CardZone::Trash; 2],
            vec![None; 2],
            vec![GroupLabel::Text(CONTINUE.text().clone())],
            MaterialConstraints {
                eligible: vec![vec![0], vec![0]],
                capacities: vec![2],
                wildcards: Vec::new(),
                conflicts: Vec::new(),
                limits: Vec::new(),
            },
            2,
            false,
            &CONTINUE,
        )?;
        if selected == [0, 1] {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn grouped_order_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        let selected = ctx.pick_grouped_combinations_prompt(
            vec!["A".into(), "B".into()],
            vec![PromptGroup::selection(&CONTINUE, vec![0, 1], (2, 2))],
            vec![CardZone::Trash; 2],
            vec![vec![0, 1]],
            &CONTINUE,
        )?;
        if selected == [0, 1] {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    const fn effect(
        when: When,
        uses_per_turn: u8,
        run: fn(&ActivationCtx<'_>) -> RunResult,
    ) -> Effect {
        Effect::new(
            when,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn,
                condition: None,
                run,
            },
        )
    }
    const fn card(number: &'static str, effects: &'static [Effect]) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects,
            ..CardDef::EMPTY
        }
    }
    static COMPULSORY: CardDef = card(
        "T531-COMPULSORY",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
            effect(When::EndOfAttack, 0, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            }),
        ],
    );
    static CAPPED: CardDef = card(
        "T531-CAPPED",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 200, unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    static OPTIONAL: CardDef = card(
        "T531-OPTIONAL",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    fn optional_opponent_suspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_for_prompt(1usize.saturating_sub(ctx.controller), &SUSPEND_CONTINUE)? {
            suspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static TWO_STOPPERS: CardDef = card(
        "T531-TWO-STOPPERS",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, optional_opponent_suspend),
        ],
    );
    fn optional_controller_suspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&SUSPEND_CONTINUE)? {
            suspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static MULTIPLE_STOPS: CardDef = card(
        "T531-MULTIPLE-STOPS",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, optional_controller_suspend),
        ],
    );
    static REQUIRED_ROUTER: CardDef = card(
        "T531-REQUIRED-ROUTER",
        &[effect(When::WhenUnsuspended, 0, |ctx| {
            if ctx.choose_yesno_prompt(&SUSPEND_CONTINUE)? {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        })],
    );
    fn mode_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_mode_prompt(&[&CONTINUE, &SUSPEND_CONTINUE], &CONTINUE)? == 0 {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static PRIVATE_ROUTER: CardDef = card(
        "T531-PRIVATE-ROUTER",
        &[effect(When::WhenUnsuspended, 0, |ctx| {
            if ctx
                .game
                .own_hand()
                .first()
                .is_none_or(|card| card.as_str() != "T531-PRIVATE-ROUTER")
            {
                return Ok(crate::OutcomeData::Nothing);
            }
            if ctx.choose_yesno_prompt(&SUSPEND_CONTINUE)? {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        })],
    );
    static FUTURE_ROUTER: CardDef = card(
        "T531-FUTURE-ROUTER",
        &[effect(When::WhenUnsuspended, 0, |ctx| {
            if ctx.choose_yesno_prompt(&SUSPEND_CONTINUE)? {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            } else {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    |ctx, _| {
                        if ctx
                            .game
                            .own_hand()
                            .last()
                            .is_some_and(|card| card.as_str() == "T531-FUTURE-ROUTER")
                        {
                            Ok(crate::OutcomeData::Nothing)
                        } else {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                iid: ctx.game.test_reference(1),
                            }]))
                        }
                    },
                ))
            }
        })],
    );
    static MODE_STOPPER: CardDef = card(
        "T531-MODE-STOPPER",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, mode_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    static OPPONENT_STOPPER: CardDef = card(
        "T531-OPPONENT-STOPPER",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, unsuspend),
            effect(When::WhenUnsuspended, 0, optional_opponent_suspend),
        ],
    );
    static BRANCH_STOPPER: CardDef = card(
        "T531-BRANCH-STOPPER",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, |_| Ok(crate::OutcomeData::Nothing)),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    fn main_toggle(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx
            .game
            .instance(&ctx.self_iid.clone().unwrap())
            .is_some_and(|instance| instance.suspended())
        {
            unsuspend(ctx)
        } else {
            suspend(ctx)
        }
    }
    static RESTARTABLE: CardDef = card(
        "T531-RESTARTABLE",
        &[
            effect(When::Main, 0, main_toggle),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    fn optional_cannot_stop(ctx: &ActivationCtx<'_>) -> RunResult {
        let _answer = ctx.pick_yesno_prompt(&CONTINUE)?;
        unsuspend(ctx)
    }
    static INEFFECTIVE_STOP: CardDef = card(
        "T531-INEFFECTIVE-STOP",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, optional_cannot_stop),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    static FINITE: CardDef = card(
        "T531-FINITE",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, finite_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );
    static NOOP: CardDef = card(
        "T531-NOOP",
        &[
            effect(When::Main, 0, |_| Ok(crate::OutcomeData::Nothing)),
            effect(When::StartOf(Phase::Main), 0, |_| {
                Ok(crate::OutcomeData::Nothing)
            }),
        ],
    );
    fn registry() -> Registry {
        Registry::new(vec![
            &COMPULSORY,
            &CAPPED,
            &OPTIONAL,
            &TWO_STOPPERS,
            &MULTIPLE_STOPS,
            &REQUIRED_ROUTER,
            &MODE_STOPPER,
            &OPPONENT_STOPPER,
            &BRANCH_STOPPER,
            &RESTARTABLE,
            &INEFFECTIVE_STOP,
            &FINITE,
            &NOOP,
        ])
    }
    fn board(card: &CardDef, deck: usize) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.next_iid = 2;
        game.players[0].battle.push(Instance {
            iid: 1,
            stack: vec![StackCard::up(card.number.to_owned().into())],
            links: vec![],
            suspended: false,
            installed: vec![],
            buffs: vec![],
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        game.players[0].deck = vec![card.number.to_owned().into(); deck];
        game
    }

    #[test]
    fn compulsory_processing_repeats_to_a_draw_and_restores_as_terminal() {
        let registry = registry();
        let mut engine = Engine::new(board(&COMPULSORY, 10), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert!(engine.committed().pending.is_empty());
        assert!(engine.decision().is_none());
        let save = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), &registry);
        assert!(
            legal_actions(restored.committed(), &registry)
                .expect("board query settles")
                .is_empty()
        );
        let before = serde_json::to_vec(restored.committed()).unwrap();
        assert_eq!(restored.act(Action::Pass), StepResult::Idle);
        assert_eq!(serde_json::to_vec(restored.committed()).unwrap(), before);
        assert!(restored.events().is_empty());
    }

    #[test]
    fn a_compulsory_attack_cycle_cannot_be_overwritten_by_a_win_or_end_of_attack() {
        let registry = registry();
        let mut engine = Engine::new(board(&COMPULSORY, 10), &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert_eq!(engine.committed().players[0].deck.len(), 10);
        assert!(engine.committed().current_attack.is_none());
    }

    #[test]
    fn a_draw_during_unsuspend_keeps_the_phase_and_does_not_open_another_turn() {
        let registry = registry();
        let mut game = board(&COMPULSORY, 10);
        game.phase = Phase::Unsuspend;
        game.players[0].battle[0].suspended = true;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert_eq!(engine.committed().phase, Phase::Unsuspend);
        assert_eq!(engine.committed().turn_count, 1);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.completed_steps().len(), 1);
    }

    #[test]
    fn deck_out_stops_in_the_draw_phase() {
        let registry = registry();
        let mut game = board(&NOOP, 0);
        game.phase = Phase::Draw;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            engine.committed().result,
            Some(GameResult::Win { player: 1 })
        );
        assert_eq!(engine.committed().phase, Phase::Draw);
        assert!(engine.decision().is_none());
    }

    #[test]
    fn a_certificate_does_not_cross_even_an_automatic_question() {
        use crate::decision::gateway::{AnswerPolicy, DecisionScope};
        let registry = registry();
        let mut game = board(&NOOP, 10);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.emit_turn_player_trigger(crate::LiveEvent::PhaseStarted(Phase::Main))
            .unwrap();
        let mut cycle = CompulsoryCycle::default();
        assert!(!cycle.repeated(&sim, None, None, sim.compulsory_boundary()));
        let answer = crate::decision::gateway::read(
            &[],
            &mut sim.used,
            Some(&sim.decisions),
            AnswerPolicy {
                chooser: 0,
                scope: DecisionScope::default(),
                decline: None,
                automatic: Some(Answer::Bool(true)),
            },
            |answer| match answer {
                Answer::Bool(value) => Some(*value),
                _ => None,
            },
        );
        assert_eq!(answer, Some(true));
        assert_eq!(sim.used, 0);
        assert!(!cycle.repeated(&sim, None, None, sim.compulsory_boundary()));
    }

    #[test]
    fn capped_and_long_finite_processing_do_not_draw() {
        let registry = registry();
        for (card, deck, drawn) in [(&CAPPED, 10, 0), (&FINITE, 600, 600)] {
            let mut engine = Engine::new(board(card, deck), &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, None);
            assert_eq!(engine.committed().players[0].hand.len(), drawn);
            assert!(engine.committed().pending.is_empty());
            assert!(
                !legal_actions(engine.committed(), &registry)
                    .expect("board query settles")
                    .is_empty()
            );
        }
    }

    fn orientation_is_self(ctx: &ActivationCtx<'_>) -> bool {
        match &ctx.event {
            crate::LiveEvent::Suspended { members } | crate::LiveEvent::Unsuspended { members } => {
                members
                    .iter()
                    .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
            }
            _ => false,
        }
    }
    fn scoped_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if orientation_is_self(ctx) {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn scoped_optional_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if orientation_is_self(ctx) {
            optional_unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn scoped_suspend(ctx: &ActivationCtx<'_>) -> RunResult {
        if orientation_is_self(ctx) {
            suspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static SECURITY_LOOP: CardDef = card(
        "T531-SECURITY-LOOP",
        &[
            effect(When::WhenSuspended, 0, scoped_unsuspend),
            effect(When::WhenUnsuspended, 0, scoped_suspend),
        ],
    );
    static SECURITY_OPTIONAL_LOOP: CardDef = card(
        "T531-SECURITY-OPTIONAL-LOOP",
        &[
            effect(When::WhenSuspended, 0, scoped_optional_unsuspend),
            effect(When::WhenUnsuspended, 0, scoped_suspend),
        ],
    );
    static SECURITY_CAPPED_LOOP: CardDef = card(
        "T531-SECURITY-CAPPED-LOOP",
        &[
            effect(When::WhenSuspended, 200, scoped_unsuspend),
            effect(When::WhenUnsuspended, 0, scoped_suspend),
        ],
    );
    static SECURITY_START: CardDef = CardDef {
        number: "T531-SECURITY-START",
        name: "T531-SECURITY-START",
        card_type: CardType::Option,
        colors: &[Color::Red],
        effects: &[
            effect(When::Security, 0, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(2),
                    },
                ]))
            }),
            effect(When::Security, 0, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: if ctx.game.hand_len(0) == 0 { 1 } else { 2 },
                    },
                ]))
            }),
        ],
        ..CardDef::EMPTY
    };
    static SECURITY_CHECKER: CardDef = card(
        "T531-SECURITY-CHECKER",
        &[effect(When::SecurityChecked, 0, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        })],
    );
    fn security_loop_board(source: &CardDef) -> Game {
        let mut game = board(&SECURITY_CHECKER, 10);
        game.memory = 3;
        let mut reactor = board(source, 0).players[0].battle.remove(0);
        reactor.iid = 2;
        reactor.suspended = true;
        game.players[0].battle.push(reactor);
        game.next_iid = 3;
        game.players[1].security = vec![SecCard::down(SECURITY_START.number.into())];
        game
    }
    fn security_loop_registry() -> Registry {
        Registry::new(vec![
            &SECURITY_CHECKER,
            &SECURITY_START,
            &SECURITY_LOOP,
            &SECURITY_OPTIONAL_LOOP,
            &SECURITY_CAPPED_LOOP,
        ])
    }

    #[test]
    fn security_descendants_detect_a_compulsory_cycle_but_preserve_a_finite_cap() {
        let registry = security_loop_registry();
        for (source, result, hand, trash) in [
            (&SECURITY_LOOP, Some(GameResult::Draw), 0, 0),
            (&SECURITY_CAPPED_LOOP, None, 1, 1),
        ] {
            let mut engine = Engine::new(security_loop_board(source), &registry);
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, result);
            assert_eq!(engine.committed().players[0].hand.len(), hand);
            assert_eq!(engine.committed().players[1].trash.len(), trash);
            assert!(engine.committed().pending.is_empty());
            assert!(engine.committed().current_attack.is_none());
        }
    }

    #[test]
    fn stopping_security_descendants_keeps_the_outer_check_trigger_until_its_window() {
        let registry = security_loop_registry();
        for count in ["0".to_owned(), "9".repeat(500)] {
            let mut engine = Engine::new(security_loop_board(&SECURITY_OPTIONAL_LOOP), &registry);
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            for _ in 0..32 {
                if engine
                    .decision()
                    .is_some_and(|decision| decision.kind == DecisionKind::DeclareLoopCount)
                {
                    break;
                }
                assert_eq!(engine.resume(Answer::Bool(true)), StepResult::AwaitDecision);
            }
            assert_eq!(
                engine.decision().unwrap().kind,
                DecisionKind::DeclareLoopCount
            );
            let save = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&save).unwrap(), &registry);
            assert_eq!(
                engine.resume(Answer::LoopCount(count.clone())),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, None);
            assert_eq!(engine.committed().memory, 2);
            assert_eq!(engine.committed().players[0].hand.len(), 1);
            assert_eq!(engine.committed().players[1].trash.len(), 1);
            assert!(engine.committed().players[1].security.is_empty());
            assert!(engine.committed().pending.is_empty());
            assert!(engine.committed().current_attack.is_none());
            let stop = engine.events().iter().position(|event| matches!(event, ClientEvent::LoopStopped { player: 0, repetitions } if repetitions == &count)).unwrap();
            let draw = engine
                .events()
                .iter()
                .position(|event| matches!(event, ClientEvent::Drew { player: 0, n: 1 }))
                .unwrap();
            assert!(stop < draw);
        }
    }

    static CHECKED_PLAYED: CardDef = card("T531-CHECKED-PLAYED", &[]);
    static CHECKED_REACTOR: CardDef = card(
        "T531-CHECKED-REACTOR",
        &[
            effect(When::WhenOwnSecurityChecked, 0, unsuspend),
            effect(When::WhenOwnSecurityChecked, 0, |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayThisSecurityCard,
                ]))
            }),
            effect(When::WhenSuspended, 0, scoped_optional_unsuspend),
            effect(When::WhenUnsuspended, 0, scoped_suspend),
        ],
    );
    #[test]
    fn stopping_a_check_trigger_cycle_commits_the_checked_cards_actual_fate() {
        let registry = Registry::new(vec![&SECURITY_CHECKER, &CHECKED_PLAYED, &CHECKED_REACTOR]);
        let mut game = board(&SECURITY_CHECKER, 10);
        let mut reactor = board(&CHECKED_REACTOR, 0).players[0].battle.remove(0);
        reactor.iid = 2;
        reactor.suspended = true;
        game.players[1].battle.push(reactor);
        game.players[1].security = vec![SecCard::down(CHECKED_PLAYED.number.into())];
        game.next_iid = 3;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChoosePendingEffect { .. }
        ));
        assert_eq!(engine.resume(Answer::Number(0)), StepResult::AwaitDecision);
        assert_eq!(
            engine.game().players[1].battle.len(),
            1,
            "the checked card must still await its fate"
        );
        for _ in 0..32 {
            if engine
                .decision()
                .is_some_and(|decision| decision.kind == DecisionKind::DeclareLoopCount)
            {
                break;
            }
            let answer = match engine.decision().unwrap().kind {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                _ => Answer::Bool(true),
            };
            assert_eq!(engine.resume(answer), StepResult::AwaitDecision);
        }
        assert_eq!(
            engine.decision().unwrap().kind,
            DecisionKind::DeclareLoopCount
        );
        assert_eq!(engine.decision().unwrap().chooser, 1);
        assert_eq!(
            engine.game().players[1].battle.len(),
            1,
            "the stop must occur before the checked card is played"
        );
        assert!(engine.game().pending.iter().any(|pe| pe.effect_idx == 1
            && matches!(pe.event, crate::LiveEvent::OwnSecurityCardChecked { .. })));
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, None);
        assert!(engine.committed().pending.is_empty());
        assert!(engine.committed().current_attack.is_none());
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert!(engine.committed().players[1].trash.is_empty());
        assert!(engine.committed().players[1].security.is_empty());
        assert_eq!(engine.committed().players[1].battle.len(), 2);
        assert_eq!(
            engine.committed().players[1].battle[1].stack[0]
                .card
                .number(),
            CHECKED_PLAYED.number
        );
    }

    static FORCED_CHECKED_REACTOR: CardDef = card(
        "T531-FORCED-CHECKED-REACTOR",
        &[
            effect(When::WhenOwnSecurityChecked, 0, unsuspend),
            effect(When::WhenOwnSecurityChecked, 0, |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayThisSecurityCard,
                ]))
            }),
            effect(When::WhenSuspended, 0, scoped_unsuspend),
            effect(When::WhenUnsuspended, 0, scoped_suspend),
        ],
    );
    #[test]
    fn a_forced_checked_cycle_draws_before_the_waiting_card_play_or_fate() {
        let registry = Registry::new(vec![
            &SECURITY_CHECKER,
            &CHECKED_PLAYED,
            &FORCED_CHECKED_REACTOR,
        ]);
        let mut game = board(&SECURITY_CHECKER, 10);
        let mut reactor = board(&FORCED_CHECKED_REACTOR, 0).players[0]
            .battle
            .remove(0);
        reactor.iid = 2;
        reactor.suspended = true;
        game.players[1].battle.push(reactor);
        game.players[1].security = vec![SecCard::down(CHECKED_PLAYED.number.into())];
        game.next_iid = 3;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(engine.resume(Answer::Number(0)), StepResult::Idle);
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert!(engine.committed().players[1].trash.is_empty());
        assert!(engine.committed().pending.is_empty());
        assert!(engine.committed().current_attack.is_none());
        assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SecurityCardMoved { card, .. } if card == CHECKED_PLAYED.number)));
    }

    #[test]
    fn a_subwindow_checkpoint_preserves_older_generations_and_decline_authority() {
        use crate::decision::gateway::DecisionScope;
        let registry = registry();
        let mut game = board(&NOOP, 10);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.emit_turn_player_trigger(crate::LiveEvent::PhaseStarted(Phase::Main))
            .unwrap();
        let older = sim.game.pending[0].sequence;
        sim.decisions.cover(0, &[older]);
        sim.emit_trigger(crate::LiveEvent::PhaseStarted(Phase::Main), 11)
            .unwrap();
        let (first, decisions, boundary) = checkpoint(&sim, Some(older)).unwrap();
        assert_eq!(boundary, Some(1));
        assert_eq!(first.pending[0].generation, 0);
        assert_eq!(first.pending[1].generation, 1);
        assert!(decisions.covers(DecisionScope::pending(0, 0), 0));
        let state = processing_state(&sim, Some(older), None).unwrap();
        sim.game.pending[1].generation = 19;
        assert_eq!(processing_state(&sim, Some(older), None).unwrap(), state);
        sim.game.pending[0].generation = 5;
        assert_ne!(processing_state(&sim, Some(older), None).unwrap(), state);
        assert_ne!(
            processing_state(&sim, None, None),
            processing_state(&sim, Some(older), None)
        );
    }

    #[test]
    fn changing_memory_is_preserved_until_the_gauge_caps_and_processing_repeats() {
        static GROWING: CardDef = card(
            "T531-GROWING-MEMORY",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, gain_memory_unsuspend),
                effect(When::WhenUnsuspended, 0, suspend),
            ],
        );
        static FINITE_MEMORY: CardDef = card(
            "T531-FINITE-MEMORY",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, |ctx| {
                    if ctx.memory_for(ctx.controller) >= 8 {
                        Ok(crate::OutcomeData::Nothing)
                    } else {
                        gain_memory_unsuspend(ctx)
                    }
                }),
                effect(When::WhenUnsuspended, 0, suspend),
            ],
        );
        let registry = Registry::new(vec![&GROWING, &FINITE_MEMORY]);
        for (card, memory, result) in [
            (&GROWING, 10, Some(GameResult::Draw)),
            (&FINITE_MEMORY, 8, None),
        ] {
            let mut engine = Engine::new(board(card, 10), &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, memory);
            assert_eq!(engine.committed().result, result);
            assert!(engine.committed().pending.is_empty());
        }
    }

    #[test]
    fn a_material_or_grouped_selection_can_stop_by_reversing_its_legal_order() {
        static MATERIALS: CardDef = card(
            "T531-MATERIAL-ORDER",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, materials_order_unsuspend),
                effect(When::WhenUnsuspended, 0, suspend),
            ],
        );
        static GROUPED: CardDef = card(
            "T531-GROUPED-ORDER",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, grouped_order_unsuspend),
                effect(When::WhenUnsuspended, 0, suspend),
            ],
        );
        let registry = Registry::new(vec![&MATERIALS, &GROUPED]);
        for card in [&MATERIALS, &GROUPED] {
            let mut engine = Engine::new(board(card, 10), &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            for _ in 0..32 {
                let question = engine.decision().unwrap();
                if question.kind == DecisionKind::DeclareLoopCount {
                    break;
                }
                assert!(matches!(
                    question.kind,
                    DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. }
                ));
                assert_eq!(
                    engine.resume(Answer::Indices(vec![0, 1])),
                    StepResult::AwaitDecision
                );
            }
            assert_eq!(
                engine.decision().unwrap().kind,
                DecisionKind::DeclareLoopCount
            );
            assert_eq!(
                engine.resume(Answer::LoopCount("0".into())),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, None);
            assert!(engine.committed().pending.is_empty());
            assert!(engine.committed().players[0].battle[0].suspended);
            assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LoopStopped { player: 0, repetitions } if repetitions == "0")));
        }
    }

    #[test]
    fn optional_processing_pauses_and_restores_without_a_compulsory_verdict() {
        let registry = registry();
        let mut engine = Engine::new(board(&OPTIONAL, 10), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let save = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&save).unwrap(), &registry);
        assert_eq!(engine.committed().result, None);
        assert_eq!(engine.resume(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.committed().result, None);
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn pending_budget_rolls_back_without_calling_a_long_finite_queue_a_draw() {
        let registry = registry();
        for length in [PENDING_STEPS_CAP, PENDING_STEPS_CAP + 1] {
            let mut game = board(&NOOP, 10);
            {
                let mut sim = Sim::new(&mut game, &registry, &[]);
                for _ in 0..length {
                    sim.emit_turn_player_trigger(crate::LiveEvent::PhaseStarted(Phase::Main))
                        .unwrap();
                }
            }
            let mut engine = Engine::new(game, &registry);
            let before = serde_json::to_vec(engine.committed()).unwrap();
            let result = engine.act(Action::ActivateMain { iid: 1 });
            if length == PENDING_STEPS_CAP {
                assert_eq!(result, StepResult::Idle);
                assert!(engine.committed().pending.is_empty());
                assert_eq!(engine.committed().result, None);
            } else {
                assert_eq!(
                    result,
                    StepResult::Failed(EngineFault::PendingEffectsTooLong {
                        limit: PENDING_STEPS_CAP
                    })
                );
                assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
                assert!(engine.events().is_empty());
                assert!(engine.decision().is_none());
            }
        }
    }

    fn reach_declaration(engine: &mut Engine<'_>) {
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        for _ in 0..32 {
            if engine
                .decision()
                .is_some_and(|decision| decision.kind == DecisionKind::DeclareLoopCount)
            {
                return;
            }
            let answer = match &engine.decision().unwrap().kind {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                _ => Answer::Bool(true),
            };
            assert_eq!(engine.resume(answer), StepResult::AwaitDecision);
        }
        panic!("a witnessed stoppable repeat must reach the declaration procedure");
    }

    #[test]
    fn a_proven_stopper_declares_without_integer_limits_and_restores() {
        let registry = registry();
        let mut engine = Engine::new(board(&OPTIONAL, 10), &registry);
        engine.set_record_frames(true);
        reach_declaration(&mut engine);
        assert_eq!(engine.decision().unwrap().chooser, 0);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(
            engine.resume(Answer::LoopCount("-1".into())),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().kind,
            DecisionKind::DeclareLoopCount
        );
        let count = "9".repeat(500);
        assert_eq!(
            engine.resume(Answer::LoopCount(count.clone())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, None);
        assert!(engine.committed().pending.is_empty());
        assert!(engine.committed().players[0].battle[0].suspended);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LoopStopped { player: 0, repetitions } if repetitions == &count)));
        assert_eq!(engine.committed().stopped_loops.len(), 1);
        let frozen = serde_json::to_vec(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&frozen).unwrap(), &registry);
        assert_eq!(
            serde_json::to_vec(restored.committed()).unwrap(),
            serde_json::to_vec(engine.committed()).unwrap()
        );
    }

    #[test]
    fn both_stoppers_declare_in_turn_order_and_the_smaller_count_selects_the_stopper() {
        let registry = registry();
        for turn in 0..2 {
            let mut game = board(&TWO_STOPPERS, 10);
            if turn == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
            }
            let mut engine = Engine::new(game, &registry);
            reach_declaration(&mut engine);
            assert_eq!(engine.decision().unwrap().chooser, turn);
            assert_eq!(
                engine.resume(Answer::LoopCount("100000000000000000000".into())),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision().unwrap().chooser, 1 - turn);
            assert_eq!(
                engine.resume(Answer::LoopCount("2".into())),
                StepResult::Idle
            );
            assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LoopStopped { player, repetitions } if *player == 1 - turn && repetitions == "2")));
            assert!(!engine.committed().players[turn].battle[0].suspended);
            assert!(
                matches!(
                    engine.events().last(),
                    Some(ClientEvent::LoopStopped { .. })
                ),
                "the stopped fact must follow every effect needed to reach the stop"
            );
            let completed = engine.completed_steps().last().unwrap();
            let stopped = completed
                .events
                .iter()
                .position(|event| matches!(event, ClientEvent::LoopStopped { .. }))
                .unwrap();
            let stopped_frame = completed
                .frames
                .iter()
                .find(|frame| frame.events_len > stopped)
                .unwrap();
            assert!(stopped_frame.board.pending.is_empty());
            assert_eq!(stopped_frame.board.stopped_loops.len(), 1);
        }
    }

    #[test]
    fn equal_declarations_select_the_turn_player_and_restore() {
        let registry = registry();
        for turn in 0..2 {
            for count in ["0".to_owned(), "3".to_owned(), "9".repeat(500)] {
                let mut game = board(&TWO_STOPPERS, 10);
                if turn == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                }
                let mut engine = Engine::new(game, &registry);
                reach_declaration(&mut engine);
                let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
                assert_eq!(engine.decision().unwrap().chooser, turn);
                assert_eq!(
                    engine.resume(Answer::LoopCount(count.clone())),
                    StepResult::AwaitDecision
                );
                let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
                assert_eq!(engine.decision().unwrap().chooser, 1 - turn);
                assert_eq!(
                    engine.resume(Answer::LoopCount(format!("000{count}"))),
                    StepResult::Idle
                );
                assert_eq!(engine.committed().result, None);
                assert!(engine.committed().pending.is_empty());
                assert!(engine.committed().players[turn].battle[0].suspended);
                assert_eq!(engine.committed().stopped_loops.len(), 1);
                assert!(engine.events().iter().any(|event| matches!(event,
                    ClientEvent::LoopStopped { player, repetitions }
                        if *player == turn && repetitions == &count)));
                let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
                let restored =
                    Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
                assert_eq!(
                    serde_json::to_vec(restored.committed()).unwrap(),
                    serde_json::to_vec(engine.committed()).unwrap()
                );
            }
        }
    }

    #[test]
    fn ineffective_yesno_routes_are_proven_unstoppable_and_draw() {
        let registry = registry();
        let mut engine = Engine::new(board(&INEFFECTIVE_STOP, 10), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let mut result = StepResult::AwaitDecision;
        for _ in 0..8 {
            result = engine.resume(Answer::Bool(true));
            if result != StepResult::AwaitDecision {
                break;
            }
            assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn the_nonturn_stopper_declares_alone_and_an_ordering_choice_keeps_its_effect_identity() {
        let registry = registry();
        for (card, chooser) in [(&OPPONENT_STOPPER, 1), (&BRANCH_STOPPER, 0)] {
            let mut engine = Engine::new(board(card, 10), &registry);
            reach_declaration(&mut engine);
            assert_eq!(engine.decision().unwrap().chooser, chooser);
            assert_eq!(
                engine.resume(Answer::LoopCount("0".into())),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, None);
            assert!(engine.committed().pending.is_empty());
        }
    }

    #[test]
    fn a_default_order_sentinel_expires_before_a_new_cycle_checkpoint() {
        let registry = registry();
        let mut engine = Engine::new(board(&BRANCH_STOPPER, 10), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        for _ in 0..20 {
            if engine.decision().unwrap().kind == DecisionKind::DeclareLoopCount {
                break;
            }
            let answer = match &engine.decision().unwrap().kind {
                DecisionKind::ChoosePendingEffect { options, .. } => {
                    Answer::Number(options.len() as i32)
                }
                _ => Answer::Bool(true),
            };
            assert_eq!(engine.resume(answer), StepResult::AwaitDecision);
        }
        assert_eq!(
            engine.decision().unwrap().kind,
            DecisionKind::DeclareLoopCount
        );
        assert_eq!(
            engine.resume(Answer::LoopCount("1".into())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, None);
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn the_stopper_selects_between_distinct_ways_to_end_the_cycle() {
        let registry = registry();
        let mut outcomes = Vec::new();
        for selection in 0..2 {
            let mut engine = Engine::new(board(&MULTIPLE_STOPS, 10), &registry);
            reach_declaration(&mut engine);
            assert_eq!(
                engine.resume(Answer::LoopCount("4".into())),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseMode {
                labels,
                target_iids,
                ..
            } = &engine.decision().unwrap().kind
            else {
                panic!("stop method choice missing")
            };
            assert_eq!(labels.len(), 2);
            assert_eq!(target_iids, &vec![Some(1), Some(1)]);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            assert_eq!(engine.resume(Answer::Number(selection)), StepResult::Idle);
            assert!(engine.committed().pending.is_empty());
            outcomes.push(engine.committed().players[0].battle[0].suspended);
        }
        assert_ne!(outcomes[0], outcomes[1]);
    }

    #[test]
    fn a_required_opponent_route_is_not_omitted_from_the_stopper_declarations() {
        let mut game = board(&OPTIONAL, 10);
        game.players[1]
            .battle
            .push(Instance::new(2, vec![REQUIRED_ROUTER.number.into()]));
        game.next_iid = 3;
        // The opponent router supplies the only When Unsuspended suspend.
        static SOURCE: CardDef = card(
            "T531-MIXED-SOURCE",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, optional_unsuspend),
            ],
        );
        game.players[0].battle[0] = Instance::new(1, vec![SOURCE.number.into()]);
        let registry = Registry::new(vec![&SOURCE, &REQUIRED_ROUTER]);
        let mut engine = Engine::new(game, &registry);
        reach_declaration(&mut engine);
        assert_eq!(engine.decision().unwrap().chooser, 0);
        assert_eq!(
            engine.resume(Answer::LoopCount("100".into())),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap().chooser, 1);
        assert_eq!(
            engine.resume(Answer::LoopCount("2".into())),
            StepResult::Idle
        );
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LoopStopped { player: 1, repetitions } if repetitions == "2")));
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn a_stopper_can_use_its_existing_private_hand_without_exposing_it() {
        static SOURCE: CardDef = card(
            "T531-PRIVATE-SOURCE",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, optional_unsuspend),
            ],
        );
        static SOURCE_UP: CardDef = card(
            "T531-PRIVATE-SOURCE-UP",
            &[
                effect(When::Main, 0, unsuspend),
                effect(When::WhenSuspended, 0, optional_unsuspend),
            ],
        );
        let registry = Registry::new(vec![&SOURCE, &SOURCE_UP, &PRIVATE_ROUTER]);
        for (source, suspended) in [(&SOURCE, false), (&SOURCE_UP, true)] {
            for (turn_count, opponent_count, stopper) in [("8", "1", 1), ("1", "8", 0)] {
                let mut game = board(source, 10);
                game.players[0].battle[0].suspended = suspended;
                game.players[1]
                    .battle
                    .push(Instance::new(2, vec![PRIVATE_ROUTER.number.into()]));
                game.players[1].hand.push(PRIVATE_ROUTER.number.into());
                game.next_iid = 3;
                let mut engine = Engine::new(game, &registry);
                reach_declaration(&mut engine);
                assert_eq!(engine.game().players[0].battle[0].suspended, !suspended);
                assert_eq!(engine.decision().unwrap().chooser, 0);
                assert_eq!(
                    engine.resume(Answer::LoopCount(turn_count.into())),
                    StepResult::AwaitDecision
                );
                assert_eq!(engine.decision().unwrap().chooser, 1);
                assert!(matches!(
                    player_view(engine.game(), 0, &registry)
                        .expect("board query settles")
                        .players[1]
                        .hand,
                    HandView::Hidden { count: 1 }
                ));
                let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
                assert_eq!(
                    engine.resume(Answer::LoopCount(opponent_count.into())),
                    StepResult::Idle
                );
                assert_eq!(
                    engine.committed().players[0].battle[0].suspended,
                    stopper == 0
                );
                assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LoopStopped { player, repetitions } if *player == stopper && repetitions == "1")));
                assert_eq!(engine.committed().players[1].hand.len(), 1);
                assert!(engine.committed().pending.is_empty());
                assert_eq!(engine.committed().result, None);
                assert!(
                    engine
                        .events()
                        .iter()
                        .all(|event| !matches!(event, ClientEvent::Revealed { .. }))
                );
            }
        }
    }
    #[test]
    fn future_hidden_reads_do_not_make_a_speculative_stopper_list_complete() {
        static SOURCE: CardDef = card(
            "T531-FUTURE-SOURCE",
            &[
                effect(When::Main, 0, suspend),
                effect(When::WhenSuspended, 0, optional_unsuspend),
            ],
        );
        let registry = Registry::new(vec![&SOURCE, &FUTURE_ROUTER]);
        let mut game = board(&SOURCE, 10);
        game.players[1]
            .battle
            .push(Instance::new(2, vec![FUTURE_ROUTER.number.into()]));
        game.players[1].deck = vec![FUTURE_ROUTER.number.into(); 10];
        game.next_iid = 3;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        for _ in 0..8 {
            assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
            assert_eq!(engine.resume(Answer::Bool(true)), StepResult::AwaitDecision);
        }
        while engine.decision().unwrap().chooser != 1 {
            assert_eq!(engine.resume(Answer::Bool(true)), StepResult::AwaitDecision);
        }
        assert_eq!(engine.resume(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.committed().result, None);
        assert_eq!(engine.committed().players[1].hand.len(), 1);
        assert!(
            engine
                .events()
                .iter()
                .all(|event| !matches!(event, ClientEvent::LoopStopped { .. }))
        );
    }

    #[test]
    fn a_required_mode_selection_can_stop_without_a_semantic_decline() {
        let registry = registry();
        let mut engine = Engine::new(board(&MODE_STOPPER, 10), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        for _ in 0..8 {
            if engine.decision().unwrap().kind == DecisionKind::DeclareLoopCount {
                break;
            }
            assert_eq!(engine.resume(Answer::Number(0)), StepResult::AwaitDecision);
        }
        assert_eq!(
            engine.decision().unwrap().kind,
            DecisionKind::DeclareLoopCount
        );
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle[0].suspended);
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn a_stopped_processing_path_cannot_restart_after_snapshot_restore() {
        let registry = registry();
        let mut engine = Engine::new(board(&RESTARTABLE, 10), &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let before = serde_json::to_vec(engine.committed()).unwrap();
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let mut result = StepResult::AwaitDecision;
        for _ in 0..10 {
            result = engine.resume(Answer::Bool(true));
            if result != StepResult::AwaitDecision {
                break;
            }
        }
        assert_eq!(
            result,
            StepResult::Failed(EngineFault::LoopRestartForbidden)
        );
        assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
        assert!(engine.events().is_empty());
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.resume(Answer::Bool(false)), StepResult::Idle);
    }
    fn trash_recycled_hand(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand {
                player: ctx.controller,
                indices: vec![0],
            },
        ]))
    }
    fn recover_recycled_trash(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices: vec![0],
            },
        ]))
    }
    fn optionally_recover_recycled_trash(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&CONTINUE)? {
            recover_recycled_trash(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static RECYCLED: CardDef = card(
        "T531-RECYCLED",
        &[
            effect(When::Main, 0, trash_recycled_hand),
            effect(When::HandTrashedByEffect, 0, recover_recycled_trash),
            effect(When::CardAddedToHand, 0, trash_recycled_hand),
        ],
    );
    static RECYCLED_CAPPED: CardDef = card(
        "T531-RECYCLED-CAPPED",
        &[
            effect(When::Main, 0, trash_recycled_hand),
            effect(When::HandTrashedByEffect, 3, recover_recycled_trash),
            effect(When::CardAddedToHand, 0, trash_recycled_hand),
        ],
    );
    static RECYCLED_OPTIONAL: CardDef = card(
        "T531-RECYCLED-OPTIONAL",
        &[
            effect(When::Main, 0, trash_recycled_hand),
            effect(
                When::HandTrashedByEffect,
                0,
                optionally_recover_recycled_trash,
            ),
            effect(When::CardAddedToHand, 0, trash_recycled_hand),
        ],
    );
    fn recycled_board(card: &CardDef) -> Game {
        let mut game = board(card, 10);
        game.players[0].hand = vec![NOOP.number.into()];
        game
    }

    #[test]
    fn recycling_one_physical_card_can_draw_but_a_live_use_cap_still_ends() {
        let registry = Registry::new(vec![&RECYCLED, &RECYCLED_CAPPED, &NOOP]);
        for (card, result) in [
            (&RECYCLED, Some(GameResult::Draw)),
            (&RECYCLED_CAPPED, None),
        ] {
            let mut engine = Engine::new(recycled_board(card), &registry);
            let copy = engine.committed().players[0].hand[0].identity.cid;
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, result);
            assert!(engine.committed().pending.is_empty());
            let cards = engine.committed().players[0]
                .hand
                .iter()
                .chain(engine.committed().players[0].trash.iter())
                .collect::<Vec<_>>();
            assert_eq!(cards.len(), 1);
            assert_eq!(cards[0].identity.cid, copy);
            if result.is_none() {
                assert_eq!(engine.committed().players[0].hand.len(), 0);
                assert_eq!(engine.committed().players[0].trash.len(), 1);
                assert!(
                    engine
                        .committed()
                        .used_counts
                        .values()
                        .any(|&uses| uses == 3)
                );
            }
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            assert_eq!(restored.committed().result, result);
            let cards = restored.committed().players[0]
                .hand
                .iter()
                .chain(restored.committed().players[0].trash.iter())
                .collect::<Vec<_>>();
            assert_eq!(cards.len(), 1);
            assert_eq!(cards[0].identity.cid, copy);
        }
    }

    #[test]
    fn a_stopped_recycling_loop_keeps_its_ban_after_lifetime_changes_and_restore() {
        let registry = Registry::new(vec![&RECYCLED_OPTIONAL, &NOOP]);
        let mut engine = Engine::new(recycled_board(&RECYCLED_OPTIONAL), &registry);
        reach_declaration(&mut engine);
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        assert_eq!(
            engine.resume(Answer::LoopCount(
                "999999999999999999999999999999999".into()
            )),
            StepResult::Idle
        );
        assert!(engine.committed().result.is_none());
        assert_eq!(engine.committed().players[0].trash.len(), 1);
        assert_eq!(engine.committed().stopped_loops.len(), 1);
        // Returning the same copy changes its rules lifetime before restarting the witnessed path.
        let mut game = engine.committed().clone();
        let copy = game.players[0].trash.remove(0);
        let arrived = game.arrive_card(
            copy,
            crate::internals::zone_placement::PlacementZone::Hand(0),
            true,
        );
        game.players[0].hand.push(arrived);
        engine = Engine::new(game, &registry);
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..32 {
            if result != StepResult::AwaitDecision {
                break;
            }
            assert_ne!(
                engine.decision().unwrap().kind,
                DecisionKind::DeclareLoopCount
            );
            result = engine.resume(Answer::Bool(true));
        }
        assert_eq!(
            result,
            StepResult::Failed(EngineFault::LoopRestartForbidden)
        );
        assert!(engine.committed().result.is_none());
        assert!(engine.events().is_empty());
    }

    #[test]
    fn the_same_zone_slot_does_not_merge_distinct_physical_loop_targets() {
        let registry = Registry::new(vec![&RECYCLED_OPTIONAL, &NOOP]);
        let mut engine = Engine::new(recycled_board(&RECYCLED_OPTIONAL), &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        let mut game = engine.committed().clone();
        let first = game.players[0].trash.remove(0);
        let first_id = first.identity.cid;
        let first = game.arrive_card(
            first,
            crate::internals::zone_placement::PlacementZone::Hand(1),
            true,
        );
        game.players[1].hand.push(first);
        game.players[0].hand.push(NOOP.number.into());
        engine = Engine::new(game, &registry);
        assert_ne!(engine.committed().players[0].hand[0].identity.cid, first_id);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().stopped_loops.len(), 2);
    }

    #[test]
    fn only_unreachable_retired_allowances_disappear_from_the_certificate() {
        let mut game = recycled_board(&RECYCLED_CAPPED);
        game.ensure_card_ids();
        game.players[0].hand[0].identity.generation = 8;
        let live = game.players[0].hand[0].identity;
        let retired = crate::internals::card_instance::CardRefId {
            generation: 3,
            ..live
        };
        let key = |reference| {
            (
                crate::state::EffectOrigin::Card(reference),
                NOOP.number.into(),
                0,
            )
        };
        let registry = Registry::new(vec![&RECYCLED_CAPPED, &NOOP]);
        let fingerprint =
            |mut game: Game| processing_state(&Sim::new(&mut game, &registry, &[]), None, None);
        let clean = fingerprint(game.clone()).unwrap();
        game.used_counts.insert(key(retired), 1);
        assert_eq!(fingerprint(game.clone()).unwrap(), clean);
        assert_eq!(game.used_counts.len(), 1);
        game.used_counts.insert(key(live), 1);
        assert_ne!(fingerprint(game.clone()).unwrap(), clean);
        let mut spent = game.clone();
        spent.used_counts.insert(key(live), 2);
        assert_ne!(fingerprint(spent), fingerprint(game.clone()));
        game.used_counts.remove(&key(live));
        game.persistent_order
            .observe(crate::internals::persistent_order::PersistentObservations {
                sources: vec![(
                    crate::internals::persistent_order::PersistentSource {
                        origin: crate::state::EffectOrigin::Card(retired),
                        host: 1,
                        index: 0,
                    },
                    Some(true),
                )],
                ..Default::default()
            });
        let remembered = fingerprint(game.clone()).unwrap();
        game.used_counts.clear();
        assert_ne!(fingerprint(game).unwrap(), remembered);
    }

    #[test]
    fn a_saved_future_allowance_cannot_be_erased_or_normalized_into_a_draw() {
        let mut game = recycled_board(&RECYCLED_CAPPED);
        game.ensure_card_ids();
        let live = game.players[0].hand[0].identity;
        let future = crate::internals::card_instance::CardRefId {
            generation: live.generation + 8,
            ..live
        };
        game.used_counts.insert(
            (
                crate::state::EffectOrigin::Card(future),
                NOOP.number.into(),
                0,
            ),
            3,
        );
        let registry = Registry::new(vec![&RECYCLED_CAPPED, &NOOP]);
        assert!(processing_state(&Sim::new(&mut game, &registry, &[]), None, None).is_none());
    }

    static RECYCLED_TRASHER: CardDef = card(
        "T531-RECYCLED-TRASHER",
        &[
            effect(When::Main, 0, trash_recycled_hand),
            effect(When::CardAddedToHand, 0, trash_recycled_hand),
        ],
    );
    static RECYCLED_RECOVERER: CardDef = card(
        "T531-RECYCLED-RECOVERER",
        &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::TestHand,
                uses_per_turn: 1,
                condition: None,
                run: recover_recycled_trash,
            },
        )],
    );
    #[test]
    fn moving_the_effect_source_resets_its_cap_without_growing_the_cycle_certificate() {
        let registry = Registry::new(vec![&RECYCLED_TRASHER, &RECYCLED_RECOVERER]);
        let mut game = recycled_board(&RECYCLED_TRASHER);
        game.players[0].hand = vec![RECYCLED_RECOVERER.number.into()];
        let mut engine = Engine::new(game, &registry);
        let copy = engine.committed().players[0].hand[0].identity.cid;
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert!(engine.committed().pending.is_empty());
        assert!(engine.committed().used_counts.len() >= 2);
        assert!(
            engine
                .committed()
                .used_counts
                .values()
                .all(|&count| count == 1)
        );
        let cards = engine.committed().players[0]
            .hand
            .iter()
            .chain(&engine.committed().players[0].trash)
            .collect::<Vec<_>>();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].identity.cid, copy);
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        assert_eq!(restored.committed().result, Some(GameResult::Draw));
    }

    static RECYCLE_RETURN_PROMPT: PromptRef = PromptRef::new(
        "Return this card to your hand?",
        "このカードを手札に戻す？",
        "把此卡返回手牌？",
        "将此卡返回手牌？",
    );
    fn optionally_return_recycled_copy(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&RECYCLE_RETURN_PROMPT)? {
            recover_recycled_trash(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn recycle_trash_to_deck(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Selected,
                selections: vec![(ctx.controller, vec![0])],
                bottom: false,
            }),
        ]))
    }
    static RECYCLE_DECK_PROMPT: PromptRef = PromptRef::new(
        "Return this card to the top of your deck?",
        "このカードをデッキの上に戻す？",
        "把此卡返回卡組頂？",
        "将此卡返回卡组顶部？",
    );
    fn optional_recycle_trash_to_deck(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&RECYCLE_DECK_PROMPT)? {
            recycle_trash_to_deck(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    fn recycle_top_deck_to_trash(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static RECYCLED_TWO_ROLES: CardDef = card(
        "T531-TWO-ROLES",
        &[
            Effect::new(
                When::HandTrashedByEffect,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::TestHand,
                    uses_per_turn: 0,
                    condition: None,
                    run: optional_recycle_trash_to_deck,
                },
            ),
            Effect::new(
                When::WhenTrashedFromDeck,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Deck,
                    uses_per_turn: 0,
                    condition: None,
                    run: optionally_return_recycled_copy,
                },
            ),
        ],
    );
    static RECYCLED_HAND_STARTER: CardDef = card(
        "T531-HAND-STARTER",
        &[
            effect(When::Main, 0, trash_recycled_hand),
            effect(When::CardAddedToHand, 0, trash_recycled_hand),
        ],
    );
    static RECYCLED_DECK_STARTER: CardDef = card(
        "T531-DECK-STARTER",
        &[
            effect(When::Main, 0, recycle_trash_to_deck),
            effect(When::DeckIncreased, 0, recycle_top_deck_to_trash),
        ],
    );
    #[test]
    fn two_roles_on_one_moving_card_cannot_restart_from_the_other_phase() {
        let registry = Registry::new(vec![
            &RECYCLED_TWO_ROLES,
            &RECYCLED_HAND_STARTER,
            &RECYCLED_DECK_STARTER,
        ]);
        let mut game = recycled_board(&RECYCLED_HAND_STARTER);
        game.players[0].hand = vec![RECYCLED_TWO_ROLES.number.into()];
        game.players[0]
            .battle
            .push(Instance::new(2, vec![RECYCLED_DECK_STARTER.number.into()]));
        game.next_iid = 3;
        let mut engine = Engine::new(game, &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMode { labels, .. } = &engine.decision().unwrap().kind else {
            panic!("two stop methods must be selectable")
        };
        let stop_trash = labels
            .iter()
            .position(|label| label.en.contains("top of your deck"))
            .unwrap();
        assert_eq!(
            engine.resume(Answer::Number(i32::try_from(stop_trash).unwrap())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].trash.len(), 1);
        assert_eq!(engine.committed().players[0].hand.len(), 0);
        assert_eq!(engine.committed().players[0].deck.len(), 10);
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 2 });
        for _ in 0..32 {
            if result != StepResult::AwaitDecision {
                break;
            }
            assert_ne!(
                engine.decision().unwrap().kind,
                DecisionKind::DeclareLoopCount
            );
            result = engine.resume(Answer::Bool(true));
        }
        assert_eq!(
            result,
            StepResult::Failed(EngineFault::LoopRestartForbidden)
        );
        assert_eq!(engine.committed().players[0].trash.len(), 1);
        assert!(engine.events().is_empty());
    }
    fn replay_from_hand(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }
    fn bounce_self(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.self_iid.clone().unwrap(),
            },
        ]))
    }
    fn optionally_bounce_self(ctx: &ActivationCtx<'_>) -> RunResult {
        let selected =
            ctx.pick_from_iids_prompt(vec![ctx.self_iid.clone().unwrap()], 0, 1, &CONTINUE)?;
        Ok(crate::OutcomeData::Sequence(
            selected
                .into_iter()
                .map(|iid| crate::OpData::ReturnToHand { iid })
                .collect(),
        ))
    }
    static REENTRY_STARTER: CardDef = card(
        "T-REENTRY-STARTER",
        &[
            effect(When::Main, 0, replay_from_hand),
            effect(When::CardAddedToHand, 0, replay_from_hand),
        ],
    );
    static REENTRY_FORCED: CardDef =
        card("T-REENTRY-FORCED", &[effect(When::OnPlay, 0, bounce_self)]);
    static REENTRY_OPTIONAL: CardDef = card(
        "T-REENTRY-OPTIONAL",
        &[effect(When::OnPlay, 0, optionally_bounce_self)],
    );

    const fn granted_reentry_bounce(uses_per_turn: u8) -> Effect {
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn,
                condition: None,
                run: bounce_self,
            },
        )
    }

    static GRANTED_REENTRY_BODY: CardDef = card("T-GRANTED-REENTRY-BODY", &[]);
    static GRANTED_REENTRY_UNLIMITED: CardDef = CardDef {
        effects: &[
            effect(When::Main, 0, replay_from_hand),
            effect(When::CardAddedToHand, 0, replay_from_hand),
            granted_reentry_bounce(0),
        ],
        granted_board_effects: &[BoardEffectGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            side: GrantSide::Yours,
            recipient: |card| card.is_digimon(),
            grant_effect_idx: 2,
        }],
        ..card("T-GRANTED-REENTRY-UNLIMITED", &[])
    };
    static GRANTED_REENTRY_ONCE: CardDef = CardDef {
        effects: &[
            effect(When::Main, 0, replay_from_hand),
            effect(When::CardAddedToHand, 0, replay_from_hand),
            granted_reentry_bounce(1),
        ],
        granted_board_effects: &[BoardEffectGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            side: GrantSide::Yours,
            recipient: |card| card.is_digimon(),
            grant_effect_idx: 2,
        }],
        ..card("T-GRANTED-REENTRY-ONCE", &[])
    };

    #[test]
    fn retired_granted_allowances_do_not_hide_a_fresh_instance_loop() {
        for starter in [&GRANTED_REENTRY_UNLIMITED, &GRANTED_REENTRY_ONCE] {
            let registry = Registry::new(vec![starter, &GRANTED_REENTRY_BODY]);
            let mut game = board(starter, 10);
            game.players[0].hand = vec![GRANTED_REENTRY_BODY.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = engine.act(Action::ActivateMain { iid: 1 });
            assert_eq!(step, StepResult::Idle, "{}", starter.number);
            assert_eq!(
                engine.committed().result,
                Some(GameResult::Draw),
                "{}",
                starter.number
            );
            assert!(engine.committed().next_iid > 3);
            assert!(engine.committed().pending.is_empty());
        }
    }

    fn modify_then_bounce_self(ctx: &ActivationCtx<'_>) -> RunResult {
        let iid = ctx.self_iid.clone().unwrap();
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ModifyDp {
                iid: iid.clone(),
                delta: 1000,
                duration: crate::DurationData::ThisTurn,
            },
            crate::OpData::ReturnToHand { iid },
        ]))
    }

    static REENTRY_WITH_RETIRED_DP: CardDef = card(
        "T-REENTRY-WITH-RETIRED-DP",
        &[effect(When::OnPlay, 0, modify_then_bounce_self)],
    );

    #[test]
    fn retired_dp_attribution_does_not_hide_a_fresh_instance_loop() {
        for body in [&REENTRY_FORCED, &REENTRY_WITH_RETIRED_DP] {
            let registry = Registry::new(vec![&REENTRY_STARTER, body]);
            let mut game = board(&REENTRY_STARTER, 10);
            game.players[0].hand = vec![body.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = engine.act(Action::ActivateMain { iid: 1 });
            assert_eq!(step, StepResult::Idle, "{}", body.number);
            assert_eq!(
                engine.committed().result,
                Some(GameResult::Draw),
                "{}",
                body.number
            );
            assert!(engine.committed().pending.is_empty());
        }
    }

    fn schedule_dead_targets_then_bounce(ctx: &ActivationCtx<'_>) -> RunResult {
        let iid = ctx.self_iid.clone().unwrap();
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::DeleteAtEndOfTurn {
                iid: iid.clone(),
                duration: EndOfTurnDuration::ThisTurn,
            },
            crate::OpData::ScheduleFutureLeave {
                iid: iid.clone(),
                repeat: false,
                when_turn_count: ctx.game.turn_count().saturating_add(1),
                kind: FutureLeaveKind::Delete,
                at: FutureLeaveAt::OpponentTurnEnd,
            },
            crate::OpData::ReturnToHand { iid },
        ]))
    }

    static REENTRY_WITH_DEAD_TARGETS: CardDef = card(
        "T-REENTRY-WITH-DEAD-TARGETS",
        &[effect(When::OnPlay, 0, schedule_dead_targets_then_bounce)],
    );

    #[test]
    fn retired_scheduled_targets_do_not_hide_a_fresh_instance_loop() {
        let registry = Registry::new(vec![&REENTRY_STARTER, &REENTRY_WITH_DEAD_TARGETS]);
        let mut game = board(&REENTRY_STARTER, 10);
        game.players[0].hand = vec![REENTRY_WITH_DEAD_TARGETS.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert!(!engine.committed().pending_eot_deletes.is_empty());
        assert!(!engine.committed().pending_future_leaves.is_empty());
    }

    #[test]
    fn returning_and_replaying_one_copy_with_fresh_field_ids_can_draw() {
        let registry = Registry::new(vec![&REENTRY_STARTER, &REENTRY_FORCED]);
        let mut game = board(&REENTRY_STARTER, 10);
        game.players[0].hand = vec![REENTRY_FORCED.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().result, Some(GameResult::Draw));
        assert!(engine.committed().next_iid > 3);
        assert!(engine.committed().pending.is_empty());
    }

    #[test]
    fn optional_reentry_transports_choices_and_preserves_the_restart_ban() {
        let registry = Registry::new(vec![&REENTRY_STARTER, &REENTRY_OPTIONAL]);
        let mut game = board(&REENTRY_STARTER, 10);
        game.players[0].hand = vec![REENTRY_OPTIONAL.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        for _ in 0..24 {
            let needed = engine.decision().unwrap();
            if needed.kind == DecisionKind::DeclareLoopCount {
                break;
            }
            let DecisionKind::ChooseDigimon { options, .. } = &needed.kind else {
                panic!("expected optional returning target, got {:?}", needed.kind);
            };
            let answer = Answer::Iids(options.clone());
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            assert_eq!(engine.resume(answer), StepResult::AwaitDecision);
        }
        assert_eq!(
            engine.decision().unwrap().kind,
            DecisionKind::DeclareLoopCount
        );
        assert_eq!(
            engine.resume(Answer::LoopCount("1000000000000000000000000000".into())),
            StepResult::Idle
        );
        assert!(engine.committed().result.is_none());
        assert_eq!(engine.committed().stopped_loops.len(), 1);
        let mut game = engine.committed().clone();
        let body = game.players[0]
            .battle
            .pop()
            .unwrap()
            .stack
            .pop()
            .unwrap()
            .card;
        let body = game.arrive_card(
            body,
            crate::internals::zone_placement::PlacementZone::Hand(0),
            true,
        );
        game.players[0].hand.push(body);
        engine = Engine::new(game, &registry);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let before = serde_json::to_vec(engine.committed()).unwrap();
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..24 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let DecisionKind::ChooseDigimon { options, .. } = &engine.decision().unwrap().kind
            else {
                panic!("a stopped procedure must not ask for another declaration");
            };
            result = engine.resume(Answer::Iids(options.clone()));
        }
        assert_eq!(
            result,
            StepResult::Failed(EngineFault::LoopRestartForbidden)
        );
        assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
        assert!(engine.events().is_empty());
    }

    fn create_loop_token(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::CreateToken {
                player: ctx.controller,
                token: LOOP_TOKEN.number.into(),
                count: 1,
            },
        ]))
    }
    fn optionally_create_loop_token(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&CONTINUE)? {
            create_loop_token(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static LOOP_TOKEN: CardDef = CardDef {
        token: true,
        ..card(
            "T-LOOP-TOKEN",
            &[effect(When::OnPlay, 0, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.self_iid.clone().unwrap(),
                }]))
            })],
        )
    };
    static TOKEN_CREATOR: CardDef = card(
        "T-LOOP-TOKEN-CREATOR",
        &[
            effect(When::Main, 0, create_loop_token),
            effect(When::OnAnyDeletion, 0, create_loop_token),
        ],
    );
    static TOKEN_CREATOR_CAPPED: CardDef = card(
        "T-LOOP-TOKEN-CAPPED",
        &[
            effect(When::Main, 0, create_loop_token),
            effect(When::OnAnyDeletion, 3, create_loop_token),
        ],
    );
    static TOKEN_CREATOR_OPTIONAL: CardDef = card(
        "T-LOOP-TOKEN-OPTIONAL",
        &[
            effect(When::Main, 0, create_loop_token),
            effect(When::OnAnyDeletion, 0, optionally_create_loop_token),
        ],
    );

    #[test]
    fn generated_token_cycles_draw_but_a_retained_use_limit_still_ends() {
        let registry = Registry::new(vec![&LOOP_TOKEN, &TOKEN_CREATOR, &TOKEN_CREATOR_CAPPED]);
        for (source, result) in [
            (&TOKEN_CREATOR, Some(GameResult::Draw)),
            (&TOKEN_CREATOR_CAPPED, None),
        ] {
            let mut engine = Engine::new(board(source, 10), &registry);
            let next = engine.committed().next_cid;
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, result);
            assert!(engine.committed().next_cid > next);
            assert!(engine.committed().players[0].trash.is_empty());
            assert!(engine.committed().pending.is_empty());
            if result.is_none() {
                assert_eq!(engine.committed().next_cid, next + 4);
                assert_eq!(engine.committed().players[0].battle.len(), 1);
            }
        }
    }

    #[test]
    fn stopped_token_history_survives_restore_and_new_generated_copies() {
        let registry = Registry::new(vec![&LOOP_TOKEN, &TOKEN_CREATOR_OPTIONAL]);
        for player in [0, 1] {
            let mut game = board(&TOKEN_CREATOR_OPTIONAL, 10);
            if player == 1 {
                game.players.swap(0, 1);
            }
            game.turn = player;
            let mut engine = Engine::new(game, &registry);
            reach_declaration(&mut engine);
            assert_eq!(
                engine.resume(Answer::LoopCount("3".into())),
                StepResult::Idle
            );
            assert_eq!(engine.committed().stopped_loops.len(), 1);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            let before = serde_json::to_vec(engine.committed()).unwrap();
            let mut result = engine.act(Action::ActivateMain { iid: 1 });
            for _ in 0..24 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                assert_ne!(
                    engine.decision().unwrap().kind,
                    DecisionKind::DeclareLoopCount
                );
                result = engine.resume(Answer::Bool(true));
            }
            assert_eq!(
                result,
                StepResult::Failed(EngineFault::LoopRestartForbidden)
            );
            assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
            assert!(engine.events().is_empty());
        }
    }
    fn renewable_rule_prevention(ctx: &ActivationCtx<'_>) -> RunResult {
        let crate::LiveEvent::WouldBeDeleted { iid, .. } = &ctx.event else {
            return Ok(crate::OutcomeData::Nothing);
        };
        if Some(iid) != ctx.self_iid.as_ref() {
            return Ok(crate::OutcomeData::Nothing);
        }
        let other = ctx.game.test_reference(1);
        let suspended = ctx.game.instance(&other).unwrap().suspended();
        let cost = if suspended {
            crate::OpData::Unsuspend { iid: other }
        } else {
            crate::OpData::Suspend { iid: other }
        };
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: vec![cost],
            replace: crate::ReplaceData::PreventLeave,
        }))
    }
    static RULE_RENEWABLE: CardDef = CardDef {
        dp: CardNumber::new(0),
        ..card(
            "T-RULE-RENEWABLE",
            &[effect(When::WouldBeDeleted, 0, renewable_rule_prevention)],
        )
    };
    static RULE_RENEWABLE_CAPPED: CardDef = CardDef {
        dp: CardNumber::new(0),
        ..card(
            "T-RULE-RENEWABLE-CAPPED",
            &[effect(When::WouldBeDeleted, 2, renewable_rule_prevention)],
        )
    };

    #[test]
    fn a_rule_check_cycle_without_pending_draws_but_a_finite_prevention_cap_ends() {
        let registry = Registry::new(vec![&NOOP, &RULE_RENEWABLE, &RULE_RENEWABLE_CAPPED]);
        for (victim, result) in [
            (&RULE_RENEWABLE_CAPPED, None),
            (&RULE_RENEWABLE, Some(GameResult::Draw)),
        ] {
            let mut game = board(&NOOP, 10);
            game.players[0]
                .battle
                .push(Instance::new(2, vec![victim.number.into()]));
            game.ensure_next_iid(3);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().result, result);
            assert!(engine.committed().pending.is_empty());
            assert_eq!(
                engine.committed().players[0].battle.len(),
                if result.is_none() { 1 } else { 2 }
            );
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            assert_eq!(engine.committed().result, result);
        }
    }
    fn optional_rule_prevention(ctx: &ActivationCtx<'_>) -> RunResult {
        if !ctx.pick_yesno_prompt(&CONTINUE)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        renewable_rule_prevention(ctx)
    }
    static RULE_RENEWABLE_OPTIONAL: CardDef = CardDef {
        dp: CardNumber::new(0),
        ..card(
            "T-RULE-RENEWABLE-OPTIONAL",
            &[effect(When::WouldBeDeleted, 0, optional_rule_prevention)],
        )
    };

    #[test]
    fn an_optional_rule_cycle_declares_restores_and_completes_the_actual_deletion() {
        let registry = Registry::new(vec![&NOOP, &RULE_RENEWABLE_OPTIONAL]);
        for player in [0, 1] {
            let mut game = board(&NOOP, 10);
            game.players[0].battle.push(Instance::new(
                2,
                vec![RULE_RENEWABLE_OPTIONAL.number.into()],
            ));
            game.ensure_next_iid(3);
            if player == 1 {
                game.players.swap(0, 1);
            }
            game.turn = player;
            let mut engine = Engine::new(game, &registry);
            reach_declaration(&mut engine);
            assert_eq!(engine.decision().unwrap().chooser, player);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            let mut result = engine.resume(Answer::LoopCount("3".into()));
            if result == StepResult::AwaitDecision {
                let DecisionKind::ChooseMode { labels, .. } = &engine.decision().unwrap().kind
                else {
                    panic!("stopping method choice missing")
                };
                assert_eq!(labels.len(), 2);
                for language in ["en", "ja", "zh-Hant", "zh-Hans"] {
                    let text = |label: &PromptText| match language {
                        "en" => label.en.to_string(),
                        "ja" => label.ja.to_string(),
                        "zh-Hant" => label.zh_hant.to_string(),
                        _ => label.zh_hans.to_string(),
                    };
                    assert_ne!(
                        text(&labels[0]),
                        text(&labels[1]),
                        "different rule stopping routes need distinguishable instructions in {language}"
                    );
                }
                result = engine.resume(Answer::Number(0));
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(engine.committed().result, None);
            assert_eq!(engine.committed().players[player].battle.len(), 1);
            assert_eq!(engine.committed().players[player].trash.len(), 1);
            assert!(engine.committed().pending.is_empty());
            assert_eq!(engine.committed().stopped_loops.len(), 1);
            assert!(matches!(
                engine.events().last(),
                Some(ClientEvent::LoopStopped { .. })
            ));
        }
    }

    fn unrecordable_unsuspend(ctx: &ActivationCtx<'_>) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand {
                player: ctx.controller,
                indices: vec![usize::MAX],
            },
            crate::OpData::Unsuspend {
                iid: ctx.self_iid.clone().unwrap(),
            },
        ]))
    }
    static UNRECORDABLE_FORCED: CardDef = card(
        "T-UNRECORDABLE-FORCED",
        &[
            effect(When::Main, 0, suspend),
            effect(When::WhenSuspended, 0, unrecordable_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );

    #[test]
    fn semantic_unknown_history_survives_a_failed_execution_capture() {
        let registry = Registry::new(vec![&UNRECORDABLE_FORCED]);
        for history in [false, true] {
            let mut game = board(&UNRECORDABLE_FORCED, 10);
            if history {
                game.stopped_loops.insert(b"unknown-loop-version".to_vec());
            }
            let mut engine = Engine::new(game, &registry);
            let before = serde_json::to_vec(engine.committed()).unwrap();
            let result = engine.act(Action::ActivateMain { iid: 1 });
            if history {
                assert_eq!(
                    result,
                    StepResult::Failed(EngineFault::PendingEffectsTooLong {
                        limit: PENDING_STEPS_CAP
                    })
                );
                assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
                assert!(engine.events().is_empty());
                assert!(engine.decision().is_none());
            } else {
                assert_eq!(result, StepResult::Idle);
                assert_eq!(engine.committed().result, Some(GameResult::Draw));
            }
        }
    }

    fn conditionally_effective_stop(ctx: &ActivationCtx<'_>) -> RunResult {
        if ctx.pick_yesno_prompt(&CONTINUE)? || ctx.game.memory() != 1 {
            unsuspend(ctx)
        } else {
            Ok(crate::OutcomeData::Nothing)
        }
    }
    static CONDITIONAL_STOPPER: CardDef = card(
        "T-CONDITIONAL-STOPPER",
        &[
            effect(When::Main, 0, main_toggle),
            effect(When::WhenSuspended, 0, conditionally_effective_stop),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );

    fn assert_history_precedes_route_classification(unknown: bool) {
        let registry = Registry::new(vec![&CONDITIONAL_STOPPER]);
        let mut game = board(&CONDITIONAL_STOPPER, 10);
        game.memory = 1;
        let mut engine = Engine::new(game, &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().stopped_loops.len(), 1);
        let mut game = engine.committed().clone();
        game.memory = 2;
        if unknown {
            game.stopped_loops =
                std::collections::BTreeSet::from([b"unknown-loop-version".to_vec()]);
        }
        engine = Engine::new(game, &registry);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let before = serde_json::to_vec(engine.committed()).unwrap();
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..32 {
            if result != StepResult::AwaitDecision {
                break;
            }
            assert_ne!(
                engine.decision().unwrap().kind,
                DecisionKind::DeclareLoopCount
            );
            result = engine.resume(Answer::Bool(true));
        }
        let fault = if unknown {
            EngineFault::PendingEffectsTooLong {
                limit: PENDING_STEPS_CAP,
            }
        } else {
            EngineFault::LoopRestartForbidden
        };
        assert_eq!(result, StepResult::Failed(fault));
        assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
        assert!(engine.events().is_empty());
        assert!(engine.decision().is_none());
    }

    #[test]
    fn history_precedes_draw_when_the_previous_stopping_method_becomes_ineffective() {
        assert_history_precedes_route_classification(false);
    }

    #[test]
    fn history_precedes_draw_when_a_relevant_saved_procedure_is_unknown() {
        assert_history_precedes_route_classification(true);
    }
    static ORDER_EQUIVALENT: CardDef = card(
        "T-ORDER-EQUIVALENT",
        &[
            effect(When::Main, 0, main_toggle),
            effect(When::WhenSuspended, 0, suspend),
            effect(When::WhenSuspended, 0, optional_unsuspend),
            effect(When::WhenUnsuspended, 0, suspend),
        ],
    );

    #[test]
    fn choosing_default_order_cannot_restart_an_already_stopped_manual_order_loop() {
        let registry = Registry::new(vec![&ORDER_EQUIVALENT]);
        let mut engine = Engine::new(board(&ORDER_EQUIVALENT, 10), &registry);
        reach_declaration(&mut engine);
        assert_eq!(
            engine.resume(Answer::LoopCount("0".into())),
            StepResult::Idle
        );
        assert_eq!(engine.committed().stopped_loops.len(), 1);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let before = serde_json::to_vec(engine.committed()).unwrap();
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..32 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            assert_ne!(
                decision.kind,
                DecisionKind::DeclareLoopCount,
                "equivalent sorting UI answers must not open a fresh declaration"
            );
            let answer = match &decision.kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(i32::try_from(options.len()).unwrap())
                }
                _ => Answer::Bool(true),
            };
            result = engine.resume(answer);
        }
        assert_eq!(
            result,
            StepResult::Failed(EngineFault::LoopRestartForbidden)
        );
        assert_eq!(serde_json::to_vec(engine.committed()).unwrap(), before);
        assert!(engine.events().is_empty());
    }
}
