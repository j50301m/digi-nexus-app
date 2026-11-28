//! P-034 DemiDevimon（ピコデビモン） — Purple Digimon, Lv.3, DP 2000, play 3.
//! Rookie / Virus / 小悪魔型.
//! Digivolve: Purple Lv.2, cost 0.
//! Inherited: [On Deletion] If you have 7 or more Digimon cards with [Devimon] in their names in your trash, you may play 1 [DanDevimon] from your trash without paying its memory cost.
//! 【消滅時】自分のトラッシュに名称に「デビモン」を含むデジモンカードが7枚以上あるとき、自分のトラッシュから、「ダンデビモン」1枚をコストを支払わずに登場できる。
//! Effect: none. Security: none.

use crate::card_query::catalog::p_034 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_034::*;

fn enough_devimons(ctx: &Ctx) -> bool {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .filter(|card| {
            ctx.registry
                .get(card)
                .is_some_and(|card| card.is_digimon_card() && query::DEVIMON.matches(&card))
        })
        .count()
        >= 7
}
pub static CARD: CardDef = CardDef {
    number: "P-034",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::EVIL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have 7 or more Digimon cards with [Devimon] in their names in your trash, you may play 1 [DanDevimon] from your trash without paying its memory cost.",
            "【消滅時】自分のトラッシュに名称に「デビモン」を含むデジモンカードが7枚以上あるとき、自分のトラッシュから、「ダンデビモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】在我方廢卡區中名稱含有「惡魔獸」的數碼寶貝卡有7張以上時，從我方廢卡區，1張「但丁惡魔獸」不需耗費消耗值即可登場。",
            "【消灭时】当我方废弃区中有7张或更多名称中包含“恶魔兽”的数码宝贝卡牌时，可以从我方的废弃区中不支付费用登场1张“但丁恶魔兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(enough_devimons)),
            run: |ctx| {
                play_one_card_from_zones_gated(
                    ctx,
                    &[Zone::Trash],
                    |card| query::DANDEVIMON.matches(&card),
                    &GATE,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.ensure_next_iid(100);
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 12];
            side.security = vec!["ST1-03".into(); 5];
        }
        game
    }
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
    }
    fn compare(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.committed(), seat, registry).unwrap())
                    .unwrap(),
                serde_json::to_value(
                    crate::player_view(right.committed(), seat, registry).unwrap()
                )
                .unwrap()
            );
        }
    }
    fn act<'a>(engine: &mut Engine<'a>, registry: &'a Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "action must be legal: {action:?}"
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.act(action.clone());
        assert_eq!(restored.act(action), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
        let answer = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            engine.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.resume(answer.clone());
        assert_eq!(restored.resume(answer), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn finish<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut step: StepResult) {
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        panic!("decision sequence did not finish");
    }

    #[test]
    fn own_post_deletion_trash_crosses_six_to_seven_and_plays_exact_physical_dan_q4148() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
        game.players[0].hand = vec!["BT7-107".into()];
        game.players[0].trash = vec![
            "BT4-088".into(),
            "BT4-088".into(),
            "ST6-08".into(),
            "ST6-08".into(),
            "ST6-08".into(),
            "ST6-08".into(),
        ];
        assert_eq!(game.players[0].trash.iter().filter_map(|card| registry.get(card)).filter(|card| card.card_type == CardType::Digimon && card.name.contains("デビモン")).count(), 6, "Q4148 starts with six actual Devimon-name cards");
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let mut step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChooseCards { options, max, .. } => {
                    if *max == 1 {
                        assert_eq!(options, &["BT4-088", "BT4-088"]);
                        Answer::Indices(vec![1])
                    } else {
                        assert_eq!(
                            *max, 2,
                            "only Calling From the Darkness's return may be skipped here"
                        );
                        Answer::Indices(vec![])
                    }
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected Dan revival {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle.len(),
            1,
            "positive revival must actually play a Digimon"
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT4-088"]
        );
        assert_eq!(engine.committed().memory, 9);
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(
            after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"]
                .as_u64()
                .unwrap(),
            before["players"][0]["trash"][1]["identity"]["cid"]
                .as_u64()
                .unwrap()
        );
        assert!(engine.events().iter().any(
            |e| matches!(e,ClientEvent::Played {card,..} if card.card.as_deref()==Some("BT4-088"))
        ));
    }
    #[test]
    fn six_matching_after_deletion_diaboromon_and_opponent_trash_do_not_qualify() {
        let registry = crate::card_registry();
        for include_diaboromon in [false, true] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
            game.players[0].hand = vec!["BT7-107".into()];
            game.players[0].trash = vec![
                "BT4-088".into(),
                "ST6-08".into(),
                "ST6-08".into(),
                "ST6-08".into(),
                "ST6-08".into(),
            ];
            if include_diaboromon {
                game.players[0].trash.push("BT2-082".into());
            }
            game.players[1].trash = vec!["ST6-08".into(); 12];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            finish(&mut engine, &registry, step);
            assert!(engine.committed().players[0].battle.is_empty());
        }
    }
    #[test]
    fn eligible_optional_revival_can_be_declined_and_formal_play_lock_is_respected() {
        let registry = crate::card_registry();
        for blocked in [false, true] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
            game.players[0].hand = vec!["BT7-107".into()];
            game.players[0].trash = vec![
                "BT4-088".into(),
                "ST6-08".into(),
                "ST6-08".into(),
                "ST6-08".into(),
                "ST6-08".into(),
                "ST6-08".into(),
            ];
            if blocked {
                game.players[1].battle = vec![inst(2, &["BT9-047"])];
            }
            let mut engine = Engine::new(game, &registry);
            let mut step = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let raw = match engine.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                    DecisionKind::ChooseCards { min, .. } => {
                        if *min == 0 {
                            Answer::Indices(vec![])
                        } else {
                            Answer::Optional(None)
                        }
                    }
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                    other => panic!("unexpected declined revival {other:?}"),
                };
                step = answer(&mut engine, &registry, raw);
            }
            finish(&mut engine, &registry, step);
            assert!(engine.committed().players[0].battle.is_empty());
        }
    }
}
