//! P-186 Gallantmon / デュークモン — digimon; red,yellow.
//! Lv: 6; DP: 12000; play cost: 12; form: Mega; attribute: Virus.
//! Traits: 聖騎士型/ロイヤルナイツ.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[WarGrowlmon] in name: Cost 3
//! effect (en): When this card would be played, if there is a Digimon with 13000 DP or more, reduce the play cost by 2 for every 5 total cards in both players' trashes.＜Rush＞ ＜Blocker＞[On Play] [When Digivolving] Delete 1 Digimon with 13000 DP or more. If this effect didn't delete, ＜Recovery +1 ≪Deck≫＞.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「メガログラウモン」を含むLv.5:コスト3
//! effect (ja): このカードが登場するとき、DP13000以上のデジモンがいるなら、お互いのトラッシュ合計5枚ごとに、支払う登場コスト-2。≪速攻≫≪ブロッカー≫【登場時】【進化時】DP13000以上のデジモン1体を消滅させる。この効果で消滅しなかったなら、≪リカバリー+1《デッキ》≫。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「大古拉獸」Lv.5:消耗值3這張卡片登場時，若場上存在DP值13000以上的數碼寶貝，雙方的廢卡區合計每有5張卡片，耗費登場消耗值-2。《速攻》《格擋》【登場時】【進化時】消滅1隻DP值13000以上的數碼寶貝。若以此效果沒有消滅，《復活+1《卡組》》。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“大古拉兽”的Lv.5：费用3
//! effect (zh-Hans): 当此卡牌将要登场时，若场上存在DP为13000或更高的数码宝贝，则双方的废弃区中合计每有5张卡牌，需支付的登场费用-2。
//! effect (zh-Hans): 《速攻》《阻挡者》
//! effect (zh-Hans): 【登场时】【进化时】消灭1只DP为13000或更高的数码宝贝。若通过此效果没有消灭，则《恢复+1〈卡组〉》。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q4629, Q4630.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_186::*;

fn play_reduce(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::any_digimon().min_dp(13000))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    };
    let count = ctx.game.trash_len(0) + ctx.game.trash_len(1);
    Ok(Outcome::replace(Replace::ReducePlayCost(
        (count / 5).saturating_mul(2).min(i32::MAX as usize) as i32,
    )))
}
fn recovery(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}
fn delete(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon().min_dp(13000), false, &TARGET)?
    else {
        return recovery(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: iid.clone() }],
        move |ctx, applied| {
            if applied.deleted(iid.clone()) {
                Ok(Outcome::Nothing)
            } else {
                recovery(ctx)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-186",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("メガログラウモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Rush, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-discount",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there is a Digimon with 13000 DP or more, reduce the play cost by 2 for every 5 total cards in both players' trashes.",
                "このカードが登場するとき、DP13000以上のデジモンがいるなら、お互いのトラッシュ合計5枚ごとに、支払う登場コスト-2。",
                "這張卡片登場時，若場上存在DP值13000以上的數碼寶貝，雙方的廢卡區合計每有5張卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，若场上存在DP为13000或更高的数码宝贝，则双方的废弃区中合计每有5张卡牌，需支付的登场费用-2。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Rush＞ ＜Blocker＞",
                "≪速攻≫≪ブロッカー≫",
                "《速攻》《格擋》",
                "《速攻》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 Digimon with 13000 DP or more. If this effect didn't delete, ＜Recovery +1 ≪Deck≫＞.",
                "【登場時】【進化時】DP13000以上のデジモン1体を消滅させる。この効果で消滅しなかったなら、≪リカバリー+1《デッキ》≫。",
                "【登場時】【進化時】消滅1隻DP值13000以上的數碼寶貝。若以此效果沒有消滅，《復活+1《卡組》》。",
                "【登场时】【进化时】消灭1只DP为13000或更高的数码宝贝。若通过此效果没有消灭，则《恢复+1〈卡组〉》。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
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
    fn no_eligible_deletion_recovers_instead() {
        let (g, r) = setup();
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
        assert_eq!(e.game().players[0].security.len(), 4);
        assert_eq!(e.game().players[1].battle.len(), 1);
    }
    #[test]
    fn high_dp_and_both_trashes_reduce_play_cost() {
        let (mut g, r) = setup();
        g.players[1].battle = vec![Instance::new(10, vec![SECOND.number.into()])];
        g.players[0].trash = vec![TARGET.number.into(); 3];
        g.players[1].trash = vec![TARGET.number.into(); 2];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert_eq!(e.game().memory, 0);
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[0].security.len(), 3);
    }
    #[test]
    fn actual_deletion_prevention_recovers_instead() {
        static IMMUNE: CardDef = CardDef {
            number: "T537-DELETION-IMMUNE",
            name: "Immune",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(12),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
                },
            }],
            ..CardDef::EMPTY
        };
        let (mut game, _) = setup();
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &TARGET, &IMMUNE]);
        let registry = Registry::new(cards);
        game.players[1].battle[0] = Instance::new(10, vec![IMMUNE.number.into()]);
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            false,
        );
        assert_eq!(engine.game().players[0].security.len(), 4);
        assert_eq!(engine.game().players[1].battle.len(), 1);
    }
    #[test]
    fn special_wargrowlmon_route_requires_name_and_level_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P186-ROUTE-named",
                name: "メガログラウモンX抗体",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P186-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P186-ROUTE-wrong-level",
                name: "メガログラウモンX抗体",
                traits: &[],
                level: CardNumber::new(4),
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
    #[test]
    fn below_thirteen_thousand_or_four_combined_trash_gives_no_discount_at_both_seats() {
        static BELOW: CardDef = CardDef {
            number: "T537-P186-BELOW",
            name: "Below",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(12999),
            ..CardDef::EMPTY
        };
        for seat in [0, 1] {
            for (opponent, trash_count) in [(&BELOW, 5), (&SECOND, 4)] {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &TARGET, &SECOND, &BELOW]);
                let registry = Registry::new(cards);
                game.players[1].battle[0] = Instance::new(10, vec![opponent.number.into()]);
                game.players[0].trash = vec![TARGET.number.into(); 2];
                game.players[1].trash = vec![TARGET.number.into(); trash_count - 2];
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let mut engine = Engine::new(game, &registry);
                act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    },
                    false,
                );
                assert_eq!(engine.game().memory, if seat == 0 { -2 } else { 2 });
                let played = engine.game().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
                    .unwrap();
                assert!(crate::has_keyword(
                    engine.game(),
                    &registry,
                    played.iid,
                    Property::Rush
                ));
                assert!(crate::has_keyword(
                    engine.game(),
                    &registry,
                    played.iid,
                    Property::Blocker
                ));
                assert!(!crate::has_keyword(
                    engine.game(),
                    &registry,
                    1,
                    Property::Rush
                ));
                assert_eq!(
                    engine.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 10),
                    trash_count == 5
                );
            }
        }
    }
}
