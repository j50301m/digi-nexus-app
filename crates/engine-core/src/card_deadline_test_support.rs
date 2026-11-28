use crate::*;

pub(crate) fn game(turn: Pid) -> Game {
    let mut game = Game::new();
    game.turn = turn;
    game.phase = Phase::Main;
    game.turn_count = 6;
    game.memory = if turn == 0 { 5 } else { -5 };
    game.next_iid = 100;
    for player in &mut game.players {
        player.deck = ["ST1-02", "ST2-02", "ST3-02", "ST4-02"]
            .into_iter()
            .flat_map(|card| std::iter::repeat_n(card.into(), 3))
            .collect();
    }
    game
}

pub(crate) fn instance(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
}

pub(crate) fn mixed_suspension_game(owner: Pid) -> Game {
    let mut game = game(owner);
    game.memory = if owner == 0 { 10 } else { -10 };
    let mut rested = instance(10, &["ST5-02"]);
    rested.suspended = true;
    game.players[1 - owner].battle = vec![rested, instance(11, &["ST1-12"])];
    game.players[1 - owner].security = vec![SecCard::down("ST5-02".into()); 4];
    game
}

#[track_caller]
pub(crate) fn assert_iid_pick(engine: &Engine<'_>, prompt: &PromptText, expected: &[Iid]) {
    let question = engine.decision().expect("a real public selection");
    assert_eq!(question.prompt.label.as_ref(), Some(prompt));
    let DecisionKind::ChooseDigimon { options, .. } = question.kind.selection_kind() else {
        panic!("expected field selection, got {:?}", question.kind);
    };
    assert_eq!(options, expected);
}

pub(crate) fn kaiser_game(owner: Pid, card: &str, host: &str) -> Game {
    let mut game = game(1 - owner);
    game.players[owner].battle = vec![instance(1, &[card, host])];
    game.players[owner].security = vec![SecCard::down("ST2-15".into())];
    game.players[1 - owner].battle = vec![instance(10, &["ST1-03"])];
    game
}

fn facts(engine: &Engine<'_>, registry: &Registry) -> serde_json::Value {
    serde_json::json!({
        "game": engine.game(),
        "decision": engine.decision(),
        "events": engine.events(),
        "snapshot": engine.snapshot(),
        "views": [
            player_view(engine.game(), 0, registry).unwrap(),
            player_view(engine.game(), 1, registry).unwrap()
        ]
    })
}

fn compare_step<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    step: impl Fn(&mut Engine<'r>) -> StepResult,
) -> StepResult {
    let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), registry);
    let mut cloned = engine.clone();
    let result = step(engine);
    assert_eq!(step(&mut restored), result);
    assert_eq!(step(&mut cloned), result);
    assert_eq!(facts(engine, registry), facts(&restored, registry));
    assert_eq!(facts(engine, registry), facts(&cloned, registry));
    *engine = restored;
    result
}

pub(crate) fn act<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    action: Action,
) -> StepResult {
    assert!(
        legal_actions(engine.game(), registry)
            .unwrap()
            .contains(&action),
        "the witness uses a public legal action"
    );
    compare_step(engine, registry, |engine| engine.act(action.clone()))
}

pub(crate) fn answer<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    answer: Answer,
) -> StepResult {
    assert!(engine.decision().is_some());
    compare_step(engine, registry, |engine| {
        engine.answer_choice(answer.clone())
    })
}

pub(crate) fn default_pending_order<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    step: StepResult,
) -> StepResult {
    if step != StepResult::AwaitDecision {
        return step;
    }
    if let Some(Decision {
        kind: DecisionKind::ChoosePendingEffect { options },
        ..
    }) = engine.decision()
    {
        let default = options.len() as i32;
        return answer(engine, registry, Answer::Number(default));
    }
    step
}

pub(crate) fn kaiser_play<'r>(engine: &mut Engine<'r>, registry: &'r Registry) -> StepResult {
    assert_eq!(
        act(
            engine,
            registry,
            Action::Attack {
                attacker: 10,
                target: AttackTargetData::Player
            }
        ),
        StepResult::AwaitDecision
    );
    answer(engine, registry, Answer::Indices(vec![0]))
}
