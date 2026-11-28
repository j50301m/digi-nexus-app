//! §1-2-3-2 deck-out — the draw-phase loss.
//!
//! `docs/rules/comprehensive-rules-ja.txt` §1-2-3-2, verbatim:
//!
//! > Your opponent has 0 cards in their deck and can't draw during their draw phase (deck-out).
//!
//! The loss is tied to the DRAW PHASE. Three things follow, each pinned here: emptying the deck
//! is not yet a loss (the next draw phase is), the first player's first turn cannot deck-out
//! (§6-3-1-1: they draw 0), and an effect draw on an empty deck stays a silent no-op. §1-2-2
//! adds a fourth: once decided, the turn stops opening — no breeding phase, no hatch question —
//! and a later `AdvancePhase` does not resume it.
//!
//! Every test drives the public engine (`Engine::act` → the chained `Action::OpenTurn`) and reads
//! the verdict the way a client does, through `player_view`.

use crate::*;

/// A plain Digimon — the only card any deck here holds.
static FILLER: CardDef = CardDef {
    number: "T-DOFILL",
    name: "Fillermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// A Digi-Egg whose printed `{Breeding}[Start of Your Main Phase]` box draws 1 — an EFFECT draw.
static EGG_DRAW: CardDef = CardDef {
    number: "T-DOEGG",
    name: "Eggdrawmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::BreedingTop,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    Registry::new(vec![&FILLER, &EGG_DRAW])
}

/// A Main-phase board on `turn`'s turn with the given deck sizes. Empty egg decks and empty
/// breeding areas, so a breeding phase has the lone "nothing" option and auto-resolves.
fn board(turn: Pid, turn_count: u32, deck0: usize, deck1: usize) -> Game {
    let mut g = Game::new();
    g.turn = turn;
    g.phase = Phase::Main;
    g.turn_count = turn_count;
    g.memory = 0;
    g.next_iid = 50;
    g.players[0].deck = vec![FILLER.number.into(); deck0];
    g.players[1].deck = vec![FILLER.number.into(); deck1];
    g
}

fn winner(e: &Engine, reg: &Registry) -> Option<Pid> {
    let seen = [
        player_view(e.committed(), 0, reg)
            .expect("board query settles")
            .winner(),
        player_view(e.committed(), 1, reg)
            .expect("board query settles")
            .winner(),
    ];
    assert_eq!(seen[0], seen[1], "both seats see the same verdict");
    seen[0]
}

// REVERT-PROOF: drop the deck check in the `Phase::Draw` arm → no winner, the game runs on.
#[test]
fn an_empty_deck_at_the_draw_phase_is_a_loss_and_the_opponent_wins() {
    let reg = registry();
    let mut e = Engine::new(board(0, 3, 5, 0), &reg);
    // p0 passes; the handover chains p1's opening turn, whose draw phase finds no card.
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().turn, 1, "the turn was handed over to p1");
    assert_eq!(winner(&e, &reg), Some(0), "p1 decked out — p0 wins");
    assert!(
        legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .is_empty(),
        "a decided game offers no action"
    );
}

// The deck being EMPTIED is not the loss: the rule names the draw phase. A drew the last card on
// A's turn; A's NEXT draw phase is where the game ends.
// REVERT-PROOF: judge the loss the moment a draw empties the deck (in `op_draw`) → the first
// assertion fails.
#[test]
fn drawing_the_last_card_is_not_yet_a_loss_the_next_draw_phase_is() {
    let reg = registry();
    // p1's turn; p0 holds exactly one card.
    let mut e = Engine::new(board(1, 3, 1, 5), &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().turn, 0);
    assert!(
        e.committed().players[0].deck.is_empty(),
        "p0 drew the last card"
    );
    assert_eq!(e.committed().players[0].hand.len(), 1);
    assert_eq!(winner(&e, &reg), None, "an emptied deck is not a loss");
    assert_eq!(
        e.committed().phase,
        Phase::Main,
        "p0's turn opened normally"
    );
    // p0's turn passes; p1 draws from a healthy deck.
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().turn, 1);
    assert_eq!(winner(&e, &reg), None);
    // p1's turn passes; p0's draw phase finds 0 cards — now the loss.
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(e.committed().turn, 0);
    assert_eq!(
        winner(&e, &reg),
        Some(1),
        "p0 decked out at their draw phase — p1 wins"
    );
}

// §1-2-2: once the draw phase decides the game, the opening turn goes no further — the breeding
// phase never runs, so a finished game never asks the hatch question.
// REVERT-PROOF: drop the `winner` guard at the entry of `advance_phase` → the opening loop walks
// into the breeding phase, which pauses on the hatch choice (`AwaitDecision`).
#[test]
fn a_decided_game_stops_opening_the_turn() {
    let reg = registry();
    let mut g = board(0, 3, 5, 0);
    // A hatchable egg and the always-pause breeding phase production games use: without the
    // guard, this is the hatch question the finished game would have asked.
    g.players[1].egg_deck = vec![EGG_DRAW.number.into()];
    g.manual_breeding_skip = true;
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(winner(&e, &reg), Some(0));
    assert!(
        e.decision().is_none(),
        "no question is asked in a finished game"
    );
    assert_ne!(
        e.committed().phase,
        Phase::Main,
        "the turn never reached Main"
    );
    assert!(
        e.committed().players[1].breeding.is_empty(),
        "the breeding phase never ran — nothing hatched"
    );
    assert_eq!(e.committed().players[1].egg_deck.len(), 1);
}

// §1-2-2: deck-out stops in Draw; a later AdvancePhase cannot open breeding.
// A decided game runs no phase for it and asks no question.
// REVERT-PROOF: drop the `winner` guard at the entry of `advance_phase` → the breeding phase runs
// and pauses on the hatch choice (`AwaitDecision`).
#[test]
fn a_decided_game_ignores_a_later_advance_phase() {
    let reg = registry();
    let mut g = board(0, 3, 5, 0);
    g.players[1].egg_deck = vec![EGG_DRAW.number.into()];
    g.manual_breeding_skip = true;
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    assert_eq!(winner(&e, &reg), Some(0));
    assert_eq!(
        e.committed().phase,
        Phase::Draw,
        "deck-out ends the game during Draw"
    );
    assert_eq!(
        e.act(Action::AdvancePhase),
        StepResult::Idle,
        "a finished game asks nothing of a later AdvancePhase"
    );
    assert!(e.decision().is_none());
    assert_eq!(e.committed().phase, Phase::Draw, "the phase did not move");
    assert_eq!(winner(&e, &reg), Some(0), "the verdict stands");
    assert!(
        e.committed().players[1].breeding.is_empty(),
        "nothing hatched"
    );
    assert_eq!(e.committed().players[1].egg_deck.len(), 1);
}

// §6-3-1-1: the first player draws 0 on their first turn — no draw, so no deck-out.
// REVERT-PROOF: judge the deck regardless of `turn_count` → the empty deck loses at once.
#[test]
fn the_first_players_first_turn_cannot_deck_out() {
    let reg = registry();
    let mut g = board(0, 0, 0, 5);
    g.phase = Phase::Unsuspend;
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::Idle);
    assert_eq!(
        winner(&e, &reg),
        None,
        "turn one draws nothing, so nothing is missed"
    );
    assert_eq!(e.committed().phase, Phase::Main);
    assert!(e.committed().players[0].hand.is_empty());
}

// An EFFECT draw on an empty deck is a silent no-op — the rule names the draw phase only.
// REVERT-PROOF: judge the loss on the deck being empty after a draw (in `op_draw`) → the verdict
// appears.
#[test]
fn an_effect_draw_on_an_empty_deck_is_a_silent_no_op() {
    let reg = registry();
    // Stepping Breeding → Main fires the egg's `[Start of Your Main Phase]` draw.
    let step = |deck: usize| {
        let mut g = board(0, 3, deck, 5);
        g.phase = Phase::Breeding;
        g.players[0]
            .breeding
            .push(Instance::new(7, vec![EGG_DRAW.number.into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        (winner(&e, &reg), e.committed().players[0].hand.len())
    };
    // Control: with a card to draw, the box draws it.
    assert_eq!(step(1), (None, 1), "the effect draw fires");
    // Empty deck: nothing drawn, nobody wins, the game runs on.
    assert_eq!(
        step(0),
        (None, 0),
        "an effect draw on an empty deck decides nothing"
    );
}
