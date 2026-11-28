//! EX13-028 Sukamon / スカモン — digimon; yellow; Lv.4; DP 2000; play cost 3.
//! Form: Champion; Attribute: Virus; Traits: ミュータント型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 2, "level": 3}].
//! effect (en): ＜Blocker＞[On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 3 or lower Digimon card with [Chuumon] or [Sukamon] in its name among them without paying the cost. Trash the rest.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 other Digimon with [Sukamon] in its name, it doesn't leave.
//! security_effect (en): none
//! effect (ja): ≪ブロッカー≫【消滅時】自分のデッキの上から3枚オープンする。その中の名称に「チューモン」/「スカモン」を含む登場コスト3以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 《格擋》【消滅時】從我方卡組最上面翻開3張卡片。其中1張名稱包含「老鼠獸」/「大便獸」登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《阻挡者》
//! 【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“吱吱兽”/“大便兽”且登场费用不高于3的数码宝贝卡牌。剩余的卡牌丢弃。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7288.
use crate::card_query::catalog::ex13_028 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_028::*;
fn on_deletion(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::Trash,
        false,
        |c| {
            c.is_digimon_card()
                && c.printed_play_cost().at_most(3)
                && (query::CHUUMON.matches(c) || query::PLAY_SUKA.matches(c))
        },
        |_| Ok(Outcome::Nothing),
    )
}
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.by_player!=Some(ctx.controller))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::any_digimon()
                        .exclude(ctx.self_iid.clone())
                        .matches_name(&query::SUKAMON),
                )
            },
            read: None,
            prompt: &FEE,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-028",
    name: "スカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::ABNORMAL],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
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
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 3 or lower Digimon card with [Chuumon] or [Sukamon] in its name among them without paying the cost. Trash the rest.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の名称に「チューモン」/「スカモン」を含む登場コスト3以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開3張卡片。其中1張名稱包含「老鼠獸」/「大便獸」登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“吱吱兽”/“大便兽”且登场费用不高于3的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 other Digimon with [Sukamon] in its name, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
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

    static HOST: CardDef = body("T540-SUKA-HOST", "Host", 6);
    static VICTIM: CardDef = body("T540-SUKA-VICTIM", "キングスカモン", 4);
    static WRONG: CardDef = body("T540-SUKA-WRONG", "Other", 4);
    static IMMUNE: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
            },
        }],
        ..body("T540-SUKA-IMMUNE", "スカモン", 4)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-SUKA-DRIVER",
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
                        .all_digimons(Filter::any_digimon().min_level(6))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::ReturnToHand { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_non_own_leave_may_delete_another_sukamon_on_either_side_but_requires_the_deletion() {
        let registry = Registry::new(vec![
            &CARD, &HOST, &VICTIM, &WRONG, &IMMUNE, &DRIVER, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for other_side in [false, true] {
                    for target in [&VICTIM, &WRONG, &IMMUNE] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                vec![CARD.number.into(), HOST.number.into()],
                            )];
                            let owner = if other_side { 1 - seat } else { seat };
                            game.players[owner]
                                .battle
                                .push(Instance::new(2, vec![target.number.into()]));
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![DRIVER.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept = opponent && target.number == VICTIM.number && accept;
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 1),
                                kept
                            );
                            assert_eq!(
                                engine.committed().players[owner]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 2),
                                !kept
                            );
                        }
                    }
                }
            }
        }
    }

    static GOOD: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T540-028-GOOD", "スカモン", 3)
    };
    static CHUU: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T540-028-CHUU", "チューモン", 3)
    };
    static BIG: CardDef = CardDef {
        play_cost: CardNumber::new(4),
        ..body("T540-028-BIG", "スカモン", 3)
    };
    static MISSING: CardDef = body("T540-028-MISSING", "スカモン", 3);
    static DELETE_DRIVER: CardDef = CardDef {
        number: "T540-028-DELETE",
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
                        .all_digimons(Filter::any_digimon())
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(10000),
        ..body("T540-028-ATTACKER", "Attacker", 5)
    };
    #[test]
    fn real_deletion_reveals_and_only_plays_a_named_digimon_with_an_existing_cost_at_most_three() {
        let registry = Registry::new(vec![
            &CARD,
            &GOOD,
            &CHUU,
            &BIG,
            &MISSING,
            &WRONG,
            &DELETE_DRIVER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for target in [&GOOD, &CHUU, &BIG, &MISSING, &WRONG] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(9, vec![DELETE_DRIVER.number.into()]),
                    ];
                    game.players[seat].deck = vec![FILL.number.into(); 10];
                    game.players[seat].deck.push(target.number.into());
                    let mut engine = Engine::new(game, &registry);
                    let mut step =
                        input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    for _ in 0..64 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = engine.decision().unwrap();
                        let a = if !accept
                            && matches!(
                                d.kind.selection_kind(),
                                DecisionKind::ChooseCards { min: 0, .. }
                            ) {
                            Answer::Indices(vec![])
                        } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                            Answer::Number(if accept { 0 } else { options.len() as i32 })
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut engine, &registry, a);
                    }
                    assert_eq!(step, StepResult::Idle);
                    let played =
                        accept && (target.number == GOOD.number || target.number == CHUU.number);
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == target.number)),
                        played
                    );
                    assert_eq!(engine.committed().players[seat].deck.len(), 8);
                    assert_eq!(
                        engine.committed().players[seat].trash.len(),
                        4 - usize::from(played)
                    );
                }
            }
        }
    }
    #[test]
    fn real_block_stops_the_security_check_and_its_battle_deletion_runs_the_reveal() {
        let registry = Registry::new(vec![&CARD, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            for block in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                game.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ATTACKER.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let mut step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let a = if d.prompt.intent == PickIntent::Block {
                        Answer::Iids(if block { vec![1] } else { vec![] })
                    } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    engine.committed().players[seat].security.len(),
                    if block { 5 } else { 4 }
                );
                assert_eq!(
                    engine.committed().players[seat].deck.len(),
                    if block { 21 } else { 24 }
                );
            }
        }
    }
}
