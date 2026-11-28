//! P-022 DNA Digivolution - Hearts United（ジョグレス進化 今、心をひとつに） — Blue Option, use cost 0.
//! [Main] If you have [Davis Motomiya] and [Ken Ichijoji] in play, you may place 1 [ExVeemon] and 1 [Stingmon] from your hand at the bottom of your deck in any order to play 1 [Paildramon] from your hand without paying its memory cost.
//! 【メイン】自分の「本宮大輔」と「一乗寺賢」がいるとき、自分の手札の「エクスブイモン」と「スティングモン」1枚ずつを好きな順番でデッキの下に戻すことで、自分の手札から、「パイルドラモン」1枚をコストを支払わずに登場させる。
//! [Security] Add this card to your hand.
//! 【セキュリティ】このカードを手札に加える。
//! Inherited: none. Q4131: Both named hand cards must be returned; a single card cannot be returned alone.

use crate::card_query::catalog::p_022 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_022::*;

fn named_on_own_field(ctx: &Ctx, name: &crate::NameRef) -> bool {
    ctx.game.battle(ctx.controller).any(|instance| {
        ctx.game
            .live_field_top(ctx.registry, &instance.iid())
            .is_some_and(|card| name.matches(&card))
    })
}

static RETURN_ROLES: [CostCardRole; 2] = [
    CostCardRole {
        accept: |card| query::EXVEEMON.matches(&card),
        prompt: &RETURN_EXVEEMON,
    },
    CostCardRole {
        accept: |card| query::STINGMON.matches(&card),
        prompt: &RETURN_STINGMON,
    },
];

static MAIN: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        named_on_own_field(ctx, &query::DAVIS) && named_on_own_field(ctx, &query::KEN)
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::ReturnCardSetToDeck {
            sources: CostCardSources::Hand,
            cards: &RETURN_ROLES,
            bottom: true,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let candidates: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, card)| {
                    ctx.registry
                        .get(card)
                        .is_some_and(|card| query::PAILDRAMON.matches(&card))
                })
                .map(|(index, card)| (index, card.clone()))
                .collect();
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(
                    candidates.iter().map(|(_, card)| card.clone()).collect(),
                    vec![CardZone::Hand; candidates.len()],
                    1,
                    1,
                    &PLAY_PAILDRAMON,
                ),
            )?;
            let Some((index, _)) = picked
                .first()
                .and_then(|&position| candidates.get(position))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index: *index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "P-022",
    name: "ジョグレス進化 今、心をひとつに",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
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
                "[Main] If you have [Davis Motomiya] and [Ken Ichijoji] in play, you may place 1 [ExVeemon] and 1 [Stingmon] from your hand at the bottom of your deck in any order to play 1 [Paildramon] from your hand without paying its memory cost.",
                "【メイン】自分の「本宮大輔」と「一乗寺賢」がいるとき、自分の手札の「エクスブイモン」と「スティングモン」1枚ずつを好きな順番でデッキの下に戻すことで、自分の手札から、「パイルドラモン」1枚をコストを支払わずに登場させる。",
                "【主要】場上存在我方的「本宮大輔」和「一乘寺賢」時，將我方手牌中的「V仔獸EX」和「飛蟲獸」各1張依任意順序放回卡組下面，並從我方手牌中，使1張「機甲龍獸」不需耗費消耗值即可登場。",
                "【主要】当我方场上存在\"本宫大辅\"和\"一乘寺贤\"时，可将我方手牌中的1张\"XV兽\"和1张\"飞虫兽\"自选顺序放回到卡组最下方，并不支付费用从我方手牌中登场1张\"机甲龙兽\"。",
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
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Action, Answer, ClientEvent, DecisionKind, Engine, Game, Phase, Registry, StepResult,
    };

    static BOTH_NAMES: CardDef = CardDef {
        number: "T-P22-BOTH-NAMES",
        name: "Shared role fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        also_named: &["エクスブイモン", "スティングモン"],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &BOTH_NAMES,
            &crate::cards::card_bt3_093::CARD,
            &crate::cards::card_bt3_094::CARD,
            &crate::cards::card_bt8_088::CARD,
            &crate::cards::card_ex10_068::CARD,
            &crate::cards::card_st9_04::CARD,
            &crate::cards::card_st9_09::CARD,
            &crate::cards::card_st9_05::CARD,
            &crate::cards::card_bt3_058::CARD,
            &crate::cards::card_bt9_047::CARD,
            &crate::cards::card_st1_03::CARD,
        ])
    }

    fn game(hand: &[&str]) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 3;
        game.ensure_next_iid(100);
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT3-093".into()]),
            Instance::new(2, vec!["BT3-094".into()]),
        ];
        game.players[0].hand = std::iter::once(CARD.number)
            .chain(hand.iter().copied())
            .map(Into::into)
            .collect();
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 12];
        }
        game
    }

    fn value(engine: &Engine<'_>) -> serde_json::Value {
        serde_json::to_value(engine.committed()).unwrap()
    }

    fn cid(card: &serde_json::Value) -> u64 {
        card["identity"]["cid"].as_u64().unwrap()
    }

    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
        let selected = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            engine.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let direct = engine.resume(selected.clone());
        assert_eq!(restored.resume(selected), direct);
        assert_eq!(value(engine), value(&restored));
        assert_eq!(
            serde_json::to_value(engine.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        *engine = restored;
        direct
    }

    fn use_option(engine: &mut Engine<'_>, registry: &Registry) -> StepResult {
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action)
        );
        engine.act(action)
    }

    #[test]
    fn full_return_then_mandatory_free_play_tracks_distinct_physical_cards_and_selected_order() {
        let registry = registry();
        let mut engine = Engine::new(game(&["ST9-04", "ST9-04", "ST9-09", "ST9-05"]), &registry);
        let before = value(&engine);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseGrouped { groups, .. } if groups.len() == 2)
        );
        let offered_state = value(&engine);
        for invalid in [vec![0], vec![0, 0], vec![0, 1]] {
            assert_eq!(
                answer(&mut engine, &registry, Answer::Indices(invalid)),
                StepResult::AwaitDecision
            );
            assert_eq!(value(&engine), offered_state);
        }
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![2, 1])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseCards {
                min: 1,
                max: 1,
                allow_none: false,
                ..
            }
        ));
        assert!(!matches!(
            engine.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let after = value(&engine);
        assert_eq!(
            cid(&after["players"][0]["hand"][0]),
            cid(&before["players"][0]["hand"][1])
        );
        assert_eq!(
            cid(&after["players"][0]["deck"][0]),
            cid(&before["players"][0]["hand"][2])
        );
        assert_eq!(
            cid(&after["players"][0]["deck"][1]),
            cid(&before["players"][0]["hand"][3])
        );
        assert_eq!(
            cid(&after["players"][0]["battle"][2]["stack"][0]["card"]),
            cid(&before["players"][0]["hand"][4])
        );
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.committed().players[0].deck.len(), 14);
        let returned: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Moved {
                    player: 0,
                    from: Zone::Hand,
                    to: Zone::DeckBottom,
                    cards,
                    ..
                } => Some(cards),
                _ => None,
            })
            .flatten()
            .cloned()
            .collect();
        assert_eq!(returned, vec![Some("ST9-09".into()), Some("ST9-04".into())]);
        assert_eq!(engine.events().iter().filter(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("ST9-05"))).count(), 1);
    }

    #[test]
    fn absent_or_wrong_roles_do_not_allow_partial_payment_and_declining_moves_nothing() {
        let registry = registry();
        for hand in [
            vec!["ST9-04", "ST9-05"],
            vec!["ST9-09", "ST9-05"],
            vec!["ST9-04", "ST9-04", "ST9-05"],
            vec!["ST9-04", "BT3-058", "ST9-05"],
            vec![BOTH_NAMES.number, "ST9-05"],
        ] {
            let mut engine = Engine::new(game(&hand), &registry);
            let before = value(&engine);
            assert_eq!(use_option(&mut engine, &registry), StepResult::Idle);
            let after = value(&engine);
            assert_eq!(after["players"][0]["deck"], before["players"][0]["deck"]);
            assert_eq!(
                after["players"][0]["battle"],
                before["players"][0]["battle"]
            );
            assert_eq!(engine.committed().players[0].hand.len(), hand.len());
            assert!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.as_str() == CARD.number)
            );
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::Played { .. } | ClientEvent::ProcessingConditionUnmet { .. }
            )));
        }
        let mut engine = Engine::new(game(&["ST9-04", "ST9-09", "ST9-05"]), &registry);
        let before = value(&engine);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Optional(None)),
            StepResult::Idle
        );
        let after = value(&engine);
        assert_eq!(after["players"][0]["deck"], before["players"][0]["deck"]);
        assert_eq!(engine.committed().players[0].hand.len(), 3);
        assert_eq!(engine.committed().players[0].battle.len(), 2);
        assert_eq!(engine.committed().memory, 3);
    }

    #[test]
    fn no_paildramon_or_a_play_lock_does_not_undo_the_complete_return_cost() {
        let registry = registry();
        for blocked in [false, true] {
            let hand = if blocked {
                vec!["ST9-04", "ST9-09", "ST9-05"]
            } else {
                vec!["ST9-04", "ST9-09"]
            };
            let mut game = game(&hand);
            if blocked {
                game.players[1]
                    .battle
                    .push(Instance::new(3, vec!["BT9-047".into()]));
            }
            let mut engine = Engine::new(game, &registry);
            let before = value(&engine);
            assert_eq!(
                use_option(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            let step = answer(&mut engine, &registry, Answer::Indices(vec![1, 0]));
            if blocked {
                assert_eq!(step, StepResult::AwaitDecision);
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Indices(vec![0])),
                    StepResult::Idle
                );
            } else {
                assert_eq!(step, StepResult::Idle);
            }
            let after = value(&engine);
            assert_eq!(
                cid(&after["players"][0]["deck"][0]),
                cid(&before["players"][0]["hand"][1])
            );
            assert_eq!(
                cid(&after["players"][0]["deck"][1]),
                cid(&before["players"][0]["hand"][2])
            );
            assert_eq!(engine.committed().players[0].battle.len(), 2);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(blocked)
            );
            assert_eq!(engine.committed().memory, 3);
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::Played { .. } | ClientEvent::ProcessingConditionUnmet { .. }
            )));
        }
    }

    #[test]
    fn exact_own_field_davis_and_ken_are_required_but_a_formal_ken_rule_alias_qualifies() {
        let registry = registry();
        for mode in ["missing-davis", "missing-ken", "opponent-ken", "dual-name"] {
            let mut game = game(&["ST9-04", "ST9-09", "ST9-05"]);
            match mode {
                "missing-davis" => {
                    game.players[0].battle.remove(0);
                }
                "missing-ken" => {
                    game.players[0].battle.remove(1);
                }
                "opponent-ken" => {
                    let ken = game.players[0].battle.remove(1);
                    game.players[1].battle.push(ken);
                }
                _ => {
                    game.players[0].battle = vec![Instance::new(1, vec!["BT8-088".into()])];
                }
            };
            game.players[0]
                .battle
                .push(Instance::new(3, vec!["ST9-04".into()]));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(use_option(&mut engine, &registry), StepResult::Idle);
            assert_eq!(engine.committed().players[0].hand.len(), 3);
            assert!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.as_str() == CARD.number)
            );
            assert_eq!(engine.committed().players[0].deck.len(), 12);
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Played { .. }))
            );
        }
        let mut game = game(&["ST9-04", "ST9-09", "ST9-05"]);
        game.players[0].battle[1] = Instance::new(2, vec!["EX10-068".into()]);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].battle.len(), 3);
        assert_eq!(
            engine.committed().players[0].battle[2]
                .stack_top()
                .map(String::as_str),
            Some("ST9-05")
        );
        assert_eq!(engine.committed().memory, 3);
    }

    #[test]
    fn synthetic_alias_overlap_requires_distinct_cards_and_retains_selected_physical_order() {
        let registry = registry();
        for hand in [
            vec![BOTH_NAMES.number, "ST9-04", "ST9-05"],
            vec![BOTH_NAMES.number, BOTH_NAMES.number, "ST9-05"],
        ] {
            let mut engine = Engine::new(game(&hand), &registry);
            let before = value(&engine);
            assert_ne!(
                cid(&before["players"][0]["hand"][1]),
                cid(&before["players"][0]["hand"][2])
            );
            assert_eq!(
                use_option(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Indices(vec![0, 0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Indices(vec![1, 0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Indices(vec![0])),
                StepResult::Idle
            );
            let after = value(&engine);
            assert_eq!(
                cid(&after["players"][0]["deck"][0]),
                cid(&before["players"][0]["hand"][1])
            );
            assert_eq!(
                cid(&after["players"][0]["deck"][1]),
                cid(&before["players"][0]["hand"][2])
            );
            assert_eq!(engine.committed().players[0].battle.len(), 3);
            assert!(engine.committed().players[0].hand.is_empty());
        }
    }

    #[test]
    fn security_returns_the_checked_physical_option_without_paying_the_main_cost() {
        let registry = registry();
        let mut game = game(&[]);
        game.turn = 1;
        game.memory = -3;
        game.players[0].battle.clear();
        game.players[0].hand.clear();
        game.players[0].security = vec!["BT3-093".into(), CARD.number.into()];
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into()]));
        let mut engine = Engine::new(game, &registry);
        let before = value(&engine);
        let action = Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        let mut step = engine.act(action);
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected security decision {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        let after = value(&engine);
        assert_eq!(
            cid(&after["players"][0]["hand"][0]),
            cid(&before["players"][0]["security"][1]["card"])
        );
        assert_eq!(
            after["players"][0]["security"][0],
            before["players"][0]["security"][0]
        );
        assert_eq!(engine.committed().players[0].security.len(), 1);
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().players[0].deck.len(), 12);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Played { .. }))
        );
    }
}
