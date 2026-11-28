//! The engine drops an answer its replay did NOT consume: a rejected answer kept in the
//! list would re-raise the same decision on every later run (the poisoned-cursor class),
//! and the retained list's growth is the delivery layer's ONLY truthful "was my answer
//! accepted?" signal — decision equality cannot tell a rejection apart from two IDENTICAL
//! serial gates (the EX12-034 double ask that stranded a live bot match).

use crate::*;

static GATE_PROMPT: PromptRef = PromptRef::new("gate", "gate", "gate", "gate");
static PICK_PROMPT: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

// [Main] delete 1 opponent Digimon — the pick expects `Iids`.
static DELETER: CardDef = CardDef {
    number: "DEL",
    name: "DEL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let targets = ctx.pick_digimons_prompt(
                    crate::FilterData::opponent_digimon(),
                    1,
                    1,
                    &PICK_PROMPT,
                )?;
                Ok(crate::OutcomeData::Sequence(
                    targets
                        .into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

static DUMMY: CardDef = CardDef {
    number: "DUM",
    name: "DUM",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A wrong-typed answer must be DROPPED (retained answers unchanged), and the follow-up
// correct answer must then resolve the pick. Revert the pause-time truncation → the
// garbage `Bool` stays retained and the first assertion fails.
#[test]
fn rejected_answer_is_dropped_and_correct_answer_recovers() {
    let reg = Registry::new(vec![&DELETER, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DEL"));
    g.players[1].battle.push(on_field(10, "DUM"));
    g.players[1].battle.push(on_field(11, "DUM"));
    g.ensure_next_iid(12);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision);

    // Wrong type: the pick wants Iids; a Bool must bounce AND not be retained.
    let r = e.answer_choice(Answer::Bool(true));
    assert_eq!(r, StepResult::AwaitDecision, "the pick must re-raise");
    assert!(
        e.snapshot().answers.is_empty(),
        "a rejected answer must be dropped, not retained: {:?}",
        e.snapshot().answers
    );

    // The correct answer then resolves normally.
    let r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::Idle);
    assert!(
        !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "the picked Digimon must be deleted"
    );
}

// Identical serial questions within one box still consume separate answers.
static DOUBLE_GATE: CardDef = CardDef {
    number: "DGT",
    name: "DGT",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let first = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                let second = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: u8::from(first) + u8::from(second),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn identical_serial_gates_each_consume_their_answer() {
    let reg = Registry::new(vec![&DOUBLE_GATE, &DUMMY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DGT"));
    g.players[0].deck = vec![("DUM".to_string()).into(), ("DUM".to_string()).into()];
    g.ensure_next_iid(2);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision);
    let first = e.decision().cloned().expect("first gate");

    let r = e.answer_choice(Answer::Bool(false));
    assert_eq!(r, StepResult::AwaitDecision, "the second gate must follow");
    let second = e.decision().cloned().expect("second gate");
    // The two decisions are indistinguishable by comparison — exactly why decision
    // equality can never be a progress signal…
    assert_eq!(first, second, "the serial gates are bit-for-bit identical");
    // …while the retained answers DID grow (the first "no" was accepted).
    assert_eq!(e.snapshot().answers.len(), 1);

    // A wrong-typed answer at the SECOND gate must not grow the list — this is the
    // rejection half of the progress signal, mid-sequence (revert the pause-time
    // truncation → the garbage stays retained and this fails).
    let r = e.answer_choice(Answer::Iids(vec![]));
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the second gate must re-raise"
    );
    assert_eq!(
        e.snapshot().answers.len(),
        1,
        "a rejected mid-sequence answer must be dropped"
    );

    let r = e.answer_choice(Answer::Bool(false));
    assert_eq!(r, StepResult::Idle, "second no commits the action");
    assert!(e.decision().is_none());
}
