//! P-172 Magnadramon / ホーリードラモン — digimon; yellow/red; play cost 11.
//! Level: 6; DP: 11000; Form: Mega; Attribute: Vaccine; Traits: 聖竜型/四大竜/NSp.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 3, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSp] trait: Cost 3[DNA Digivolve] Yellow/red Lv.5 + green/black Lv.5: Cost 0
//! Effect (en): When this card would be played, if [Nature Spirits] is in your face-up security cards, reduce the play cost by 4.＜Blocker＞[On Play] [On Deletion] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, delete 1 of their Digimon with 5000 DP or less.
//! Effect (ja): [特殊進化] 〔進化〕特徴に「NSp」を持つLv.5:コスト3〔ジョグレス〕黄/赤Lv.5+緑/黒Lv.5:コスト0
//! Effect (ja): このカードが登場するとき、自分の表向きのセキュリティに「ネイチャースピリッツ」があるなら、支払う登場コスト-4。≪ブロッカー≫【登場時】【消滅時】ターン終了まで、相手のデジモン1体をDP-5000。その後、DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_172 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_172::*;

fn discount(ctx: &Ctx) -> RunResult {
    let present = ctx.game.security_face_up(ctx.controller).any(|(_, c)| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::FIELD.matches(&d))
    });
    Ok(if present {
        Outcome::replace(Replace::ReducePlayCost(4))
    } else {
        Outcome::Nothing
    })
}
fn follow(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn reduce(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)? else {
        return follow(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid,
            delta: -5000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _| follow(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-172",
    name: "ホーリードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::HOLY_DRAGON,
        TypeTrait::FOUR_GREAT_DRAGONS,
        TypeTrait::NSP,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["NSp"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if [Nature Spirits] is in your face-up security cards, reduce the play cost by 4.",
                "このカードが登場するとき、自分の表向きのセキュリティに「ネイチャースピリッツ」があるなら、支払う登場コスト-4。",
                "這張卡片登場時，若我方安全區正面朝上的卡片中有「自然靈魂」，耗費登場消耗值-4。",
                "当此卡牌将要登场时，若我方正面朝上的安防卡牌中存在“自然灵魂”，则需支付的登场费用-4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, delete 1 of their Digimon with 5000 DP or less.",
                "【登場時】【消滅時】ターン終了まで、相手のデジモン1体をDP-5000。その後、DP5000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-5000。之後，消滅對方1隻DP值5000以下的數碼寶貝。",
                "【登场时】【消灭时】直到回合结束为止，对方1只数码宝贝的DP-5000。此后，消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reduce(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reduce(ctx),
            },
        ),
    ],
    properties: &[Property::Blocker],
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
        level: CardNumber::new(5),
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

    fn play<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        finish(engine, registry, false);
    }
    #[test]
    fn q4421_post_reduction_pick_can_delete_the_same_zero_dp_subject() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(
            answer(&mut e, &r, Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(answer(&mut e, &r, Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.game().players[1].battle.is_empty());
    }
    #[test]
    fn reduce_then_delete_another_subject_and_zero_cleanup_follows() {
        let (mut g, r) = setup();
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-010".into()]));
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(
            answer(&mut e, &r, Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(answer(&mut e, &r, Answer::Iids(vec![11])), StepResult::Idle);
        assert!(e.game().players[1].battle.is_empty());
    }
    #[test]
    fn real_seven_thousand_subject_becomes_a_legal_delete_target() {
        let (mut g, r) = setup();
        g.players[1].battle = vec![Instance::new(10, vec!["BT1-019".into()])];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(e.game().players[1].battle.is_empty());
    }
    #[test]
    fn printed_dna_routes_merge_two_distinct_level_five_sources_for_zero() {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(2, vec![SOURCE.number.into()]));
        let a = Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        };
        assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(a));
        finish(&mut e, &r, false);
        assert_eq!(e.game().players[0].battle.len(), 1);
        assert_eq!(e.game().players[0].battle[0].stack().len(), 3);
        assert_eq!(e.game().memory, 10);
    }
    #[test]
    fn dna_rejects_a_level_three_partner() {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(2, vec![MATCH.number.into()]));
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources: [1, 2]
                })
        );
    }
    #[test]
    fn numeric_five_thousand_delete_uses_another_hosts_global_bonus() {
        for boosted in [false, true] {
            let (mut game, registry) = setup();
            game.players[0].battle = vec![Instance::new(
                1,
                if boosted {
                    vec!["BT9-009".into(), "ST1-03".into()]
                } else {
                    vec!["ST1-03".into()]
                },
            )];
            game.players[1].battle = vec![
                Instance::new(20, vec!["ST1-11".into()]),
                Instance::new(21, vec!["BT1-019".into()]),
                Instance::new(22, vec!["BT1-023".into()]),
            ];
            game.ensure_next_iid(100);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let step = answer(&mut engine, &registry, Answer::Iids(vec![20]));
            if boosted {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![21])
                );
                answer(&mut engine, &registry, Answer::Iids(vec![21]));
            }
            finish(&mut engine, &registry, true);
            assert_eq!(
                engine.game().players[1].battle.iter().any(|i| i.iid == 21),
                !boosted
            );
            assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 20));
            assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 22));
        }
    }
    #[test]
    fn actual_play_discount_requires_a_face_up_matching_nature_spirits() {
        for (security, discount) in [
            (vec![SecCard::up("EX8-069".into())], true),
            (vec![SecCard::down("EX8-069".into())], false),
            (vec![SecCard::up("EX8-068".into())], false),
            (
                vec![SecCard::up("EX8-069".into()), SecCard::up("EX8-069".into())],
                true,
            ),
        ] {
            let (mut game, registry) = setup();
            game.ensure_next_iid(100);
            game.manual_breeding_skip = true;
            game.players[0].battle.clear();
            game.players[0].security = security;
            game.players[1].battle.clear();
            let mut engine = Engine::new(game, &registry);
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 }),
            );
            finish(&mut engine, &registry, true);
            assert_eq!(
                engine.game().players[0].battle[0].stack_top().unwrap(),
                "P-172"
            );
            assert_eq!(engine.game().memory, if discount { 3 } else { -1 });
            assert_eq!(engine.game().turn, if discount { 0 } else { 1 });
        }
    }
    #[test]
    fn real_battle_deletion_reduces_dp_then_selects_a_post_reduction_delete() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.players[0].hand.clear();
        game.players[0].battle = vec![Instance::new(1, vec!["P-172".into()])];
        game.players[1].battle = vec![
            Instance::new(20, vec!["ST1-11".into()]).with_suspended(true),
            Instance::new(21, vec!["BT1-019".into()]),
            Instance::new(22, vec!["BT1-010".into()]),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Digimon(20)
                })
            ),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        assert_eq!(decision.prompt.source.as_deref(), Some("P-172"));
        assert_eq!(decision.prompt.timing, Some(EffectTiming::OnDeletion));
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![21])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(engine.game(), &registry, 21), 1000);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options.contains(&21)&&options.contains(&22)&&!options.contains(&20))
        );
        answer(&mut engine, &registry, Answer::Iids(vec![21]));
        finish(&mut engine, &registry, true);
        assert!(engine.game().players[0].battle.is_empty());
        assert!(engine.game().players[0].trash.iter().any(|c| c == "P-172"));
        assert!(!engine.game().players[1].battle.iter().any(|i| i.iid == 21));
        assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 20));
    }
}
