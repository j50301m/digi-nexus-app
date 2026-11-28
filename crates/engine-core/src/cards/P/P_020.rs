//! P-020 VenomMyotismon（ヴェノムヴァンデモン） — Purple Digimon, Lv.6, DP 11000, play cost 11.
//! Mega / Virus / 魔獣型.
//! Digivolve: Purple Lv.5, cost 3.
//! Effect: [On Deletion] You may play a purple Digimon Card with a level of 4 or less from your trash without paying its memory cost. Any[On Play] effects on Digimon played with this effect don't activate.
//! 【消滅時】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_020::*;

pub static CARD: CardDef = CardDef {
    number: "P-020",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::DARK_ANIMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play a purple Digimon Card with a level of 4 or less from your trash without paying its memory cost. Any[On Play] effects on Digimon played with this effect don't activate.",
            "【消滅時】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
            "【消滅時】從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
            "【消灭时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(mut play) = pick_free_play_from_zones_gated(
                    ctx,
                    &[Zone::Trash],
                    |card| {
                        card.is_digimon_card()
                            && card.has_color(Color::Purple)
                            && card.effective_level() <= 4
                    },
                    &PICK,
                )?
                else {
                    return Ok(Outcome::Nothing);
                };
                if let Op::PlayCardFromZone {
                    trigger_on_play, ..
                } = &mut play
                {
                    *trigger_on_play = false;
                }
                Ok(Outcome::Sequence(vec![play]))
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
    fn deletion_plays_actual_low_level_purple_copy_without_its_on_play() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        game.players[0].trash = vec![
            "P-018".into(),
            "P-018".into(),
            "ST1-03".into(),
            "BT3-085".into(),
        ];
        game.players[0].hand = vec!["BT7-107".into()];
        game.players[1].battle = vec![inst(2, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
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
        let mut step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { options, min, .. } => {
                    if *min == 0 {
                        step = answer(&mut engine, &registry, Answer::Indices(vec![]));
                        continue;
                    }
                    assert_eq!(options, &["P-018", "P-018"]);
                    Answer::Indices(vec![1])
                }
                // Keep the final board assertion meaningful if On Play is accidentally enabled.
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options[..usize::from(*min)].to_vec())
                }
                other => panic!("unexpected deletion decision: {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-018"]
        );
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .any(|instance| instance.iid == 2),
            "suppressed On Play must not delete this rookie"
        );
        assert_eq!(
            engine.committed().memory,
            9,
            "only the option cost spends memory; the selected Digimon is free"
        );
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(
            after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"]
                .as_u64()
                .unwrap(),
            before["players"][0]["trash"][1]["identity"]["cid"]
                .as_u64()
                .unwrap()
        );
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("P-018"))));
    }
    #[test]
    fn missing_candidate_decline_and_formal_play_lock_do_not_play() {
        let registry = crate::card_registry();
        for (trash, blocked) in [(&["ST1-03", "BT3-085"][..], false), (&["P-018"][..], true)] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number])];
            game.players[0].trash = trash.iter().map(|c| (*c).into()).collect();
            game.players[0].hand = vec!["BT7-107".into()];
            if blocked {
                game.players[1].battle = vec![inst(2, &["BT9-047"])];
            }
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
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        game.players[0].trash = vec!["P-018".into()];
        game.players[0].hand = vec!["BT7-107".into()];
        let mut engine = Engine::new(game, &registry);
        let mut step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = engine.decision().unwrap().kind.selection_kind();
            let raw = match kind {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                DecisionKind::ChooseCards { min, .. } => {
                    if *min == 0 {
                        Answer::Indices(vec![])
                    } else {
                        Answer::Optional(None)
                    }
                }
                other => panic!("unexpected decline {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].battle.is_empty());
    }
}
