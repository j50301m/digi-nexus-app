use crate::cards::prelude::*;
use crate::state_selection_test_support::{answer, input};
static OFFER: PromptRef = PromptRef::new(
    "Unsuspend your Digimon to keep the original suspended leavers?",
    "自分のデジモンをアクティブにして、最初にレストしていたデジモンを残す？",
    "要將我方數碼寶貝置為活動狀態，使原本休息的數碼寶貝留下嗎？",
    "是否将我方数码宝贝转换为活跃状态，使原本休息的数码宝贝留下？",
);
static PICK: PromptRef = PromptRef::new(
    "Choose your Digimon to unsuspend",
    "アクティブにする自分のデジモンを選ぶ",
    "選擇要置為活動狀態的我方數碼寶貝",
    "选择要转换为活跃状态的我方数码宝贝",
);
static CAPTURE: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                m.by_player != Some(ctx.controller)
                    && m.facts.as_ref().is_some_and(|f| {
                        f.owner == ctx.controller && f.is_digimon && f.suspended == Some(true)
                    })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&OFFER),
        payment: CostPlan::One(CostPart::UnsuspendTogether {
            subjects: &[CostPlacementHost::Field {
                candidates: |ctx| ctx.all_digimons(Filter::your_digimon().suspended(true)),
                prompt: &PICK,
                auto_single: false,
            }],
        }),
        benefit: &EffectStage::Replace(|_, i| Replace::PreventLeaves {
            targets: i.captured().clone(),
        }),
    }),
);
static STAGE: EffectStage = CAPTURE.stage();
const fn body(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        level: CardNumber::new(level),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    }
}
static PROTECTOR: CardDef = CardDef {
    effects: &[Effect::staged(
        When::WouldLeaveBoard,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &STAGE,
        },
    )],
    ..body("T541-PROTECTOR", 6)
};
static VICTIM: CardDef = body("T541-VICTIM", 4);
static FEE: CardDef = body("T541-EXTRA-FEE", 3);
static FILL: CardDef = body("T541-FILL", 3);
static DRIVER: CardDef = CardDef {
    number: "T541-DRIVER",
    name: "Driver",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::opponent_digimon().min_level(4).max_level(4))
                        .into_iter()
                        .map(|iid| Op::ReturnToHand { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn both_originally_triggered_protectors_can_pay_after_the_first_readies_the_subject() {
    let registry = Registry::new(vec![&PROTECTOR, &VICTIM, &FEE, &DRIVER, &FILL]);
    for owner in 0..2 {
        let actor = 1 - owner;
        let mut g = Game::new();
        g.turn = actor;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if actor == 0 { 5 } else { -5 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(DRIVER.number.into()); 5];
        }
        g.players[owner].battle = vec![
            Instance::new(1, vec![VICTIM.number.into()]).with_suspended(true),
            Instance::new(2, vec![FEE.number.into()]).with_suspended(true),
            Instance::new(10, vec![PROTECTOR.number.into()]),
            Instance::new(11, vec![PROTECTOR.number.into()]),
        ];
        g.players[actor].battle = vec![Instance::new(20, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &registry);
        let mut step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 20 }));
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(
                d.kind.selection_kind(),
                DecisionKind::ChooseReaction { .. } | DecisionKind::ChoosePendingEffect { .. }
            ) {
                Answer::Number(0)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(&mut e, &registry, a);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(
            e.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the second originally triggered source can pay using the remaining suspended Digimon"
        );
    }
}

static BLOCKED: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unsuspend)],
        },
    }],
    ..body("T593-BLOCKED", 4)
};
static BATCH: CardDef = CardDef {
    number: "T593-BATCH",
    name: "Batch",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    Simultaneous::ReturnToHand {
                        targets: ctx
                            .all_digimons(Filter::opponent_digimon().min_level(4).max_level(4)),
                    }
                    .into_ops(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn setup(owner: Pid, victim: &CardDef, original_suspended: bool, fee_suspended: bool) -> Game {
    let actor = 1 - owner;
    let mut game = Game::new();
    game.turn = actor;
    game.phase = Phase::Main;
    game.turn_count = 5;
    game.memory = if actor == 0 { 5 } else { -5 };
    game.next_iid = 100;
    for player in &mut game.players {
        player.deck = vec![FILL.number.into(); 12];
        player.security = vec![SecCard::down(DRIVER.number.into()); 5];
    }
    game.players[owner].battle = vec![
        Instance::new(1, vec![victim.number.into()]).with_suspended(original_suspended),
        Instance::new(2, vec![FEE.number.into()]).with_suspended(fee_suspended),
        Instance::new(10, vec![PROTECTOR.number.into()]),
        Instance::new(11, vec![PROTECTOR.number.into()]),
    ];
    game.players[actor].battle = vec![Instance::new(20, vec![BATCH.number.into()])];
    game
}
fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, mut step: StepResult, accept: bool) {
    for _ in 0..64 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = engine.decision().unwrap();
        let k = d.kind.selection_kind();
        let choice = if let DecisionKind::ChooseReaction { options } = k {
            Answer::Number(if accept { 0 } else { options.len() as i32 })
        } else if let DecisionKind::ChoosePendingEffect { options } = k {
            Answer::Number(if accept { 0 } else { options.len() as i32 })
        } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
            Answer::Optional(None)
        } else if !accept && matches!(k, DecisionKind::YesNo) {
            Answer::Bool(false)
        } else {
            crate::card_test_choices::first_complete_selection(&d.kind)
        };
        step = answer(engine, registry, choice);
    }
    assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
}
#[test]
fn a_ready_original_subject_never_borrows_a_suspended_fee_as_its_trigger_fact() {
    let registry = Registry::new(vec![&PROTECTOR, &VICTIM, &FEE, &BATCH, &DRIVER, &FILL]);
    for owner in 0..2 {
        let game = setup(owner, &VICTIM, false, true);
        let mut engine = Engine::new(game, &registry);
        let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 20 }));
        finish(&mut engine, &registry, step, true);
        assert!(
            engine.committed().players[owner]
                .battle
                .iter()
                .all(|i| i.iid != 1)
        );
        assert!(
            engine.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert_eq!(engine.committed().players[owner].hand, [VICTIM.number]);
    }
}
#[test]
fn a_suspended_original_subject_is_not_protected_without_an_executable_accepted_cost() {
    let registry = Registry::new(vec![
        &PROTECTOR, &VICTIM, &BLOCKED, &FEE, &BATCH, &DRIVER, &FILL,
    ]);
    for owner in 0..2 {
        for restricted in [false, true] {
            let victim = if restricted { &BLOCKED } else { &VICTIM };
            let game = setup(owner, victim, true, false);
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut engine, &registry, step, false);
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .all(|i| i.iid != 1)
            );
            assert_eq!(engine.committed().players[owner].hand, [victim.number]);
        }
        let game = setup(owner, &BLOCKED, true, false);
        let mut engine = Engine::new(game, &registry);
        let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 20 }));
        finish(&mut engine, &registry, step, true);
        assert!(
            engine.committed().players[owner]
                .battle
                .iter()
                .all(|i| i.iid != 1)
        );
        assert_eq!(engine.committed().players[owner].hand, [BLOCKED.number]);
    }
}
#[test]
fn one_frozen_mixed_departure_batch_keeps_only_the_originally_suspended_subject() {
    let registry = Registry::new(vec![&PROTECTOR, &VICTIM, &FEE, &BATCH, &DRIVER, &FILL]);
    for owner in 0..2 {
        let mut game = setup(owner, &VICTIM, true, true);
        game.players[owner]
            .battle
            .insert(1, Instance::new(3, vec![VICTIM.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 20 }));
        finish(&mut engine, &registry, step, true);
        assert!(
            engine.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert!(
            engine.committed().players[owner]
                .battle
                .iter()
                .all(|i| i.iid != 3)
        );
        for iid in [1, 2] {
            assert!(
                !engine.committed().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .suspended
            );
        }
        assert_eq!(engine.committed().players[owner].hand, [VICTIM.number]);
    }
}
