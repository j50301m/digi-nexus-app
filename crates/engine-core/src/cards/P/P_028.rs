//! P-028 Pulsemon（パルスモン） — Yellow Digimon, Lv.3, DP 2000, play 3.
//! Rookie / Vaccine / 獣人型.
//! Digivolve: Yellow Lv.2, cost 0.
//! Effect: [On Play] If you have 3 or more security cards, trigger ＜Draw 1＞. (Draw 1 card from your deck.) If you have 3 or fewer security cards, gain 1 memory.
//! 【登場時】自分のセキュリティが3枚以上なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。自分のセキュリティが3枚以下なら、メモリー+1。
//! Inherited: none. Security: none.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-028",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BEASTKIN],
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
            "[On Play] If you have 3 or more security cards, trigger ＜Draw 1＞. (Draw 1 card from your deck.) If you have 3 or fewer security cards, gain 1 memory.",
            "【登場時】自分のセキュリティが3枚以上なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。自分のセキュリティが3枚以下なら、メモリー+1。",
            "【登場時】我方安全區有3張卡片以上時，《1抽》（從我方的卡組中抽取1張卡片）。我方安全區有3張卡片以下時，記憶體+1。",
            "【登场时】当我方持有3张或更多的安防卡牌时，《抽1张卡》（从我方的卡组上抽取1张卡牌）。当我方持有的安防卡牌不多于3张时，内存值+1。",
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
                let mut ops = Vec::new();
                if ctx.game.security_len(ctx.controller) >= 3 {
                    ops.push(Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    });
                }
                if ctx.game.security_len(ctx.controller) <= 3 {
                    ops.push(Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    });
                }
                Ok(Outcome::Sequence(ops))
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
    fn two_three_four_security_execute_the_two_independent_conditions_q4137() {
        let registry = crate::card_registry();
        for (security, draws, memory) in [(2, 0, 8), (3, 1, 8), (4, 1, 7)] {
            let mut game = game();
            game.players[0].security = vec!["ST1-03".into(); security];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[0].hand.len(), draws);
            assert_eq!(engine.committed().memory, memory);
            assert_eq!(engine.committed().players[0].security.len(), security);
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|e| matches!(e, ClientEvent::Drew { .. }))
                    .count(),
                draws
            );
        }
    }
    #[test]
    fn independent_memory_processing_still_runs_when_deck_is_empty() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].security = vec!["ST1-03".into(); 3];
        game.players[0].deck.clear();
        game.players[0].hand = vec![CARD.number.into()];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 8);
        assert!(engine.committed().players[0].hand.is_empty());
    }
}
