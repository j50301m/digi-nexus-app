//! P-001 Agumon（アグモン） — Red Digimon, Lv.3, DP 3000, play cost 5.
//! Rookie / Vaccine / 爬虫類型.
//! Digivolve: Red Lv.2, cost 0.
//! Effect: [On Play] Delete 1 of your opponent's Digimon with 3000 DP or less.
//! 【登場時】DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_001::*;

pub static CARD: CardDef = CardDef {
    number: "P-001",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【登場時】DP3000以下の相手のデジモン1体を消滅させる。",
            "【登場時】消滅對方1隻DP值3000以下的數碼寶貝。",
            "【登场时】消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(iid) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon()
                        .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
                    false,
                    &PICK,
                )?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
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
    fn on_play_controller_selects_live_dp_boundary_and_logs_deletion() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![inst(1, &["ST1-03"])];
        game.players[1].battle = vec![
            inst(2, &["ST1-03"]),
            inst(3, &["P-003"]),
            inst(4, &["ST1-06"]),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap().chooser, 0);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[2, 3])
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![3]));
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![2, 4]
        );
        assert_eq!(engine.committed().players[0].battle.len(), 2);
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Deleted { card, by: Some(by), .. } if card.card.as_deref() == Some("P-003") && by == CARD.number)));
    }
    #[test]
    fn no_eligible_opponent_has_no_deletion_window() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].battle = vec![inst(2, &["ST1-06"])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Deleted { .. }))
        );
    }
}
