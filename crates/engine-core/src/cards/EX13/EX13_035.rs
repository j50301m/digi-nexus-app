//! EX13-035 KingEtemon / キングエテモン — digimon; yellow; Lv.6; DP 13000; play cost 13.
//! Form: Mega; Attribute: Virus; Traits: パペット型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Sukamon]/[Etemon] in name: Cost 4
//! [On Play] [When Digivolving] You may play up to 2 Digimon cards with [Chuumon], [Sukamon] or [Etemon] in their names and up to 6 total play cost from your hand or trash without paying the costs. By returning 10 cards with [Chuumon], [Sukamon] or [Etemon] in their names from your trash to the bottom of the deck, add 6 to the play cost maximum.[All Turns] While there are 3 or more Digimon with [Sukamon] or [Etemon] in their names, give all of your opponent's Digimon ＜Security A. -1＞ and -3000 DP.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「スカモン」/「エテモン」を含むLv.5:コスト4
//! 【登場時】【進化時】自分の手札/トラッシュから、名称に「チューモン」/「スカモン」/「エテモン」を含むデジモンカード2枚までを登場コスト合計6まで、コストを支払わず登場できる。自分のトラッシュから、名称に「チューモン」/「スカモン」/「エテモン」を含むカード10枚をデッキの下に戻すことで、この効果の登場コスト上限+6。【お互いのターン】名称に「スカモン」/「エテモン」を含むデジモンが3体以上いる間、相手のデジモン全てに≪Sアタック-1≫を与え、DP-3000。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「大便獸」/「悟空獸」Lv.5:消耗值4【登場時】【進化時】從我方手牌/廢卡區中，至多2張名稱包含「老鼠獸」/「大便獸」/「悟空獸」的數碼寶貝卡合計在登場消耗值6以內不需耗費消耗值即可登場。從我方廢卡區中，將10張名稱包含「老鼠獸」/「大便獸」/「悟空獸」的卡片放回卡組下面，此效果的登場消耗值上限+6。【雙方回合】場上存在名稱包含「大便獸」/「悟空獸」的數碼寶貝3隻以上時，造成對方全數數碼寶貝《S攻擊-1》、DP值-3000。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“大便兽”/“猿猴兽”的Lv.5：费用4
//! 【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场最多2张名称中包含“吱吱兽”/“大便兽”/“猿猴兽”且登场费用合计最多为6的数码宝贝卡牌。可从我方的废弃区中，将10张名称中包含“吱吱兽”/“大便兽”/“猿猴兽”的卡牌放回到卡组最下方，并使此效果的登场费用上限+6。
//! 【双方的回合】场上存在3只或更多名称中包含“大便兽”/“猿猴兽”的数码宝贝期间，给与对方的所有数码宝贝《安防攻击-1》效果，且其DP-3000。
//! ※此卡属于名称中包含“猿猴兽”的数码宝贝
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7315, Q7316, Q7317.
use crate::card_query::catalog::ex13_035 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_035::*;
fn family(c: LiveCard<'_>) -> bool {
    query::PAY_CHUU.matches(&c) || query::PAY_SUKA.matches(&c) || query::PAY_ETE.matches(&c)
}
fn play(ctx: &Ctx, cap: i32) -> RunResult {
    let a = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::PLAY_CHUU);
    let b = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::PLAY_SUKA);
    let c = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::PLAY_ETE);
    let selected = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.pick_budget_cards_prompt(
            &[
                (BudgetSource::Hand, a),
                (BudgetSource::Hand, b),
                (BudgetSource::Hand, c),
                (BudgetSource::Trash(ctx.controller), a),
                (BudgetSource::Trash(ctx.controller), b),
                (BudgetSource::Trash(ctx.controller), c),
            ],
            CardBudget::printed_play_cost(cap).count(0, 2),
            &PLAY,
        ),
    )?;
    Ok(ops_or_nothing(
        Simultaneous::PlayWithoutPaying {
            sources: selected
                .into_iter()
                .map(|card| PlaySource::Selected { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}
static BOOST_STAGE: EffectStage = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&BOOST),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: family,
            count: CostCardCount::Exact(10),
            auto_all: false,
            prompt: &RETURN,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| play(ctx, 12)),
    },
    otherwise: &EffectStage::Process(|ctx, _| play(ctx, 6)),
};
static PLAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &BOOST_STAGE,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-035",
    name: "キングエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::PUPPET],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("スカモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("エテモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[On Play] [When Digivolving] You may play up to 2 Digimon cards with [Chuumon], [Sukamon] or [Etemon] in their names and up to 6 total play cost from your hand or trash without paying the costs. By returning 10 cards with [Chuumon], [Sukamon] or [Etemon] in their names from your trash to the bottom of the deck, add 6 to the play cost maximum.",
                "【登場時】【進化時】自分の手札/トラッシュから、名称に「チューモン」/「スカモン」/「エテモン」を含むデジモンカード2枚までを登場コスト合計6まで、コストを支払わず登場できる。自分のトラッシュから、名称に「チューモン」/「スカモン」/「エテモン」を含むカード10枚をデッキの下に戻すことで、この効果の登場コスト上限+6。",
                "【登場時】【進化時】從我方手牌/廢卡區中，至多2張名稱包含「老鼠獸」/「大便獸」/「悟空獸」的數碼寶貝卡合計在登場消耗值6以內不需耗費消耗值即可登場。從我方廢卡區中，將10張名稱包含「老鼠獸」/「大便獸」/「悟空獸」的卡片放回卡組下面，此效果的登場消耗值上限+6。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场最多2张名称中包含“吱吱兽”/“大便兽”/“猿猴兽”且登场费用合计最多为6的数码宝贝卡牌。可从我方的废弃区中，将10张名称中包含“吱吱兽”/“大便兽”/“猿猴兽”的卡牌放回到卡组最下方，并使此效果的登场费用上限+6。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] While there are 3 or more Digimon with [Sukamon] or [Etemon] in their names, give all of your opponent's Digimon ＜Security A. -1＞ and -3000 DP.",
                "【お互いのターン】名称に「スカモン」/「エテモン」を含むデジモンが3体以上いる間、相手のデジモン全てに≪Sアタック-1≫を与え、DP-3000。",
                "【雙方回合】場上存在名稱包含「大便獸」/「悟空獸」的數碼寶貝3隻以上時，造成對方全數數碼寶貝《S攻擊-1》、DP值-3000。",
                "【双方的回合】场上存在3只或更多名称中包含“大便兽”/“猿猴兽”的数码宝贝期间，给与对方的所有数码宝贝《安防攻击-1》效果，且其DP-3000。",
            ),
        },
    ],
    effects: &[
        PLAY_BOX.at(When::OnPlay),
        PLAY_BOX.at(When::WhenDigivolving),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.matching(InstanceFilter::any_digimon())
                    .iter()
                    .filter(|id| {
                        top_card_def(pctx.game, pctx.registry, *id).is_some_and(|c| {
                            query::COUNT_SUKA.matches(&c) || query::COUNT_ETE.matches(&c)
                        })
                    })
                    .count()
                    >= 3
            },
            grants: &[
                Modifier::Keyword(Property::SecurityAttack(-1)),
                Modifier::Dp(-3000),
            ],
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
        ..body("T540-035-SOURCE", "スカモン", 5)
    };
    static SMALL: CardDef = CardDef {
        colors: &[Color::Yellow],
        also_named: &["エテモン"],
        play_cost: CardNumber::new(3),
        ..body("T540-035-SMALL", "スカモン", 3)
    };
    static LARGE: CardDef = CardDef {
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(7),
        ..body("T540-035-LARGE", "チューモン", 4)
    };
    static RETURN_CARD: CardDef = CardDef {
        number: "T540-035-RETURN",
        name: "スカモン",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static OTHER_SUKA: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T540-035-OTHER-SUKA", "スカモン", 4)
    };
    static DEFENDER: CardDef = CardDef {
        dp: CardNumber::new(6000),
        ..body("T540-035-DEFENDER", "Defender", 4)
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(8000),
        ..body("T540-035-ATTACKER", "Attacker", 5)
    };
    #[test]
    fn actual_play_or_special_evolution_returns_ten_first_then_uses_a_six_or_twelve_budget_with_at_most_two_physical_cards()
     {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &SMALL,
            &LARGE,
            &RETURN_CARD,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for count in [9, 10, 11] {
                    for large in [false, true] {
                        for boost in [false, true] {
                            let mut game = setup(seat);
                            game.players[seat].hand = vec![
                                CARD.number.into(),
                                if large { LARGE.number } else { SMALL.number }.into(),
                                SMALL.number.into(),
                                SMALL.number.into(),
                            ];
                            game.players[seat].trash = vec![RETURN_CARD.number.into(); count];
                            let action = if evolve {
                                game.players[seat].battle =
                                    vec![Instance::new(1, vec![SOURCE.number.into()])];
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
                            let mut step = input(&mut engine, &registry, Ok(action));
                            for _ in 0..96 {
                                if step != StepResult::AwaitDecision {
                                    break;
                                }
                                let d = engine.decision().unwrap();
                                let a = if !boost
                                    && (d.prompt.label.as_ref() == Some(BOOST.text())
                                        || matches!(
                                            d.kind.selection_kind(),
                                            DecisionKind::ChooseCards { min: 10, .. }
                                        )) {
                                    Answer::Bool(false)
                                } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                                    Answer::Number(0)
                                } else if let DecisionKind::ChooseCardsSumCapped {
                                    values,
                                    cap,
                                    max_count,
                                    ..
                                } = d.kind.selection_kind()
                                {
                                    let mut ids = vec![];
                                    let mut total = 0;
                                    for (i, v) in values.iter().enumerate() {
                                        if ids.len() >= max_count.unwrap_or(values.len()) {
                                            break;
                                        }
                                        if total + v <= *cap {
                                            ids.push(i);
                                            total += v;
                                        }
                                    }
                                    Answer::Indices(ids)
                                } else if let DecisionKind::OrderCards {
                                    options,
                                    constraints,
                                    ..
                                } = &d.kind
                                {
                                    let order = (0..options.len()).collect::<Vec<_>>();
                                    Answer::Indices(
                                        constraints.complete_order(&order, &order).unwrap(),
                                    )
                                } else {
                                    crate::card_test_choices::first_complete_selection(&d.kind)
                                };
                                step = answer(&mut engine, &registry, a);
                            }
                            assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
                            let paid = count >= 10 && boost;
                            let played = 2;
                            assert_eq!(engine.committed().players[seat].battle.len(), 1 + played);
                            assert_eq!(
                                engine.committed().players[seat].trash.len(),
                                count - if paid { 10 } else { 0 }
                            );
                            assert_eq!(
                                engine.committed().players[seat].deck.len(),
                                24 - usize::from(evolve) + if paid { 10 } else { 0 }
                            );
                            assert_eq!(
                                engine.committed().players[seat]
                                    .hand
                                    .iter()
                                    .filter(|c| *c == LARGE.number)
                                    .count(),
                                usize::from(large && !paid)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn the_global_three_name_condition_counts_opponent_digimon_and_changes_actual_battles() {
        let registry = Registry::new(vec![
            &CARD,
            &SMALL,
            &OTHER_SUKA,
            &DEFENDER,
            &ATTACKER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for third_on_opponent in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![SMALL.number.into()]),
                    Instance::new(3, vec![DEFENDER.number.into()]).with_suspended(true),
                ];
                game.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ATTACKER.number.into()])];
                if third_on_opponent {
                    game.players[1 - seat]
                        .battle
                        .push(Instance::new(21, vec![OTHER_SUKA.number.into()]));
                }
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(3),
                    }),
                );
                finish(&mut engine, &registry, step, false);
                assert_eq!(
                    engine.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 3),
                    third_on_opponent
                );
                assert_eq!(
                    engine.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !third_on_opponent
                );
            }
        }
    }
    #[test]
    fn the_active_aura_changes_the_opponents_actual_number_of_security_checks() {
        let registry = Registry::new(vec![&CARD, &SMALL, &OTHER_SUKA, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            for third in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![SMALL.number.into()]),
                ];
                game.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ATTACKER.number.into()])];
                if third {
                    game.players[1 - seat]
                        .battle
                        .push(Instance::new(21, vec![OTHER_SUKA.number.into()]));
                }
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut engine, &registry, step, false);
                assert_eq!(
                    engine.committed().players[seat].security.len(),
                    if third { 5 } else { 4 }
                );
            }
        }
    }
}
