//! Incremental event delivery — while paused, `Engine::events` exposes the
//! run-so-far facts, and that list is a STABLE PREFIX of the eventual commit (replay
//! determinism). Delivery layers stream the suffix per push; these tests pin the engine
//! contract they rely on.

use crate::*;

fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.players[0].deck = vec!["ST1-03".into(); 10];
    g.players[1].deck = vec!["ST1-03".into(); 10];
    g.players[0].battle = vec![Instance::new(1, vec!["ST1-07".to_string()])];
    g.players[0].hand = vec!["ST1-08".into()]; // [When Digivolving] pauses on a DP pick
    g
}

#[test]
fn paused_events_expose_the_run_so_far() {
    // Pre- a pause DROPPED the partial events, so everything that already visibly
    // happened (cost paid, the digivolve itself, the §8-3-3 draw) reached the UI only at
    // commit — one late batch after the whole decision chain. (Revert the pause change in
    // engine.rs → this fails.)
    let registry = card_registry();
    let mut e = Engine::new(board(), &registry);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    assert_eq!(r, StepResult::AwaitDecision);
    let paused = e.events().to_vec();
    assert!(
        paused
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Digivolved { .. })),
        "the digivolve already happened and must be visible at the pause; got {paused:?}"
    );
    assert!(
        paused
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Drew { player: 0, n: 1 })),
        "the digivolve draw too; got {paused:?}"
    );
}

#[test]
fn paused_events_are_a_stable_prefix_of_the_commit() {
    // The suffix-streaming contract: the committed run's event list must start with exactly
    // the paused run's list (same committed game + same answer prefix + same RNG ⇒ same
    // facts in the same order).
    let registry = card_registry();
    let mut e = Engine::new(board(), &registry);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::AwaitDecision
    );
    let paused = e.events().to_vec();
    assert!(!paused.is_empty(), "this pause point has prior facts");
    assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
    let committed = e.events();
    assert!(
        committed.len() > paused.len(),
        "the answered effect adds facts (EffectActivated / DpChanged)"
    );
    assert_eq!(
        &committed[..paused.len()],
        paused.as_slice(),
        "the paused list is a byte-stable prefix of the commit"
    );
}
