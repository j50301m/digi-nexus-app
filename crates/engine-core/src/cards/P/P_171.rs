//! P-171 Pukumon / プクモン — digimon; blue/black; play cost 11.
//! Level: 6; DP: 11000; Form: Mega; Attribute: Virus; Traits: 突然変異型/DS.
//! Digivolve: [{"colors": ["blue", "black"], "cost": 3, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[DS] trait: Cost 3[DNA Digivolve] Blue/black Lv.5 + purple Lv.5: Cost 0
//! Effect (en): When this card would be played, if [Deep Savers] is in your face-up security cards, reduce the play cost by 4.＜Blocker＞[On Play] [When Digivolving] Trash the top 2 digivolution cards of all of your opponent's Digimon. Then, delete 1 of their Digimon with no digivolution cards.
//! Effect (ja): [特殊進化] 〔進化〕特徴に「DS」を持つLv.5:コスト3〔ジョグレス〕青/黒Lv.5+紫Lv.5:コスト0
//! Effect (ja): このカードが登場するとき、自分の表向きのセキュリティに「ディープセイバーズ」があるなら、支払う登場コスト-4。≪ブロッカー≫【登場時】【進化時】相手のデジモン全ての進化元を上から2枚破棄する。その後、進化元を持たない相手のデジモン1体を消滅させる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_171 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_171::*;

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
            Filter::opponent_digimon().max_digivolution_cards(0),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn strip(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| Op::TrashTopDigivolution { iid, count: 2 })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        return follow(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| follow(ctx)))
}

pub static CARD: CardDef = CardDef {
    number: "P-171",
    name: "プクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MUTANT, TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            cost: 3,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["DS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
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
                color: Some(Color::Purple),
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
                "When this card would be played, if [Deep Savers] is in your face-up security cards, reduce the play cost by 4.",
                "このカードが登場するとき、自分の表向きのセキュリティに「ディープセイバーズ」があるなら、支払う登場コスト-4。",
                "這張卡片登場時，若我方安全區正面朝上的卡片中有「深海救星」，耗費登場消耗值-4。",
                "当此卡牌将要登场时，若我方正面朝上的安防卡牌中存在“深海救星”，则需支付的登场费用-4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 2 digivolution cards of all of your opponent's Digimon. Then, delete 1 of their Digimon with no digivolution cards.",
                "【登場時】【進化時】相手のデジモン全ての進化元を上から2枚破棄する。その後、進化元を持たない相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從最上面廢除對方全數數碼寶貝的進化元卡2張。之後，消滅對方1隻未持有進化元的數碼寶貝。",
                "【登场时】【进化时】丢弃对方所有数码宝贝最上方的2张进化源。此后，消灭对方1只没有进化源的数码宝贝。",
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
                run: |ctx| strip(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| strip(ctx),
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
    fn on_play_trashes_two_each_then_selects_no_under_after_processing() {
        let (mut g, r) = setup();
        g.players[1].battle[0] = Instance::new(
            10,
            vec![MATCH.number.into(), "BT1-010".into(), "BT1-023".into()],
        );
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[1].trash.len(), 3);
    }
    #[test]
    fn face_up_matching_field_only_reduces_fee() {
        for face in [false, true] {
            let (mut g, r) = setup();
            g.players[0].security = vec![if face {
                SecCard::up("EX8-068".into())
            } else {
                SecCard::down("EX8-068".into())
            }];
            g.players[1].battle.clear();
            let mut e = Engine::new(g, &r);
            play(&mut e, &r);
            assert_eq!(e.game().memory, if face { 3 } else { -1 });
        }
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
}
