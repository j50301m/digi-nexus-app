//! Synthetic immediate effects isolate payment timing; these are not official card rulings.
use crate::*;

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    }
}
static FILL: CardDef = body("T558-FILL");
static INTO: CardDef = CardDef {
    level: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 6,
        ..DigivolveReq::EMPTY
    }],
    ..body("T558-INTO")
};
static LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: None,
    }],
    ..body("T558-LOCK")
};
static CHANGER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let mode = ctx.pick_mode_prompt(
                    &[
                        &PromptRef::position(0),
                        &PromptRef::position(1),
                        &PromptRef::position(2),
                        &PromptRef::position(3),
                    ],
                    &PromptRef::position(0),
                )?;
                let mut ops = vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(2),
                }];
                match mode {
                    1 => ops.push(crate::OpData::Restrict {
                        iid: ctx.game.test_reference(1),
                        restriction: Restriction::Digivolve,
                        duration: crate::DurationData::ThisTurn,
                    }),
                    2 => ops.push(crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }),
                    3 if ctx.pick_yesno_for_prompt(1, &PromptRef::position(3))? => {
                        ops.push(crate::OpData::GainMemory {
                            player: 1,
                            delta: 16,
                        })
                    }
                    _ => {}
                }
                Ok(crate::OutcomeData::Sequence(ops))
            },
        },
    )],
    ..body("T558-CHANGER")
};
static HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let mode = ctx.pick_mode_prompt(
                    &[
                        &PromptRef::position(0),
                        &PromptRef::position(1),
                        &PromptRef::position(2),
                        &PromptRef::position(3),
                        &PromptRef::position(4),
                    ],
                    &PromptRef::position(0),
                )?;
                let payment = match mode {
                    3 => Payment::WithoutPaying,
                    4 => Payment::Specified(2),
                    _ => ctx.live_digivolve_payment(|ctx| {
                        assert_eq!(ctx.source, Some(ctx.target.clone()));
                        assert_eq!(ctx.target, ctx.game.battle(0).next().unwrap().iid());
                        (0..2)
                            .flat_map(|p| ctx.game.battle(p))
                            .filter(|i| i.iid() != ctx.target && i.suspended())
                            .count() as u32
                    }),
                };
                let requirements = RequirementMode::test_respect();
                let lines = if mode == 2 {
                    LineScope::StandardActionRoutes
                } else {
                    LineScope::PrintedRequirements
                };
                Ok(crate::OutcomeData::Sequence(vec![if mode == 1 {
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target: ctx.game.test_reference(1),
                        trash_index: 0,
                        payment,
                        requirements,
                        lines,
                        line_cost_cap: None,
                    }
                } else {
                    crate::OpData::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment,
                        requirements,
                        lines,
                        line_cost_cap: None,
                    }
                }]))
            },
        },
    )],
    ..body("T558-HOST")
};
fn setup(locked: bool) -> (Game, Registry) {
    let registry = Registry::new(vec![&FILL, &INTO, &LOCK, &CHANGER, &HOST]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.memory = 10;
    game.next_iid = 30;
    game.players[0].battle = vec![
        Instance::new(1, vec![HOST.number.into()]),
        Instance::new(2, vec![FILL.number.into()]),
        Instance::new(3, vec![CHANGER.number.into()]),
    ];
    if locked {
        game.players[1]
            .battle
            .push(Instance::new(10, vec![LOCK.number.into()]));
    }
    game.players[0].hand = vec![INTO.number.into()];
    game.players[0].trash = vec![INTO.number.into()];
    for p in &mut game.players {
        p.deck = vec![FILL.number.into(); 5];
        p.security = vec![SecCard::down(FILL.number.into()); 3];
    }
    (game, registry)
}
fn answer<'r>(e: &mut Engine<'r>, r: &'r Registry, answer: Answer) -> StepResult {
    let continuation = serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
    *e = Engine::restore(continuation, r);
    e.answer_choice(answer)
}
#[test]
fn all_single_source_routes_read_after_immediate_processing_and_restore() {
    for mode in [0, 1, 2] {
        let (g, r) = setup(false);
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Number(mode)),
            StepResult::AwaitDecision
        );
        assert_eq!(answer(&mut e, &r, Answer::Number(0)), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            5,
            "mode {mode}: cost6 minus the newly suspended card"
        );
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .unwrap()
                .as_str(),
            INTO.number
        );
    }
}
#[test]
fn reduction_prohibition_free_and_specified_remain_distinct() {
    for (locked, mode, expected) in [(true, 0, 4), (true, 3, 10), (false, 3, 10), (false, 4, 8)] {
        let (g, r) = setup(locked);
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Number(mode)),
            StepResult::AwaitDecision
        );
        assert_eq!(answer(&mut e, &r, Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, expected);
        assert!(
            e.committed().players[0].battle[1].suspended,
            "Would still occurs for free evolution"
        );
    }
}
#[test]
fn requirement_loss_preserves_immediate_processing_and_returns_original_card() {
    for mode in [0, 1, 2] {
        let (g, r) = setup(false);
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Number(mode)),
            StepResult::AwaitDecision
        );
        assert_eq!(answer(&mut e, &r, Answer::Number(1)), StepResult::Idle);
        let game = e.committed();
        assert_eq!(game.memory, 10);
        assert!(game.players[0].battle[1].suspended);
        assert_eq!(game.players[0].battle[0].stack().len(), 1);
        assert_eq!(game.players[0].hand[0].as_str(), INTO.number);
        assert_eq!(game.players[0].trash[0].as_str(), INTO.number);
    }
}
#[test]
fn removed_host_cannot_be_resurrected_by_live_discount() {
    let (g, r) = setup(false);
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, &r, Answer::Number(0)),
        StepResult::AwaitDecision
    );
    assert_eq!(answer(&mut e, &r, Answer::Number(2)), StepResult::Idle);
    assert_eq!(e.committed().memory, 10);
    assert!(e.committed().players[0].battle.iter().all(|i| i.iid != 1));
    assert_eq!(e.committed().players[0].hand[0].as_str(), INTO.number);
}

#[test]
fn unpayable_after_immediate_processing_keeps_changes_and_returns_original_card() {
    for mode in [0, 1, 2] {
        let (g, r) = setup(false);
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Number(mode)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Number(3)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().chooser, 1);
        assert_eq!(answer(&mut e, &r, Answer::Bool(true)), StepResult::Idle);
        let game = e.committed();
        assert_eq!(game.memory, -6, "cost 6 minus 1 exceeds the remaining 4");
        assert!(game.players[0].battle[1].suspended);
        assert_eq!(game.players[0].battle[0].stack().len(), 1);
        assert_eq!(game.players[0].hand[0].as_str(), INTO.number);
        assert_eq!(game.players[0].trash[0].as_str(), INTO.number);
    }
}
