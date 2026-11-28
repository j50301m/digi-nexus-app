//! P-190 Tweetmon / ツブモン — digimon; blue.
//! Lv: 3; DP: 1000; play cost: 3; form: Stnd./Appmon; attribute: Social.
//! Traits: つぶやき.
//! Digivolve: [{"colors": ["blue"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//! effect (en): [On Play] ＜Draw 1＞
//! effect (en): [Link DP] +2000 DP
//! effect (en): [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area sideways into the specified Digimon in the battle area.)
//! effect (en): [Link Effect] [When Linking] ＜Draw 1＞
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「アプモン」を持つLv.2:コスト0
//! effect (ja): 【登場時】≪1ドロー≫
//! effect (ja): [特別ルール] DP+2000
//! effect (ja): 〈リンク〉特徴「アプモン」:コスト1（手札/バトルエリアから、このカードをバトルエリアの指定のデジモンに横向きで差し込む）【リンク時】≪1ドロー≫
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「APP獸」特徵Lv.2:消耗值0【登場時】《1抽》
//! effect (zh-Hant): 〈連線〉特徵「APP獸」:消耗值1（從手牌/戰鬥區，將這張卡片以橫向插入戰鬥區指定的數碼寶貝）【連線時】《1抽》[連線狀態] DP值+2000
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“应用兽”特征的Lv.2：费用0
//! effect (zh-Hans): 【登场时】《抽1张卡》
//! effect (zh-Hans): 〈链接〉特征“应用兽”：费用1（从手牌/战斗区中，将此卡牌以横向状态插入战斗区中指定的数码宝贝中）
//! effect (zh-Hans): 【DP+2000】
//! effect (zh-Hans): 【链接时】《抽1张卡》
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none

use crate::cards::prelude::*;

fn draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-190",
    name: "ツブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::AppStandard,
    attribute: Attribute::Social,
    traits: &[TypeTrait::TWEETING],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    link_dp: 2000,
    link: Some(LinkReq {
        traits: &["アプモン"],
        cost: 1,
        ..LinkReq::EMPTY
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞",
                "【登場時】≪1ドロー≫",
                "【登場時】《1抽》",
                "【登场时】《抽1张卡》",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜Draw 1＞",
                "【リンク時】≪1ドロー≫",
                "【連線時】《1抽》",
                "【链接时】《抽1张卡》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw(ctx),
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
    fn play_and_link_each_draw_and_link_dp_is_two_thousand() {
        for seat in [0, 1] {
            let (mut g, r) = setup();
            g.players[0].hand = vec![CARD.number.into(), CARD.number.into()];
            if seat == 1 {
                g.players.swap(0, 1);
                g.turn = 1;
                g.memory = -10;
            }
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
                false,
            );
            assert_eq!(e.game().players[seat].deck.len(), 11);
            let memory_before_link = e.game().memory;
            act(
                &mut e,
                &r,
                Action::Link {
                    player: seat,
                    source: crate::LinkSource::Hand(0),
                    target: 1,
                },
                false,
            );
            assert_eq!(e.game().players[seat].deck.len(), 10);
            assert_eq!(
                e.game().memory,
                memory_before_link + if seat == 0 { -1 } else { 1 }
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 11000);
            assert!(
                e.game().players[seat].battle[0]
                    .links()
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
    #[test]
    fn link_rejects_non_appmon_host_and_produces_no_inherited_draw() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![TARGET.number.into()]);
        let e = Engine::new(g, &r);
        assert!(
            !crate::legal_actions(e.game(), &r)
                .unwrap()
                .contains(&Action::Link {
                    player: 0,
                    source: crate::LinkSource::Hand(0),
                    target: 1
                })
        );
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]);
        g.players[0].hand = vec![TAMER.number.into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(e.game().players[0].deck.len(), 12);
    }
    #[test]
    fn special_appmon_route_requires_trait_and_level_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::DigiEgg,
            colors: &[Color::White],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P190-ROUTE-trait",
                name: "Route",
                traits: &[TypeTrait::APPMON],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P190-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P190-ROUTE-wrong-level",
                name: "Route",
                traits: &[TypeTrait::APPMON],
                level: CardNumber::new(3),
                card_type: CardType::Digimon,
                ..ROUTE_SOURCE
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle.clear();
                game.players[0].breeding = vec![Instance::new(1, vec![source.number.into()])];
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
                    assert_eq!(engine.game().memory, if seat == 0 { 10 } else { -10 });
                    assert_eq!(
                        engine.game().players[seat].breeding[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
}
