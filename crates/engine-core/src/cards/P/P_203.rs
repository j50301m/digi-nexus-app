//! P-203 Justimon: Accel Arm / ジャスティモン：アクセルアーム — digimon; black.
//! Lv: 6; DP: 12000; play cost: 12; form: Mega; attribute: Vaccine.
//! Traits: サイボーグ型.
//! Digivolve: [{"colors": ["black"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Justimon: Blitz Arm]/[Justimon: Critical Arm]: Cost 1[Digivolve] Lv.5 w/[Cyberdramon] in name: Cost 3
//! effect (en): [On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, by trashing 1 Option card in the battle area, this Digimon gains ＜Piercing＞ and ＜Security A. +1＞ for the turn.[All Turns] [Once Per Turn] When Option cards in the battle area are trashed, 1 of your opponent's Digimon can't digivolve or attack players until their turn ends.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ジャスティモン：ブリッツアーム」/「ジャスティモン：クリティカルアーム」:コスト1〔進化〕名称に「サイバードラモン」を含むLv.5:コスト3
//! effect (ja): 【登場時】【進化時】【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。その後、バトルエリアのオプションカード1枚を破棄することで、ターン終了まで、このデジモンは≪貫通≫と≪Sアタック+1≫を得る。【お互いのターン】[ターンに1回]バトルエリアのオプションカードが破棄されたとき、相手のターン終了まで、相手のデジモン1体は進化できず、プレイヤーにアタックできない。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「裁決獸：閃電臂」/「裁決獸：致命臂」:消耗值1〔進化〕名稱包含「電子龍獸」Lv.5:消耗值3【登場時】【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。之後，廢除1張戰鬥區的行動卡，在回合結束前，此數碼寶貝獲得《貫通》和《S攻擊+1》。【雙方回合】［每回合1次］戰鬥區的行動卡被廢除時，在對方回合結束前，對方1隻數碼寶貝無法進化、無法攻擊玩家。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“正义兽：电击武装”/“正义兽：临界武装”：费用1
//! effect (zh-Hans): 〔进化〕名称中包含“电子龙兽”的Lv.5：费用3
//! effect (zh-Hans): 【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。此后，可丢弃战斗区中的1张选项卡牌，直到回合结束为止，此数码宝贝获得《贯通》和《安防攻击+1》效果。
//! effect (zh-Hans): 【双方的回合】[每回合1次]当战斗区中的选项卡牌被丢弃时，直到对方的回合结束为止，对方的1只数码宝贝无法进化，且无法攻击玩家。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q5197, Q5198.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_203::*;

fn options(ctx: &Ctx) -> Vec<Iid> {
    (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.printed_card_type() == CardType::Option)
        })
        .map(|i| i.iid())
        .collect()
}
static GAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: options,
        prompt: &OPTION,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
            Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            },
        ]))
    }),
});
static STRIP: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEGENERATE)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 1 })
            .collect())
    },
    next: &GAIN,
};
fn lock(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::Digivolve,
            duration: until_their_turn_end(ctx),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::AttackPlayers,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "P-203",
    name: "ジャスティモン：アクセルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジャスティモン：ブリッツアーム"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジャスティモン：クリティカルアーム"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("サイバードラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, by trashing 1 Option card in the battle area, this Digimon gains ＜Piercing＞ and ＜Security A. +1＞ for the turn.",
                "【登場時】【進化時】【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。その後、バトルエリアのオプションカード1枚を破棄することで、ターン終了まで、このデジモンは≪貫通≫と≪Sアタック+1≫を得る。",
                "【登場時】【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。之後，廢除1張戰鬥區的行動卡，在回合結束前，此數碼寶貝獲得《貫通》和《S攻擊+1》。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。此后，可丢弃战斗区中的1张选项卡牌，直到回合结束为止，此数码宝贝获得《贯通》和《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Option cards in the battle area are trashed, 1 of your opponent's Digimon can't digivolve or attack players until their turn ends.",
                "【お互いのターン】[ターンに1回]バトルエリアのオプションカードが破棄されたとき、相手のターン終了まで、相手のデジモン1体は進化できず、プレイヤーにアタックできない。",
                "【雙方回合】［每回合1次］戰鬥區的行動卡被廢除時，在對方回合結束前，對方1隻數碼寶貝無法進化、無法攻擊玩家。",
                "【双方的回合】[每回合1次]当战斗区中的选项卡牌被丢弃时，直到对方的回合结束为止，对方的1只数码宝贝无法进化，且无法攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &STRIP,
            },
        ),
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn opponent_option_is_a_payable_cost_and_produces_lock() {
        let (mut g, r) = setup();
        g.players[1].battle[0] =
            Instance::new(10, vec![TARGET.number.into(), SECOND.number.into()]);
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT19-092".into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            false,
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Piercing));
        assert!(crate::has_keyword(
            e.game(),
            &r,
            1,
            Property::SecurityAttack(1)
        ));
        assert!(crate::restriction_active(
            e.game(),
            &r,
            10,
            Restriction::Digivolve
        ));
    }
    #[test]
    fn declining_option_cost_keeps_option_and_withholds_keywords() {
        let (mut g, r) = setup();
        g.players[1].battle[0] =
            Instance::new(10, vec![TARGET.number.into(), SECOND.number.into()]);
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT19-092".into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert!(!crate::has_keyword(e.game(), &r, 1, Property::Piercing));
        assert_eq!(
            e.game().players[1].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(TARGET.number)
        );
    }
    #[test]
    fn second_actual_option_trash_does_not_lock_again_and_player_attack_is_refused_at_both_seats() {
        static TRASH_OPTION: CardDef = CardDef {
            number: "T537-P203-TRASH-OPTION",
            name: "TrashOption",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(Outcome::Sequence(vec![Op::TrashOptionInBattle {
                            iid: ctx.game.test_reference(12),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for seat in [0, 1] {
            let (mut game, _) = setup();
            let mut cards = crate::cards::all_cards();
            cards.extend([&SOURCE, &TARGET, &SECOND, &TRASH_OPTION]);
            let registry = Registry::new(cards);
            game.players[0].battle[0].suspended = true;
            game.players[0]
                .battle
                .push(Instance::new(2, vec![TRASH_OPTION.number.into()]));
            game.players[1].battle = vec![
                Instance::new(10, vec![TARGET.number.into(), SECOND.number.into()]),
                Instance::new(11, vec!["BT19-092".into()]).with_effect_placement(),
                Instance::new(12, vec!["BT19-092".into()]).with_effect_placement(),
                Instance::new(13, vec![TARGET.number.into()]),
            ];
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 1;
                game.memory = -10;
            }
            let mut engine = Engine::new(game, &registry);
            act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::Digivolve
            ));
            assert!(crate::restriction_active(
                engine.game(),
                &registry,
                10,
                Restriction::AttackPlayers
            ));
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11)
            );
            assert!(!matches!(
                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 2 })),
                StepResult::Failed(_)
            ));
            assert!(
                engine.decision().is_none(),
                "used main-2 must not offer another target"
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 12)
            );
            assert_eq!(
                engine.game().players[1 - seat]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == "BT19-092")
                    .count(),
                2
            );
            assert!(!crate::restriction_active(
                engine.game(),
                &registry,
                13,
                Restriction::AttackPlayers
            ));
            assert!(!crate::restriction_active(
                engine.game(),
                &registry,
                13,
                Restriction::Digivolve
            ));
            act(&mut engine, &registry, Action::Pass, true);
            let legal = crate::legal_actions(engine.game(), &registry).unwrap();
            assert!(!legal.contains(&Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }));
            assert!(legal.contains(&Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1)
            }));
            assert!(legal.contains(&Action::Attack {
                attacker: 13,
                target: crate::AttackTargetData::Player
            }));
        }
    }
    #[test]
    fn special_arm_routes_require_exact_name_and_pay_one_at_both_seats() {
        const ARM: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P203-BLITZ",
                name: "ジャスティモン：ブリッツアーム",
                ..ARM
            },
            CardDef {
                number: "T537-P203-CRITICAL",
                name: "ジャスティモン：クリティカルアーム",
                ..ARM
            },
            CardDef {
                number: "T537-P203-NEAR-BLITZ",
                name: "ジャスティモン：ブリッツアームX抗体",
                ..ARM
            },
            CardDef {
                number: "T537-P203-NEAR-CRITICAL",
                name: "ジャスティモン：クリティカルアームX抗体",
                ..ARM
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle[0] = Instance::new(1, vec![source.number.into()]);
                game.players[1].battle.clear();
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    crate::legal_actions(&game, &registry)
                        .unwrap()
                        .contains(&action),
                    qualifies
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(engine.game().memory, if seat == 0 { 9 } else { -9 });
                    assert_eq!(
                        engine.game().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
    #[test]
    fn special_cyberdramon_route_requires_name_and_level_and_pays_three_at_both_seats() {
        const CYBER: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P203-CYBER",
                name: "サイバードラモンX抗体",
                ..CYBER
            },
            CardDef {
                number: "T537-P203-UNRELATED",
                name: "Route",
                ..CYBER
            },
            CardDef {
                number: "T537-P203-WRONG-LEVEL",
                name: "サイバードラモンX抗体",
                level: CardNumber::new(4),
                ..CYBER
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle[0] = Instance::new(1, vec![source.number.into()]);
                game.players[1].battle.clear();
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    crate::legal_actions(&game, &registry)
                        .unwrap()
                        .contains(&action),
                    qualifies
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(engine.game().memory, if seat == 0 { 7 } else { -7 });
                    assert_eq!(
                        engine.game().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
}
