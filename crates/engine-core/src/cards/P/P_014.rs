//! P-014 Kurisarimon（クリサリモン） — Black Digimon, Lv.4, DP 5000, play cost 4.
//! Champion / Unknown / 種族不明.
//! Digivolve: Black Lv.3, cost 2.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)[When Attacking] Lose 2 memory.
//! ≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）【アタック時】メモリーを-2する。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-014",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Champion,
    attribute: Attribute::Unknown,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-blocker",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）",
                "《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）",
                "《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-attack",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 2 memory.",
                "【アタック時】メモリーを-2する。",
                "【攻擊時】記憶體-2。",
                "【攻击时】内存值-2",
            ),
        },
    ],
    properties: &[Property::Blocker],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: -2,
                }]))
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
    fn attacking_loses_two_memory_and_does_not_cancel_the_attack() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 8);
        assert_eq!(engine.committed().players[1].security.len(), 4);
        assert!(
            engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::MemoryChanged { to: 8 }))
        );
    }
    #[test]
    fn real_block_suspends_and_wins_without_attacking_memory_penalty() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        game.players[1].battle = vec![inst(2, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: AttackTargetData::Player
                }
            ),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].battle[0].suspended);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().memory, -10);
        assert_eq!(engine.committed().players[0].security.len(), 5);
        assert!(
            engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Blocked { .. }))
        );
    }
}
