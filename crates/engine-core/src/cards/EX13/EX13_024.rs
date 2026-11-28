//! EX13-024 Slayerdramon / スレイヤードラモン — digimon; blue / red; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Vaccine; Traits: 竜人型.
//! Digivolve: [{"colors": ["blue", "red"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Wingdramon]/[Groundramon]: Cost 3
//! ＜Raid＞ ＜Blocker＞[On Play] [When Digivolving] For each of this Digimon's digivolution cards, trash any 1 digivolution card from your opponent's Digimon. Then, you may return all of their Digimon with the fewest digivolution cards to the bottom of the deck.[All Turns] [Once Per Turn] When any of your [Dracomon] or [Examon] text Digimon would leave the battle area, by suspending 1 of your such Digimon, they don't leave.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Dracomon]/[Examon] in text
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your [Dracomon] or [Examon] text Digimon would leave the battle area, by suspending 1 of your such Digimon, they don't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ウイングドラモン」/「グラウンドラモン」:コスト3
//! ≪突進≫≪ブロッカー≫【登場時】【進化時】このデジモンの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚破棄する。その後、最も進化元枚数の少ない相手のデジモン全てをデッキの下に戻せる。【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルエリアを離れるとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体をレストさせることで、離れない。
//! [特殊登場] アセンブリ-5:「ドラコモン」/「エグザモン」の記述がある、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルエリアを離れるとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体をレストさせることで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「翼龍獸」/「地龍獸」:消耗值3《突進》《格擋》【登場時】【進化時】此數碼寶貝每有1張進化元卡，選擇並廢除1張對方數碼寶貝的進化元卡。之後，可將對方全數進化元卡張數最少的數碼寶貝放回卡組下面 。【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝即將離開戰鬥區時，使我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝休息，即不會離開。集結-5:有記載「天龍獸」/「艾克薩獸」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝即將離開戰鬥區時，使我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝休息，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“翼龙兽”/“地龙兽”：费用3
//! 《突进》《阻挡者》
//! 【登场时】【进化时】此数码宝贝每持有1张进化源，选择并丢弃对方数码宝贝的1张进化源。此后，可以将对方所有进化源张数最少的数码宝贝放回到其卡组最下方。
//! 【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝将要离开战斗区时，可将我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝转换为休息状态，并使其不会离开。
//! 【组装-5：记述有“龙仔兽”/“艾可萨兽”，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝将要离开战斗区时，可将我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝转换为休息状态，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7270, Q7271, Q7272, Q7273, Q7274.
use crate::card_query::catalog::ex13_024 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_024::*;
fn return_least(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = ids
        .iter()
        .filter_map(|i| ctx.game.instance(i).map(|i| i.digivolution_len()))
        .min();
    let ids = ids
        .into_iter()
        .filter(|i| {
            ctx.game
                .instance(i)
                .is_some_and(|i| Some(i.digivolution_len()) == min)
        })
        .collect::<Vec<_>>();
    if ids.is_empty() || !ctx.pick_yesno_prompt(&RETURN)? {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        Simultaneous::ReturnToDeck {
            targets: ids,
            top: false,
        }
        .into_ops(),
    ))
}
fn trash_then_return(ctx: &Ctx) -> RunResult {
    let n = ctx
        .self_iid
        .as_ref()
        .and_then(|i| ctx.game.instance(i))
        .map_or(0, |i| i.digivolution_len());
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let ops = trash_chosen_under_slots(ctx, &ids, n, &TRASH)?;
    if ops.is_empty() {
        return_least(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| return_least(ctx)))
    }
}
static TRASH_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| trash_then_return(ctx),
};
static LEAVERS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && query::DRAGON.matches_event(d)
                })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::SuspendField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i)
                            .is_some_and(|d| query::DRAGON.matches(&d))
                    })
                    .collect()
            },
            prompt: &SUSPEND,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT: EffectStage = LEAVERS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX13-024",
    name: "スレイヤードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::DRAGONKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
            name_exact: Some("ウイングドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グラウンドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Blocker＞",
                "≪突進≫≪ブロッカー≫",
                "《突進》《格擋》",
                "《突进》《阻挡者》",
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
                "[On Play] [When Digivolving] For each of this Digimon's digivolution cards, trash any 1 digivolution card from your opponent's Digimon. Then, you may return all of their Digimon with the fewest digivolution cards to the bottom of the deck.",
                "【登場時】【進化時】このデジモンの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚破棄する。その後、最も進化元枚数の少ない相手のデジモン全てをデッキの下に戻せる。",
                "【登場時】【進化時】此數碼寶貝每有1張進化元卡，選擇並廢除1張對方數碼寶貝的進化元卡。之後，可將對方全數進化元卡張數最少的數碼寶貝放回卡組下面 。",
                "【登场时】【进化时】此数码宝贝每持有1张进化源，选择并丢弃对方数码宝贝的1张进化源。此后，可以将对方所有进化源张数最少的数码宝贝放回到其卡组最下方。",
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
                "[All Turns] [Once Per Turn] When any of your [Dracomon] or [Examon] text Digimon would leave the battle area, by suspending 1 of your such Digimon, they don't leave.",
                "【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルエリアを離れるとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体をレストさせることで、離れない。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝即將離開戰鬥區時，使我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝休息，即不會離開。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝将要离开战斗区时，可将我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝转换为休息状态，并使其不会离开。",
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
                "[All Turns] [Once Per Turn] When any of your [Dracomon] or [Examon] text Digimon would leave the battle area, by suspending 1 of your such Digimon, they don't leave.",
                "【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルエリアを離れるとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体をレストさせることで、離れない。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝即將離開戰鬥區時，使我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝休息，即不會離開。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝将要离开战斗区时，可将我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝转换为休息状态，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        TRASH_BOX.at(When::OnPlay),
        TRASH_BOX.at(When::WhenDigivolving),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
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
    properties: &[Property::Raid, Property::Blocker],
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
        ..body("T540-024-SOURCE", "ウイングドラモン", 5)
    };
    static HOST: CardDef = body("T540-024-HOST", "ドラコモン", 7);
    static QUAL: CardDef = body("T540-024-QUAL", "エグザモン", 6);
    static WRONG: CardDef = body("T540-024-WRONG", "Other", 6);
    static MATERIAL: CardDef = body("T540-024-MATERIAL", "エグザモン", 5);
    static THREE: CardDef = body("T540-024-THREE", "ドラコモン", 3);
    static FOUR: CardDef = body("T540-024-FOUR", "ドラコモン", 4);
    static ENEMY: CardDef = body("T540-024-ENEMY", "Enemy", 4);
    static DRIVER: CardDef = CardDef {
        number: "T540-024-DRIVER",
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
                        Simultaneous::ReturnToDeck {
                            targets: ctx.all_digimons(Filter::opponent_digimon()),
                            top: false,
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_evolution_trashes_a_shared_under_set_then_returns_the_post_trash_least_ties() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &THREE, &FOUR, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for under in 0..4 {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    let mut stack = vec![THREE.number.into(); under];
                    stack.push(SOURCE.number.into());
                    game.players[seat].battle = vec![Instance::new(1, stack)];
                    game.players[seat].hand = vec![CARD.number.into()];
                    game.players[1 - seat].battle = vec![
                        Instance::new(
                            20,
                            vec![
                                THREE.number.into(),
                                THREE.number.into(),
                                ENEMY.number.into(),
                            ],
                        ),
                        Instance::new(
                            21,
                            vec![FOUR.number.into(), FOUR.number.into(), ENEMY.number.into()],
                        ),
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
                    finish(&mut engine, &registry, step, accept);
                    let trashed = (under + 1).min(4);
                    assert_eq!(
                        engine.committed().players[1 - seat].trash.len(),
                        if accept { trashed.max(2) } else { trashed }
                    );
                    if accept {
                        assert!(engine.committed().players[1 - seat].battle.len() < 2);
                    } else {
                        assert_eq!(engine.committed().players[1 - seat].battle.len(), 2);
                    }
                }
            }
        }
    }
    #[test]
    fn either_source_role_can_prevent_every_matching_member_of_one_batch_with_one_actual_suspend() {
        let registry = Registry::new(vec![&CARD, &HOST, &QUAL, &WRONG, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for rested in [false, true] {
                    for accept in [false, true] {
                        let mut game = setup(1 - seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                },
                            )
                            .with_suspended(rested),
                            Instance::new(2, vec![QUAL.number.into()]).with_suspended(rested),
                            Instance::new(3, vec![WRONG.number.into()]),
                        ];
                        game.players[1 - seat].battle =
                            vec![Instance::new(9, vec![DRIVER.number.into()])];
                        let mut engine = Engine::new(game, &registry);
                        let step =
                            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                        finish(&mut engine, &registry, step, accept);
                        let kept = accept && !rested;
                        assert_eq!(
                            engine.committed().players[seat].battle.len(),
                            if kept { 2 } else { 0 }
                        );
                        if kept {
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .filter(|i| i.suspended)
                                    .count(),
                                1
                            );
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, true);
                            assert!(engine.committed().players[seat].battle.is_empty());
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn an_inherited_listener_cannot_protect_a_top_card_without_the_printed_text_family() {
        let registry = Registry::new(vec![&CARD, &WRONG, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), WRONG.number.into()],
            )];
            game.players[1 - seat].battle = vec![Instance::new(9, vec![DRIVER.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[seat].battle.is_empty());
        }
    }
    #[test]
    fn actual_text_family_assembly_places_all_three_printed_levels() {
        let registry = Registry::new(vec![&CARD, &THREE, &FOUR, &MATERIAL, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash = vec![
                THREE.number.into(),
                FOUR.number.into(),
                MATERIAL.number.into(),
            ];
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
            finish(&mut engine, &registry, step, false);
            assert_eq!(engine.committed().players[seat].battle[0].stack().len(), 4);
            assert!(engine.committed().players[seat].trash.is_empty());
        }
    }
    static PARTITION_HOST: CardDef = CardDef {
        properties: &[Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Red],
                    level: Some(6),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Blue],
                    level: Some(6),
                    name: None,
                },
            ],
        }],
        ..body("T540-024-PARTITION-HOST", "ドラコモン", 7)
    };
    static RED_PART: CardDef = CardDef {
        colors: &[Color::Red],
        play_cost: CardNumber::new(9),
        ..body("T540-024-RED-PART", "エグザモン", 6)
    };
    #[test]
    fn partition_can_still_play_its_sources_after_the_inherited_effect_prevents_the_host_leaving() {
        let registry = Registry::new(vec![
            &CARD,
            &PARTITION_HOST,
            &RED_PART,
            &DRIVER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![
                    RED_PART.number.into(),
                    CARD.number.into(),
                    PARTITION_HOST.number.into(),
                ],
            )];
            game.players[1 - seat].battle = vec![Instance::new(9, vec![DRIVER.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            for _ in 0..96 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if let DecisionKind::ChooseReaction { options } = &d.kind {
                    Answer::Number(
                        options
                            .iter()
                            .position(|o| {
                                o.effect_ref.as_ref().is_some_and(|r| r.card == CARD.number)
                            })
                            .unwrap_or(0) as i32,
                    )
                } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
            assert_eq!(engine.committed().players[seat].battle.len(), 3);
            let host = engine.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap();
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some(PARTITION_HOST.number)
            );
            assert_eq!(host.stack().len(), 1);
            assert!(host.suspended);
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == RED_PART.number))
            );
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
            );
        }
    }
    #[test]
    fn top_and_inherited_protection_on_the_same_host_have_independent_limits() {
        let registry = Registry::new(vec![&CARD, &QUAL, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), CARD.number.into()]),
                Instance::new(2, vec![QUAL.number.into()]),
            ];
            game.players[1 - seat].battle = vec![Instance::new(9, vec![DRIVER.number.into()])];
            let mut engine = Engine::new(game, &registry);
            for attempt in 0..3 {
                let mut step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));

                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let paid = engine.game().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.suspended)
                        .count()
                        > attempt;
                    let a = if paid && matches!(d.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else if paid && matches!(d.kind, DecisionKind::YesNo) {
                        Answer::Bool(false)
                    } else if let DecisionKind::ChooseReaction { options } = &d.kind {
                        Answer::Number(if paid { options.len() } else { 0 } as i32)
                    } else if let DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } = &d.kind
                    {
                        Answer::Indices(constraints.complete_order(selected, selected).unwrap())
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    engine.committed().players[seat].battle.len(),
                    if attempt < 2 { 2 } else { 0 }
                );
                if attempt < 2 {
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .filter(|i| i.suspended)
                            .count(),
                        attempt + 1
                    );
                }
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::Raid, Property::Blocker],
        );
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
}
