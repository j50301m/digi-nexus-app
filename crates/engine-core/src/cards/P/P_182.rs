//! P-182 WarGreymon / ウォーグレイモン — digimon; red.
//! Lv: 6; DP: 12000; play cost: 12; form: Mega; attribute: Vaccine.
//! Traits: 竜人型/アドベンチャー.
//! Digivolve: [{"colors": ["red"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[MetalGreymon] in name or w/[ADVENTURE] trait: Cost 3
//! effect (en): ＜Security A. +1＞ ＜Blocker＞[When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.[All Turns] This Digimon gets +1000 DP for each color Digimon and Tamers have.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「メタルグレイモン」を含むLv.5/特徴に「アドベンチャー」を持つLv.5:コスト3
//! effect (ja): ≪Sアタック+1≫≪ブロッカー≫【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。【お互いのターン】デジモンとテイマーの色1色ごとに、このデジモンをDP+1000。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「機械暴龍獸」Lv.5/擁有「大冒險」特徵Lv.5:消耗值3《S攻擊+1》《格擋》【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。【雙方回合】數碼寶貝和馴獸師每有1種顏色，此數碼寶貝的DP值+1000。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“机械暴龙兽”的Lv.5/拥有“大冒险”特征的Lv.5：费用3
//! effect (zh-Hans): 《安防攻击+1》《阻挡者》
//! effect (zh-Hans): 【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。
//! effect (zh-Hans): 【双方的回合】数码宝贝和驯兽师每有1种颜色，此数码宝贝的DP+1000。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_182::*;

fn delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(ctx.dp(&me)),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn colors<'a>(ctx: &PersistentCtx<'a>) -> Option<CardCount<'a>> {
    let colors = (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .flat_map(|i| ctx.effective_colors(&i.iid()))
        .collect::<Vec<_>>();
    Some(ctx.count_colors(&colors))
}

pub static CARD: CardDef = CardDef {
    number: "P-182",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::DRAGONKIN, TypeTrait::ADVENTURE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("メタルグレイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["アドベンチャー"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::SecurityAttack(1), Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞ ＜Blocker＞",
                "≪Sアタック+1≫≪ブロッカー≫",
                "《S攻擊+1》《格擋》",
                "《安防攻击+1》《阻挡者》",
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-dp",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gets +1000 DP for each color Digimon and Tamers have.",
                "【お互いのターン】デジモンとテイマーの色1色ごとに、このデジモンをDP+1000。",
                "【雙方回合】數碼寶貝和馴獸師每有1種顏色，此數碼寶貝的DP值+1000。",
                "【双方的回合】数码宝贝和驯兽师每有1种颜色，此数码宝贝的DP+1000。",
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
            run: |ctx| delete(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: colors,
            grants: &[CountedModifier::Dp(1000)],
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
    fn dp_counts_distinct_field_colours_and_evolution_deletes_at_own_dp() {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(2, vec![TAMER.number.into()]));
        g.players[1]
            .battle
            .push(Instance::new(11, vec![SECOND.number.into()]));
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
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Blocker));
        assert!(crate::has_keyword(
            e.game(),
            &r,
            1,
            Property::SecurityAttack(1)
        ));
        assert!(!crate::has_keyword(
            e.game(),
            &r,
            11,
            Property::SecurityAttack(1)
        ));
    }
    #[test]
    fn extra_same_colour_does_not_increase_dp() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![TARGET.number.into()]),
        ];
        assert_eq!(crate::effective_dp(&g, &r, 1), 13000);
        g.players[0]
            .battle
            .push(Instance::new(3, vec![TARGET.number.into()]));
        assert_eq!(crate::effective_dp(&g, &r, 1), 13000);
    }
    #[test]
    fn special_name_and_adventure_routes_require_level_five_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P182-ROUTE-named",
                name: "メタルグレイモンX抗体",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P182-ROUTE-trait",
                name: "Route",
                traits: &[TypeTrait::ADVENTURE],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P182-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P182-ROUTE-wrong-level",
                name: "メタルグレイモンX抗体",
                traits: &[TypeTrait::ADVENTURE],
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
