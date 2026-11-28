//! EX13-014 Jesmon / ジエスモン — digimon; red / white; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Data; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["red"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Huckmon] in text: Cost 3
//! [When Digivolving] [When Attacking] [Once Per Turn] You may use 1 use cost 5 or lower [Huckmon] text Option card from your hand or this Digimon's digivolution cards without paying the cost.[All Turns] [Once Per Turn] When any of your Digimon are played, you may delete 1 of your opponent's lowest DP Digimon. Then, if you don't have [Atho, René & Por], you may play 1 [Atho, René & Por] Token. (Digimon/White/6000 DP/＜Reboot＞ ＜Blocker＞ ＜Decoy(Red)/(Black)＞)
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Huckmon] in text
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ハックモン」の記述があるLv.5:コスト3
//! 【進化時】【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、「ハックモン」の記述がある使用コスト5以下のオプションカード1枚をコストを支払わず使用できる。【お互いのターン】[ターン1回]自分のデジモンが登場したとき、最もDPの低い相手のデジモン1体を消滅できる。その後、自分の「アト＆ルネ＆ポル」がいないなら、「アト＆ルネ＆ポル」（デジモン・白・DP6000・≪再起動≫≪ブロッカー≫≪デコイ《赤》/《黒》≫）トークン1体を登場できる。
//! [特殊登場] アセンブリ-5:「ハックモン」の記述がある、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「哈克獸」Lv.5:消耗值3【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張有記載「哈克獸」使用消耗值5以下的行動卡不需耗費消耗值即可使用。【雙方回合】［每回合1次］我方數碼寶貝登場時，可以消滅對方1隻DP值最低的數碼寶貝。之後，若場上不存在我方的「阿多＆勒內＆波爾」，1隻「阿多＆勒內＆波爾」（數碼寶貝・白・DP6000・《再起動》《格擋》《誘餌《紅》/《黑》》）的指示物可以登場。集結-5:有記載「哈克獸」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“哈克兽”的Lv.5：费用3
//! 【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用使用1张记述有“哈克兽”且费用不高于5的选项卡牌。
//! 【双方的回合】[每回合1次]当我方的数码宝贝登场时，可以消灭对方1只DP最低的数码宝贝。此后，若我方的场上不存在“阿多&勒内&波尔”，则可以登场1只“阿多&勒内&波尔”（数码宝贝·白色·DP6000·《重启》《阻挡者》《诱饵<红色>/<黑色>》）的替代卡。
//! 【组装-5：记述有“哈克兽”，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7241, Q7242, Q7243, Q7244, Q7245, Q7246.
use crate::card_query::catalog::ex13_014 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_014::*;
fn option_matches(card: LiveCard<'_>) -> bool {
    card.is_option_card()
        && card.printed_use_cost().matches(|n| n <= 5)
        && query::HUCKMON.matches(&card)
}
fn free_option_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    common::gated_free_option_use(
        ctx,
        common::FreeOptionSources::HandOrUnderSelf,
        &mut ops,
        option_matches,
        &USE,
        &OPTION,
    )?;
    Ok(ops_or_nothing(ops))
}
fn token(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::your_digimon()).iter().any(|iid| {
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| query::TOKEN.matches(&d))
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.pick_yesno_prompt(&TOKEN)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "EX13-AthoRenePorToken".into(),
        count: 1,
    }]))
}
fn delete_then_token(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(ids.iter().map(|iid| ctx.dp(iid)));
    let ids = ids
        .into_iter()
        .filter(|iid| ctx.dp(iid).equal_to(min))
        .collect();
    let ops = ctx
        .pick_from_iids_or_none_prompt(ids, 1, &DELETE)?
        .into_iter()
        .map(|iid| Op::Delete { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        token(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| token(ctx)))
    }
}
static USE_OPTION: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: free_option_use,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-014",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Huckmon),
            cost: 3,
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
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may use 1 use cost 5 or lower [Huckmon] text Option card from your hand or this Digimon's digivolution cards without paying the cost.",
                "【進化時】【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、「ハックモン」の記述がある使用コスト5以下のオプションカード1枚をコストを支払わず使用できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張有記載「哈克獸」使用消耗值5以下的行動卡不需耗費消耗值即可使用。",
                "【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用使用1张记述有“哈克兽”且费用不高于5的选项卡牌。",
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
                "[All Turns] [Once Per Turn] When any of your Digimon are played, you may delete 1 of your opponent's lowest DP Digimon. Then, if you don't have [Atho, René & Por], you may play 1 [Atho, René & Por] Token. (Digimon/White/6000 DP/＜Reboot＞ ＜Blocker＞ ＜Decoy(Red)/(Black)＞)",
                "【お互いのターン】[ターン1回]自分のデジモンが登場したとき、最もDPの低い相手のデジモン1体を消滅できる。その後、自分の「アト＆ルネ＆ポル」がいないなら、「アト＆ルネ＆ポル」（デジモン・白・DP6000・≪再起動≫≪ブロッカー≫≪デコイ《赤》/《黒》≫）トークン1体を登場できる。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場時，可以消滅對方1隻DP值最低的數碼寶貝。之後，若場上不存在我方的「阿多＆勒內＆波爾」，1隻「阿多＆勒內＆波爾」（數碼寶貝・白・DP6000・《再起動》《格擋》《誘餌《紅》/《黑》》）的指示物可以登場。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场时，可以消灭对方1只DP最低的数码宝贝。此后，若我方的场上不存在“阿多&勒内&波尔”，则可以登场1只“阿多&勒内&波尔”（数码宝贝·白色·DP6000·《重启》《阻挡者》《诱饵<红色>/<黑色>》）的替代卡。",
            ),
        },
    ],
    effects: &[
        USE_OPTION.at(When::WhenDigivolving),
        USE_OPTION.at(When::WhenAttacking),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event
                        .digimon_plays()
                        .any(|p| p.player == ctx.controller)
                })),
                run: |ctx| delete_then_token(ctx),
            },
        ),
    ],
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

    use crate::cards::card_ex13_athoreneportoken::CARD as TOKEN_CARD;
    static SOURCE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-014-SOURCE", "ハックモン", 5)
    };
    static PLAYED: CardDef = CardDef {
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..body("T540-014-PLAYED", "Played", 3)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(1000),
        ..body("T540-014-LOW", "Low", 3)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(2000),
        ..body("T540-014-HIGH", "High", 3)
    };
    static OPTION: CardDef = CardDef {
        number: "T540-014-OPTION",
        name: "ハックモン",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5),
        effects: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::Process(|ctx, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            }),
        })],
        ..CardDef::EMPTY
    };
    static TOO_BIG: CardDef = CardDef {
        number: "T540-014-TOO-BIG",
        name: "ハックモン",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T540-014-WRONG",
        name: "Other",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WRONG_COLOR: CardDef = CardDef {
        number: "T540-014-WRONG-COLOR",
        name: "ハックモン",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_uses_a_qualified_option_from_hand_or_own_under_and_keeps_the_other_copy_for_the_shared_attack_limit()
     {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &OPTION,
            &TOO_BIG,
            &WRONG,
            &WRONG_COLOR,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for under in [false, true] {
                for target in [&OPTION, &TOO_BIG, &WRONG, &WRONG_COLOR] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.memory = 8 * if seat == 0 { 1 } else { -1 };
                        game.players[seat].battle = vec![Instance::new(
                            1,
                            if under {
                                vec![
                                    target.number.into(),
                                    target.number.into(),
                                    SOURCE.number.into(),
                                ]
                            } else {
                                vec![SOURCE.number.into()]
                            },
                        )];
                        game.players[seat].hand = if under {
                            vec![CARD.number.into()]
                        } else {
                            vec![
                                CARD.number.into(),
                                target.number.into(),
                                target.number.into(),
                            ]
                        };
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
                        let applied = target.number == OPTION.number && accept;
                        assert_eq!(
                            engine.committed().players[seat]
                                .trash
                                .iter()
                                .filter(|c| *c == target.number)
                                .count(),
                            usize::from(applied)
                        );
                        assert_eq!(
                            engine.committed().memory,
                            (5 + i32::from(applied)) * if seat == 0 { 1 } else { -1 }
                        );
                        if applied {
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
                                engine.committed().players[seat]
                                    .trash
                                    .iter()
                                    .filter(|c| *c == target.number)
                                    .count(),
                                1
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn an_own_digimon_play_deletes_only_a_lowest_opponent_then_can_create_a_missing_token() {
        let registry = Registry::new(vec![&CARD, &PLAYED, &LOW, &HIGH, &TOKEN_CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for existing in [false, true] {
                for enemies in [false, true] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        if existing {
                            game.players[seat]
                                .battle
                                .push(Instance::new(2, vec![TOKEN_CARD.number.into()]));
                        }
                        if enemies {
                            game.players[1 - seat].battle = vec![
                                Instance::new(20, vec![HIGH.number.into()]),
                                Instance::new(21, vec![LOW.number.into()]),
                            ];
                        }
                        game.players[seat].hand = vec![PLAYED.number.into(); 2];
                        let mut engine = Engine::new(game, &registry);
                        for n in 0..2 {
                            let step = input(
                                &mut engine,
                                &registry,
                                Ok(Action::PlayFromHand {
                                    player: seat,
                                    idx: 0,
                                }),
                            );
                            finish(&mut engine, &registry, step, accept);
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .filter(|i| i
                                        .stack_top()
                                        .is_some_and(|c| c == TOKEN_CARD.number))
                                    .count(),
                                usize::from(existing || accept)
                            );
                            assert_eq!(
                                engine.committed().players[1 - seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 21),
                                enemies && !accept
                            );
                            assert_eq!(
                                engine.committed().players[1 - seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 20),
                                enemies
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (9 - n) * if seat == 0 { 1 } else { -1 }
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_assembly_inherits_the_white_play_listener_and_self_play_also_creates_its_token() {
        let egg = &crate::cards::card_ex13_009::CARD;
        let four = &crate::cards::card_ex13_011::CARD;
        let five = &crate::cards::card_ex13_012::CARD;
        let registry = Registry::new(vec![&CARD, egg, four, five, &TOKEN_CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash =
                vec![egg.number.into(), four.number.into(), five.number.into()];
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
            assert_eq!(
                engine.committed().memory,
                4 * if seat == 0 { 1 } else { -1 }
            );
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == TOKEN_CARD.number))
            );
            assert!(engine.committed().players[seat].trash.is_empty());
        }
    }
    static RETALIATOR: CardDef = CardDef {
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|Some(&m.iid)==ctx.self_iid.as_ref())),
                )),
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::opponent_digimon().min_dp(12000))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            },
        )],
        ..body("T540-014-RETALIATOR", "Retaliator", 3)
    };
    #[test]
    fn token_then_still_resolves_after_the_source_leaves_during_the_initial_deletion() {
        let registry = Registry::new(vec![&CARD, &PLAYED, &RETALIATOR, &TOKEN_CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![RETALIATOR.number.into()])];
            game.players[seat].hand = vec![PLAYED.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(
                !engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert!(
                engine.committed().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == TOKEN_CARD.number))
            );
        }
    }
    #[test]
    fn attack_cannot_borrow_an_option_from_another_own_digimons_sources() {
        let registry = Registry::new(vec![&CARD, &PLAYED, &OPTION, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![OPTION.number.into(), PLAYED.number.into()]),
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
            finish(&mut engine, &registry, step, true);
            assert!(
                !engine.committed().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == OPTION.number)
            );
            assert_eq!(engine.committed().players[seat].battle[1].stack().len(), 2);
            assert_eq!(engine.committed().memory, if seat == 0 { 10 } else { -10 });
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
