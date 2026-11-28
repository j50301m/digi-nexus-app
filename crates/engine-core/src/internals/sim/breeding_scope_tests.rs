//! The breeding area's §4-3-3 position split.
//!
//! `docs/rules/comprehensive-rules-ja.txt` §4-3-3, verbatim:
//!
//! > A Digimon **gains the inherited effects** of its digivolution cards.
//!
//! Inherited effects, and only those. A printed `[Effect]` box belongs to the card that is the
//! Digimon — the stack's top card — so once something is stacked over it the box is off, and a
//! second copy of the same card sitting among the digivolution cards is not a second copy of the
//! box. The breeding scans used to read every card in the stack at one scope, which turned a
//! printed `{Breeding}` box into one activation per copy in the stack.
//!
//! Q4943 (BT22-079) is the other half: two copies of an INHERITED `{Breeding}` box among one
//! breeding Digimon's digivolution cards ARE two separate effects, so the split must not collapse
//! them either.
//!
//! And the split runs both ways. An inherited box is, per the glossary, "active only as a
//! digivolution card", so the stack's own TOP card supplies none of its own: a freshly hatched
//! Digi-Egg offers nothing until something digivolves over it.

use crate::*;

/// A Digi-Egg carrying a printed `{Breeding}[Start of Your Main Phase]` box: draw 1.
static PRINTED: CardDef = CardDef {
    number: "T-BPRINT",
    name: "Printedmon",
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

/// The same timing in an `[Inherited]` `{Breeding}` box.
static INHERITED: CardDef = CardDef {
    number: "T-BINH",
    name: "Inheritedmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Breeding,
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

/// A Digi-Egg with no boxes at all — a host to bury the other two under.
static PLAIN: CardDef = CardDef {
    number: "T-BPLAIN",
    name: "Plainmon",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    ..CardDef::EMPTY
};

/// Cards drawn by stepping the breeding phase into Main with `stack` in the breeding area.
fn draws(stack: &[&str]) -> usize {
    let reg = Registry::new(vec![&PRINTED, &INHERITED, &PLAIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.turn_count = 5;
    g.phase = Phase::Breeding;
    g.next_iid = 60;
    g.players[0].deck = vec!["T-BPRINT".into(); 8];
    g.players[0].breeding.push(Instance::new(
        7,
        stack.iter().map(|c| c.to_string()).collect(),
    ));
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::AdvancePhase);
    while step == StepResult::AwaitDecision {
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!("unexpected decision")
        };
        step = e.answer_choice(Answer::Number(options.len() as i32));
    }
    assert_eq!(step, StepResult::Idle);
    e.committed().players[0].hand.len()
}

// The printed box is ONE box on ONE card however many copies of that card are buried under it.
// REVERT-PROOF: author it `ActiveAt::Breeding` and the scan reads all three positions — 3 draws.
#[test]
fn a_printed_breeding_box_activates_once_per_stack_not_once_per_copy() {
    assert_eq!(draws(&["T-BPRINT", "T-BPRINT", "T-BPRINT"]), 1);
}

// §4-3-3: buried, the printed box is a digivolution card's printed box — off entirely.
#[test]
fn a_printed_breeding_box_is_off_from_a_digivolution_card() {
    assert_eq!(draws(&["T-BPRINT", "T-BPLAIN"]), 0);
}

// The other direction: an inherited box on the card that IS the Digimon is not an inherited
// effect at all (§4-3-3, glossary "active only as a digivolution card"). A hatched egg with
// nothing over it therefore supplies nothing.
// REVERT-PROOF: read `ActiveAt::Breeding` as live from any position and this draws 1.
#[test]
fn an_inherited_breeding_box_is_off_while_its_card_is_the_top() {
    assert_eq!(draws(&["T-BINH"]), 0);
    assert_eq!(
        draws(&["T-BINH", "T-BPLAIN"]),
        1,
        "the same card, now a digivolution card, does supply it"
    );
}

// Q4943: two copies of an inherited box among the digivolution cards are two separate effects.
// The top card's own printed box adds the third draw.
#[test]
fn an_inherited_breeding_box_activates_once_per_digivolution_card() {
    assert_eq!(draws(&["T-BINH", "T-BINH", "T-BPRINT"]), 3);
}
