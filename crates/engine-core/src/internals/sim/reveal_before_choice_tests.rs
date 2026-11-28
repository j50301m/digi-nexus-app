//! The reveals that never showed the player what they turned up.
//!
//! A fifth of the reveal cards built their pick from the candidates alone, so the dialog listed
//! only what qualified and the rest were trashed or buried without the player ever seeing them.
//! The gated ones were worse: they asked "do you want to use this?" BEFORE showing anything, so
//! the answer that spends the effect was the one made blind.

use crate::*;

fn base(cards: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = cards
        .iter()
        .map(|c| c.to_string())
        .map(Into::into)
        .collect();
    g
}

/// BT14-064's `[On Play]` reveals 3 and asks whether to play one [D-Brigade]/[DigiPolice] with
/// play cost 4 or less. The gate is where the effect is spent, so it is the one answer that must
/// not be blind: the reveal row rides the yes/no, not just the pick that follows it.
#[test]
fn an_optional_pick_shows_the_revealed_cards_before_consent() {
    let reg = Registry::new(crate::cards::all_cards());
    // Deck tail = top. BT14-056 Commandramon is [D-Brigade] with play cost 3 — a real candidate.
    let mut g = base(&["ST1-03", "ST1-03", "BT14-056"]);
    g.players[0].hand = vec!["BT14-064".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the gate pauses");
    assert!(
        matches!(d.kind, DecisionKind::ChooseCards { min: 0, max: 1, .. }),
        "the first pause directly offers the optional card"
    );
    assert_eq!(
        d.prompt.revealed.len(),
        3,
        "the player can see all three revealed cards while deciding whether to use the effect"
    );
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.option_index.is_some())
            .collect::<Vec<_>>(),
        vec![true, false, false],
        "and which of them the effect could actually take — Commandramon sits at the deck TOP, \
         which is reveal position 0"
    );
}

/// The plain (non-gated) shape: an optional "you may play 1" now shows the two cards it is about
/// to trash alongside the one it is offering.
#[test]
fn an_optional_pick_shows_the_cards_it_passed_over() {
    let reg = Registry::new(crate::cards::all_cards());
    // BT13-074 reveals 3 and may play 1 [Mamemon]-named card with play cost 10 or less.
    let mut g = base(&["ST1-03", "ST1-03", "BT11-068"]); // Mamemon, play cost 7
    g.players[0].hand = vec!["BT13-074".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the pick pauses");
    assert_eq!(
        d.prompt.revealed.len(),
        3,
        "all three ride the prompt, not just the candidate"
    );
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .filter(|r| r.option_index.is_some())
            .count(),
        1,
        "exactly one of them was on offer"
    );
}

/// The grouped path — twice as many card files as the single-slot one. Its options ARE the whole
/// reveal, so the leftovers were already on screen; what was missing is everything the entries
/// carry. BT12-021 reveals 3 and adds one [Imperialdramon]/Free Digimon plus one Davis Tamer.
#[test]
fn a_grouped_reveal_describes_its_cards_too() {
    let reg = Registry::new(crate::cards::all_cards());
    // TWO [Imperialdramon] Digimon, so the slot is a real choice rather than a forced single.
    let mut g = base(&["ST1-03", "BT12-031", "BT12-030"]);
    g.players[0].hand = vec!["BT12-021".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the grouped add pauses");
    assert!(
        matches!(d.kind, DecisionKind::ChooseGrouped { .. }),
        "this is the grouped path"
    );
    assert_eq!(d.prompt.revealed.len(), 3, "the whole reveal is described");
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.option_index)
            .collect::<Vec<_>>(),
        vec![Some(0), Some(1), Some(2)],
        "every revealed card IS an option here, so each entry knows its own tile — which is what \
         lets the row and the picker share one ordinal"
    );
}

/// The reveal-scoped identity clauses reach the grouped path as well. This is the case
/// could not do without a card-file signal: the engine cannot tell a grouped pick over a reveal
/// from one over a hand, so the card has to say so — and now it does.
#[test]
fn a_grouped_reveal_carries_the_reveal_scoped_clauses() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["BT17-068", "BT12-031", "BT12-030"]);
    g.players[0].hand = vec!["BT12-021".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the grouped add pauses");
    let meph = d
        .prompt
        .revealed
        .iter()
        .find(|r| r.card == "BT17-068")
        .expect("Mephistomon is in the reveal");
    assert_eq!(
        meph.also_level,
        Some(6),
        "a grouped dialog can explain a Lv.5 card sitting in a Lv.6 group too"
    );
}

/// The gate must carry the reveal even when EVERY revealed card qualifies — the case a
/// themed deck makes ordinary. Review found the dialog dropping the row exactly there, because
/// the frontend was deciding "is anything not offered?" instead of "does the picker below already
/// show these?", and a yes/no has no picker at all. The engine side is pinned here; the frontend
/// answers the right question now (`rowNeeded` in DecisionModal).
#[test]
fn an_optional_pick_carries_the_reveal_even_when_every_card_qualifies() {
    let reg = Registry::new(crate::cards::all_cards());
    // Three [D-Brigade]/[DigiPolice] cards with play cost 4 or less: all three qualify.
    let mut g = base(&["ST1-03", "BT14-060", "BT14-058", "BT14-056"]);
    g.players[0].hand = vec!["BT14-064".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the gate pauses");
    assert!(matches!(
        d.kind,
        DecisionKind::ChooseCards { min: 0, max: 1, .. }
    ));
    assert_eq!(d.prompt.revealed.len(), 3);
    assert!(
        d.prompt.revealed.iter().all(|r| r.option_index.is_some()),
        "all three are on offer — which is precisely the shape that used to hide them"
    );
}
