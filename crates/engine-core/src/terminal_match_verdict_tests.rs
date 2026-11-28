use crate::*;

#[test]
fn a_draw_stops_actions_and_turn_chaining_after_continuation_restore() {
    let reg = Registry::new(vec![]);
    for phase in [Phase::Main, Phase::Unsuspend] {
        let mut g = Game::new();
        g.phase = phase;
        g.result = Some(GameResult::Draw);
        let e = Engine::new(g, &reg);
        let saved = serde_json::to_value(e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_value(saved).unwrap(), &reg);
        let before = serde_json::to_value(e.committed()).unwrap();
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .is_empty()
        );
        for action in [Action::Pass, Action::OpenTurn, Action::AdvancePhase] {
            assert_eq!(e.act(action), StepResult::Idle);
            assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
            assert!(e.events().is_empty());
        }
        for seat in [0, 1] {
            let view = player_view(e.committed(), seat, &reg).expect("board query settles");
            assert_eq!(view.result, Some(GameResult::Draw));
            assert_eq!(view.winner(), None);
        }
    }
}

#[test]
fn a_game_restores_legacy_winners_without_accepting_two_verdicts() {
    let mut saved = serde_json::to_value(Game::new()).unwrap();
    let object = saved.as_object_mut().unwrap();
    object.remove("result");
    object.insert("winner".into(), serde_json::json!(1));
    let restored: Game = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(restored.result, Some(GameResult::Win { player: 1 }));
    assert_eq!(restored.winner(), Some(1));
    saved
        .as_object_mut()
        .unwrap()
        .insert("result".into(), serde_json::json!({"kind": "draw"}));
    assert!(serde_json::from_value::<Game>(saved).is_err());
}
