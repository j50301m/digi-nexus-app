//! P-004 Gomamon（ゴマモン） — Blue Digimon, Lv.3, DP 1000, play cost 3.
//! Rookie / Vaccine / 海獣型.
//! Digivolve: Blue Lv.2, cost 0.
//! Effect: none
//! none
//! Inherited: [Your Turn][Once Per Turn] When you trash a digivolution card on one of your opponent's Digimon, gain 1 memory.
//! 【自分のターン】[ターンに1回]相手のデジモンの進化元を破棄したとき、メモリーを+1する。
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-004",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::SEA_BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you trash a digivolution card on one of your opponent's Digimon, gain 1 memory.",
            "【自分のターン】[ターンに1回]相手のデジモンの進化元を破棄したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］廢除對方數碼寶貝的進化元時，記憶體+1。",
            "【我方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                |ctx| matches!(&ctx.event, Event::DigivolutionCardTrashed { hosts } if hosts.iter().any(|(_, facts)| facts.owner != ctx.controller)),
            )),
            run: |ctx| {
                let Event::DigivolutionCardTrashed { ref hosts } = ctx.event else {
                    return Ok(Outcome::Nothing);
                };
                Ok(
                    if hosts.iter().any(|(_, facts)| facts.owner != ctx.controller) {
                        Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    },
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
    fn effect_trash_of_opposing_sources_gains_memory_only_once_per_turn() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST2-08"])];
        game.players[0].hand = vec!["P-003".into(), "P-003".into()];
        game.players[1].battle = vec![inst(2, &["ST2-02", "ST2-04", "ST2-08"])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 7);
        assert_eq!(engine.committed().players[1].trash.len(), 1);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.committed().players[1].trash.len(), 2);
    }
    #[test]
    fn pile_return_rule_disposal_does_not_trigger_inherited_memory_q4113() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST2-08"]), inst(2, &["BT2-079"])];
        game.players[0].hand = vec!["BT2-083".into()];
        game.players[1].battle = vec![inst(3, &["ST2-02", "ST2-04", "ST2-08"])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[1].trash.len(), 2);
        assert_eq!(
            engine.committed().memory,
            4,
            "rule disposal cannot grant memory"
        );
    }
    #[test]
    fn opponent_turn_effect_trash_does_not_trigger_your_turn_observer() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST2-08"])];
        game.players[1].hand = vec!["P-003".into()];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 1, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, -6);
        assert_eq!(engine.committed().players[0].trash[0], CARD.number);
    }
}
