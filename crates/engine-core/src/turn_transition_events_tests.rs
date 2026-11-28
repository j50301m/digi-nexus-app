//! Event-emission completeness — every player-visible board change produces a
//! `ClientEvent`. These pin the holes found by the emission audit (an entire real game had
//! ZERO `Drew`/`SuspendChanged`): each test fails if its fix is reverted.

use crate::*;

fn reg() -> Registry {
    card_registry()
}

fn vanilla(iid: u32, number: &str, suspended: bool) -> Instance {
    Instance::new(iid, vec![number.to_string()]).with_suspended(suspended)
}

/// A Main-phase board with NO eggs/breeding (so a turn handover auto-advances through the
/// opponent's whole opening — unsuspend, draw, empty breeding — without pausing).
fn main_board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2; // past the first turn, so the turn draw applies (§6-3-1-1)
    g.memory = 3;
    g.players[0].deck = vec!["ST1-03".into(); 10];
    g.players[1].deck = vec!["ST1-03".into(); 10];
    g
}

#[test]
fn turn_handover_emits_drew_for_the_new_turn_player() {
    // S1: the turn draw ran through a bare `apply_op`, which bypasses `post_event` — an
    // entire real game logged ZERO draws. (Revert the apply_sequence rewiring in turn.rs → fails.)
    let registry = reg();
    let mut e = Engine::new(main_board(), &registry);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Drew { player: 1, n: 1 })),
        "the opponent's turn-opening draw must be a logged fact; got {:?}",
        e.events()
    );
}

#[test]
fn turn_start_unsuspend_emits_suspend_changed() {
    // S2: the turn-start mass unsuspend went through `Sim::unsuspend`, which only fired the
    // INTERNAL trigger — never the display fact. (Revert the transition-point emission → fails.)
    let registry = reg();
    let mut g = main_board();
    g.players[1].battle = vec![vanilla(7, "ST1-03", true)]; // suspended; unsuspends on their turn
    let mut e = Engine::new(g, &registry);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(7)
        )),
        "the turn-start unsuspend must be a logged fact; got {:?}",
        e.events()
    );
}

#[test]
fn attack_declaration_emits_attacker_suspend_exactly_once() {
    // S2: the §11-2 declaration suspend was silent. Also pins single-source emission — the
    // transition point fires exactly ONE SuspendChanged (no double from removed old sites).
    let registry = reg();
    let mut g = main_board();
    g.players[0].battle = vec![vanilla(1, "ST1-06", false)];
    g.players[1].security = vec!["ST1-03".into()];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let suspends: Vec<_> = e
        .events()
        .iter()
        .filter(|ev| {
            matches!(
                ev,
                ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(1)
            )
        })
        .collect();
    assert_eq!(
        suspends.len(),
        1,
        "declaration suspend = exactly one display fact; got {:?}",
        e.events()
    );
}

#[test]
fn digivolve_emits_drew() {
    // S1: the §8-3-3 digivolve draw also ran through a bare `apply_op`.
    let registry = reg();
    let mut g = main_board();
    g.players[0].battle = vec![vanilla(1, "ST1-03", false)]; // Lv3 red
    g.players[0].hand = vec!["ST1-07".into()]; // Lv4 red, digivolves over Lv3
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Drew { player: 0, n: 1 })),
        "the digivolve draw must be a logged fact; got {:?}",
        e.events()
    );
}

#[test]
fn hatch_emits_moved_egg_deck_to_breeding() {
    // The hatch was a bare state push — a player action with zero log record.
    let registry = reg();
    let mut g = main_board();
    g.players[1].egg_deck = vec!["ST1-01".into()];
    let mut e = Engine::new(g, &registry);
    // Pass → opponent's opening pauses at their breeding choice (they have an egg).
    assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
    // Modes are [nothing, hatch] → pick 1 = hatch.
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved { player: 1, from: Zone::EggDeck, to: Zone::Breeding, cards, .. }
                if cards == &vec![Some("ST1-01".to_string())]
        )),
        "hatching must be a logged fact; got {:?}",
        e.events()
    );
}

#[test]
fn breeding_promotion_emits_moved_to_battle_area() {
    // The §6-4 breeding→battle move was a bare Vec move — the user-visible "moved to battle".
    let registry = reg();
    let mut g = main_board();
    g.players[1].breeding = vec![vanilla(9, "ST1-03", false)]; // Lv3+ → movable
    let mut e = Engine::new(g, &registry);
    assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
    // Modes are [nothing, move] → pick 1 = move.
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved { player: 1, from: Zone::Breeding, to: Zone::BattleArea, cards, .. }
                if cards == &vec![Some("ST1-03".to_string())]
        )),
        "the promotion must be a logged fact; got {:?}",
        e.events()
    );
}
