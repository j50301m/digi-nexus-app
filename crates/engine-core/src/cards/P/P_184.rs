//! P-184 Dorugoramon / ドルゴラモン — digimon; black,purple.
//! Lv: 6; DP: 12000; play cost: 12; form: Mega; attribute: Data.
//! Traits: 獣竜型/X抗体/SoC.
//! Digivolve: [{"colors": ["black", "purple"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[DoruGreymon] in name or w/[SoC] trait: Cost 3
//! effect (en): ＜Collision＞ ＜Security A. +1＞[When Digivolving] This Digimon gets +3000 DP until your opponent's turn ends. Then, if [Kosuke Kisakata] is in this Digimon's digivolution cards, all of your Digimon with the [SoC] trait unsuspend.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「ドルグレモン」を含むLv.5/特徴に「SoC」を持つLv.5:コスト3
//! effect (ja): ≪衝突≫≪Sアタック+1≫【進化時】相手のターン終了まで、このデジモンをDP+3000。その後、このデジモンの進化元に「象潟講介」があるなら、特徴に「SoC」を持つ自分のデジモン全てをアクティブにする。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「多路龍獸」Lv.5/擁有「SoC」特徵Lv.5:消耗值3《衝突》《S攻擊+1》【進化時】在對方回合結束前，此數碼寶貝的DP值+3000。之後，若此數碼寶貝的進化元中有「象潟講介」，將我方擁有「SoC」特徵的數碼寶貝全數置為活動狀態。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“多路暴龙兽”的Lv.5/拥有“SoC”特征的Lv.5：费用3
//! effect (zh-Hans): 《冲突》《安防攻击+1》
//! effect (zh-Hans): 【进化时】直到对方的回合结束为止，此数码宝贝的DP+3000。此后，若此数码宝贝的进化源中存在“象泻讲介”，则将我方所有拥有“SoC”特征的数码宝贝转换为活跃状态。
//! effect (zh-Hans): ※此卡不属于名称中包含“龙兽”的数码宝贝
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none

use crate::card_query::catalog::p_184 as query;
use crate::cards::prelude::*;

fn evolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: until_their_turn_end(ctx),
        }],
        move |ctx, _| {
            if !ctx.game.instance(&me).is_some_and(|i| {
                i.under_cards(ctx.registry)
                    .any(|(_, d)| query::KOSUKE.matches(&d))
            }) {
                return Ok(Outcome::Nothing);
            };
            let targets = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| query::SOC.matches(&d))
                })
                .collect();
            Ok(ops_or_nothing(
                Simultaneous::Unsuspend { targets }.into_ops(),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-184",
    name: "ドルゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[
        TypeTrait::BEAST_DRAGON,
        TypeTrait::X_ANTIBODY,
        TypeTrait::SOC,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("ドルグレモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["SoC"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Collision, Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Collision＞ ＜Security A. +1＞",
                "≪衝突≫≪Sアタック+1≫",
                "《衝突》《S攻擊+1》",
                "《冲突》《安防攻击+1》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon gets +3000 DP until your opponent's turn ends. Then, if [Kosuke Kisakata] is in this Digimon's digivolution cards, all of your Digimon with the [SoC] trait unsuspend.",
                "【進化時】相手のターン終了まで、このデジモンをDP+3000。その後、このデジモンの進化元に「象潟講介」があるなら、特徴に「SoC」を持つ自分のデジモン全てをアクティブにする。",
                "【進化時】在對方回合結束前，此數碼寶貝的DP值+3000。之後，若此數碼寶貝的進化元中有「象潟講介」，將我方擁有「SoC」特徵的數碼寶貝全數置為活動狀態。",
                "【进化时】直到对方的回合结束为止，此数码宝贝的DP+3000。此后，若此数码宝贝的进化源中存在“象泻讲介”，则将我方所有拥有“SoC”特征的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| evolve(ctx),
        },
    )],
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
    fn named_under_card_unsuspends_only_soc_digimon_after_dp_boost() {
        for named in [false, true] {
            let (mut g, r) = setup();
            let under = if named { "BT16-087" } else { TAMER.number };
            g.players[0].battle[0] =
                Instance::new(1, vec![under.into(), SOURCE.number.into()]).with_suspended(true);
            g.players[0]
                .battle
                .push(Instance::new(2, vec![TARGET.number.into()]).with_suspended(true));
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
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 15000);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Collision));
            assert!(crate::has_keyword(
                e.game(),
                &r,
                1,
                Property::SecurityAttack(1)
            ));
            assert!(!crate::has_keyword(e.game(), &r, 2, Property::Collision));
            assert_eq!(e.game().players[0].battle[0].suspended, !named);
            assert!(e.game().players[0].battle[1].suspended);
        }
    }
    #[test]
    fn special_name_and_soc_routes_require_level_five_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P184-ROUTE-named",
                name: "ドルグレモンX抗体",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P184-ROUTE-trait",
                name: "Route",
                traits: &[TypeTrait::SOC],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P184-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P184-ROUTE-wrong-level",
                name: "ドルグレモンX抗体",
                traits: &[TypeTrait::SOC],
                level: CardNumber::new(4),
                ..ROUTE_SOURCE
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle = vec![Instance::new(1, vec![source.number.into()])];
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
                    qualifies,
                    "{} at seat {seat}",
                    source.number
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(
                        engine.game().memory,
                        if seat == 0 { 10 - 3 } else { -10 + 3 }
                    );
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
