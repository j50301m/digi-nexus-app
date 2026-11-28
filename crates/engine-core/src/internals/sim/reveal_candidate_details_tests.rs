//! The reveal row saying what it knows.
//!
//! A reveal used to be described by two position-aligned arrays, which could say what was turned
//! up and which positions were on offer, and nothing else. Three things the player could see but
//! not understand were invisible to it: which of two identical copies is which, why a greyed-out
//! card is greyed out, and why a Lv.5 card is being offered for a Lv.6 slot. These pin all three
//! onto one entry per revealed card, and pin the rule that none of it may reach the rules.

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

/// A Digimon satisfying BOTH of BT19-017's slots ([Sea Animal] AND [LIBERATOR]) — no printed card
/// does, and the overlap is exactly what makes two copies confusable.
static DUAL: CardDef = CardDef {
    number: "T-DUAL",
    name: "Dualmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::SEA_ANIMAL, crate::TypeTrait::LIBERATOR],
    ..CardDef::EMPTY
};
static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// The serial two-question shape (the SEA-then-LIBERATOR reveal BT19-017 used to ask;
/// merged that card's questions into one window, so the shape survives here as a local effect —
/// still a live engine path via BT12-086 and every single-question pick after a reveal).
fn serial_sea_then_liberator(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let sea = crate::cards::common::pick_one_revealed_where(
                ctx,
                &reveal,
                |r| r.has_trait("Aqua") || r.has_trait("水棲哺乳類型"),
                &SERIAL_Q,
            )?;
            let lib = crate::cards::common::pick_one_revealed_where(
                ctx,
                &reveal,
                |r| Some(r.offset) != sea && r.has_trait("リベレイター"),
                &SERIAL_Q,
            )?;
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::RouteRevealed {
                    batch,
                    routes: vec![crate::RevealRouteData::Hand(
                        sea.into_iter().chain(lib).collect(),
                    )],
                    rest: RevealRemainder::DeckBottom,
                },
            ]))
        },
    ))
}

static SERIAL_Q: PromptRef = PromptRef::new("serial add", "serial add", "serial add", "serial add");
static SERIAL_CARD: CardDef = CardDef {
    number: "T-SERIAL343",
    name: "Serialmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| serial_sea_then_liberator(ctx),
        },
    )],
    ..CardDef::EMPTY
};

/// THE headline. A reveal of 3 adds one [Aqua]/[Sea Animal] AND one [LIBERATOR] as two serial
/// questions. With two identical Dualmon on top, the second pick's dialog shows three cards, two
/// of them the same art, one of those greyed out — and the greyed-out one is greyed out for a
/// DIFFERENT reason than the third card. Saying "does not qualify" for both is a lie about one of
/// them: the copy the player just took qualifies perfectly well, it is simply gone.
#[test]
fn the_second_pick_says_which_copy_was_taken_and_which_never_qualified() {
    let reg = Registry::new(vec![&SERIAL_CARD, &DUAL, &PLAIN]);
    // Deck tail = top, so the reveal turns up DUAL (0), DUAL (1), PLAIN (2).
    let mut g = base(&["T-PLAIN", "T-DUAL", "T-DUAL"]);
    g.players[0].hand = vec!["T-SERIAL343".into()];
    let mut e = Engine::new(g, &reg);

    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // First slot offers both copies and nothing has been taken yet.
    let d = e.decision().expect("the first add pauses");
    assert_eq!(d.prompt.revealed.len(), 3);
    assert!(
        d.prompt.revealed.iter().all(|r| !r.taken),
        "nothing has been taken before the first pick"
    );
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.option_index)
            .collect::<Vec<_>>(),
        vec![Some(0), Some(1), None],
        "both copies are on offer as options 0 and 1; Plainmon is not on offer"
    );
    e.answer_choice(Answer::Indices(vec![0])); // take the deck-top copy

    let d = e.decision().expect("the [LIBERATOR] add follows");
    let v = &d.prompt.revealed;
    assert_eq!(v.len(), 3, "the player still sees all three");
    assert!(
        v[0].taken && v[0].option_index.is_none(),
        "position 0 is the copy the player just took — not 'does not qualify'"
    );
    assert_eq!(
        (v[1].taken, v[1].option_index),
        (false, Some(0)),
        "position 1 is the copy still available, and it is option 0 of this pick"
    );
    assert_eq!(
        (v[2].taken, v[2].option_index),
        (false, None),
        "position 2 genuinely does not qualify — it has neither trait"
    );
}

/// The reveal-scoped clause reaches the dialog as a FACT, so the UI can explain why a card printed
/// Lv.5 is sitting in a "add 1 level 6" list without the player having to open the card.
#[test]
fn a_reveal_scoped_extra_level_is_visible_to_the_dialog() {
    let reg = Registry::new(crate::cards::all_cards());
    // BT3-051 Dokugumon reveals 3 and adds 1 level 5 + 1 level 6. BT17-068 Mephistomon prints Lv.5
    // and is ALSO Lv.6 while revealed (Q2826) — the case the player would read as a bug.
    let mut g = base(&["ST1-03", "BT17-068", "ST1-09"]);
    g.players[0].hand = vec!["BT3-051".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the add pauses");
    let meph = d
        .prompt
        .revealed
        .iter()
        .find(|r| r.card == "BT17-068")
        .expect("メフィスモン is in the reveal");
    assert_eq!(
        meph.also_level,
        Some(6),
        "the dialog is told the reveal-scoped level, not just the printed one"
    );
    assert!(meph.also_named.is_empty(), "this card claims no extra name");
}

/// The name alias reaches the dialog the same way (BT15-060 Omekamon, Q2543).
#[test]
fn a_reveal_scoped_alias_is_visible_to_the_dialog() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "BT15-060", "ST1-09"]);
    g.players[0].hand = vec!["BT3-051".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the add pauses");
    let omeka = d
        .prompt
        .revealed
        .iter()
        .find(|r| r.card == "BT15-060")
        .expect("オメカモン is in the reveal");
    assert_eq!(omeka.also_named, vec!["オメガモン".to_string()]);
    assert_eq!(omeka.also_level, None);
}
