//! EX13-056 Giromon / ギロモン — digimon; black; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Vaccine; Traits: 機雷型.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 4}].
//! effect (en): ＜Collision＞ ＜Blocker＞[All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck. You may play 1 level 4 or lower black Digimon card with ＜Blocker＞ among them without paying the cost. Trash the rest.(Rule) Trait: Has [Machine] Type.
//! inherited_effect (en): [Opponent's Turn] [Once Per Turn] When any of your Digimon suspend, you may play 1 level 5 or lower black Digimon card with ＜Blocker＞ from your hand without paying the cost.
//! security_effect (en): none
//! effect (ja): ≪衝突≫≪ブロッカー≫【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分のデッキの上から3枚オープンする。その中の≪ブロッカー≫を持つ黒のLv.4以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。〈ルール〉特徴:タイプ「マシーン型」を持つ。
//! inherited_effect (ja): 【相手のターン】[ターン1回]自分のデジモンがレストしたとき、自分の手札から、≪ブロッカー≫を持つ黒のLv.5以下のデジモンカード1枚をコストを支払わず登場できる。
//! security_effect (ja): none
//! effect (zh-Hant): 《衝突》《格擋》【雙方回合】［每回合1次］此數碼寶貝休息時，從我方卡組最上面翻開3張卡片。其中1張持有《格擋》黑色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。〈規則〉特徵:擁有「機械型」類型。
//! inherited_effect (zh-Hant): 【對方回合】［每回合1次］我方數碼寶貝休息時，從我方手牌中，1張持有《格擋》黑色Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《冲突》《阻挡者》
//! 【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有《阻挡者》效果且等级不高于Lv.4的黑色数码宝贝卡牌。剩余的卡牌丢弃。
//! <规则>特征：拥有类型“机械型”。
//! inherited_effect (zh-Hans): 【对方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张拥有《阻挡者》效果且等级不高于Lv.5的黑色数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7379.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_056::*;

fn blocker_four(c: &RevealedCard) -> bool {
    c.is_digimon_card()
        && c.has_color(Color::Black)
        && c.printed_level().matches(|l| l <= 4)
        && c.has_keyword(Property::Blocker)
}
fn blocker_five(c: LiveCard<'_>) -> bool {
    c.is_digimon_card()
        && c.has_color(Color::Black)
        && c.printed_level().matches(|l| l <= 5)
        && c.has_keyword(Property::Blocker)
}
fn reveal(ctx: &Ctx) -> RunResult {
    common::reveal_then_play_one(
        ctx,
        3,
        common::RevealRest::Trash,
        false,
        blocker_four,
        |_| Ok(Outcome::Nothing),
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX13-056",
    name: "ギロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MINE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
                "＜Collision＞ ＜Blocker＞",
                "≪衝突≫≪ブロッカー≫",
                "《衝突》《格擋》",
                "《冲突》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck. You may play 1 level 4 or lower black Digimon card with ＜Blocker＞ among them without paying the cost. Trash the rest.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分のデッキの上から3枚オープンする。その中の≪ブロッカー≫を持つ黒のLv.4以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方卡組最上面翻開3張卡片。其中1張持有《格擋》黑色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有《阻挡者》效果且等级不高于Lv.4的黑色数码宝贝卡牌。剩余的卡牌丢弃。",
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
                "[Opponent's Turn] [Once Per Turn] When any of your Digimon suspend, you may play 1 level 5 or lower black Digimon card with ＜Blocker＞ from your hand without paying the cost.",
                "【相手のターン】[ターン1回]自分のデジモンがレストしたとき、自分の手札から、≪ブロッカー≫を持つ黒のLv.5以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【對方回合】［每回合1次］我方數碼寶貝休息時，從我方手牌中，1張持有《格擋》黑色Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以从我方的手牌中，不支付费用登场1张拥有《阻挡者》效果且等级不高于Lv.5的黑色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|&m.iid==me)))
                })),
                run: |ctx| reveal(ctx),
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
                    common::play_one_card_from_zones_gated(ctx, &[Zone::Hand], blocker_five, &PLAY)
                },
            },
        ),
    ],
    properties: &[Property::Collision, Property::Blocker],
    rule_traits: &["マシーン型"],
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

    const GOOD4: CardDef = CardDef {
        colors: &[Color::Black],
        properties: &[Property::Blocker],
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..body("T541-056-GOOD4", "Good4", 4)
    };
    static GOOD5: CardDef = CardDef {
        number: "T541-056-GOOD5",
        level: CardNumber::new(5),
        ..GOOD4
    };
    static TOO_HIGH: CardDef = CardDef {
        number: "T541-056-TOO-HIGH",
        level: CardNumber::new(6),
        ..GOOD4
    };
    static RED: CardDef = CardDef {
        number: "T541-056-RED",
        colors: &[Color::Red],
        ..GOOD4
    };
    static CONDITIONAL: CardDef = CardDef {
        number: "T541-056-CONDITIONAL",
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
        ..GOOD4
    };
    static INHERITED: CardDef = CardDef {
        number: "T541-056-INHERITED",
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
        ..GOOD4
    };
    static COSTLESS_LEVEL: CardDef = CardDef {
        number: "T541-056-NO-LEVEL",
        level: CardNumber::ABSENT,
        ..GOOD4
    };
    static TAMER: CardDef = CardDef {
        number: "T541-056-TAMER",
        card_type: CardType::Tamer,
        ..GOOD4
    };
    #[test]
    fn q7379_real_self_suspend_reveals_three_and_only_plays_a_printed_black_level_four_or_lower_blocker()
     {
        for (candidate, qualifies) in [
            (&GOOD4, true),
            (&GOOD5, false),
            (&TOO_HIGH, false),
            (&RED, false),
            (&CONDITIONAL, false),
            (&INHERITED, false),
            (&COSTLESS_LEVEL, false),
            (&TAMER, false),
        ] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.memory = if seat == 0 { 6 } else { -6 };
                    game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    game.players[seat].deck = vec![
                        FILL.number.into(),
                        FILL.number.into(),
                        candidate.number.into(),
                    ];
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
                    let played = qualifies && accept;
                    assert_eq!(
                        engine.committed().players[seat].battle.len(),
                        1 + usize::from(played)
                    );
                    assert_eq!(
                        engine.committed().players[seat].trash.len(),
                        3 - usize::from(played)
                    );
                    assert!(engine.committed().players[seat].deck.is_empty());
                    assert_eq!(
                        crate::memory_from(engine.committed(), seat),
                        6 + i32::from(played)
                    );
                }
            }
        }
    }
    static HOST: CardDef = CardDef {
        ..body("T541-056-HOST", "Host", 6)
    };
    static ALLY: CardDef = CardDef {
        ..body("T541-056-ALLY", "Ally", 3)
    };
    static SUSPEND_OTHER: CardDef = CardDef {
        number: "T541-056-SUSPEND",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(3).suspended(false))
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
    static READY: CardDef = CardDef {
        number: "T541-056-READY",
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
                        ctx.all_digimons(Filter::any_digimon().min_level(5).max_level(5))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn only_the_holder_suspending_reveals_and_it_cannot_reveal_twice_in_one_turn() {
        let registry = Registry::new(vec![
            &CARD,
            &GOOD4,
            &ALLY,
            &SUSPEND_OTHER,
            &READY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
                Instance::new(8, vec![READY.number.into()]),
                Instance::new(9, vec![SUSPEND_OTHER.number.into()]),
            ];
            game.players[seat].deck.extend([
                FILL.number.into(),
                FILL.number.into(),
                GOOD4.number.into(),
            ]);
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].deck.len(), 27);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].deck.len(), 24);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 8 }));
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
            assert_eq!(engine.committed().players[seat].deck.len(), 24);
            assert_eq!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some(GOOD4.number))
                    .count(),
                1
            );
        }
    }
    #[test]
    fn inherited_opponent_turn_play_checks_black_level_five_and_unconditional_printed_blocker() {
        for (candidate, qualifies) in [
            (&GOOD4, true),
            (&GOOD5, true),
            (&TOO_HIGH, false),
            (&RED, false),
            (&CONDITIONAL, false),
            (&INHERITED, false),
            (&COSTLESS_LEVEL, false),
            (&TAMER, false),
        ] {
            let registry = Registry::new(vec![
                &CARD,
                &HOST,
                &ALLY,
                &SUSPEND_OTHER,
                candidate,
                &FILL,
                &SEC,
            ]);
            for seat in 0..2 {
                for opponent in [false, true] {
                    for accept in [false, true] {
                        let actor = if opponent { 1 - seat } else { seat };
                        let mut game = setup(actor);
                        game.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                            Instance::new(2, vec![ALLY.number.into()]),
                        ];
                        game.players[actor]
                            .battle
                            .push(Instance::new(9, vec![SUSPEND_OTHER.number.into()]));
                        game.players[seat].hand = vec![candidate.number.into()];
                        let mut engine = Engine::new(game, &registry);
                        let step =
                            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                        finish(&mut engine, &registry, step, accept);
                        let played = opponent && qualifies && accept;
                        assert_eq!(
                            engine.committed().players[seat].battle.len(),
                            2 + usize::from(!opponent) + usize::from(played),
                            "seat={seat} opponent={opponent} candidate={} accept={accept}",
                            candidate.number
                        );
                        assert_eq!(
                            engine.committed().players[seat].hand.len(),
                            usize::from(!played)
                        );
                        if played {
                            assert_eq!(crate::memory_from(engine.committed(), seat), -9);
                        }
                    }
                }
            }
        }
    }
    static WEAK: CardDef = CardDef {
        ..body("T541-056-WEAK", "Weak", 4)
    };
    #[test]
    fn real_collision_forces_the_other_digimon_to_block_and_printed_blocker_protects_a_player() {
        let registry = Registry::new(vec![&CARD, &WEAK, &FILL, &SEC]);
        for seat in 0..2 {
            for own_attack in [false, true] {
                let mut game = setup(if own_attack { seat } else { 1 - seat });
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![WEAK.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let mut step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: if own_attack { 1 } else { 20 },
                        target: crate::AttackTargetData::Player,
                    }),
                );
                let mut blocked = false;
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let a = if d.prompt.intent == PickIntent::Block {
                        blocked = true;
                        Answer::Iids(vec![if own_attack { 20 } else { 1 }])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(blocked);
                assert!(engine.committed().players[1 - seat].battle.is_empty());
                assert_eq!(engine.committed().players[seat].security.len(), 5);
                assert_eq!(engine.committed().players[1 - seat].security.len(), 5);
            }
        }
    }
}
