//! P-202 Tyrannomon / ティラノモン — digimon; green.
//! Lv: 4; DP: 4000; play cost: 4; form: Champion; attribute: Data.
//! Traits: 恐竜型/DM/Ver.1.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2
//! effect (en): ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)[Your Turn] [Once Per Turn] When any of your suspended Digimon would digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] or [Ver.1] trait, reduce the digivolution cost by 1.
//! inherited_effect (en): ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks security before the attack ends.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「DM」を持つLv.3:コスト2
//! effect (ja): ≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）【自分のターン】[ターンに1回]レスト状態の自分のデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」/「Ver.1」を持つデジモンカードに進化するとき、支払う進化コスト-1。
//! inherited_effect (ja): ≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.3:消耗值2《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）【我方回合】［每回合1次］我方休息狀態的數碼寶貝進化成名稱包含「巨龍獸」或擁有「恐龍型」/「Ver.1」特徵的數碼寶貝卡時，耗費進化消耗值-1。
//! inherited_effect (zh-Hant): 《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.3：费用2
//! effect (zh-Hans): 《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）
//! effect (zh-Hans): 【我方的回合】[每回合1次]当我方休息状态的数码宝贝将要进化成名称中包含“巨龙兽”或拥有“恐龙型”/“Ver.1”特征的数码宝贝卡牌时，需支付的进化费用-1。
//! effect (zh-Hans): ※此卡不属于名称中包含“龙兽”的数码宝贝
//! inherited_effect (zh-Hans): 《贯通》（当此数码宝贝进行攻击的战斗中对方数码宝贝被消灭时，在攻击结束前进行判定）
//! security_effect (zh-Hans): none
//! Q&A: Q5193, Q5194, Q5195, Q5196.

use crate::card_query::catalog::p_202 as query;
use crate::cards::prelude::*;

fn discount(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let qualifies = ctx.registry.get(into).is_some_and(|d| {
        d.is_digimon_card()
            && (query::TYRANNO.matches(&d) || query::DINOSAUR.matches(&d) || query::VER.matches(&d))
    });
    let suspended = ctx.digivolving_digimon_sources().iter().any(|i| {
        ctx.game.battle(ctx.controller).any(|x| x.iid() == *i) && is_suspended(ctx.game, i)
    });
    Ok(if qualifies && suspended {
        Outcome::replace(Replace::ReduceDigivolveCost(1))
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "P-202",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::DINOSAUR, TypeTrait::DM, TypeTrait::VER_1],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["DM"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    main_in_breeding: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-training",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)",
                "≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）",
                "《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）",
                "《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your suspended Digimon would digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] or [Ver.1] trait, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]レスト状態の自分のデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」/「Ver.1」を持つデジモンカードに進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］我方休息狀態的數碼寶貝進化成名稱包含「巨龍獸」或擁有「恐龍型」/「Ver.1」特徵的數碼寶貝卡時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当我方休息状态的数码宝贝将要进化成名称中包含“巨龙兽”或拥有“恐龙型”/“Ver.1”特征的数码宝贝卡牌时，需支付的进化费用-1。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks security before the attack ends.)",
                "≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）",
                "《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）",
                "《贯通》（当此数码宝贝进行攻击的战斗中对方数码宝贝被消灭时，在攻击结束前进行判定）",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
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
    fn training_suspends_and_adds_face_down_under_card() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::ActivateMain { iid: 1 }, false);
        assert!(e.game().players[0].battle[0].suspended);
        assert_eq!(e.game().players[0].battle[0].face_down_ids().len(), 1);
        assert_eq!(e.game().players[0].deck.len(), 11);
    }
    #[test]
    fn suspended_source_receives_once_per_turn_discount() {
        let (mut g, r) = setup();
        g.players[0].hand = vec![EVOLUTION.number.into()];
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]).with_suspended(true);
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
        assert_eq!(e.game().memory, 8);
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Piercing));
    }
    #[test]
    fn active_source_and_opponents_source_receive_no_discount() {
        let (mut g, r) = setup();
        g.players[0].hand = vec![EVOLUTION.number.into()];
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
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
        assert_eq!(e.game().memory, 7);
    }
    #[test]
    fn training_in_breeding_produces_hidden_bottom_card() {
        let (mut g, r) = setup();
        g.players[0].battle.clear();
        g.players[0].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].hand.clear();
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::ActivateMain { iid: 1 }, false);
        assert!(e.game().players[0].breeding[0].suspended);
        assert_eq!(e.game().players[0].breeding[0].face_down_ids().len(), 1);
        assert_eq!(e.game().players[0].deck.len(), 11);
    }
    #[test]
    fn special_dm_route_requires_trait_and_level_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P202-ROUTE-trait",
                name: "Route",
                traits: &[TypeTrait::DM],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P202-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P202-ROUTE-wrong-level",
                name: "Route",
                traits: &[TypeTrait::DM],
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
                        if seat == 0 { 10 - 2 } else { -10 + 2 }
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
    fn discount_ignores_other_owner_and_stops_after_one_use_at_both_seats() {
        for seat in [0, 1] {
            for opposing in [false, true] {
                let (mut game, registry) = setup();
                game.players[0].battle = vec![
                    Instance::new(2, vec![MATCH.number.into()]).with_suspended(true),
                    Instance::new(3, vec![MATCH.number.into()]).with_suspended(true),
                ];
                game.players[usize::from(opposing)]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
                game.players[0].hand = vec![EVOLUTION.number.into(), EVOLUTION.number.into()];
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let mut engine = Engine::new(game, &registry);
                for (target, own_memory) in [
                    (2, if opposing { 7 } else { 8 }),
                    (3, if opposing { 4 } else { 5 }),
                ] {
                    act(
                        &mut engine,
                        &registry,
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target,
                        },
                        false,
                    );
                    assert_eq!(
                        engine.game().memory,
                        if seat == 0 { own_memory } else { -own_memory }
                    );
                    assert_eq!(
                        engine.game().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == target)
                            .unwrap()
                            .stack_top()
                            .map(String::as_str),
                        Some(EVOLUTION.number)
                    );
                }
            }
        }
    }
}
