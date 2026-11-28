//! EX13-051 Guardromon / ガードロモン — digimon; black; Lv.4; DP 5000; play cost 4.
//! Form: Champion; Attribute: Virus; Traits: マシーン型.
//! Digivolve: [{"colors": ["black"], "cost": 2, "level": 3}].
//! effect (en): ＜Blocker＞[All Turns] When any of your other Digimon with ＜Blocker＞ would leave the battle area other than by your effects, by suspending this Digimon, they don't leave.
//! inherited_effect (en): [Opponent's Turn] [Once Per Turn] When any of your Digimon suspend, this Digimon may unsuspend.
//! security_effect (en): none
//! effect (ja): ≪ブロッカー≫【お互いのターン】≪ブロッカー≫を持つ他の自分のデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。
//! inherited_effect (ja): 【相手のターン】[ターン1回]自分のデジモンがレストしたとき、このデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 《格擋》【雙方回合】我方其他持有《格擋》的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。
//! inherited_effect (zh-Hant): 【對方回合】［每回合1次］我方數碼寶貝休息時，此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《阻挡者》
//! 【双方的回合】当我方其它拥有《阻挡者》效果的数码宝贝因我方效果以外的方式将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。
//! inherited_effect (zh-Hans): 【对方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7372.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_051::*;

static PROTECTED: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                Some(m.iid.clone()) != ctx.self_iid
                    && m.by_player != Some(ctx.controller)
                    && m.facts
                        .as_ref()
                        .is_some_and(|f| f.owner == ctx.controller && f.is_digimon && f.has_blocker)
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT: EffectStage = PROTECTED.stage();

pub static CARD: CardDef = CardDef {
    number: "EX13-051",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MACHINE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your other Digimon with ＜Blocker＞ would leave the battle area other than by your effects, by suspending this Digimon, they don't leave.",
                "【お互いのターン】≪ブロッカー≫を持つ他の自分のデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。",
                "【雙方回合】我方其他持有《格擋》的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。",
                "【双方的回合】当我方其它拥有《阻挡者》效果的数码宝贝因我方效果以外的方式将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your Digimon suspend, this Digimon may unsuspend.",
                "【相手のターン】[ターン1回]自分のデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【對方回合】［每回合1次］我方數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【对方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|m.facts.owner==ctx.controller&&m.facts.is_digimon)),
                )),
                run: |ctx| {
                    if !ctx.activation_gate(&READY)? {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(ops_or_nothing(
                        ctx.self_iid
                            .clone()
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        ),
    ],
    properties: &[Property::Blocker],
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
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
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
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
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

    static BLOCKER: CardDef = CardDef {
        properties: &[Property::Blocker],
        ..body("T541-051-BLOCKER", "Blocker", 6)
    };
    static WRONG: CardDef = CardDef {
        ..body("T541-051-WRONG", "Other", 6)
    };
    static ALLY: CardDef = CardDef {
        ..body("T541-051-ALLY", "Ally", 5)
    };
    static RETURN: CardDef = CardDef {
        number: "T541-051-RETURN",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Simultaneous(
                        Simultaneous::ReturnToHand {
                            targets: ctx.all_digimons(Filter::any_digimon().min_level(5)),
                        },
                    )]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn one_real_suspend_cost_protects_the_whole_other_blocker_batch_only_from_non_own_causes() {
        let registry = Registry::new(vec![&CARD, &BLOCKER, &WRONG, &RETURN, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for rested in [false, true] {
                    for qualifies in [false, true] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![
                                Instance::new(1, vec![CARD.number.into()]).with_suspended(rested),
                                Instance::new(
                                    2,
                                    vec![
                                        if qualifies {
                                            BLOCKER.number
                                        } else {
                                            WRONG.number
                                        }
                                        .into(),
                                    ],
                                ),
                                Instance::new(
                                    3,
                                    vec![
                                        if qualifies {
                                            BLOCKER.number
                                        } else {
                                            WRONG.number
                                        }
                                        .into(),
                                    ],
                                ),
                                Instance::new(4, vec![WRONG.number.into()]),
                            ];
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![RETURN.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept = opponent && !rested && qualifies && accept;
                            for iid in [2, 3] {
                                assert_eq!(
                                    engine.committed().players[seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == iid),
                                    kept,
                                    "seat{seat} opponent{opponent} rested{rested} qualifies{qualifies} accept{accept}"
                                );
                            }
                            assert!(
                                !engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 4)
                            );
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 1)
                                    .unwrap()
                                    .suspended,
                                rested || kept
                            );
                        }
                    }
                }
            }
        }
    }
    static SUSPEND: CardDef = CardDef {
        number: "T541-051-SUSPEND",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(5).suspended(false))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Suspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RESET: CardDef = CardDef {
        number: "T541-051-RESET",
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
                        ctx.all_digimons(Filter::any_digimon().min_level(6))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Suspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn inherited_ready_is_opponent_turn_only_and_a_decline_does_not_spend_the_activation() {
        let registry = Registry::new(vec![&CARD, &BLOCKER, &ALLY, &SUSPEND, &RESET, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for accept_first in [false, true] {
                    let actor = if opponent { 1 - seat } else { seat };
                    let mut game = setup(actor);
                    game.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into(), BLOCKER.number.into()])
                            .with_suspended(true),
                        Instance::new(2, vec![ALLY.number.into()]),
                        Instance::new(3, vec![ALLY.number.into()]),
                    ];
                    game.players[actor].battle.extend([
                        Instance::new(9, vec![SUSPEND.number.into()]),
                        Instance::new(8, vec![RESET.number.into()]),
                    ]);
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut engine, &registry, step, accept_first);
                    assert_eq!(
                        engine.committed().players[seat].battle[0].suspended,
                        !(opponent && accept_first)
                    );
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 8 }));
                    finish(&mut engine, &registry, step, true);
                    assert!(engine.committed().players[seat].battle[0].suspended);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().players[seat].battle[0].suspended,
                        !(opponent && !accept_first)
                    );
                }
            }
        }
    }
    static ATTACKER: CardDef = CardDef {
        ..body("T541-051-ATTACKER", "Enemy", 4)
    };
    #[test]
    fn the_printed_blocker_redirects_a_real_player_attack() {
        let registry = Registry::new(vec![&CARD, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut blocked = false;
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.intent == PickIntent::Block {
                    blocked = true;
                    Answer::Iids(vec![1])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(blocked);
            assert_eq!(engine.committed().players[seat].security.len(), 5);
            assert!(engine.committed().players[1 - seat].battle.is_empty());
        }
    }
    static LARGE: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T541-051-LARGE", "Large", 6)
    };
    #[test]
    fn another_blocker_can_be_kept_after_losing_a_real_battle() {
        let registry = Registry::new(vec![&CARD, &BLOCKER, &LARGE, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![BLOCKER.number.into()]).with_suspended(true),
                ];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![LARGE.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(2),
                    }),
                );
                finish(&mut engine, &registry, step, accept);
                assert_eq!(
                    engine.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    accept
                );
                assert_eq!(
                    engine.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended,
                    accept
                );
            }
        }
    }
}
