//! P-164 Shellmon / シェルモン — digimon; blue; play cost 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Data; Traits: 軟体型/リベレイター.
//! Digivolve: [{"colors": ["blue"], "cost": 2, "level": 3}].
//! Effect (en): [On Play] [When Digivolving] By placing 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card, ＜Draw 1＞.(Rule) Trait: Has [Aquatic] Type.
//! Effect (ja): 【登場時】【進化時】自分の手札から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。〈ルール〉特徴:タイプ「水棲型」を持つ。
//! Inherited (en): [End of Attack] [Once Per Turn] ＜Draw 1＞
//! Inherited (ja): 【アタック終了時】[ターンに1回]≪1ドロー≫
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_164 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_164::*;

static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
        accept: |d| d.is_digimon_card() && d.printed_level().at_most(5) && query::AQUA.matches(&d),
        prompt: &CARD_PICK,
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-164",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MOLLUSK, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        cost: 2,
        level: Some(3),
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 level 5 or lower Digimon card with [Aqua] or [Sea Animal] in any of its traits from your hand as this Digimon's bottom digivolution card, ＜Draw 1＞.",
                "【登場時】【進化時】自分の手札から、特徴に「水棲」を含むLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【登場時】【進化時】從我方手牌中，將1張含有「水棲」特徵Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，《1抽》。",
                "【登场时】【进化时】可从我方的手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] ＜Draw 1＞",
                "【アタック終了時】[ターンに1回]≪1ドロー≫",
                "【攻擊結束時】［每回合1次］《1抽》",
                "【攻击结束时】[每回合1次]《抽1张卡》",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    rule_traits: &["水棲型"],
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
    fn play<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        finish(engine, registry, false);
    }

    #[test]
    fn real_on_play_places_hand_before_drawing_and_rule_trait_is_live() {
        let (mut g, r) = setup();
        g.players[0].hand.push(MATCH.number.into());
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        let card = e.game().players[0].battle.last().unwrap();
        assert_eq!(
            card.stack(),
            vec![MATCH.number.to_owned(), "P-164".to_owned()]
        );
        assert_eq!(e.game().players[0].hand.len(), 1);
        assert!({
            let board = Board::test_full(e.game(), 0);
            let reference = board.test_reference(20);
            let card = board.live_top(&r, &reference).unwrap();
            card.matches_trait(&crate::TraitRef::test_exact("水棲型"))
        });
    }
    #[test]
    fn cannot_pay_unqualified_hand_or_decline_does_not_draw() {
        for can in [false, true] {
            let (mut g, r) = setup();
            g.players[0]
                .hand
                .push(if can { MATCH.number } else { "BT1-010" }.into());
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            finish(&mut e, &r, true);
            assert_eq!(e.game().players[0].hand.len(), 1);
            assert_eq!(e.game().players[0].deck.len(), 12);
        }
    }
    #[test]
    fn end_attack_inherited_draws_once() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-164".into(), SOURCE.number.into()])];
        g.players[0].battle[0].played_this_turn = false;
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert_eq!(e.game().players[0].hand.len(), 1);
    }
    #[test]
    fn actual_digivolution_places_a_matching_hand_card_and_draws_after_payment() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.players[0].battle = vec![Instance::new(1, vec!["BT1-027".into()])];
        game.players[0].hand = vec!["P-164".into(), "P-164".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
            ),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        assert_eq!(decision.prompt.source.as_deref(), Some("P-164"));
        assert_eq!(decision.prompt.timing, Some(EffectTiming::OnDigivolve));
        finish(&mut engine, &registry, false);
        assert_eq!(
            engine.game().players[0].battle[0].stack(),
            vec!["P-164".to_owned(), "BT1-027".to_owned(), "P-164".to_owned()]
        );
        assert_eq!(engine.game().memory, 8);
        assert_eq!(engine.game().players[0].hand.len(), 2);
        assert_eq!(engine.game().players[0].deck.len(), 10);
    }
}
