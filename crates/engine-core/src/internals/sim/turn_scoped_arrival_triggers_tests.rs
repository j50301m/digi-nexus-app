//! Declared turn windows belong to the engine, independent of the card callback.
use crate::state_selection_test_support::{answer, input};
use crate::*;
const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
macro_rules! source {
    ($name:ident, $number:literal, $location:expr, $turn:expr) => {
        source!($name, $number, When::WhenPlayed, $location, $turn);
    };
    ($name:ident, $number:literal, $when:expr, $location:expr, $turn:expr) => {
        pub(super) static $name: CardDef = CardDef {
            effects: &[Effect::new(
                $when,
                EffectBox {
                    turn: $turn,
                    active_at: $location,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(OutcomeData::Sequence(vec![OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..body($number)
        };
    };
}
source!(
    TOP_YOUR,
    "T591-TOP-YOUR",
    EffectLocation::Top,
    TurnScope::YourTurn
);
source!(
    TOP_OPP,
    "T591-TOP-OPP",
    EffectLocation::Top,
    TurnScope::OpponentTurn
);
source!(
    TOP_ALWAYS,
    "T591-TOP-ALWAYS",
    EffectLocation::Top,
    TurnScope::Always
);
source!(
    TOP_UNMARKED,
    "T591-TOP-UNMARKED",
    EffectLocation::Top,
    TurnScope::Unmarked
);
source!(
    TRASH_YOUR,
    "T591-TRASH-YOUR",
    EffectLocation::Trash,
    TurnScope::YourTurn
);
source!(
    TRASH_OPP,
    "T591-TRASH-OPP",
    EffectLocation::Trash,
    TurnScope::OpponentTurn
);
source!(
    TRASH_ALWAYS,
    "T591-TRASH-ALWAYS",
    EffectLocation::Trash,
    TurnScope::Always
);
source!(
    TRASH_UNMARKED,
    "T591-TRASH-UNMARKED",
    EffectLocation::Trash,
    TurnScope::Unmarked
);
source!(
    BREED_YOUR,
    "T591-BREED-YOUR",
    EffectLocation::BreedingTop,
    TurnScope::YourTurn
);
source!(
    BREED_OPP,
    "T591-BREED-OPP",
    EffectLocation::BreedingTop,
    TurnScope::OpponentTurn
);
source!(
    BREED_ALWAYS,
    "T591-BREED-ALWAYS",
    EffectLocation::BreedingTop,
    TurnScope::Always
);
source!(
    BREED_UNMARKED,
    "T591-BREED-UNMARKED",
    EffectLocation::BreedingTop,
    TurnScope::Unmarked
);
static ARRIVAL: CardDef = body("T591-ARRIVAL");
static FILL: CardDef = body("T591-FILL");
static PLAYER: CardDef = CardDef {
    number: "T591-PLAYER",
    name: "Synthetic player",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let player = if ctx.game.hand_len(ctx.controller) > 0 {
                    ctx.controller
                } else {
                    1 - ctx.controller
                };
                Ok(OutcomeData::Sequence(vec![OpData::PlayCardFromZone {
                    player,
                    zone: Zone::Hand,
                    index: 0,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn settle<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
    for _ in 0..32 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().expect("actual decision");
        let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
            Answer::Number(0)
        } else {
            crate::card_test_choices::first_complete_selection(&d.kind)
        };
        step = answer(e, r, choice);
    }
    assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
}
#[test]
fn public_arrivals_respect_declared_turns_for_top_trash_and_breeding_without_manual_card_guards() {
    for (location, sources) in [
        (
            EffectLocation::Top,
            [&TOP_YOUR, &TOP_OPP, &TOP_ALWAYS, &TOP_UNMARKED],
        ),
        (
            EffectLocation::Trash,
            [&TRASH_YOUR, &TRASH_OPP, &TRASH_ALWAYS, &TRASH_UNMARKED],
        ),
        (
            EffectLocation::BreedingTop,
            [&BREED_YOUR, &BREED_OPP, &BREED_ALWAYS, &BREED_UNMARKED],
        ),
    ] {
        for source in sources {
            let r = Registry::new(vec![source, &PLAYER, &ARRIVAL, &FILL]);
            for turn in 0..2 {
                for owner in 0..2 {
                    let mut g = Game::new();
                    g.phase = Phase::Main;
                    g.turn = turn;
                    g.turn_count = 5;
                    g.memory = if turn == 0 { 5 } else { -5 };
                    g.next_iid = 100;
                    for p in &mut g.players {
                        p.deck = vec![FILL.number.into(); 10];
                    }
                    g.players[owner].hand = vec![ARRIVAL.number.into()];
                    match location {
                        EffectLocation::Top => g.players[owner]
                            .battle
                            .push(Instance::new(1, vec![source.number.into()])),
                        EffectLocation::Trash => g.players[owner].trash.push(source.number.into()),
                        EffectLocation::BreedingTop => g.players[owner]
                            .breeding
                            .push(Instance::new(1, vec![source.number.into()])),
                        _ => unreachable!(),
                    }
                    g.players[turn]
                        .battle
                        .push(Instance::new(30, vec![PLAYER.number.into()]));
                    let active = match source.effects[0].turn {
                        TurnScope::YourTurn => turn == owner,
                        TurnScope::OpponentTurn => turn != owner,
                        _ => true,
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 30 }));
                    settle(&mut e, &r, step);
                    assert_eq!(
                        e.committed().players[owner].hand.len(),
                        usize::from(active),
                        "{} turn={turn} owner={owner}",
                        source.number
                    );
                    assert_eq!(
                        e.committed().players[owner].deck.len(),
                        10 - usize::from(active)
                    );
                    assert_eq!(e.events().iter().filter(|event|matches!(event,ClientEvent::EffectActivated{source:card,..}if card.card.as_deref()==Some(source.number))).count(),usize::from(active));
                    assert_eq!(
                        e.committed()
                            .used_counts
                            .iter()
                            .filter(|((_, card, _), _)| card == source.number)
                            .map(|(_, count)| usize::from(*count))
                            .sum::<usize>(),
                        usize::from(active)
                    );
                }
            }
        }
    }
}

source!(
    HAND_YOUR,
    "T591-HAND-YOUR",
    When::HandTrashedByEffect,
    EffectLocation::TestHand,
    TurnScope::YourTurn
);
source!(
    HAND_OPP,
    "T591-HAND-OPP",
    When::HandTrashedByEffect,
    EffectLocation::TestHand,
    TurnScope::OpponentTurn
);
source!(
    HAND_ALWAYS,
    "T591-HAND-ALWAYS",
    When::HandTrashedByEffect,
    EffectLocation::TestHand,
    TurnScope::Always
);
source!(
    HAND_UNMARKED,
    "T591-HAND-UNMARKED",
    When::HandTrashedByEffect,
    EffectLocation::TestHand,
    TurnScope::Unmarked
);
source!(
    DECK_YOUR,
    "T591-DECK-YOUR",
    When::WhenTrashedFromDeck,
    EffectLocation::Deck,
    TurnScope::YourTurn
);
source!(
    DECK_OPP,
    "T591-DECK-OPP",
    When::WhenTrashedFromDeck,
    EffectLocation::Deck,
    TurnScope::OpponentTurn
);
source!(
    DECK_ALWAYS,
    "T591-DECK-ALWAYS",
    When::WhenTrashedFromDeck,
    EffectLocation::Deck,
    TurnScope::Always
);
source!(
    DECK_UNMARKED,
    "T591-DECK-UNMARKED",
    When::WhenTrashedFromDeck,
    EffectLocation::Deck,
    TurnScope::Unmarked
);
static HAND_TRASHER: CardDef = CardDef {
    number: "T591-HAND-TRASHER",
    name: "Synthetic hand trasher",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let player = if ctx.game.hand_len(ctx.controller) > 0 {
                    ctx.controller
                } else {
                    1 - ctx.controller
                };
                Ok(OutcomeData::Sequence(vec![OpData::TrashFromHand {
                    player,
                    indices: vec![0],
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static DECK_TRASHER: CardDef = CardDef {
    number: "T591-DECK-TRASHER",
    name: "Synthetic deck trasher",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let player = if ctx.game.deck_len(ctx.controller) > 10 {
                    ctx.controller
                } else {
                    1 - ctx.controller
                };
                Ok(OutcomeData::Sequence(vec![OpData::TrashTopDeck {
                    player,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn declared_turn_hand_and_deck_trash_use_the_same_window_without_card_side_guards() {
    for (hand, sources, driver) in [
        (
            true,
            [&HAND_YOUR, &HAND_OPP, &HAND_ALWAYS, &HAND_UNMARKED],
            &HAND_TRASHER,
        ),
        (
            false,
            [&DECK_YOUR, &DECK_OPP, &DECK_ALWAYS, &DECK_UNMARKED],
            &DECK_TRASHER,
        ),
    ] {
        for source in sources {
            let r = Registry::new(vec![source, driver, &FILL]);
            for turn in 0..2 {
                for owner in 0..2 {
                    let mut g = Game::new();
                    g.phase = Phase::Main;
                    g.turn = turn;
                    g.turn_count = 5;
                    g.memory = if turn == 0 { 5 } else { -5 };
                    g.next_iid = 100;
                    for p in &mut g.players {
                        p.deck = vec![FILL.number.into(); 10];
                    }
                    if hand {
                        g.players[owner].hand = vec![source.number.into()];
                    } else {
                        g.players[owner].deck.push(source.number.into());
                    }
                    g.players[turn].battle = vec![Instance::new(30, vec![driver.number.into()])];
                    let active = match source.effects[0].turn {
                        TurnScope::YourTurn => turn == owner,
                        TurnScope::OpponentTurn => turn != owner,
                        _ => true,
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 30 }));
                    settle(&mut e, &r, step);
                    assert!(
                        e.committed().players[owner]
                            .trash
                            .iter()
                            .any(|card| card == source.number)
                    );
                    assert_eq!(
                        e.committed().players[owner].hand.len(),
                        usize::from(active),
                        "{} turn={turn} owner={owner}",
                        source.number
                    );
                    assert_eq!(
                        e.committed().players[owner].deck.len(),
                        10 - usize::from(active)
                    );
                    assert_eq!(e.events().iter().filter(|event|matches!(event,ClientEvent::EffectActivated{source:card,..}if card.card.as_deref()==Some(source.number))).count(),usize::from(active));
                    assert_eq!(
                        e.committed()
                            .used_counts
                            .iter()
                            .filter(|((_, card, _), _)| card == source.number)
                            .map(|(_, count)| usize::from(*count))
                            .sum::<usize>(),
                        usize::from(active)
                    );
                }
            }
        }
    }
}
