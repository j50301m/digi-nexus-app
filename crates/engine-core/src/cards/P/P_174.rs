//! P-174 Boltmon / ボルトモン — digimon; black/purple; play cost 11.
//! Level: 6; DP: 11000; Form: Mega; Attribute: Data; Traits: サイボーグ型/NSo.
//! Digivolve: [{"colors": ["black", "purple"], "cost": 3, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSo] trait: Cost 3[DNA Digivolve] Black/yellow Lv.5 + purple/red Lv.5: Cost 0
//! Effect (en): When this card would be played, if [Nightmare Soldiers] is in your face-up security cards, reduce the play cost by 4.＜Blocker＞[When Digivolving] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of their level 4 or lower Digimon.
//! Effect (ja): [特殊進化] 〔進化〕特徴に「NSo」を持つLv.5:コスト3〔ジョグレス〕黒/黄Lv.5+紫/赤Lv.5:コスト0
//! Effect (ja): このカードが登場するとき、自分の表向きのセキュリティに「ナイトメアソルジャーズ」があるなら、支払う登場コスト-4。≪ブロッカー≫【進化時】【消滅時】相手のデジモン1体を≪退化1≫。その後、Lv.4以下の相手のデジモン1体を消滅させる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_174 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_174::*;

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
        .pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn de_digivolve(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)?
    else {
        return follow(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 1 }],
        |ctx, _| follow(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-174",
    name: "ボルトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::CYBORG, TypeTrait::NSO],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["NSo"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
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
                color: Some(Color::Purple),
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
                color: Some(Color::Red),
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
                "When this card would be played, if [Nightmare Soldiers] is in your face-up security cards, reduce the play cost by 4.",
                "このカードが登場するとき、自分の表向きのセキュリティに「ナイトメアソルジャーズ」があるなら、支払う登場コスト-4。",
                "這張卡片登場時，若我方安全區正面朝上的卡片中有「噩夢軍團」，耗費登場消耗值-4。",
                "当此卡牌将要登场时，若我方正面朝上的安防卡牌中存在“噩梦军团”，则需支付的登场费用-4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of their level 4 or lower Digimon.",
                "【進化時】【消滅時】相手のデジモン1体を≪退化1≫。その後、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】【消滅時】將對方1隻數碼寶貝《退化1》。之後，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】【消灭时】将对方的1只数码宝贝《退化1》。此后，消灭对方1只等级不高于Lv.4的数码宝贝。",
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_digivolve(ctx),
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

    #[test]
    fn evolution_selects_delete_only_after_de_digivolve_changes_level() {
        let (mut g, r) = setup();
        g.players[1].battle[0] = Instance::new(10, vec!["BT1-010".into(), "BT1-023".into()]);
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(answer(&mut e, &r, Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.game().players[1].battle.is_empty());
    }
    #[test]
    fn deletion_executes_same_whole_box() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec!["P-174".into()]),
            Instance::new(2, vec![DRIVER.number.into()]),
        ];
        g.players[1].battle[0] = Instance::new(10, vec!["BT1-010".into(), "BT1-023".into()]);
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
        finish(&mut e, &r, false);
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
    fn actual_play_discount_requires_a_face_up_matching_nightmare_soldiers() {
        for (security, discount) in [
            (vec![SecCard::up("EX8-071".into())], true),
            (vec![SecCard::down("EX8-071".into())], false),
            (vec![SecCard::up("EX8-069".into())], false),
            (
                vec![SecCard::up("EX8-071".into()), SecCard::up("EX8-071".into())],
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
                "P-174"
            );
            assert_eq!(engine.game().memory, if discount { 3 } else { -1 });
            assert_eq!(engine.game().turn, if discount { 0 } else { 1 });
        }
    }
}
