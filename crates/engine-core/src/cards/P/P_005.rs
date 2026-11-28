//! P-005 Patamon（パタモン） — Yellow Digimon, Lv.3, DP 2000, play cost 4.
//! Rookie / Data / 哺乳類型.
//! Digivolve: Yellow Lv.2, cost 0.
//! Effect: [On Play] If you have 1 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck in your security stack.)
//! 【登場時】自分のセキュリティが1枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-005",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::MAMMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
            "[On Play] If you have 1 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck in your security stack.)",
            "【登場時】自分のセキュリティが1枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
            "【登場時】我方安全區有1張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【登场时】当我方持有的安防卡牌不多于1张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.security_len(ctx.controller) <= 1
            })),
            run: |ctx| {
                Ok(if ctx.game.security_len(ctx.controller) <= 1 {
                    Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }])
                } else {
                    Outcome::Nothing
                })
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
    fn recovery_only_at_zero_or_one_security_moves_the_actual_deck_top() {
        let registry = crate::card_registry();
        for security in 0..=2 {
            let mut game = game();
            game.players[0].security = vec!["ST1-03".into(); security];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            finish(&mut engine, &registry, step);
            let expected = usize::from(security <= 1);
            assert_eq!(
                engine.committed().players[0].security.len(),
                security + expected
            );
            assert_eq!(engine.committed().players[0].deck.len(), 12 - expected);
            if expected == 1 {
                let after = serde_json::to_value(engine.committed()).unwrap();
                assert_eq!(
                    after["players"][0]["security"][security]["card"]["identity"]["cid"]
                        .as_u64()
                        .unwrap(),
                    before["players"][0]["deck"][11]["identity"]["cid"]
                        .as_u64()
                        .unwrap()
                );
            }
        }
    }
    #[test]
    fn empty_deck_does_not_create_a_security_card() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].deck.clear();
        game.players[0].security.clear();
        game.players[0].hand = vec![CARD.number.into()];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].security.is_empty());
    }
}
