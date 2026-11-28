//! EX13-058 Knightmon / ナイトモン — digimon; black; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Data; Traits: 戦士型.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Knightmon] in text: Cost 3
//! [When Attacking] [On Deletion] You may play or use 1 card with [Knightmon] in its text and a play or use cost of 4 or less from your hand without paying the cost.[Opponent's Turn] All of your Digimon with [Knightmon] in their texts gain ＜Reboot＞ and ＜Blocker＞.
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your Digimon with [Knightmon] in their texts are played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ナイトモン」の記述があるLv.4:コスト3
//! 【アタック時】【消滅時】自分の手札から、「ナイトモン」の記述がある登場/使用コスト4以下のカード1枚をコストを支払わず登場/使用できる。【相手のターン】「ナイトモン」の記述がある自分のデジモン全ては≪再起動≫と≪ブロッカー≫を得る。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「ナイトモン」の記述がある自分のデジモンが登場したとき、相手のデジモン1体を≪退化1≫。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「騎士獸」Lv.4:消耗值3【攻擊時】【消滅時】從我方手牌中，1張有記載「騎士獸」登場/使用消耗值4以下的卡片不需耗費消耗值即可登場/使用。【對方回合】我方有記載「騎士獸」的數碼寶貝全體獲得《再起動》和《格擋》。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方有記載「騎士獸」的數碼寶貝登場時，將對方1隻數碼寶貝《退化1》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“骑士兽”的Lv.4：费用3
//! 【攻击时】【消灭时】可以从我方的手牌中，不支付费用登场/使用1张记述有“骑士兽”且登场费用/费用不高于4的卡牌。
//! 【对方的回合】我方所有记述有“骑士兽”的数码宝贝获得《重启》和《阻挡者》效果。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方记述有“骑士兽”的数码宝贝登场时，将对方的1只数码宝贝《退化1》。
//! security_effect (zh-Hans): none
//! Q&A: Q7389.
use crate::card_query::catalog::ex13_058 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_058::*;

fn hand_card(c: LiveCard<'_>) -> bool {
    if !query::PLAY.matches(&c) {
        return false;
    }
    match common::PlayUsePermission::PlayOrUse.action_for(c) {
        Some(common::PlayUseAction::Use) => c.printed_use_cost().matches(|n| n <= 4),
        Some(common::PlayUseAction::Play) => c.is_play_cost_at_most(4),
        None => false,
    }
}
fn play_or_use(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    common::play_or_use_free(
        ctx,
        &mut ops,
        common::PlayUsePermission::PlayOrUse,
        hand_card,
        &PLAY,
    )?;
    Ok(ops_or_nothing(ops))
}
static PLAY_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| play_or_use(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-058",
    name: "ナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::WARRIOR],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            in_text: Some(TextToken::Knightmon),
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
                "[When Attacking] [On Deletion]",
                "【アタック時】【消滅時】",
                "【攻擊時】【消滅時】",
                "【攻击时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Attacking] [On Deletion] You may play or use 1 card with [Knightmon] in its text and a play or use cost of 4 or less from your hand without paying the cost.",
                "【アタック時】【消滅時】自分の手札から、「ナイトモン」の記述がある登場/使用コスト4以下のカード1枚をコストを支払わず登場/使用できる。",
                "【攻擊時】【消滅時】從我方手牌中，1張有記載「騎士獸」登場/使用消耗值4以下的卡片不需耗費消耗值即可登場/使用。",
                "【攻击时】【消灭时】可以从我方的手牌中，不支付费用登场/使用1张记述有“骑士兽”且登场费用/费用不高于4的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] All of your Digimon with [Knightmon] in their texts gain ＜Reboot＞ and ＜Blocker＞.",
                "【相手のターン】「ナイトモン」の記述がある自分のデジモン全ては≪再起動≫と≪ブロッカー≫を得る。",
                "【對方回合】我方有記載「騎士獸」的數碼寶貝全體獲得《再起動》和《格擋》。",
                "【对方的回合】我方所有记述有“骑士兽”的数码宝贝获得《重启》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Knightmon] in their texts are played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]「ナイトモン」の記述がある自分のデジモンが登場したとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方有記載「騎士獸」的數碼寶貝登場時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方记述有“骑士兽”的数码宝贝登场时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        PLAY_BOX.at(When::WhenAttacking),
        PLAY_BOX.at(When::OnDeletion),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.digimon_plays().any(|p| {
                        p.player == ctx.controller
                            && p.facts
                                .as_ref()
                                .is_some_and(|f| query::PLAYED.matches_event(f))
                    })
                })),
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEGI)?
                            .into_iter()
                            .map(|iid| Op::DeDigivolve { iid, max: 1 })
                            .collect(),
                    ))
                },
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|d| d.is_digimon() && query::AURA.matches(d)),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Reboot),
                Modifier::Keyword(Property::Blocker),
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

    const GAIN: EffectBox = EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        },
    };
    const CHILD: CardDef = CardDef {
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        effects: &[GAIN.at(When::OnPlay)],
        ..body("T541-058-CHILD", "ダークナイトモン", 3)
    };
    static CHILD_TAMER: CardDef = CardDef {
        number: "T541-058-CHILD-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..CHILD
    };
    static TOO_HIGH: CardDef = CardDef {
        number: "T541-058-TOO-HIGH",
        play_cost: CardNumber::new(5),
        ..CHILD
    };
    static COSTLESS: CardDef = CardDef {
        number: "T541-058-COSTLESS",
        play_cost: CardNumber::ABSENT,
        ..CHILD
    };
    static WRONG: CardDef = CardDef {
        number: "T541-058-WRONG",
        name: "Other",
        ..CHILD
    };
    const OPTION: CardDef = CardDef {
        number: "T541-058-OPTION",
        name: "ナイトモンの試験",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static OPTION_HIGH: CardDef = CardDef {
        number: "T541-058-OPTION-HIGH",
        play_cost: CardNumber::new(5),
        ..OPTION
    };
    static OPTION_RED: CardDef = CardDef {
        number: "T541-058-OPTION-RED",
        colors: &[Color::Red],
        ..OPTION
    };
    static DUAL_LOW: CardDef = CardDef {
        number: "T541-058-DUAL-LOW",
        play_cost: CardNumber::new(7),
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "ナイトモンの試験",
            colors: &[Color::Black],
            use_cost: CardNumber::new(3),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            })],
        }),
        ..CHILD
    };
    static DUAL_HIGH: CardDef = CardDef {
        number: "T541-058-DUAL-HIGH",
        play_cost: CardNumber::new(3),
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "ナイトモンの試験",
            colors: &[Color::Black],
            use_cost: CardNumber::new(7),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            })],
        }),
        ..CHILD
    };
    static SUPPORT: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-058-SUPPORT", "Support", 6)
    };
    static DELETE: CardDef = CardDef {
        number: "T541-058-DELETE",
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
                        ctx.all_digimons(Filter::your_digimon().min_level(5).max_level(5))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_attack_or_deletion_can_play_digimon_tamer_or_use_only_an_eligible_costed_color_legal_option()
     {
        for (candidate, eligible, play) in [
            (&CHILD, true, true),
            (&CHILD_TAMER, true, true),
            (&OPTION, true, false),
            (&OPTION_HIGH, false, false),
            (&OPTION_RED, false, false),
            (&TOO_HIGH, false, true),
            (&COSTLESS, false, true),
            (&WRONG, false, true),
            (&DUAL_LOW, true, false),
            (&DUAL_HIGH, false, false),
        ] {
            let registry = Registry::new(vec![&CARD, &SUPPORT, &DELETE, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for deletion in [false, true] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.memory = if seat == 0 { 6 } else { -6 };
                        game.players[seat].battle = vec![
                            Instance::new(1, vec![SUPPORT.number.into()]),
                            Instance::new(2, vec![CARD.number.into()]),
                            Instance::new(9, vec![DELETE.number.into()]),
                        ];
                        game.players[seat].hand = vec![candidate.number.into()];
                        let mut engine = Engine::new(game, &registry);
                        let action = if deletion {
                            Action::ActivateMain { iid: 9 }
                        } else {
                            Action::Attack {
                                attacker: 2,
                                target: crate::AttackTargetData::Player,
                            }
                        };
                        let step = input(&mut engine, &registry, Ok(action));
                        finish(&mut engine, &registry, step, accept);
                        let acted = eligible && accept;
                        assert_eq!(
                            engine.committed().players[seat].hand.len(),
                            usize::from(!acted)
                        );
                        assert_eq!(
                            engine.committed().players[seat].battle.len(),
                            3 - usize::from(deletion) + usize::from(acted && play),
                            "seat{seat} deletion{deletion} candidate{} accept{accept}",
                            candidate.number
                        );
                        assert_eq!(
                            crate::memory_from(engine.committed(), seat),
                            6 + 2 * i32::from(acted)
                        );
                        assert_eq!(
                            engine.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c == candidate.number),
                            acted && !play
                        );
                    }
                }
            }
        }
    }
    static BLUE_KNIGHT: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-058-BLUE-KNIGHT", "ナイトモン", 4)
    };
    #[test]
    fn real_text_special_evolution_accepts_blue_and_the_aura_is_only_during_the_opponents_turn() {
        let registry = Registry::new(vec![
            &CARD,
            &BLUE_KNIGHT,
            &CHILD,
            &CHILD_TAMER,
            &WRONG,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![BLUE_KNIGHT.number.into()]),
                Instance::new(2, vec![CHILD.number.into()]),
                Instance::new(3, vec![WRONG.number.into()]),
                Instance::new(4, vec![CHILD_TAMER.number.into()]),
            ];
            game.players[seat].hand = vec![CARD.number.into()];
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
            assert_eq!(crate::memory_from(engine.committed(), seat), 7);
            for iid in [1, 2] {
                assert!(!crate::has_keyword(
                    engine.committed(),
                    &registry,
                    iid,
                    Property::Blocker
                ));
            }
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            for iid in [1, 2] {
                assert!(crate::has_keyword(
                    engine.committed(),
                    &registry,
                    iid,
                    Property::Blocker
                ));
                assert!(crate::has_keyword(
                    engine.committed(),
                    &registry,
                    iid,
                    Property::Reboot
                ));
            }
            for iid in [3, 4] {
                assert!(!crate::has_keyword(
                    engine.committed(),
                    &registry,
                    iid,
                    Property::Blocker
                ));
            }
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            assert!(!crate::has_keyword(
                engine.committed(),
                &registry,
                2,
                Property::Blocker
            ));
        }
    }
    static UNDER: CardDef = CardDef {
        ..body("T541-058-UNDER", "Under", 3)
    };
    static MID: CardDef = CardDef {
        ..body("T541-058-MID", "Mid", 4)
    };
    static HIGH: CardDef = CardDef {
        ..body("T541-058-HIGH", "High", 5)
    };
    const PLAYED: CardDef = CardDef {
        play_cost: CardNumber::new(0),
        ..body("T541-058-PLAYED", "ダークナイトモン", 3)
    };
    static PLAYED_WRONG: CardDef = CardDef {
        number: "T541-058-PLAYED-WRONG",
        name: "Other",
        ..PLAYED
    };
    static PLAYED_TAMER: CardDef = CardDef {
        number: "T541-058-PLAYED-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..PLAYED
    };
    #[test]
    fn inherited_real_qualifying_own_digimon_play_dedigivolves_once_but_tamers_other_cards_and_opponent_plays_do_not()
     {
        for candidate in [&PLAYED, &PLAYED_WRONG, &PLAYED_TAMER] {
            let registry = Registry::new(vec![
                &CARD, &SUPPORT, &UNDER, &MID, &HIGH, candidate, &FILL, &SEC,
            ]);
            for seat in 0..2 {
                for own in [false, true] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut game = setup(actor);
                    game.players[seat].battle = vec![Instance::new(
                        1,
                        vec![CARD.number.into(), SUPPORT.number.into()],
                    )];
                    game.players[1 - seat].battle = vec![Instance::new(
                        20,
                        vec![UNDER.number.into(), MID.number.into(), HIGH.number.into()],
                    )];
                    game.players[actor].hand = vec![candidate.number.into(); 2];
                    let mut engine = Engine::new(game, &registry);
                    for _ in 0..2 {
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::PlayFromHand {
                                player: actor,
                                idx: 0,
                            }),
                        );
                        finish(&mut engine, &registry, step, true);
                        let expected = if own && candidate.number == PLAYED.number {
                            MID.number
                        } else {
                            HIGH.number
                        };
                        assert_eq!(
                            engine.committed().players[1 - seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 20)
                                .unwrap()
                                .stack_top()
                                .map(String::as_str),
                            Some(expected)
                        );
                    }
                }
            }
        }
    }
    static PLAY_LATE: CardDef = CardDef {
        number: "T541-058-PLAY-LATE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: 1 - ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RETURN: CardDef = CardDef {
        number: "T541-058-RETURN",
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
                        ctx.all_digimons(Filter::opponent_digimon().min_level(5).max_level(5))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::ReturnToHand { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn late_formal_gladimon_free_play_gains_the_aura_and_loses_it_as_soon_as_knightmon_leaves() {
        let gladi = &crate::cards::card_ex13_052::CARD;
        let registry = Registry::new(vec![
            &CARD,
            gladi,
            &SUPPORT,
            &PLAYED_WRONG,
            &PLAY_LATE,
            &RETURN,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(3, vec![PLAYED_WRONG.number.into()]),
            ];
            game.players[seat].hand = vec![gladi.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(9, vec![PLAY_LATE.number.into()]),
                Instance::new(8, vec![RETURN.number.into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            let iid = engine.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(gladi.number))
                .unwrap()
                .iid;
            assert!(crate::has_keyword(
                engine.committed(),
                &registry,
                iid,
                Property::Blocker
            ));
            assert!(crate::has_keyword(
                engine.committed(),
                &registry,
                iid,
                Property::Reboot
            ));
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 8 }));
            finish(&mut engine, &registry, step, false);
            assert!(
                !engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert!(!crate::has_keyword(
                engine.committed(),
                &registry,
                iid,
                Property::Blocker
            ));
            assert!(!crate::has_keyword(
                engine.committed(),
                &registry,
                iid,
                Property::Reboot
            ));
        }
    }
}
