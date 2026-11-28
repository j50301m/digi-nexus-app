//! (BT16) — engine-mechanism tests: G2 (`Op::ScheduleFutureLeave` + `FutureLeaveKind` +
//! `Game::pending_future_leaves`). A LEAVE (delete / return-top-to-hand) scheduled at turn N fires at
//! the controller's NEXT opponent turn-end (turn_count N+1), NOT at the controller's OWN turn-end. The
//! leave-shaped mirror of A2 `pending_future_play` (`breeding_reactions_and_play_cost_tests.rs`). Each test builds throwaway
//! `CardDef` statics and drives them through the public `Engine` surface, inspecting `pub(crate)` state.

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

const fn tamer(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors,
        ..CardDef::EMPTY
    }
}

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

/// Drive the engine to `Idle`, answering any incidental engine decision pessimistically.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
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

// A target Digimon that lives on player 0's board — the thing the scheduled leave acts on.
static G2_TARGET: CardDef = dgm("G2TGT", &[Color::Red], 5, 6000);
// A second target card used as the TOP of a 2-card stack in the return-to-hand test.
static G2_TARGET2: CardDef = dgm("G2TGT2", &[Color::Red], 6, 9000);

// ════════════════════════════════════ G2 — Delete ════════════════════════════════════

// A Tamer whose `[Main]` schedules a future DELETE of iid 9 for the controller's next opponent
// turn-end (turn_count + 1). The card's `run` owns the schedule; here it is unconditional.
static G2_DELETE_SCHEDULER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ScheduleFutureLeave {
                        repeat: false,
                        iid: ctx.game.test_reference(9),
                        when_turn_count: ctx.game.turn_count().saturating_add(1),
                        kind: FutureLeaveKind::Delete,
                        at: FutureLeaveAt::OpponentTurnEnd,
                    },
                ]))
            },
        },
    )],
    ..tamer("G2DSCHED", &[Color::Purple])
};

#[test]
fn future_delete_fires_at_next_opponent_turn_end_not_before() {
    let reg = Registry::new(vec![&G2_DELETE_SCHEDULER, &G2_TARGET]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["G2DSCHED"])); // the scheduler
    g.players[0].battle.push(on_field(9, &["G2TGT"])); // the target to delete
    g.players[0].deck = vec!["G2TGT".into(); 5];
    g.players[1].deck = vec!["G2TGT".into(); 5];
    let mut e = Engine::new(g, &reg);
    // Activate the scheduler on player 0's turn (turn_count 2): it schedules for turn_count 3.
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(
            c.pending_future_leaves.len(),
            1,
            "a future leave was scheduled"
        );
        assert_eq!(c.pending_future_leaves[0].when_turn_count, 3);
        assert_eq!(c.pending_future_leaves[0].controller, 0);
        assert_eq!(c.pending_future_leaves[0].iid, 9);
        assert!(matches!(
            c.pending_future_leaves[0].kind,
            FutureLeaveKind::Delete
        ));
        // NOT yet deleted.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 9),
            "target alive at scheduling time"
        );
    }
    // Player 0 passes → end of player 0's OWN turn (turn_count 2→3). The schedule must NOT fire here
    // (it fires at the OPPONENT's turn-end, not the controller's own).
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(c.turn, 1, "now player 1's turn");
        assert_eq!(
            c.pending_future_leaves.len(),
            1,
            "the schedule survives player 0's own turn-end (fires at the OPPONENT's turn-end)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 9),
            "target still alive"
        );
    }
    // Player 1 passes → end of player 1's turn (turn_count 3). NOW player 0's schedule fires
    // (`EndOfOpponentTurn` for player 0, turn_count matches) → iid 9 is deleted.
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 9),
        "the target was deleted at the opponent's turn-end"
    );
    assert!(
        c.pending_future_leaves.is_empty(),
        "the fired entry was drained"
    );
}

// ════════════════════════════════════ G2 — ReturnTopToHand ════════════════════════════════════

// A Tamer whose `[Main]` schedules a future RETURN-TOP-TO-HAND of iid 9 for the next opponent turn-end.
static G2_RETURN_SCHEDULER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ScheduleFutureLeave {
                        repeat: false,
                        iid: ctx.game.test_reference(9),
                        when_turn_count: ctx.game.turn_count().saturating_add(1),
                        kind: FutureLeaveKind::ReturnTopToHand,
                        at: FutureLeaveAt::OpponentTurnEnd,
                    },
                ]))
            },
        },
    )],
    ..tamer("G2RSCHED", &[Color::Purple])
};

#[test]
fn future_return_to_hand_fires_at_next_opponent_turn_end_top_to_hand_under_trashed() {
    let reg = Registry::new(vec![&G2_RETURN_SCHEDULER, &G2_TARGET, &G2_TARGET2]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["G2RSCHED"]));
    // Target has a digivolution (under) card "G2TGT" below its top "G2TGT2"; only the TOP returns to
    // hand, the under-card is trashed (Q2675/Q2677/Q2681).
    g.players[0].battle.push(on_field(9, &["G2TGT", "G2TGT2"]));
    g.players[0].deck = vec!["G2TGT".into(); 5];
    g.players[1].deck = vec!["G2TGT".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    // Player 0 passes (own turn-end, turn_count 2→3) → must NOT fire.
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert!(
        e.committed().players[0].battle.iter().any(|i| i.iid == 9),
        "target still on field after the controller's own turn-end"
    );
    // Player 1 passes (turn_count 3 turn-end) → player 0's schedule fires → return top to hand.
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 9),
        "the target left the battle area (returned to hand)"
    );
    assert!(
        c.players[0].hand.iter().any(|x| x == "G2TGT2"),
        "the TOP card returned to its owner's hand"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "G2TGT"),
        "the under (digivolution) card was trashed, not returned"
    );
    assert!(
        c.pending_future_leaves.is_empty(),
        "the fired entry was drained"
    );
}

// A no-longer-on-field iid is a harmless no-op at drain time (Q5534): schedule a leave for an iid that
// has already left → nothing happens, the entry is still drained.
#[test]
fn future_leave_for_gone_iid_is_noop() {
    let reg = Registry::new(vec![&G2_DELETE_SCHEDULER, &G2_TARGET]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["G2DSCHED"]));
    // NOTE: iid 9 is NOT on the field — the scheduler still schedules it (unconditional).
    g.players[0].deck = vec!["G2TGT".into(); 5];
    g.players[1].deck = vec!["G2TGT".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(
        r,
        StepResult::Idle,
        "drain of a gone-iid leave does not pause or panic"
    );
    assert!(
        e.committed().pending_future_leaves.is_empty(),
        "the (no-op) entry was still drained"
    );
}

// ════════════════════════════ N4 — Pulsemon-text digivolve line ════════════════════════════
// §8-1-2-1 / Q5846: the BT16 Pulsemon line prints "[Digivolve] Lv.4 w/[Pulsemon] in its TEXT" —
// the source's whole print, not its name, so the line carries `in_text`.
static N4_PULSE_LINE: DigivolveReq = DigivolveReq {
    level: Some(4),
    cost: 3,
    in_text: Some(TextToken::Pulsemon),
    ..DigivolveReq::EMPTY
};
// A Lv.4 source in the BT16 Pulsemon-TEXT family BY NUMBER, but whose NAME is not "Pulsemon".
static N4_TEXT_SRC: CardDef = CardDef {
    number: "BT16-034", // Tempomon — references [Pulsemon] in printed text, not in its name
    name: "テンポモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    ..CardDef::EMPTY
};
// A plain Lv.4 source with no [Pulsemon] in name or text.
static N4_PLAIN_SRC: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    ..CardDef::EMPTY
};

#[test]
fn n4_pulsemon_text_line_accepts_text_family_source_not_plain() {
    // The text line ACCEPTS a Pulsemon-text Lv.4 source even though its NAME isn't Pulsemon
    // (reverting the slot to `name` makes `digivolve_line_ok` reject this → the assert fails).
    assert!(super::digivolve_line_ok(
        &N4_PULSE_LINE,
        &crate::LiveCard::loose(&N4_TEXT_SRC)
    ));
    // ...but REJECTS a plain Lv.4 source with no [Pulsemon] in name or text.
    assert!(!super::digivolve_line_ok(
        &N4_PULSE_LINE,
        &crate::LiveCard::loose(&N4_PLAIN_SRC),
    ));
}
