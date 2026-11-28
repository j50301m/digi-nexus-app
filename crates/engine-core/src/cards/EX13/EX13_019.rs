//! EX13-019 Veedramon / ブイドラモン — digimon; blue; Lv.4; DP 6000; play cost 6.
//! Form: Champion; Attribute: Vaccine; Traits: 幻竜型 / CS.
//! Digivolve: [{"colors": ["blue"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2
//! ＜Jamming＞[When Attacking] [Once Per Turn] You may play 1 Tamer card with [Veedramon] in its text from your hand with the cost reduced by 2.
//! inherited_effect (en): ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.3:コスト2
//! ≪ジャミング≫【アタック時】[ターン1回]自分の手札から、「ブイドラモン」の記述があるテイマーカード1枚を支払うコスト-2で登場できる。
//! inherited_effect (ja): ≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルで消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.3:消耗值2《干擾》【攻擊時】［每回合1次］從我方手牌中，1張有記載「V龍獸」的馴獸師卡耗費消耗值-2即可登場。
//! inherited_effect (zh-Hant): 《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.3：费用2
//! 《干扰》
//! 【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场1张记述有“V龙兽”的驯兽师卡牌。
//! inherited_effect (zh-Hans): 《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）
//! security_effect (zh-Hans): none
//! Q&A: Q7259.
use crate::card_query::catalog::ex13_019 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_019::*;
fn play_tamer(ctx: &ActivationCtx) -> RunResult {
    let mut ops = vec![];
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOnly,
        |c| c.is_tamer_card() && query::VEEDRAMON.matches(&c),
        2,
        &PLAY,
        &PICK,
    )?;
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-019",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MYTHICAL_DRAGON, TypeTrait::CS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["CS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Jamming＞", "≪ジャミング≫", "《干擾》", "《干扰》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 Tamer card with [Veedramon] in its text from your hand with the cost reduced by 2.",
                "【アタック時】[ターン1回]自分の手札から、「ブイドラモン」の記述があるテイマーカード1枚を支払うコスト-2で登場できる。",
                "【攻擊時】［每回合1次］從我方手牌中，1張有記載「V龍獸」的馴獸師卡耗費消耗值-2即可登場。",
                "【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场1张记述有“V龙兽”的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)",
                "≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルで消滅しない）",
                "《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）",
                "《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: play_tamer,
        },
    )],
    properties: &[Property::Jamming],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Unmarked,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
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
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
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

    static HOST: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-019-HOST", "Host", 5)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-019-TAMER",
        name: "ブイドラモン",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T540-019-WRONG",
        name: "Other",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NOT_TAMER: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T540-019-NOT-TAMER", "ブイドラモン", 3)
    };
    static SECURITY: CardDef = CardDef {
        dp: CardNumber::new(20000),
        ..body("T540-019-SECURITY", "Security", 6)
    };
    #[test]
    fn real_attack_plays_only_the_text_tamer_at_minus_two_and_jamming_survives_a_larger_security_digimon()
     {
        let registry = Registry::new(vec![
            &CARD, &TAMER, &WRONG, &NOT_TAMER, &SECURITY, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for target in [&TAMER, &WRONG, &NOT_TAMER] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    game.players[seat].hand = vec![target.number.into()];
                    game.players[1 - seat].security =
                        vec![SecCard::down(SECURITY.number.into()); 5];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut engine, &registry, step, accept);
                    let played = target.number == TAMER.number && accept;
                    assert!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1)
                    );
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number)),
                        played
                    );
                    assert_eq!(
                        engine.committed().memory,
                        (10 - i32::from(played)) * if seat == 0 { 1 } else { -1 }
                    );
                    assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
                }
            }
        }
    }
    #[test]
    fn inherited_jamming_changes_actual_security_battle_only_when_buried() {
        let registry = Registry::new(vec![&CARD, &HOST, &SECURITY, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(
                    1,
                    if inherited {
                        vec![CARD.number.into(), HOST.number.into()]
                    } else {
                        vec![HOST.number.into()]
                    },
                )];
                game.players[1 - seat].security = vec![SecCard::down(SECURITY.number.into()); 5];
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
                assert_eq!(
                    !engine.committed().players[seat].battle.is_empty(),
                    inherited
                );
            }
        }
    }
    static UNSUSPEND_DRIVER: CardDef = CardDef {
        number: "T540-019-UNSUSPEND",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::your_digimon())
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Unsuspend { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn a_second_actual_attack_cannot_reuse_the_discounted_tamer_play_box() {
        let registry = Registry::new(vec![&CARD, &TAMER, &UNSUSPEND_DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(9, vec![UNSUSPEND_DRIVER.number.into()]),
            ];
            game.players[seat].hand = vec![TAMER.number.into(); 2];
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
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].hand.len(), 1);
            assert_eq!(engine.committed().memory, if seat == 0 { 9 } else { -9 });
            assert_eq!(engine.committed().players[1 - seat].security.len(), 3);
        }
    }
}
