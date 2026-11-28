//! P-013 Keramon（ケラモン） — Black Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Unknown / 種族不明.
//! Digivolve: Black Lv.2, cost 0.
//! Effect: none
//! none
//! Inherited: [Opponent's Turn] This Digimon gets +1000 DP.
//! 【相手のターン】このデジモンをDP+1000。
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-013",
    name: "ケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Rookie,
    attribute: Attribute::Unknown,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "inherited-1",
        registrations: &[],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] This Digimon gets +1000 DP.",
            "【相手のターン】このデジモンをDP+1000。",
            "【對方回合】此數碼寶貝的DP值+1000。",
            "【对方的回合】此数码宝贝的DP+1000。",
        ),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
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
    fn inherited_opponent_turn_dp_appears_after_real_turn_handoff() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST5-10"])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            crate::player_view(engine.committed(), 0, &registry)
                .unwrap()
                .players[0]
                .battle[0]
                .effective_dp,
            Some(9000)
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1);
        assert_eq!(
            crate::player_view(engine.committed(), 1, &registry)
                .unwrap()
                .players[0]
                .battle[0]
                .effective_dp,
            Some(10000)
        );
    }
    #[test]
    fn top_card_does_not_receive_its_inherited_opponent_turn_bonus() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        let mut engine = Engine::new(game, &registry);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(
            crate::player_view(engine.committed(), 0, &registry)
                .unwrap()
                .players[0]
                .battle[0]
                .effective_dp,
            Some(2000)
        );
    }
}
