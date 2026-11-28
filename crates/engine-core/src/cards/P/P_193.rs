//! P-193 The Wicked God Emerges! / 邪・神・顕・現！！ — option; purple.
//! Lv: None; DP: None; play cost: 3; form: None; attribute: None.
//! Traits: 邪神型.
//! Digivolve: [].
//! effect (en): [Main] By trashing 1 card with the [Composite] or [Wicked God] trait from your hand, ＜Draw 2＞. Then, place this card in the battle area.[End of All Turns] ＜Delay＞・By deleting 1 of your [Millenniummon], you may play 1 [Wicked God] trait Digimon card from your hand or trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Activate this card's [Main] effects.
//! effect (ja): 【メイン】自分の手札から、特徴に「合成型」/「邪神型」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。【お互いのターン終了時】≪ディレイ≫・自分の「ミレニアモン」1体を消滅させることで、自分の手札/トラッシュから、特徴に「邪神型」を持つデジモンカード1枚をコストを支払わずに登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードの【メイン】効果を発揮する。
//! effect (zh-Hant): 【主要】從我方手牌中，廢除1張擁有「合成型」/「邪神型」特徵的卡片，並《2抽》。之後，將這張卡片放置在戰鬥區。【雙方回合結束時】《延遲》・消滅我方1隻「千年獸」，從我方手牌/廢卡區中，1張擁有「邪神型」特徵的數碼寶貝卡不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】發揮這張卡片的【主要】效果。
//! effect (zh-Hans): 【主要】可从我方的手牌中，丢弃1张拥有“合成型”/“邪神型”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【双方的回合结束时】《延迟》
//! effect (zh-Hans): ·可消灭我方的1只“千年兽”，并可以从我方的手牌/废弃区中，不支付费用登场1张拥有“邪神型”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】发动此卡牌的【主要】效果。
//! Q&A: Q4987.

use crate::card_query::catalog::p_193 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_193::*;

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::COMPOSITE.matches(&d) || query::WICKED.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    // Q4987: the conditional hand trash also gates the later placement.
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(vec![Op::Draw {
                player: ctx.controller,
                n: 2,
            }])
        },
        next: &EffectStage::Process(|_, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        }),
    },
});
static SACRIFICE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i)
                        .is_some_and(|d| query::MILLENNIUM.matches(&d))
                })
                .collect()
        },
        read: None,
        prompt: &TARGET,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Hand, Zone::Trash],
                |d| d.is_digimon_card() && query::WICKED.matches(&d),
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});
static DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_PROMPT),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &SACRIFICE,
});

pub static CARD: CardDef = CardDef {
    number: "P-193",
    name: "邪・神・顕・現！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::WICKED_GOD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing 1 card with the [Composite] or [Wicked God] trait from your hand, ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】自分の手札から、特徴に「合成型」/「邪神型」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「合成型」/「邪神型」特徵的卡片，並《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“合成型”/“邪神型”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-delay",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns]",
                "【お互いのターン終了時】",
                "【雙方回合結束時】",
                "【双方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of All Turns] ＜Delay＞・By deleting 1 of your [Millenniummon], you may play 1 [Wicked God] trait Digimon card from your hand or trash without paying the cost.",
                "【お互いのターン終了時】≪ディレイ≫・自分の「ミレニアモン」1体を消滅させることで、自分の手札/トラッシュから、特徴に「邪神型」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】《延遲》・消滅我方1隻「千年獸」，從我方手牌/廢卡區中，1張擁有「邪神型」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合结束时】《延迟》\n·可消灭我方的1只“千年兽”，并可以从我方的手牌/废弃区中，不支付费用登场1张拥有“邪神型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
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
    fn q4987_declined_hand_cost_withholds_draw_and_placement() {
        for decline in [true, false] {
            let (mut g, r) = setup();
            g.players[0].hand.push(MATCH.number.into());
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                decline,
            );
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number)),
                !decline
            );
            assert_eq!(
                e.game().players[0].deck.len(),
                if decline { 12 } else { 10 }
            );
            assert_eq!(
                e.game().players[0].trash.iter().any(|c| c == MATCH.number),
                !decline
            );
        }
    }
    #[test]
    fn delay_rejects_same_turn_and_aged_delay_pays_real_millennium_deletion() {
        static MILLENNIUM: CardDef = CardDef {
            number: "T537-MILLENNIUM",
            name: "ミレニアモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        for entered_now in [false, true] {
            let (mut game, _) = setup();
            let mut cards = crate::cards::all_cards();
            cards.extend([&SOURCE, &TARGET, &MATCH, &MILLENNIUM]);
            let registry = Registry::new(cards);
            game.players[0].hand = vec![MATCH.number.into()];
            let mut option = Instance::new(2, vec![CARD.number.into()]).with_effect_placement();
            option.entered_turn = if entered_now { 3 } else { 2 };
            game.players[0].battle = vec![Instance::new(1, vec![MILLENNIUM.number.into()]), option];
            let mut engine = Engine::new(game, &registry);
            act(&mut engine, &registry, Action::Pass, false);
            assert_eq!(
                engine.game().players[0].battle.iter().any(|i| i.iid == 2),
                entered_now
            );
            assert_eq!(
                engine.game().players[0].battle.iter().any(|i| i.iid == 1),
                entered_now
            );
            assert_eq!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(MATCH.number)),
                !entered_now
            );
        }
    }
    #[test]
    fn security_main_without_qualifying_hand_fee_does_not_place_option() {
        let (mut game, registry) = setup();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle.clear();
        game.players[0].hand = vec![TARGET.number.into()];
        game.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        assert!(engine.game().players[0].battle.is_empty());
        assert_eq!(engine.game().players[0].deck.len(), 12);
        assert!(
            engine.game().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
    }
    #[test]
    fn security_main_pays_hand_fee_draws_two_and_places_at_both_seats() {
        for seat in [0, 1] {
            let (mut game, registry) = setup();
            game.turn = 1;
            game.memory = -10;
            game.players[0].battle.clear();
            game.players[0].hand = vec![MATCH.number.into()];
            game.players[0].security = vec![SecCard::down(CARD.number.into())];
            if seat == 1 {
                game.players.swap(0, 1);
                game.turn = 0;
                game.memory = 10;
            }
            let mut engine = Engine::new(game, &registry);
            act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
                false,
            );
            assert_eq!(engine.game().players[seat].deck.len(), 10);
            assert_eq!(
                engine.game().players[seat].hand,
                vec![TARGET.number.to_string(); 2]
            );
            assert!(
                engine.game().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == MATCH.number)
            );
            assert!(
                engine.game().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            );
            assert!(
                !engine.game().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }

    #[test]
    fn opponent_turn_delay_pays_before_free_play_and_rejects_unpayable_or_fresh_cases() {
        static MILLENNIUM: CardDef = CardDef {
            number: "T537-P193-OPPONENT-MILLENNIUM",
            name: "ミレニアモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        for seat in 0..2 {
            for (has_millennium, entered_now, from_trash) in [
                (true, false, false),
                (true, false, true),
                (false, false, false),
                (true, true, false),
            ] {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.extend([&SOURCE, &TARGET, &MATCH, &MILLENNIUM]);
                let registry = Registry::new(cards);
                game.turn = 1 - seat;
                game.memory = if game.turn == 0 { 10 } else { -10 };
                let mut option = Instance::new(2, vec![CARD.number.into()]).with_effect_placement();
                option.entered_turn = if entered_now { 3 } else { 2 };
                game.players[seat].battle = vec![
                    Instance::new(
                        1,
                        vec![
                            if has_millennium {
                                MILLENNIUM.number
                            } else {
                                SOURCE.number
                            }
                            .into(),
                        ],
                    ),
                    option,
                ];
                game.players[1 - seat].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
                game.players[seat].hand = if from_trash {
                    vec![]
                } else {
                    vec![MATCH.number.into()]
                };
                game.players[seat].trash = if from_trash {
                    vec![MATCH.number.into()]
                } else {
                    vec![]
                };
                let mut engine = Engine::new(game, &registry);
                let mut step = input(&mut engine, &registry, Ok(Action::Pass));
                let mut saw_opponent_end = false;
                for _ in 0..64 {
                    let activated = |event: &crate::ClientEvent| {
                        matches!(event, crate::ClientEvent::EffectActivated {
                        owner, effect_ref: Some(effect), timing: Some(EffectTiming::EndOfOpponentTurn), ..
                    } if *owner == seat && effect.card == CARD.number && effect.id == "main-delay")
                    };
                    saw_opponent_end |= engine
                        .event_log()
                        .project(EventViewer::Seat(seat))
                        .iter()
                        .any(activated)
                        || engine
                            .completed_steps()
                            .iter()
                            .flat_map(|completed| completed.events.iter())
                            .any(activated);
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let choice = choose(&engine.decision().unwrap().kind, false);
                    step = answer(&mut engine, &registry, choice);
                }
                assert_eq!(step, StepResult::Idle);
                let paid = has_millennium && !entered_now;
                assert!(engine.decision().is_none());
                assert_eq!(engine.game().turn, seat);
                assert_eq!(
                    engine.game().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    entered_now
                );
                assert_eq!(
                    engine.game().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    !paid
                );
                assert_eq!(
                    engine.game().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == MATCH.number)),
                    paid
                );
                assert_eq!(
                    engine.game().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == CARD.number),
                    !entered_now
                );
                assert_eq!(
                    engine.game().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == MILLENNIUM.number),
                    paid
                );
                assert_eq!(
                    engine.game().players[seat]
                        .hand
                        .iter()
                        .any(|c| c == MATCH.number),
                    !paid && !from_trash
                );
                assert!(
                    !engine.game().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == MATCH.number)
                );
                assert_eq!(engine.game().memory, if seat == 0 { 3 } else { -3 });
                if paid {
                    assert!(saw_opponent_end);
                }
            }
        }
    }
}
