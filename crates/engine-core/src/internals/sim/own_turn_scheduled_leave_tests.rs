//! Engine-mechanism tests: [`FutureLeaveAt::OwnTurnEnd`], the "at the end of YOUR turn"
//! shape of a scheduled leave (EX10-072 ＜Delay＞, Q5744). An `OwnTurnEnd` entry fires at the end of
//! the CONTROLLER's own turn `when_turn_count`, not at an opponent turn-end; a parity-mismatched
//! entry stays pending (fail-safe); and the field's serde default keeps legacy saves on the
//! original `OpponentTurnEnd` behaviour. Drives through the public `Engine` surface, inspecting
//! `pub(crate)` state (the `future_leave_and_text_lines_tests` convention). The card-side end-to-end lives in
//! `cards/EX10/EX10_072.rs`.

use crate::*;

static TARGET: CardDef = CardDef {
    number: "S387TGT",
    name: "S387TGT",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance {
        iid,
        stack: vec![StackCard::up((card.to_string()).into())],
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

/// A board mid-way through the OPPONENT's (p1's) turn `turn_count` 6, with `iid` 9 on p0's field —
/// the instant an EX10-072-shaped ＜Delay＞ would resolve at that turn's end.
fn opponent_turn_game() -> Game {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = -3; // §16-16: p1 is the acting player on p1's turn
    g.next_iid = 50;
    g.players[0].battle.push(on_field(9, "S387TGT"));
    g.players[0].deck = vec!["S387TGT".into(); 5];
    g.players[1].deck = vec!["S387TGT".into(); 5];
    g
}

/// Drive the engine to `Idle`, answering any incidental engine decision pessimistically.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 25 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

// An `OwnTurnEnd` delete scheduled (from the opponent's turn 6) for the controller's own turn 7:
// it must NOT fire at the opponent's turn-end it was scheduled on, and MUST fire at the end of the
// controller's own turn 7.
#[test]
fn own_turn_end_leave_fires_at_controllers_own_turn_end_not_before() {
    let reg = Registry::new(vec![&TARGET]);
    let mut g = opponent_turn_game();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 0,
        when_turn_count: 7, // the controller's own next turn (turn 6 is the opponent's)
        iid: 9,
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OwnTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    // The opponent (p1) passes → end of turn 6. `when_turn_count` 7 ≠ 6 → kept, target alive.
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(c.turn, 0, "handover to the controller's own turn");
        assert_eq!(c.turn_count, 7);
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 9),
            "target alive through the opponent's turn-end"
        );
        assert_eq!(c.pending_future_leaves.len(), 1, "entry kept");
    }
    // The controller (p0) passes → end of their OWN turn 7 → `controller == turn` → fires.
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 9),
        "target deleted at the end of the controller's OWN turn"
    );
    assert!(
        c.pending_future_leaves.is_empty(),
        "the fired entry was drained"
    );
}

// Fail-safe: an `OwnTurnEnd` entry whose `when_turn_count` lands on an OPPONENT turn (wrong parity)
// does not fire at that turn's end — it stays pending instead of leaving at the wrong player's
// turn-end.
#[test]
fn own_turn_end_leave_with_opponent_turn_parity_stays_pending() {
    let reg = Registry::new(vec![&TARGET]);
    let mut g = opponent_turn_game();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 0,
        when_turn_count: 6, // turn 6 is the OPPONENT's turn — a mis-scheduled OwnTurnEnd
        iid: 9,
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OwnTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 9),
        "target NOT deleted at the opponent's turn-end (guard held)"
    );
    assert_eq!(
        c.pending_future_leaves.len(),
        1,
        "the mismatched entry stays pending (fail-safe), not silently dropped"
    );
}

// serde compatibility: a `FutureLeave` saved BEFORE the `at` field existed (the key absent from the
// JSON) loads as `OpponentTurnEnd` — the original G2 behaviour; a round-trip preserves `OwnTurnEnd`.
#[test]
fn future_leave_at_field_defaults_to_opponent_turn_end_for_old_saves() {
    let mut g = Game::new();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 0,
        when_turn_count: 7,
        iid: 9,
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OwnTurnEnd,
        by: None,
    });
    let mut v = serde_json::to_value(&g).expect("serialize");
    // Round-trip keeps the explicit `OwnTurnEnd`.
    let round: Game = serde_json::from_value(v.clone()).expect("round-trip");
    assert_eq!(round.pending_future_leaves[0].at, FutureLeaveAt::OwnTurnEnd);
    // Strip the field — the shape every legacy save has.
    if let Some(entry) = v
        .get_mut("pending_future_leaves")
        .and_then(|l| l.get_mut(0))
        .and_then(|e| e.as_object_mut())
    {
        entry.remove("at");
    }
    let old: Game = serde_json::from_value(v).expect("old-shape save still loads");
    assert_eq!(
        old.pending_future_leaves[0].at,
        FutureLeaveAt::OpponentTurnEnd,
        "the serde default is the original behaviour"
    );
}
