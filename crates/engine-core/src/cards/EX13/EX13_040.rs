//! EX13-040 Mikemon / ミケモン — digimon; green; Lv.4; DP 5000; play cost 4.
//! Form: Champion; Attribute: Data; Traits: 獣型.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! effect (en): [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.[All Turns] When this Digimon suspends, suspend 1 of your opponent's Digimon or Tamers.
//! inherited_effect (en): [All Turns] All of your suspended Digimon get +1000 DP.
//! security_effect (en): none
//! effect (ja): 【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。【お互いのターン】このデジモンがレストしたとき、相手のデジモン/テイマー1体をレストさせる。
//! inherited_effect (ja): 【お互いのターン】レスト状態の自分のデジモン全てをDP+1000。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。【雙方回合】此數碼寶貝休息時，使對方1隻數碼寶貝/馴獸師休息。
//! inherited_effect (zh-Hant): 【雙方回合】我方休息狀態的數碼寶貝全體DP值+1000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! 【双方的回合】当此数码宝贝转换为休息状态时，将对方的1只数码宝贝/驯兽师转换为休息状态。
//! inherited_effect (zh-Hans): 【双方的回合】我方所有休息状态的数码宝贝DP+1000。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_040::*;
fn target(ctx: &Ctx, prompt: &'static PromptRef) -> Result<Option<Iid>, NeedDecision> {
    ctx.pick_digimon_prompt(Filter::opponent_digimon().digimon_or_tamer(), false, prompt)
}
static LOCK: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        Ok(ops_or_nothing(
            target(ctx, &LOCK_PICK)?
                .into_iter()
                .map(|iid| Op::Restrict {
                    iid,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    },
};
pub static CARD: CardDef = CardDef {
    number: "EX13-040",
    name: "ミケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon suspends, suspend 1 of your opponent's Digimon or Tamers.",
                "【お互いのターン】このデジモンがレストしたとき、相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】此數碼寶貝休息時，使對方1隻數碼寶貝/馴獸師休息。",
                "【双方的回合】当此数码宝贝转换为休息状态时，将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] All of your suspended Digimon get +1000 DP.",
                "【お互いのターン】レスト状態の自分のデジモン全てをDP+1000。",
                "【雙方回合】我方休息狀態的數碼寶貝全體DP值+1000。",
                "【双方的回合】我方所有休息状态的数码宝贝DP+1000。",
            ),
        },
    ],
    effects: &[
        LOCK.at(When::OnPlay),
        LOCK.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|Some(&m.iid)==ctx.self_iid.as_ref())),
                )),
                run: |ctx| {
                    Ok(ops_or_nothing(
                        target(ctx, &SUSPEND_PICK)?
                            .into_iter()
                            .map(|iid| Op::Suspend { iid })
                            .collect(),
                    ))
                },
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourInstanceMatching(|_, i| i.suspended()),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-040-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-040-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-040-SOURCE", "Source", 3)
    };
    static HOST: CardDef = CardDef {
        ..body("T541-040-HOST", "Host", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(3500),
        ..body("T541-040-ENEMY", "Enemy", 5)
    };
    #[test]
    fn real_play_or_evolution_prevents_the_selected_opponents_next_unsuspend() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
                let action = if evolve {
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }
                };
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(action));
                finish(&mut engine, &registry, step, true);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                assert!(engine.committed().players[1 - seat].battle[0].suspended);
            }
        }
    }
    #[test]
    fn self_suspension_rests_an_opponent_and_the_inherited_aura_changes_a_real_battle() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[1 - seat].battle[0].suspended);
            for inherited in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![
                    Instance::new(
                        1,
                        if inherited {
                            vec![CARD.number.into(), HOST.number.into()]
                        } else {
                            vec![HOST.number.into()]
                        },
                    )
                    .with_suspended(true),
                ];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(1),
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    !engine.committed().players[seat].battle.is_empty(),
                    inherited
                );
            }
        }
    }
    #[test]
    fn formal_delay_options_are_excluded_from_both_target_windows_even_when_alone() {
        let option = &crate::cards::card_p_038::CARD;
        let tamer = &crate::cards::card_ex13_073::CARD;
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC, option, tamer]);
        for seat in 0..2 {
            for entry in 0..3 {
                for mixed in [false, true] {
                    let mut game = setup(seat);
                    game.players[1 - seat].battle =
                        vec![Instance::new(22, vec![option.number.into()]).with_effect_placement()];
                    if mixed {
                        game.players[1 - seat].battle.extend([
                            Instance::new(20, vec![ENEMY.number.into()]),
                            Instance::new(21, vec![tamer.number.into()]),
                        ]);
                    }
                    let action = match entry {
                        0 => {
                            game.players[seat].hand = vec![CARD.number.into()];
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        }
                        1 => {
                            game.players[seat].battle =
                                vec![Instance::new(1, vec![SOURCE.number.into()])];
                            game.players[seat].hand = vec![CARD.number.into()];
                            Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }
                        }
                        _ => {
                            game.players[seat].battle =
                                vec![Instance::new(1, vec![CARD.number.into()])];
                            Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }
                        }
                    };
                    let mut engine = Engine::new(game, &registry);
                    let mut step = input(&mut engine, &registry, Ok(action));
                    if mixed {
                        let decision = engine.decision().expect("real Digimon/Tamer choice");
                        let DecisionKind::ChooseDigimon { options, .. } =
                            decision.kind.selection_kind()
                        else {
                            panic!("unexpected target decision: {decision:?}");
                        };
                        assert_eq!(
                            options
                                .iter()
                                .copied()
                                .collect::<std::collections::BTreeSet<_>>(),
                            [20, 21].into()
                        );
                        step = answer(&mut engine, &registry, Answer::Iids(vec![21]));
                    }
                    finish(&mut engine, &registry, step, true);
                    let enemy = &engine.committed().players[1 - seat];
                    let placed = enemy.battle.iter().find(|i| i.iid == 22).unwrap();
                    assert!(!placed.suspended);
                    assert!(!crate::internals::state::restriction_active(
                        engine.game(),
                        &registry,
                        22,
                        Restriction::Unsuspend
                    ));
                    if mixed {
                        if entry == 2 {
                            assert!(enemy.battle.iter().find(|i| i.iid == 21).unwrap().suspended);
                        } else {
                            assert!(crate::internals::state::restriction_active(
                                engine.game(),
                                &registry,
                                21,
                                Restriction::Unsuspend
                            ));
                        }
                    }
                }
            }
        }
    }
}
