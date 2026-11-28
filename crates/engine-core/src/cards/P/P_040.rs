//! P-040 Purple Memory Boost!（ヴァイオレット・メモリーブースト！！） — Purple Option, use cost 3.
//! Level / DP / digivolution / traits / inherited: none.
//! 【メイン】自分のデッキの上から4枚オープンする。その中の紫のデジモンカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・メモリー+2。
//! 【セキュリティ】このカードをバトルエリアに置く。
//! Q4159, Q4160: a placed Option does not supply color; Delay needs no color source.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_040::*;

fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |card| card.is_digimon_card() && card.has_color(Color::Purple),
                &REVEAL_PICK,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

static DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-040",
    name: "ヴァイオレット・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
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
                "[Main] Reveal the top 4 cards of your deck. Add 1 purple Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order. Then, place this card in your battle area.",
                "【メイン】自分のデッキの上から4枚オープンする。その中の紫のデジモンカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開4張卡片。將其中1張紫色的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的4张卡牌。将其中的1张紫色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (Trash this card in your battle area to activate the effect below. You can't activate this effect the turn this card enters play.) ・Gain 2 memory.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・メモリー+2。",
                "【主要】《延遲》（廢除戰鬥區的此張卡片，發揮以下的效果。此效果在放置的回合無法發揮）・記憶體+2。",
                "【主要】≪延迟≫（可从战斗区中丢弃此卡牌，并发动以下效果。此效果不能在放置此卡牌的回合中发动）\n・内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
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

    const BASE: CardDef = CardDef {
        number: "T-MB-MATCH",
        name: "Matching Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef { ..BASE };
    static MULTI: CardDef = CardDef {
        number: "T-MB-MULTI",
        colors: &[Color::Purple, Color::White],
        ..BASE
    };
    static WRONG: CardDef = CardDef {
        number: "T-MB-WRONG",
        colors: &[Color::White],
        ..BASE
    };
    static TAMER: CardDef = CardDef {
        number: "T-MB-TAMER",
        name: "Matching Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-MB-OPTION",
        name: "Matching Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &MATCH, &MULTI, &WRONG, &TAMER, &OPTION])
    }
    fn base() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 8;
        game.ensure_next_iid(100);
        game.players[0]
            .battle
            .push(Instance::new(1, vec![MATCH.number.into()]));
        game.players[0].hand = vec![CARD.number.into()];
        for side in &mut game.players {
            side.deck = vec![WRONG.number.into(); 16];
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
        assert_eq!(engine.decision(), restored.decision());
        assert_eq!(
            serde_json::to_value(engine.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for viewer in [0, 1] {
            assert_eq!(
                serde_json::to_value(
                    crate::player_view(engine.committed(), viewer, registry).unwrap()
                )
                .unwrap(),
                serde_json::to_value(
                    crate::player_view(restored.committed(), viewer, registry).unwrap()
                )
                .unwrap()
            );
        }
        *engine = restored;
        direct
    }
    fn act(engine: &mut Engine<'_>, registry: &Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "action was not legal: {action:?}"
        );
        engine.act(action)
    }
    fn finish<'a>(
        engine: &mut Engine<'a>,
        registry: &'a Registry,
        mut step: StepResult,
    ) -> Vec<ClientEvent> {
        let mut delivered = engine.events().to_vec();
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return delivered;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => {
                    let reverse: Vec<_> = selected.iter().copied().rev().collect();
                    Answer::Indices(constraints.complete_order(selected, &reverse).unwrap())
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision {other:?}"),
            };
            step = answer(engine, registry, raw);
            delivered.extend_from_slice(engine.events());
        }
        panic!("decision sequence did not finish");
    }
    fn boost_iid(engine: &Engine<'_>) -> crate::Iid {
        engine.committed().players[0]
            .battle
            .iter()
            .find(|instance| instance.stack_top().is_some_and(|card| card == CARD.number))
            .unwrap()
            .iid
    }

    #[test]
    fn main_requires_one_matching_digimon_and_preserves_physical_choice_and_bottom_order() {
        let registry = registry();
        let mut game = base();
        game.players[0].deck = vec![
            WRONG.number.into(),
            OPTION.number.into(),
            TAMER.number.into(),
            MATCH.number.into(),
            MATCH.number.into(),
        ];
        let mut engine = Engine::new(game, &registry);
        let before = value(&engine);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }
            ),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseCards { min: 1, max: 1, options, .. } if options == &vec![MATCH.number.to_string(), MATCH.number.to_string()])
        );
        assert!(!matches!(
            engine.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Indices(vec![1]));
        finish(&mut engine, &registry, step);
        let after = value(&engine);
        assert_eq!(
            cid(&after["players"][0]["hand"][0]),
            cid(&before["players"][0]["deck"][3])
        );
        let actual: Vec<_> = after["players"][0]["deck"]
            .as_array()
            .unwrap()
            .iter()
            .map(cid)
            .collect();
        let expected: Vec<_> = [4, 2, 1, 0]
            .iter()
            .map(|&index| cid(&before["players"][0]["deck"][index]))
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            cid(&after["players"][0]["battle"][1]["stack"][0]["card"]),
            cid(&before["players"][0]["hand"][0])
        );
        assert_eq!(engine.committed().memory, 5);
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain {
                    iid: boost_iid(&engine)
                })
        );
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some(CARD.number))));
    }

    #[test]
    fn main_places_even_with_no_matching_card_or_a_short_or_empty_deck() {
        let registry = registry();
        for deck in [
            vec![],
            vec![OPTION.number],
            vec![WRONG.number, TAMER.number, OPTION.number],
            vec![MULTI.number],
        ] {
            let mut game = base();
            game.players[0].deck = deck.iter().map(|number| (*number).into()).collect();
            let mut engine = Engine::new(game, &registry);
            let before = value(&engine);
            let step = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            finish(&mut engine, &registry, step);
            let matching = usize::from(deck == vec![MULTI.number]);
            assert_eq!(engine.committed().players[0].hand.len(), matching);
            assert_eq!(
                engine.committed().players[0].deck.len(),
                deck.len() - matching
            );
            assert_eq!(engine.committed().players[0].battle.len(), 2);
            assert_eq!(engine.committed().memory, 5);
            assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some(CARD.number))));
            if matching == 1 {
                assert_eq!(
                    cid(&value(&engine)["players"][0]["hand"][0]),
                    cid(&before["players"][0]["deck"][0])
                );
            } else {
                let mut original: Vec<_> = before["players"][0]["deck"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(cid)
                    .collect();
                let mut final_cards: Vec<_> = value(&engine)["players"][0]["deck"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(cid)
                    .collect();
                original.sort_unstable();
                final_cards.sort_unstable();
                assert_eq!(final_cards, original);
            }
        }
    }

    #[test]
    fn real_turns_release_delay_and_declining_keeps_cost_and_memory_untouched() {
        let registry = registry();
        let mut engine = Engine::new(base(), &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut engine, &registry, step);
        let iid = boost_iid(&engine);
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid })
        );
        let initial_turn = engine.committed().turn_count;
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        for _ in 0..12 {
            if engine.committed().turn == 0 && engine.committed().phase == Phase::Main {
                break;
            }
            let action = if engine.committed().phase == Phase::Main {
                Action::Pass
            } else {
                Action::AdvancePhase
            };
            let step = act(&mut engine, &registry, action);
            finish(&mut engine, &registry, step);
        }
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().phase, Phase::Main);
        assert!(engine.committed().turn_count > initial_turn);
        let memory = engine.committed().memory;
        let trash = engine.committed().players[0].trash.clone();
        assert_eq!(
            act(&mut engine, &registry, Action::ActivateMain { iid }),
            StepResult::AwaitDecision
        );
        let no = if matches!(
            engine.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ) {
            Answer::Optional(None)
        } else {
            Answer::Bool(false)
        };
        assert_eq!(answer(&mut engine, &registry, no), StepResult::Idle);
        assert_eq!(engine.committed().memory, memory);
        assert_eq!(engine.committed().players[0].trash, trash);
        assert_eq!(boost_iid(&engine), iid);
        let step = act(&mut engine, &registry, Action::ActivateMain { iid });
        let completed = finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, memory + 2);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|instance| instance.iid == iid)
        );
        assert_eq!(
            engine.committed().players[0]
                .trash
                .iter()
                .filter(|card| card.as_str() == CARD.number)
                .count(),
            1
        );
        assert!(
            completed.iter().any(
                |event| matches!(event, ClientEvent::MemoryChanged { to } if *to == memory + 2)
            )
        );
        assert!(completed.iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(CARD.number) && source.iid == Some(iid))));
        assert!(completed.iter().any(|event| matches!(event, ClientEvent::LeftField { card, to: Zone::Trash, .. } if card.card.as_deref() == Some(CARD.number) && card.iid == Some(iid))));
    }

    #[test]
    fn placed_option_does_not_supply_color_but_delay_needs_no_color_source() {
        let registry = registry();
        let mut game = base();
        game.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
        let mut engine = Engine::new(game, &registry);
        let actions = crate::legal_actions(engine.committed(), &registry).unwrap();
        assert!(!actions.contains(&Action::UseOption {
            player: 0,
            hand_idx: 0
        }));
        assert!(actions.contains(&Action::ActivateMain { iid: 1 }));
        let step = act(&mut engine, &registry, Action::ActivateMain { iid: 1 });
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 10);
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().players[0].hand.len(), 1);
    }

    #[test]
    fn security_places_the_checked_physical_option_without_revealing_or_adding_memory() {
        let registry = registry();
        let mut game = base();
        game.turn = 1;
        game.memory = -8;
        game.players[0].battle.clear();
        game.players[0].hand.clear();
        game.players[0].security = vec![WRONG.number.into(), CARD.number.into()];
        game.players[1]
            .battle
            .push(Instance::new(2, vec![WRONG.number.into()]));
        let mut engine = Engine::new(game, &registry);
        let before = value(&engine);
        let deck = engine.committed().players[0].deck.clone();
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        let after = value(&engine);
        assert_eq!(
            cid(&after["players"][0]["battle"][0]["stack"][0]["card"]),
            cid(&before["players"][0]["security"][1]["card"])
        );
        assert_eq!(
            after["players"][0]["security"][0],
            before["players"][0]["security"][0]
        );
        assert_eq!(engine.committed().players[0].deck, deck);
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().memory, -8);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some(CARD.number))));
    }
}
