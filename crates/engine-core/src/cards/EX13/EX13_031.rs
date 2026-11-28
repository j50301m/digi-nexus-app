//! EX13-031 KingSukamon / スカモン大王 — digimon; yellow; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Virus; Traits: 突然変異型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 3, "level": 4}].
//! effect (en): [On Play] [When Digivolving] [On Deletion] By trashing 1 card with [Chuumon] or [Sukamon] in its name from your hand or your Digimon's digivolution cards, you may change the base name, color and DP of 1 of your opponent’s Digimon to [Sukamon], white and 3000 until their turn ends.
//! [Special Play Condition] Assembly -4: 3 Lv.4 or lower Digimon cards w/[Sukamon] in name
//! inherited_effect (en): [All Turns] [Once Per Turn] When any other Digimon with [Sukamon] in their names are deleted, reveal the top 3 cards of your deck. You may play 1 play cost 3 or lower Digimon card with [Chuumon] or [Sukamon] in its name among them without paying the cost. Trash the rest.
//! security_effect (en): none
//! effect (ja): 【登場時】【進化時】【消滅時】自分の手札かデジモンの進化元から、名称に「チューモン」/「スカモン」を含むカード1枚を破棄することで、相手のターン終了まで、相手のデジモン1体を元々の名称「スカモン」・白・DP3000に変更できる。
//! [特殊登場] アセンブリ-4:名称に「スカモン」を含むLv.4以下のデジモンカード3枚
//! inherited_effect (ja): 【お互いのターン】[ターン1回]名称に「スカモン」を含む他のデジモンが消滅したとき、自分のデッキの上から3枚オープンする。その中の名称に「チューモン」/「スカモン」を含む登場コスト3以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【進化時】【消滅時】從我方手牌中或從數碼寶貝的進化元中，廢除1張名稱包含「老鼠獸」/「大便獸」的卡片，在對方回合結束前，可將對方1隻數碼寶貝變成原始名稱「大便獸」・白・DP3000。集結-4:名稱包含「大便獸」Lv.4以下的數碼寶貝卡3張
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］其他名稱包含「大便獸」的數碼寶貝消滅時，從我方卡組最上面翻開3張卡片。其中1張名稱包含「老鼠獸」/「大便獸」登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】【进化时】【消灭时】可从我方手牌中或我方数码宝贝的进化源中，丢弃1张名称中包含“吱吱兽”/“大便兽”的卡牌，直到对方的回合结束为止，可以将对方1只数码宝贝变更为原本的名称为“大便兽”·白色·DP3000的数码宝贝。
//! 【组装-4：3张名称中包含“大便兽”且等级不高于Lv.4的数码宝贝卡牌】
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当名称中包含“大便兽”的其它数码宝贝被消灭时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“吱吱兽”/“大便兽”且登场费用不高于3的数码宝贝卡牌。剩余的卡牌丢弃。
//! security_effect (zh-Hans): none
//! Q&A: Q7294, Q7295, Q7296, Q7297, Q7298, Q7299, Q7300.
use crate::card_query::catalog::ex13_031 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_031::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnCard {
        sources: CostTrashSources::HandOrDigivolution,
        accept: |c| query::PAY_CHUU.matches(&c) || query::PAY_SUKA.matches(&c),
        prompt: &TRASH,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), true, &CHANGE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::OverrideCardInfo {
                    targets: vec![iid],
                    name: Some(crate::rename::EX13_031.name()),
                    colors: vec![Color::White],
                    base_dp: Some(3000),
                    duration: until_their_turn_end(ctx),
                }])
            }))
    }),
});
static PAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &PAY,
};
fn reveal(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::Trash,
        false,
        |c| {
            c.is_digimon_card()
                && c.printed_play_cost().at_most(3)
                && (query::PLAY_CHUU.matches(c) || query::PLAY_SUKA.matches(c))
        },
        |_| Ok(Outcome::Nothing),
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX13-031",
    name: "スカモン大王",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MUTANT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [On Deletion]",
                "【登場時】【進化時】【消滅時】",
                "【登場時】【進化時】【消滅時】",
                "【登场时】【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [On Deletion] By trashing 1 card with [Chuumon] or [Sukamon] in its name from your hand or your Digimon's digivolution cards, you may change the base name, color and DP of 1 of your opponent’s Digimon to [Sukamon], white and 3000 until their turn ends.",
                "【登場時】【進化時】【消滅時】自分の手札かデジモンの進化元から、名称に「チューモン」/「スカモン」を含むカード1枚を破棄することで、相手のターン終了まで、相手のデジモン1体を元々の名称「スカモン」・白・DP3000に変更できる。",
                "【登場時】【進化時】【消滅時】從我方手牌中或從數碼寶貝的進化元中，廢除1張名稱包含「老鼠獸」/「大便獸」的卡片，在對方回合結束前，可將對方1隻數碼寶貝變成原始名稱「大便獸」・白・DP3000。",
                "【登场时】【进化时】【消灭时】可从我方手牌中或我方数码宝贝的进化源中，丢弃1张名称中包含“吱吱兽”/“大便兽”的卡牌，直到对方的回合结束为止，可以将对方1只数码宝贝变更为原本的名称为“大便兽”·白色·DP3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any other Digimon with [Sukamon] in their names are deleted, reveal the top 3 cards of your deck. You may play 1 play cost 3 or lower Digimon card with [Chuumon] or [Sukamon] in its name among them without paying the cost. Trash the rest.",
                "【お互いのターン】[ターン1回]名称に「スカモン」を含む他のデジモンが消滅したとき、自分のデッキの上から3枚オープンする。その中の名称に「チューモン」/「スカモン」を含む登場コスト3以下のデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【雙方回合】［每回合1次］其他名稱包含「大便獸」的數碼寶貝消滅時，從我方卡組最上面翻開3張卡片。其中1張名稱包含「老鼠獸」/「大便獸」登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【双方的回合】[每回合1次]当名称中包含“大便兽”的其它数码宝贝被消灭时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张名称中包含“吱吱兽”/“大便兽”且登场费用不高于3的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        PAY_BOX.at(When::OnPlay),
        PAY_BOX.at(When::WhenDigivolving),
        PAY_BOX.at(When::OnDeletion),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.deletions().iter().any(|m| {
                        Some(&m.iid) != ctx.self_iid.as_ref()
                            && m.facts
                                .as_ref()
                                .is_some_and(|d| d.is_digimon && d.matches_name(&query::DELETED))
                    })
                })),
                run: |ctx| reveal(ctx),
            },
        ),
    ],
    assembly: Some(AssemblyReq {
        discount: 4,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 3,
            is: |c| {
                c.is_digimon_card() && c.printed_level().at_most(4) && query::MATERIAL.matches(&c)
            },
        }]),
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
        colors: &[Color::Yellow],
        ..body("T540-031-SOURCE", "Source", 4)
    };
    static HOST: CardDef = body("T540-031-HOST", "Host", 6);
    static PAY: CardDef = CardDef {
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..body("T540-031-PAY", "チューモン", 3)
    };
    static VICTIM: CardDef = body("T540-031-VICTIM", "スカモン", 4);
    static WRONG: CardDef = body("T540-031-WRONG", "Other", 4);
    static INTO: CardDef = CardDef {
        colors: &[Color::Red],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..body("T540-031-INTO", "New", 5)
    };
    static DELETE_SOURCE: CardDef = CardDef {
        number: "T540-031-DELETE",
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
                        .all_digimons(Filter::any_digimon().min_level(5).max_level(5))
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
    static DELETE_SMALL: CardDef = CardDef {
        number: "T540-031-DELETE-SMALL",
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
                        .all_digimons(Filter::any_digimon().max_level(4))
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
    static DEDIGI: CardDef = CardDef {
        number: "T540-031-DEDIGI",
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
                            Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_may_pay_from_hand_or_another_own_digimon_but_never_opponent_sources() {
        let target = &crate::cards::card_bt15_035::CARD;
        let registry = Registry::new(vec![&CARD, &SOURCE, &HOST, &PAY, target, &FILL, &SEC]);
        for seat in 0..2 {
            for zone in 0..4 {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand = vec![CARD.number.into()];
                    game.players[1 - seat].battle = vec![Instance::new(
                        20,
                        if zone == 2 {
                            vec![PAY.number.into(), target.number.into()]
                        } else {
                            vec![target.number.into()]
                        },
                    )];
                    if zone == 0 {
                        game.players[seat].hand.push(PAY.number.into());
                    } else if zone == 1 {
                        game.players[seat].battle.push(Instance::new(
                            2,
                            vec![PAY.number.into(), HOST.number.into()],
                        ));
                    }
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
                    finish(&mut engine, &registry, step, accept);
                    let applied = zone < 2 && accept;
                    assert_eq!(
                        crate::name_matches_is(engine.committed(), &registry, 20, "スカモン"),
                        applied
                    );
                    assert_eq!(
                        crate::name_matches_is(engine.committed(), &registry, 20, "ヌメモン"),
                        !applied
                    );
                    assert_eq!(
                        crate::effective_dp(engine.committed(), &registry, 20),
                        if applied {
                            3000
                        } else {
                            target.dp.test_value()
                        }
                    );
                    assert_eq!(
                        engine.committed().players[seat]
                            .trash
                            .iter()
                            .any(|c| c == PAY.number),
                        applied
                    );
                }
            }
        }
    }
    #[test]
    fn actual_override_erases_rule_aliases_and_survives_digivolution_and_top_card_trash() {
        let target = &crate::cards::card_bt15_035::CARD;
        let registry = Registry::new(vec![
            &CARD, &SOURCE, &PAY, &INTO, &DEDIGI, target, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            game.players[seat].hand = vec![CARD.number.into(), PAY.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![target.number.into()]),
                Instance::new(9, vec![DEDIGI.number.into()]),
            ];
            game.players[1 - seat].hand = vec![INTO.number.into()];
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
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: 1 - seat,
                    hand_idx: 0,
                    target: 20,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(crate::name_matches_is(
                engine.committed(),
                &registry,
                20,
                "スカモン"
            ));
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 3000);
            assert_eq!(
                crate::effective_colors(engine.committed(), &registry, 20),
                vec![Color::White]
            );
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert!(crate::name_matches_is(
                engine.committed(),
                &registry,
                20,
                "スカモン"
            ));
            assert!(!crate::name_matches_is(
                engine.committed(),
                &registry,
                20,
                "ヌメモン"
            ));
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 3000);
        }
    }
    #[test]
    fn actual_on_deletion_override_retains_the_targets_effect_granted_green_color() {
        let target = &crate::cards::card_ex1_005::CARD;
        let registry = Registry::new(vec![&CARD, &PAY, &DELETE_SOURCE, target, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[seat].hand = vec![PAY.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![target.number.into()]),
                Instance::new(9, vec![DELETE_SOURCE.number.into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert!(crate::name_matches_is(
                engine.committed(),
                &registry,
                20,
                "スカモン"
            ));
            let colors = crate::effective_colors(engine.committed(), &registry, 20);
            assert_eq!(colors.len(), 2);
            assert!(colors.contains(&Color::White) && colors.contains(&Color::Green));
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 3000);
        }
    }
    #[test]
    fn actual_other_sukamon_deletion_on_either_side_reveals_and_free_plays_the_qualified_card() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &PAY,
            &VICTIM,
            &WRONG,
            &DELETE_SMALL,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for other_side in [false, true] {
                for matching in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                        Instance::new(9, vec![DELETE_SMALL.number.into()]),
                    ];
                    let owner = if other_side { 1 - seat } else { seat };
                    game.players[owner].battle.push(Instance::new(
                        2,
                        vec![
                            if matching {
                                VICTIM.number
                            } else {
                                WRONG.number
                            }
                            .into(),
                        ],
                    ));
                    game.players[seat].deck = vec![FILL.number.into(); 10];
                    game.players[seat].deck.push(PAY.number.into());
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == PAY.number)),
                        matching
                    );
                    assert_eq!(
                        engine.committed().players[seat].deck.len(),
                        if matching { 8 } else { 11 }
                    );
                }
            }
        }
    }
    static NO_DP_TAMER: CardDef = CardDef {
        number: "T540-031-NO-DP",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DIGIMON_TOP: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-031-DIGIMON-TOP", "Top", 4)
    };
    #[test]
    fn actual_override_keeps_missing_dp_when_a_dedigivolution_exposes_a_tamer() {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &PAY,
            &NO_DP_TAMER,
            &DIGIMON_TOP,
            &DEDIGI,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            game.players[seat].hand = vec![CARD.number.into(), PAY.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(
                    20,
                    vec![NO_DP_TAMER.number.into(), DIGIMON_TOP.number.into()],
                ),
                Instance::new(9, vec![DEDIGI.number.into()]),
            ];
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
            assert!(crate::has_dp(engine.committed(), &registry, 20));
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(NO_DP_TAMER.number)
            );
            assert!(!crate::has_dp(engine.committed(), &registry, 20));
            assert!(crate::name_matches_is(
                engine.committed(),
                &registry,
                20,
                "スカモン"
            ));
            assert_eq!(
                crate::effective_colors(engine.committed(), &registry, 20),
                vec![Color::White]
            );
        }
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
}
