//! P-178 Sagittarimon / サジタリモン — digimon; red/yellow; play cost 6.
//! Level: 4; DP: 6000; Form: Armor Form; Attribute: Free; Traits: 幻獣型.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 3, "level": 3}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2
//! Effect (en): ＜Armor Purge＞[When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less.
//! Effect (ja): [特殊進化] 〔進化〕「ブイモン」:コスト2
//! Effect (ja): ≪アーマー解除≫【進化時】ターン終了まで、相手のデジモン1体をDP-3000。【アタック時】DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_178::*;

fn reduce(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }])
        }))
}
fn delete(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-178",
    name: "サジタリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Armor,
    attribute: Attribute::Free,
    traits: &[TypeTrait::MYTHICAL_BEAST],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            cost: 3,
            level: Some(3),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            cost: 3,
            level: Some(3),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ブイモン"),
            cost: 2,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【アタック時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Armor Purge＞",
                "≪アーマー解除≫",
                "《解除裝甲》",
                "《装甲解除》",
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
                run: |ctx| reduce(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        ),
    ],
    properties: &[Property::ArmorPurge],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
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
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }

    fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(engine, registry, false);
    }
    #[test]
    fn real_evolution_minus_then_attack_sees_current_dp() {
        let (mut g, r) = setup();
        g.players[1].battle[0] = Instance::new(10, vec!["BT1-023".into()]);
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-010".into()]));
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(crate::effective_dp(e.game(), &r, 10), 4000);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Player,
            }),
        );
        answer(&mut e, &r, Answer::Iids(vec![11]));
        finish(&mut e, &r, true);
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
    }
    #[test]
    fn armor_purge_retains_under_and_requires_it() {
        let (mut g, r) = setup();
        g.players[0].battle =
            vec![Instance::new(1, vec!["BT1-010".into(), "P-178".into()]).with_suspended(true)];
        g.players[0].hand.clear();
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle[0] = Instance::new(10, vec![SOURCE.number.into()]);
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Digimon(1),
            }),
        );
        finish(&mut e, &r, false);
        assert_eq!(
            e.game().players[0].battle[0].stack_top().unwrap(),
            "BT1-010"
        );
    }
    #[test]
    fn exact_veemon_special_line_is_color_independent() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["BT3-021".into()])];
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(e.game().memory, 8);
    }
    #[test]
    fn numeric_four_thousand_attack_delete_uses_another_hosts_global_bonus() {
        for boosted in [false, true] {
            let (mut game, registry) = setup();
            game.players[0].hand.clear();
            game.players[0].battle = vec![
                Instance::new(1, vec!["P-178".into()]),
                Instance::new(
                    2,
                    if boosted {
                        vec!["BT9-009".into(), "ST1-03".into()]
                    } else {
                        vec!["ST1-03".into()]
                    },
                ),
            ];
            game.players[1].battle = vec![
                Instance::new(20, vec!["BT21-068".into()]),
                Instance::new(21, vec!["BT1-019".into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Player,
                }),
            );
            if boosted {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![20])
                );
                answer(&mut engine, &registry, Answer::Iids(vec![20]));
            }
            finish(&mut engine, &registry, true);
            assert_eq!(
                engine.game().players[1].battle.iter().any(|i| i.iid == 20),
                !boosted
            );
            assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 21));
        }
    }
}
