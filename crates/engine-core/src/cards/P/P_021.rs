//! P-021 A New World（新たな世界） — Green Option, use cost 0.
//! [Main] If you have [Mimi Tachikawa] in play, you may play a [Palmon] from your hand without paying its memory cost to return 1 of your [Mimi Tachikawa] cards to its owner's hand.
//! 【メイン】自分の「太刀川ミミ」がいるとき、自分の手札から、「パルモン」1枚をコストを支払わずに登場させることで、自分の「太刀川ミミ」1体を手札に戻す。
//! [Security] Add this card to your hand.
//! 【セキュリティ】このカードを手札に加える。
//! Inherited: none. Q4130: Palmon is played without paying its cost.

use crate::card_query::catalog::p_021 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_021::*;

fn own_mimis(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|instance| {
            ctx.game
                .live_field_top(ctx.registry, &instance.iid())
                .is_some_and(|card| query::MIMI.matches(&card))
        })
        .map(|instance| instance.iid())
        .collect()
}

static MAIN: EffectStage = EffectStage::If {
    condition: |ctx, _| !own_mimis(ctx).is_empty(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::PlayHandFree {
            accept: |card| query::PALMON.matches(&card),
            prompt: &PLAY_PAYMENT,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let candidates = own_mimis(ctx);
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let chosen = ctx.pick_from_iids_prompt(candidates, 1, 1, &RETURN_MIMI)?;
            Ok(Outcome::Sequence(
                chosen
                    .into_iter()
                    .map(|iid| Op::ReturnToHand { iid })
                    .collect(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "P-021",
    name: "新たな世界",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] If you have [Mimi Tachikawa] in play, you may play a [Palmon] from your hand without paying its memory cost to return 1 of your [Mimi Tachikawa] cards to its owner's hand.",
                "【メイン】自分の「太刀川ミミ」がいるとき、自分の手札から、「パルモン」1枚をコストを支払わずに登場させることで、自分の「太刀川ミミ」1体を手札に戻す。",
                "【主要】場上存在我方的「太刀川美美」時，從我方手牌中，使1張「巴魯獸」不需耗費消耗值即可登場，並將我方1隻「太刀川美美」放回手牌。",
                "【主要】当我方场上存在”太刀川美美“时，可从我方的手牌中不支付费用登场1张\"巴鲁兽\"，并将我方的1张\"太刀川美美\"放回到手牌中。",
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

    static PROTECTED_MIMI: CardDef = CardDef {
        number: "T-P21-PROTECTED-MIMI",
        name: "太刀川ミミ",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::ReturnByEffects)],
            },
        }],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &PROTECTED_MIMI,
            &crate::cards::card_bt1_089::CARD,
            &crate::cards::card_bt9_088::CARD,
            &crate::cards::card_bt9_047::CARD,
            &crate::cards::card_bt15_045::CARD,
            &crate::cards::card_bt1_067::CARD,
            &crate::cards::card_st4_04::CARD,
            &crate::cards::card_st1_03::CARD,
            &crate::cards::card_st9_04::CARD,
        ])
    }

    fn game(hand: &[&str]) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 3;
        game.ensure_next_iid(100);
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-089".into()]));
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

    fn finish<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut step: StepResult) {
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        panic!("decision sequence did not finish");
    }

    #[test]
    fn palmon_payment_and_mimi_return_move_the_selected_physical_copies() {
        let registry = registry();
        let mut game = game(&["ST4-04", "ST4-04"]);
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT1-089".into()]));
        let mut engine = Engine::new(game, &registry);
        let before = value(&engine);
        assert_ne!(
            cid(&before["players"][0]["hand"][1]),
            cid(&before["players"][0]["hand"][2])
        );
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseCards { min: 1, max: 1, .. }
        ));
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![2])),
            StepResult::Idle
        );
        let after = value(&engine);
        assert_eq!(
            cid(&after["players"][0]["hand"][0]),
            cid(&before["players"][0]["hand"][1])
        );
        assert_eq!(
            cid(&after["players"][0]["hand"][1]),
            cid(&before["players"][0]["battle"][1]["stack"][0]["card"])
        );
        assert_eq!(
            cid(&after["players"][0]["battle"][1]["stack"][0]["card"]),
            cid(&before["players"][0]["hand"][2])
        );
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("ST4-04"))));
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::LeftField { card, to: Zone::Hand, .. } if card.card.as_deref() == Some("BT1-089"))));
    }

    #[test]
    fn declining_and_unavailable_palmon_payments_never_return_mimi() {
        let registry = registry();
        for mode in ["decline", "missing", "wrong-name", "locked"] {
            let hand = match mode {
                "missing" => vec![],
                "wrong-name" => vec!["BT15-045"],
                _ => vec!["ST4-04"],
            };
            let mut game = game(&hand);
            if mode == "locked" {
                game.players[1]
                    .battle
                    .push(Instance::new(2, vec!["BT9-047".into()]));
            }
            let mut engine = Engine::new(game, &registry);
            let before = value(&engine);
            let step = use_option(&mut engine, &registry);
            if mode == "decline" {
                assert_eq!(step, StepResult::AwaitDecision);
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Optional(None)),
                    StepResult::Idle
                );
            } else {
                assert_eq!(step, StepResult::Idle);
            }
            let after = value(&engine);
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
            assert_eq!(engine.committed().memory, 3);
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::Played { .. } | ClientEvent::ProcessingConditionUnmet { .. }
            )));
        }
    }

    #[test]
    fn only_an_own_field_exact_mimi_satisfies_the_condition() {
        let registry = registry();
        for mode in ["missing", "opponent", "dual-name"] {
            let mut game = game(&["ST4-04"]);
            game.players[0].battle.clear();
            game.players[0]
                .battle
                .push(Instance::new(3, vec!["ST4-04".into()]));
            match mode {
                "opponent" => game.players[1]
                    .battle
                    .push(Instance::new(1, vec!["BT1-089".into()])),
                "dual-name" => game.players[0]
                    .battle
                    .push(Instance::new(1, vec!["BT9-088".into()])),
                _ => (),
            }
            let mut engine = Engine::new(game, &registry);
            assert_eq!(use_option(&mut engine, &registry), StepResult::Idle);
            assert_eq!(engine.committed().players[0].hand.len(), 1);
            assert!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.as_str() == CARD.number)
            );
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Played { .. }))
            );
        }
    }

    #[test]
    fn a_paid_palmon_stays_when_the_named_return_benefit_is_prohibited() {
        let registry = registry();
        let mut game = game(&["ST4-04"]);
        game.players[0].battle = vec![Instance::new(1, vec![PROTECTED_MIMI.number.into()])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].battle.len(), 2);
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().memory, 3);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("ST4-04"))));
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::LeftField { .. }))
        );
    }

    #[test]
    fn real_palmon_on_play_pending_processing_and_reveal_still_resolve() {
        let registry = registry();
        let mut game = game(&["BT1-067"]);
        game.players[0].deck = vec!["ST1-03".into(), "ST1-03".into(), "ST9-04".into()];
        let mut engine = Engine::new(game, &registry);
        let step = use_option(&mut engine, &registry);
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut engine, &registry, Answer::Indices(vec![0]));
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT1-067")
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.as_str() == "BT1-089")
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.as_str() == "ST9-04")
        );
        assert_eq!(engine.committed().players[0].deck.len(), 2);
        assert_eq!(engine.committed().memory, 3);
    }

    #[test]
    fn security_adds_this_physical_option_to_hand_without_running_main() {
        let registry = registry();
        let mut game = game(&[]);
        game.turn = 1;
        game.memory = -3;
        game.players[0].battle.clear();
        game.players[0].hand.clear();
        game.players[0].security = vec!["BT1-089".into(), CARD.number.into()];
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
        let step = engine.act(action);
        finish(&mut engine, &registry, step);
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
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Played { .. }))
        );
    }
}
