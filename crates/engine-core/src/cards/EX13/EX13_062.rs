//! EX13-062 Craniamon / クレニアムモン — digimon; black; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Vaccine; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 5}].
//! effect (en): ＜Reboot＞ ＜Blocker＞[On Play] [When Digivolving] Your opponent's effects don't affect this Digimon until their turn ends.[All Turns] [Once Per Turn] When this Digimon suspends, you may delete all of your opponent's Digimon with the lowest play cost.[All Turns] When this Digimon unsuspends, it gets +3000 DP until your turn ends.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all black w/＜Blocker＞
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): ≪再起動≫≪ブロッカー≫【登場時】【進化時】相手のターン終了まで、このデジモンは相手の効果を受けない。【お互いのターン】[ターン1回]このデジモンがレストしたとき、最も登場コストの低い相手のデジモン全てを消滅できる。【お互いのターン】このデジモンがアクティブになったとき、自分のターン終了まで、このデジモンをDP+3000。
//! [特殊登場] アセンブリ-5:≪ブロッカー≫を持つ黒の、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 《再起動》《格擋》【登場時】【進化時】在對方回合結束前，此數碼寶貝不受對方的效果影響。【雙方回合】［每回合1次］此數碼寶貝休息時，可以消滅對方全數登場消耗值最低的數碼寶貝。【雙方回合】此數碼寶貝為活動狀態時，在我方回合結束前，此數碼寶貝的DP值+3000。集結-5:持有《格擋》黑色Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《重启》《阻挡者》
//! 【登场时】【进化时】直到对方的回合结束为止，此数码宝贝不受到对方的效果影响。
//! 【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以消灭对方所有登场费用最低的数码宝贝。
//! 【双方的回合】当此数码宝贝转换为活跃状态时，直到我方的回合结束为止，此数码宝贝的DP+3000。
//!
//! 【组装-5：拥有《阻挡者》效果的黑色，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7406, Q7407, Q7408, Q7409, Q7410, Q7411, Q7412, Q7413.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_062::*;

fn lowest(ctx: &Ctx) -> Vec<Iid> {
    common::extreme_play_cost_iids(
        ctx,
        ctx.all_digimons(Filter::opponent_digimon()),
        common::Extreme::Lowest,
    )
}
static IMMUNE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        Ok(ops_or_nothing(
            ctx.self_iid
                .clone()
                .into_iter()
                .map(|iid| Op::GrantImmunity {
                    targets: vec![iid],
                    immunity: Immunity::OpponentAllEffects,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    },
};
fn delete(ctx: &ActivationCtx) -> RunResult {
    let targets = lowest(ctx);
    if targets.is_empty() || !ctx.activation_gate(&DELETE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-062",
    name: "クレニアムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ ＜Blocker＞",
                "≪再起動≫≪ブロッカー≫",
                "《再起動》《格擋》",
                "《重启》《阻挡者》",
            ),
        },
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
                "[On Play] [When Digivolving] Your opponent's effects don't affect this Digimon until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、このデジモンは相手の効果を受けない。",
                "【登場時】【進化時】在對方回合結束前，此數碼寶貝不受對方的效果影響。",
                "【登场时】【进化时】直到对方的回合结束为止，此数码宝贝不受到对方的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, you may delete all of your opponent's Digimon with the lowest play cost.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、最も登場コストの低い相手のデジモン全てを消滅できる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，可以消滅對方全數登場消耗值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon unsuspends, it gets +3000 DP until your turn ends.",
                "【お互いのターン】このデジモンがアクティブになったとき、自分のターン終了まで、このデジモンをDP+3000。",
                "【雙方回合】此數碼寶貝為活動狀態時，在我方回合結束前，此數碼寶貝的DP值+3000。",
                "【双方的回合】当此数码宝贝转换为活跃状态时，直到我方的回合结束为止，此数码宝贝的DP+3000。",
            ),
        },
    ],
    effects: &[
        IMMUNE.at(When::OnPlay),
        IMMUNE.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|&m.iid==me)))
                })),
                run: delete,
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::Unsuspended{members}if members.iter().any(|m|&m.iid==me)))
                })),
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.self_iid
                            .clone()
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: 3000,
                                duration: if ctx.game.turn() == ctx.controller {
                                    Duration::ThisTurn
                                } else {
                                    Duration::UntilNextTurn
                                },
                            })
                            .collect(),
                    ))
                },
            },
        ),
    ],
    properties: &[Property::Reboot, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| c.has_color(Color::Black) && c.has_keyword(Property::Blocker),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| c.has_color(Color::Black) && c.has_keyword(Property::Blocker),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| c.has_color(Color::Black) && c.has_keyword(Property::Blocker),
            },
        ]),
    }),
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
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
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

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-062-SOURCE", "Source", 5)
    };
    const DAMAGE: CardDef = CardDef {
        number: "T541-062-DAMAGE",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon().min_level(6))
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: -6000,
                                duration: Duration::ThisTurn,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..body("T541-062-DAMAGE", "Damage", 3)
    };
    static TAMER_DAMAGE: CardDef = CardDef {
        number: "T541-062-TAMER-DAMAGE",
        card_type: CardType::Tamer,
        ..DAMAGE
    };
    static OPTION_DAMAGE: CardDef = CardDef {
        number: "T541-062-OPTION-DAMAGE",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::opponent_digimon().min_level(6))
                        .into_iter()
                        .map(|iid| Op::ModifyDp {
                            iid,
                            delta: -6000,
                            duration: Duration::ThisTurn,
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static COLOR: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-062-COLOR", "Color support", 3)
    };
    #[test]
    fn actual_play_and_evolution_ignore_opponent_digimon_tamer_and_option_effects_until_their_turn_ends()
     {
        for driver in [&DAMAGE, &TAMER_DAMAGE, &OPTION_DAMAGE] {
            let registry = Registry::new(vec![&CARD, &SOURCE, driver, &COLOR, &FILL, &SEC]);
            for seat in 0..2 {
                for evolve in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[1 - seat].battle = vec![Instance::new(7, vec![COLOR.number.into()])];
                    if driver.card_type == CardType::Option {
                        g.players[1 - seat].hand = vec![driver.number.into(); 2]
                    } else {
                        g.players[1 - seat]
                            .battle
                            .push(Instance::new(9, vec![driver.number.into()]));
                    }
                    let action = if evolve {
                        g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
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
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    finish(&mut e, &registry, step, false);
                    let iid = e.committed().players[seat].battle[0].iid;
                    if e.committed().turn == seat {
                        let step = input(&mut e, &registry, Ok(Action::Pass));
                        finish(&mut e, &registry, step, false);
                    }
                    let action = || {
                        if driver.card_type == CardType::Option {
                            Action::UseOption {
                                player: 1 - seat,
                                hand_idx: 0,
                            }
                        } else {
                            Action::ActivateMain { iid: 9 }
                        }
                    };
                    let step = input(&mut e, &registry, Ok(action()));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(crate::effective_dp(e.committed(), &registry, iid), 12000);
                    for _ in 0..2 {
                        let step = input(&mut e, &registry, Ok(Action::Pass));
                        finish(&mut e, &registry, step, false);
                    }
                    let step = input(&mut e, &registry, Ok(action()));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(crate::effective_dp(e.committed(), &registry, iid), 6000);
                }
            }
        }
    }
    static LOW: CardDef = CardDef {
        play_cost: CardNumber::new(2),
        ..body("T541-062-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        play_cost: CardNumber::new(7),
        ..body("T541-062-HIGH", "High", 5)
    };
    static NO_COST: CardDef = CardDef {
        ..body("T541-062-NOCOST", "No cost", 4)
    };
    static RESET: CardDef = CardDef {
        number: "T541-062-RESET",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let mut ops = ctx
                        .all_digimons(Filter::your_digimon().min_level(6))
                        .into_iter()
                        .map(|iid| Op::Unsuspend { iid })
                        .collect::<Vec<_>>();
                    ops.push(Op::PlayCardFromZone {
                        player: 1 - ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    });
                    Ok(Outcome::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SUSPEND: CardDef = CardDef {
        number: "T541-062-SUSPEND",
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
                        ctx.all_digimons(Filter::opponent_digimon().min_level(6))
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
    fn actual_self_suspend_deletes_all_lowest_ties_once_and_declining_preserves_the_activation() {
        let registry = Registry::new(vec![&CARD, &LOW, &HIGH, &NO_COST, &RESET, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(9, vec![RESET.number.into()]),
                ];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HIGH.number.into()]),
                    Instance::new(23, vec![NO_COST.number.into()]),
                ];
                g.players[1 - seat].hand = vec![LOW.number.into()];
                let mut e = Engine::new(g, &registry);
                let step = input(
                    &mut e,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &registry, step, accept);
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    if accept { 2 } else { 4 }
                );
                let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut e, &registry, step, true);
                assert_eq!(crate::effective_dp(e.committed(), &registry, 1), 15000);
                let step = input(
                    &mut e,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &registry, step, true);
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    if accept { 3 } else { 2 }
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 23)
                );
                let step = input(&mut e, &registry, Ok(Action::Pass));
                finish(&mut e, &registry, step, false);
                assert!(!e.committed().players[seat].battle[0].suspended);
                assert_eq!(
                    crate::effective_dp(e.committed(), &registry, 1),
                    15000,
                    "the own-turn bonus expired, then Reboot supplied one new bonus"
                );
                let step = input(&mut e, &registry, Ok(Action::Pass));
                finish(&mut e, &registry, step, false);
                assert_eq!(crate::effective_dp(e.committed(), &registry, 1), 15000);
                let step = input(&mut e, &registry, Ok(Action::Pass));
                finish(&mut e, &registry, step, false);
                assert_eq!(crate::effective_dp(e.committed(), &registry, 1), 12000);
            }
        }
    }
    #[test]
    fn an_opponent_turn_self_suspend_also_deletes_and_the_printed_blocker_protects_security() {
        let registry = Registry::new(vec![&CARD, &LOW, &HIGH, &SUSPEND, &FILL, &SEC]);
        for seat in 0..2 {
            for block in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(9, vec![SUSPEND.number.into()]),
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HIGH.number.into()]),
                ];
                let mut e = Engine::new(g, &registry);
                let action = if block {
                    Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    Action::ActivateMain { iid: 9 }
                };
                let mut step = input(&mut e, &registry, Ok(action));
                let mut blocked = false;
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let choice = if d.prompt.intent == PickIntent::Block {
                        blocked = true;
                        Answer::Iids(vec![1])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &registry, choice);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(blocked, block);
                assert_eq!(e.committed().players[seat].security.len(), 5);
                assert_eq!(e.committed().players[1 - seat].battle.len(), 2);
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
            }
        }
    }
    const BLOCK3: CardDef = CardDef {
        colors: &[Color::Black],
        properties: &[Property::Blocker],
        ..body("T541-062-BLOCK3", "Block3", 3)
    };
    const BLOCK4: CardDef = CardDef {
        colors: &[Color::Black],
        properties: &[Property::Blocker],
        ..body("T541-062-BLOCK4", "Block4", 4)
    };
    const BLOCK5: CardDef = CardDef {
        colors: &[Color::Black],
        properties: &[Property::Blocker],
        ..body("T541-062-BLOCK5", "Block5", 5)
    };
    static RED: CardDef = CardDef {
        number: "T541-062-RED",
        colors: &[Color::Red],
        ..BLOCK5
    };
    static INHERITED: CardDef = CardDef {
        number: "T541-062-INHERITED",
        properties: &[],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        }],
        ..BLOCK5
    };
    static CONDITIONAL: CardDef = CardDef {
        number: "T541-062-CONDITIONAL",
        properties: &[],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        }],
        ..BLOCK5
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T541-062-WRONGLEVEL",
        level: CardNumber::new(4),
        ..BLOCK5
    };
    #[test]
    fn q7412_and_q7413_assembly_requires_black_and_printed_blocker_on_each_distinct_level() {
        for last in [&BLOCK5, &RED, &INHERITED, &CONDITIONAL, &WRONG_LEVEL] {
            let registry = Registry::new(vec![&CARD, &BLOCK3, &BLOCK4, last, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![
                    BLOCK3.number.into(),
                    BLOCK4.number.into(),
                    last.number.into(),
                ];
                let action = crate::legal_actions(&g, &registry)
                    .unwrap()
                    .into_iter()
                    .find(|a| matches!(a, Action::Assembly { .. }));
                assert_eq!(action.is_some(), last.number == BLOCK5.number);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    finish(&mut e, &registry, step, true);
                    assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
                    assert_eq!(crate::memory_from(e.committed(), seat), 3);
                }
            }
        }
    }
}
