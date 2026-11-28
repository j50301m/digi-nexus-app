//! EX13-020 Magnamon / マグナモン — digimon; blue / yellow; Lv.4; DP 7000; play cost 7.
//! Form: Armor Form; Attribute: Free; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["blue", "yellow"], "cost": 4, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 3
//! ＜Blocker＞ ＜Armor Purge＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] This Digimon gets +1000 DP until your opponent's turn ends for each color in trashes. Then, to 1 of your opponent's Digimon, give -4000 DP until their turn ends for every 5000 DP this Digimon has.[End of Your Turn] [Once Per Turn] 1 of your [Free] or [Royal Knight] trait Digimon may unsuspend.
//! [Special Play Condition] Assembly -2: [Veemon]
//! inherited_effect (en): [End of Your Turn] [Once Per Turn] 1 of your Digimon with the [Free] or [Royal Knight] trait may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ブイモン」:コスト3
//! ≪ブロッカー≫≪アーマー解除≫【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、トラッシュの色1色ごとに、このデジモンをDP+1000。その後、相手のターン終了まで、相手のデジモン1体をこのデジモンのDP5000ごとに、DP-4000。【自分のターン終了時】[ターン1回]特徴「フリー」/「ロイヤルナイツ」を持つ自分のデジモン1体をアクティブにできる。
//! [特殊登場] アセンブリ-2:「ブイモン」
//! inherited_effect (ja): 【自分のターン終了時】[ターン1回]特徴「フリー」/「ロイヤルナイツ」を持つ自分のデジモン1体をアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「V仔獸」:消耗值3《格擋》《解除裝甲》【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，廢卡區的卡片每有1種顏色，此數碼寶貝的DP值+1000。之後，在對方回合結束前，此數碼寶貝的DP值每有5000，對方1隻數碼寶貝的DP值-4000。【我方回合結束時】［每回合1次］我方1隻擁有「自由種」/「皇家騎士」特徵的數碼寶貝可置為活動狀態。集結-2:「V仔獸」
//! inherited_effect (zh-Hant): 【我方回合結束時】［每回合1次］我方1隻擁有「自由種」/「皇家騎士」特徵的數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“V仔兽”：费用3
//! 《阻挡者》《装甲解除》
//! 【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，双方的废弃区中每有1种颜色，此数码宝贝的DP+1000。此后，选择对方的1只数码宝贝，直到对方的回合结束为止，此数码宝贝的DP每有5000，被选中的数码宝贝DP-4000。
//! 【我方的回合结束时】[每回合1次]可以将我方1只拥有“自由”/“皇家骑士”特征的数码宝贝转换为活跃状态。
//! ※此卡不属于名称中包含“龙兽”的数码宝贝
//! 【组装-2：“V仔兽”】
//! inherited_effect (zh-Hans): 【我方的回合结束时】[每回合1次]可以将我方1只拥有“自由”/“皇家骑士”特征的数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7260.
use crate::card_query::catalog::ex13_020 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_020::*;
fn boost_then_reduce(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut colors = vec![];
    for id in ctx.game.trash(0).iter().chain(ctx.game.trash(1)) {
        if let Some(card) = ctx.registry.get(id) {
            for color in card.printed_colors() {
                if !colors.contains(color) {
                    colors.push(*color)
                }
            }
        }
    }
    let amount = colors.len() as i32 * 1000;
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me.clone(),
            delta: amount,
            duration: until_their_turn_end(ctx),
        }],
        move |ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(unit) = std::num::NonZero::new(5000_i32) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::modify_dp_amount(
                target,
                ctx.dp(&me).divided_by(unit).times(-4000),
                until_their_turn_end(ctx),
            ))
        },
    ))
}
fn unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let ids = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|c| query::FREE.matches(&c) || query::KNIGHT.matches(&c))
        })
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(ids, 1, 1, &UNSUSPEND)?
                .into_iter()
                .map(|iid| Op::Unsuspend { iid })
                .collect(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static BOOST: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| boost_then_reduce(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-020",
    name: "マグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Armor,
    attribute: Attribute::Free,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ブイモン"),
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
                "＜Blocker＞ ＜Armor Purge＞",
                "≪ブロッカー≫≪アーマー解除≫",
                "《格擋》《解除裝甲》",
                "《阻挡者》《装甲解除》",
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] This Digimon gets +1000 DP until your opponent's turn ends for each color in trashes. Then, to 1 of your opponent's Digimon, give -4000 DP until their turn ends for every 5000 DP this Digimon has.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、トラッシュの色1色ごとに、このデジモンをDP+1000。その後、相手のターン終了まで、相手のデジモン1体をこのデジモンのDP5000ごとに、DP-4000。",
                "【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，廢卡區的卡片每有1種顏色，此數碼寶貝的DP值+1000。之後，在對方回合結束前，此數碼寶貝的DP值每有5000，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，双方的废弃区中每有1种颜色，此数码宝贝的DP+1000。此后，选择对方的1只数码宝贝，直到对方的回合结束为止，此数码宝贝的DP每有5000，被选中的数码宝贝DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your [Free] or [Royal Knight] trait Digimon may unsuspend.",
                "【自分のターン終了時】[ターン1回]特徴「フリー」/「ロイヤルナイツ」を持つ自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻擁有「自由種」/「皇家騎士」特徵的數碼寶貝可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方1只拥有“自由”/“皇家骑士”特征的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon with the [Free] or [Royal Knight] trait may unsuspend.",
                "【自分のターン終了時】[ターン1回]特徴「フリー」/「ロイヤルナイツ」を持つ自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻擁有「自由種」/「皇家騎士」特徵的數碼寶貝可置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方1只拥有“自由”/“皇家骑士”特征的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        BOOST.at(When::OnPlay),
        BOOST.at(When::WhenDigivolving),
        BOOST.at(When::WhenAttacking),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: unsuspend,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: unsuspend,
            },
        ),
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
    assembly: Some(AssemblyReq {
        discount: 2,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 1,
            is: |c| query::VEEMON.matches(&c),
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
        ..body("T540-020-SOURCE", "ブイモン", 3)
    };
    static HOST: CardDef = body("T540-020-HOST", "Host", 5);
    static RED: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-020-RED", "Red", 3)
    };
    static BLUE_WHITE: CardDef = CardDef {
        colors: &[Color::Blue, Color::White],
        ..body("T540-020-BW", "Blue white", 3)
    };
    static ALL: CardDef = CardDef {
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        ..body("T540-020-ALL", "All", 3)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(20000),
        ..body("T540-020-ENEMY", "Enemy", 6)
    };
    static FREE: CardDef = CardDef {
        attribute: Attribute::Free,
        ..body("T540-020-FREE", "Free", 3)
    };
    static KNIGHT: CardDef = CardDef {
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..body("T540-020-KNIGHT", "Knight", 3)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-020-DRIVER",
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
                        .all_digimons(Filter::opponent_digimon())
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
    #[test]
    fn real_special_evolution_counts_distinct_colors_in_both_trashes_then_reads_the_boosted_dp_once()
     {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &RED,
            &BLUE_WHITE,
            &ALL,
            &ENEMY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for count in [0, 1, 3, 7] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                if count > 0 {
                    game.players[seat].trash = vec![RED.number.into(); 2];
                    game.players[1 - seat].trash = vec![
                        if count == 7 {
                            ALL.number
                        } else if count == 3 {
                            BLUE_WHITE.number
                        } else {
                            RED.number
                        }
                        .into(),
                    ];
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
                finish(&mut engine, &registry, step, true);
                let own_dp = 7000 + 1000 * count;
                assert_eq!(
                    crate::effective_dp(engine.committed(), &registry, 1),
                    own_dp
                );
                assert_eq!(
                    crate::effective_dp(engine.committed(), &registry, 20),
                    20000 - (own_dp / 5000) * 4000
                );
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
                    crate::effective_dp(engine.committed(), &registry, 1),
                    own_dp
                );
                assert_eq!(
                    crate::effective_dp(engine.committed(), &registry, 20),
                    20000 - (own_dp / 5000) * 4000
                );
            }
        }
    }
    #[test]
    fn actual_own_end_turn_can_unsuspend_a_free_attribute_or_royal_knight_in_either_source_role() {
        let registry = Registry::new(vec![&CARD, &HOST, &FREE, &KNIGHT, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for target in [&FREE, &KNIGHT, &HOST] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                },
                            )
                            .with_suspended(true),
                            Instance::new(2, vec![target.number.into()]).with_suspended(true),
                        ];
                        let mut engine = Engine::new(game, &registry);
                        let mut step = input(&mut engine, &registry, Ok(Action::Pass));
                        for _ in 0..64 {
                            if step != StepResult::AwaitDecision {
                                break;
                            }
                            let d = engine.decision().unwrap();
                            let a = if d.prompt.label.as_ref() == Some(UNSUSPEND.text()) {
                                if accept
                                    && matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon{options,..}if options.contains(&2))
                                {
                                    Answer::Iids(vec![2])
                                } else {
                                    Answer::Optional(None)
                                }
                            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                                Answer::Number(if accept { 0 } else { options.len() as i32 })
                            } else {
                                crate::card_test_choices::first_complete_selection(&d.kind)
                            };
                            step = answer(&mut engine, &registry, a);
                        }
                        assert_eq!(step, StepResult::Idle);
                        assert_eq!(
                            engine.committed().players[seat].battle[1].suspended,
                            !(accept && target.number != HOST.number)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn armor_purge_can_pay_a_real_deletion_and_its_decline_leaves_no_digimon() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut game = setup(1 - seat);
                game.players[seat].battle = vec![Instance::new(
                    1,
                    vec![SOURCE.number.into(), CARD.number.into()],
                )];
                game.players[1 - seat].battle = vec![Instance::new(9, vec![DRIVER.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut engine, &registry, step, accept);
                assert_eq!(!engine.committed().players[seat].battle.is_empty(), accept);
                if accept {
                    assert_eq!(
                        engine.committed().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(SOURCE.number)
                    );
                }
                assert!(
                    engine.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == CARD.number)
                );
            }
        }
    }
    #[test]
    fn real_block_can_protect_security_and_the_named_assembly_pays_its_two_discount() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![1])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(engine.committed().players[seat].security.len(), 5);
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash = vec![SOURCE.number.into()];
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
            assert_eq!(engine.committed().memory, if seat == 0 { 5 } else { -5 });
            assert_eq!(engine.committed().players[seat].battle[0].stack().len(), 2);
        }
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
