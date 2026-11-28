use engine_core::{Continuation, Deck, Engine, GameResult, Registry, StepResult};
use std::time::Duration;

pub(crate) const CORPUS_JSON: &str = include_str!("../fixtures/reported-expert-game.json");

pub(crate) const RESPONSE_CASES: [(usize, u64); 10] = [
    (7, 5),
    (8, 5),
    (20, 5),
    (22, 5),
    (43, 10),
    (44, 10),
    (75, 10),
    (85, 10),
    (86, 10),
    (90, 10),
];

pub(crate) fn response_target(index: usize) -> Duration {
    Duration::from_secs(
        RESPONSE_CASES
            .iter()
            .find(|(case, _)| *case == index)
            .expect("case outside the fixed corpus")
            .1,
    )
}

pub(crate) fn reported_positions(reg: &Registry) -> Vec<(usize, Continuation)> {
    let raw: serde_json::Value = serde_json::from_str(CORPUS_JSON).unwrap();
    let deck = |key: &str| Deck {
        main: serde_json::from_value(raw[key]["main"].clone()).unwrap(),
        eggs: serde_json::from_value(raw[key]["eggs"].clone()).unwrap(),
    };
    let a = deck("deck_a");
    let b = deck("deck_b");
    let (mut engine, _) = Engine::begin(
        a,
        b,
        raw["first"].as_u64().unwrap() as usize,
        raw["seed"].as_u64().unwrap(),
        reg,
    );
    let mut out = Vec::new();
    for (index, step) in raw["inputs"].as_array().unwrap().iter().enumerate() {
        let mut cont = engine.snapshot();
        cont.committed.manual_breeding_skip = raw["manual_breeding_skip"].as_bool().unwrap();
        engine = Engine::restore_without_frames(cont, reg);
        let chooser = engine
            .decision()
            .map(|d| d.chooser)
            .unwrap_or(engine.committed().turn);
        if chooser == 1 && engine.snapshot().pregame.is_none() && engine.game().result.is_none() {
            out.push((index, engine.snapshot()));
        }
        let result = if let Some(action) = step.get("Act") {
            engine.act(serde_json::from_value(action.clone()).unwrap())
        } else {
            engine.resume(serde_json::from_value(step["Resume"].clone()).unwrap())
        };
        assert!(
            !matches!(result, StepResult::Failed(_)),
            "input {index}: {result:?}"
        );
    }
    assert_eq!(
        engine.committed().result,
        Some(GameResult::Win { player: 1 })
    );
    out
}
