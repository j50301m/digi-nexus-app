//! EX13-037 Dynasmon / デュナスモン — digimon; yellow / red; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Data; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Witchelny] in text: Cost 3
//! ＜Raid＞ ＜Piercing＞ ＜Blocker＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Trash your top security card and this Digimon gets +10000 DP until your opponent's turn ends. Then, if you have 3 or fewer security cards, trash their top security card.[All Turns] [Once Per Turn] When security stacks are removed from, 1 of your opponent's Digimon gets -12000 DP until their turn ends. Then, if you have 3 or fewer security cards, ＜Recovery +1＞.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Witchelny] in text
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ウィッチェルニー」の記述があるLv.5:コスト3
//! ≪突進≫≪貫通≫≪ブロッカー≫【登場時】【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄し、相手のターン終了まで、このデジモンをDP+10000。その後、自分のセキュリティが3枚以下なら、相手のセキュリティを上から1枚破棄する。【お互いのターン】[ターン1回]セキュリティが減ったとき、相手のターン終了まで、相手のデジモン1体をDP-12000。その後、自分のセキュリティが3枚以下なら、≪リカバリー+1≫。
//! [特殊登場] アセンブリ-5:「ウィッチェルニー」の記述がある、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「威徹爾尼」Lv.5:消耗值3《突進》《貫通》《格擋》【登場時】【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片、在對方回合結束前，此數碼寶貝的DP值+10000。之後，若我方安全區卡片在3張以下，從對方安全區最上面廢除1張卡片。【雙方回合】［每回合1次］安全區卡片減少時，在對方回合結束前，對方1隻數碼寶貝的DP值-12000。之後，若我方安全區卡片在3張以下，《復活+1》。集結-5:有記載「威徹爾尼」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“威彻尔尼”的Lv.5：费用3
//! 《突进》《贯通》《阻挡者》
//! 【登场时】【进化时】【攻击时】[每回合1次]丢弃我方安防区最上方的1张卡牌，且直到对方的回合结束为止，此数码宝贝的DP+10000。此后，若我方持有的安防卡牌不多于3张，则丢弃对方安防区最上方的1张卡牌。
//! 【双方的回合】[每回合1次]当安防卡牌减少时，直到对方的回合结束为止，对方1只数码宝贝的DP-12000。此后，若我方持有的安防卡牌不多于3张，则《恢复+1》。
//! 【组装-5：记述有“威彻尔尼”，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7325, Q7326, Q7327, Q7328, Q7329, Q7330.
use crate::card_query::catalog::ex13_037 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_037::*;
fn trash_opponent(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 3 {
        Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}
fn boost(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashSecurityTop {
                player: ctx.controller,
                n: 1,
            },
            Op::ModifyDp {
                iid,
                delta: 10000,
                duration: until_their_turn_end(ctx),
            },
        ],
        |ctx, _| trash_opponent(ctx),
    ))
}
fn recover(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 3 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}
fn reduce(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
        .into_iter()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -12000,
            duration: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        recover(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| recover(ctx)))
    }
}
static BOOST: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| boost(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-037",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Witchelny),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Piercing＞ ＜Blocker＞",
                "≪突進≫≪貫通≫≪ブロッカー≫",
                "《突進》《貫通》《格擋》",
                "《突进》《贯通》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Trash your top security card and this Digimon gets +10000 DP until your opponent's turn ends. Then, if you have 3 or fewer security cards, trash their top security card.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄し、相手のターン終了まで、このデジモンをDP+10000。その後、自分のセキュリティが3枚以下なら、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片、在對方回合結束前，此數碼寶貝的DP值+10000。之後，若我方安全區卡片在3張以下，從對方安全區最上面廢除1張卡片。",
                "【登场时】【进化时】【攻击时】[每回合1次]丢弃我方安防区最上方的1张卡牌，且直到对方的回合结束为止，此数码宝贝的DP+10000。此后，若我方持有的安防卡牌不多于3张，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When security stacks are removed from, 1 of your opponent's Digimon gets -12000 DP until their turn ends. Then, if you have 3 or fewer security cards, ＜Recovery +1＞.",
                "【お互いのターン】[ターン1回]セキュリティが減ったとき、相手のターン終了まで、相手のデジモン1体をDP-12000。その後、自分のセキュリティが3枚以下なら、≪リカバリー+1≫。",
                "【雙方回合】［每回合1次］安全區卡片減少時，在對方回合結束前，對方1隻數碼寶貝的DP值-12000。之後，若我方安全區卡片在3張以下，《復活+1》。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，直到对方的回合结束为止，对方1只数码宝贝的DP-12000。此后，若我方持有的安防卡牌不多于3张，则《恢复+1》。",
            ),
        },
    ],
    effects: &[
        BOOST.at(When::OnPlay),
        BOOST.at(When::WhenDigivolving),
        BOOST.at(When::WhenAttacking),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| reduce(ctx),
            },
        ),
    ],
    properties: &[Property::Raid, Property::Piercing, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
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
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseCardsSumCapped {
                values,
                cap,
                max_count,
                ..
            } = decision.kind.selection_kind()
            {
                let mut ids = vec![];
                let mut total = 0;
                if accept {
                    for (i, v) in values.iter().enumerate() {
                        if ids.len() >= max_count.unwrap_or(values.len()) {
                            break;
                        }
                        if total + v <= *cap {
                            ids.push(i);
                            total += v;
                        }
                    }
                }
                Answer::Indices(ids)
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
        colors: &[Color::Purple],
        traits: &[TypeTrait::WITCHELNY],
        ..body("T540-037-SOURCE", "Source", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(40000),
        ..body("T540-037-ENEMY", "Enemy", 7)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-037-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OTHER_DRIVER: CardDef = CardDef {
        number: "T540-037-OTHER-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_special_evolution_still_boosts_at_zero_security_then_trashes_opponent_security_and_recovers_after_either_removal()
     {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [0, 1, 4, 5] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].security = vec![SecCard::down(SEC.number.into()); security];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                let after = security.saturating_sub(1);
                let low = after <= 3;
                assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 22000);
                assert_eq!(
                    crate::effective_dp(engine.committed(), &registry, 20),
                    28000
                );
                assert_eq!(
                    engine.committed().players[seat].security.len(),
                    after + usize::from(low)
                );
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    5 - usize::from(low)
                );
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut engine, &registry, step, false);
                assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 22000);
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    4 - usize::from(low)
                );
            }
        }
    }
    #[test]
    fn either_players_security_removal_on_either_turn_debuffs_once_and_recovers_even_without_an_opponent_target()
     {
        let registry = Registry::new(vec![&CARD, &ENEMY, &DRIVER, &OTHER_DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for remove_own in [false, true] {
                    for security in [2, 4] {
                        for enemy in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            game.players[seat].battle =
                                vec![Instance::new(1, vec![CARD.number.into()])];
                            if enemy {
                                game.players[1 - seat].battle =
                                    vec![Instance::new(20, vec![ENEMY.number.into()])];
                            }
                            let driver = if own_turn == remove_own {
                                &DRIVER
                            } else {
                                &OTHER_DRIVER
                            };
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![driver.number.into()]));
                            game.players[seat].security =
                                vec![SecCard::down(SEC.number.into()); security];
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, true);
                            let after = security - usize::from(remove_own);
                            let expected = after + usize::from(after <= 3);
                            assert_eq!(engine.committed().players[seat].security.len(), expected);
                            if enemy {
                                assert_eq!(
                                    crate::effective_dp(engine.committed(), &registry, 20),
                                    28000
                                );
                            }
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, true);
                            assert_eq!(
                                engine.committed().players[seat].security.len(),
                                expected - usize::from(remove_own)
                            );
                            if enemy {
                                assert_eq!(
                                    crate::effective_dp(engine.committed(), &registry, 20),
                                    28000
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actual_assembly_requires_a_witchelny_text_card_of_each_printed_level() {
        let three = &crate::cards::card_ex13_025::CARD;
        let four = &crate::cards::card_ex13_029::CARD;
        let five = &crate::cards::card_ex13_034::CARD;
        let registry = Registry::new(vec![&CARD, three, four, five, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash =
                vec![three.number.into(), four.number.into(), five.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].battle[0].stack().len(), 4);
            assert_eq!(engine.committed().players[seat].trash.len(), 1);
            assert!(
                engine.committed().players[seat]
                    .trash
                    .iter()
                    .all(|c| c == SEC.number)
            );
            assert_eq!(engine.committed().memory, if seat == 0 { 3 } else { -3 });
            assert_eq!(
                crate::effective_dp(
                    engine.committed(),
                    &registry,
                    engine.committed().players[seat].battle[0].iid
                ),
                22000
            );
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::Raid, Property::Piercing, Property::Blocker],
        );
    }
}
