//! P-185 EmperorGreymon / カイゼルグレイモン — digimon; green,red,blue.
//! Lv: 6; DP: 12000; play cost: 12; form: Hybrid; attribute: Variable.
//! Traits: 竜戦士型.
//! Digivolve: [{"colors": ["green", "red", "blue"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Takuya Kanbara] w/5 [Hybrid] trait cards under: Cost 4
//! effect (en): ＜Blocker＞[When Digivolving] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.[All Turns] This Digimon gets +1000 DP for each color in its digivolution cards.[End of Your Turn] [Once per Turn] This Digimon unsuspends.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「ハイブリッド体」を持つカードが下に5枚ある「神原拓也」:コスト4
//! effect (ja): ≪ブロッカー≫【進化時】このデジモンのDP以下の相手のデジモン1体を消滅させる。【お互いのターン】このデジモンの進化元の色1色ごとに、このデジモンをDP+1000。【自分のターン終了時】[ターンに1回]このデジモンをアクティブにする。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕下面有5張擁有「混合體」特徵卡片的「神原拓也」:消耗值4《格擋》【進化時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。【雙方回合】此數碼寶貝的進化元每有1種顏色，此數碼寶貝的DP值+1000。【我方回合結束時】［每回合1次］將此數碼寶貝置為活動狀態。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕下方有5张拥有“混合体”特征的卡牌的“神原拓也”：费用4
//! effect (zh-Hans): 《阻挡者》
//! effect (zh-Hans): 【进化时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。
//! effect (zh-Hans): 【双方的回合】此数码宝贝的进化源中每有1种颜色，此数码宝贝的DP+1000。
//! effect (zh-Hans): 【我方的回合结束时】[每回合1次]将此数码宝贝转换为活跃状态。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q6917, Q6918, Q6919, Q6920, Q6921, Q6922.

use crate::card_query::catalog::p_185 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_185::*;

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
    let me = ctx.self_iid.clone()?;
    let colors = ctx
        .game
        .instance(&me)?
        .under_cards(ctx.registry)
        .flat_map(|(_, d)| d.printed_colors().to_vec())
        .collect::<Vec<_>>();
    Some(ctx.count_colors(&colors))
}
fn hybrid(d: LiveCard<'_>) -> bool {
    query::HYBRID.matches(&d)
}
fn ready(ctx: &Ctx) -> RunResult {
    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |iid| {
        Outcome::Sequence(vec![Op::Unsuspend { iid }])
    }))
}

pub static CARD: CardDef = CardDef {
    number: "P-185",
    name: "カイゼルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red, Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Hybrid,
    attribute: Attribute::Variable,
    traits: &[TypeTrait::DRAGON_WARRIOR],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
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
                "[All Turns] This Digimon gets +1000 DP for each color in its digivolution cards.",
                "【お互いのターン】このデジモンの進化元の色1色ごとに、このデジモンをDP+1000。",
                "【雙方回合】此數碼寶貝的進化元每有1種顏色，此數碼寶貝的DP值+1000。",
                "【双方的回合】此数码宝贝的进化源中每有1种颜色，此数码宝贝的DP+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-ready",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once per Turn] This Digimon unsuspends.",
                "【自分のターン終了時】[ターンに1回]このデジモンをアクティブにする。",
                "【我方回合結束時】［每回合1次］將此數碼寶貝置為活動狀態。",
                "【我方的回合结束时】[每回合1次]将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| ready(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: colors,
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 6,
        },
        names: &["神原拓也"],
        cost: SpiritCost::Memory(4),
        min_under_cards: 5,
        under_pred: Some(hybrid),
        ..SpiritEvolution::EMPTY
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
    fn colour_bonus_counts_only_face_up_under_cards() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle[0] = Instance::new(
            1,
            vec![
                TARGET.number.into(),
                TAMER.number.into(),
                CARD.number.into(),
            ],
        );
        assert_eq!(crate::effective_dp(&g, &r, 1), 14000);
        g.players[0].battle[0] = Instance::new(
            1,
            vec![
                TARGET.number.into(),
                TARGET.number.into(),
                CARD.number.into(),
            ],
        );
        assert_eq!(crate::effective_dp(&g, &r, 1), 13000);
        g.players[0].battle[0] = Instance::new(1, vec![TARGET.number.into(), CARD.number.into()])
            .with_facedown_digivolution(vec![TAMER.number.into()]);
        assert_eq!(
            g.players[0].battle[0].face_down_ids(),
            vec![TAMER.number.to_string()]
        );
        assert_eq!(crate::effective_dp(&g, &r, 1), 13000);
        assert!(crate::has_keyword(&g, &r, 1, Property::Blocker));
        assert!(!crate::has_keyword(&g, &r, 10, Property::Blocker));
    }
    #[test]
    fn end_own_turn_mandatorily_unsuspends() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]).with_suspended(true);
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::Pass, false);
        assert!(!e.game().players[0].battle[0].suspended);
    }
    #[test]
    fn special_takuya_route_counts_at_least_five_hybrid_cards() {
        for count in [4, 5, 6] {
            let (mut g, r) = setup();
            let mut stack = vec!["BT4-011".into(); count];
            stack.push("BT7-085".into());
            g.players[0].battle[0] = Instance::new(1, stack);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            let legal = crate::legal_actions(&g, &r).unwrap();
            assert_eq!(legal.contains(&action), count >= 5);
            if count >= 5 {
                let mut e = Engine::new(g, &r);
                act(&mut e, &r, action, false);
                assert_eq!(e.game().memory, 6);
                assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
            }
        }
    }
}
