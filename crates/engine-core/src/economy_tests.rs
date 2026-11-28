//! Memory economy (§4-1 / §6-1-4 / §7-1-3 / §8-1-3 / §9-1-9), §5-2
//! pre-game bootstrap, and the serializable RNG. Drives the public API only
//! (`setup` / `Engine`), so it doubles as a separation-of-concerns check.

use crate::*;

// A plain Digimon with a play cost of 3 (economy probe).
static D3: CardDef = CardDef {
    number: "E-D3",
    name: "Threemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A free (<Rush>) Digimon — plays for 0 and can attack the turn it is played.
static RUSH0: CardDef = CardDef {
    number: "E-RUSH0",
    name: "Rushmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(0),
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};

fn distinct_deck(n: usize) -> Vec<CardId> {
    (0..n).map(|i| format!("C{i}")).collect()
}

// A free Digimon whose [On Play] tutors 1 [Tamer] from the trash and then takes the bottom card
// of the deck too (a deck access ⇒ the deck is reshuffled afterwards). Used for the pause/resume
// × RNG test: the pick pauses, the shuffle happens after the resume.
static TUTOR: CardDef = CardDef {
    number: "E-TUT",
    name: "Tutormon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let picks = ctx.pick_zone_cards(
                    p,
                    CardZone::Trash,
                    CardFilter::any().card_type(CardType::Tamer),
                    1,
                    1,
                )?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MoveToHand {
                        player: p,
                        zone: CardZone::Trash,
                        indices: picks,
                    },
                    crate::OpData::MoveToHand {
                        player: p,
                        zone: CardZone::Deck,
                        indices: vec![0],
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static TUT_TAMER: CardDef = CardDef {
    number: "E-TMR",
    name: "Tamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};
static FILLER: CardDef = CardDef {
    number: "E-FIL",
    name: "Fillermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

#[test]
fn setup_deals_hands_security_memory_and_turn() {
    // §5-2: 20-card decks, no eggs, p0 first, no mulligan.
    let d0 = Deck {
        main: distinct_deck(20),
        eggs: vec![],
    };
    let d1 = Deck {
        main: distinct_deck(20),
        eggs: vec![],
    };
    let g = setup(d0, d1, 0, [false, false], 42);
    for p in 0..2 {
        assert_eq!(g.players[p].hand.len(), 5); // §5-2-1-4 opening hand
        assert_eq!(g.players[p].security.len(), 5); // §5-2-1-6 security
        assert_eq!(g.players[p].deck.len(), 10); // 20 - 5 hand - 5 security
    }
    assert_eq!(g.memory, 0); // §5-2-1-7
    assert_eq!(g.turn, 0); // §5-2-1-8 first player's turn
}

#[test]
fn setup_is_deterministic_per_seed() {
    let mk = || Deck {
        main: distinct_deck(20),
        eggs: vec![],
    };
    let a = setup(mk(), mk(), 0, [false, false], 7);
    let b = setup(mk(), mk(), 0, [false, false], 7);
    let c = setup(mk(), mk(), 0, [false, false], 8);
    // Same seed → byte-identical card order; different seed → (overwhelmingly) different.
    assert_eq!(a.players[0].hand, b.players[0].hand);
    assert_eq!(a.players[0].deck, b.players[0].deck);
    assert_eq!(a.players[1].security, b.players[1].security);
    assert_ne!(a.players[0].deck, c.players[0].deck);
}

#[test]
fn mulligan_redraws_only_that_players_hand() {
    let mk = || Deck {
        main: distinct_deck(20),
        eggs: vec![],
    };
    let no = setup(mk(), mk(), 0, [false, false], 5);
    let yes = setup(mk(), mk(), 0, [true, false], 5);
    // p0 mulliganed (whole hand back, reshuffle, redraw) → different opening hand;
    // p1 did not, and p1's order was fixed before p0's reshuffle → identical.
    assert_ne!(no.players[0].hand, yes.players[0].hand);
    assert_eq!(no.players[1].hand, yes.players[1].hand);
}

#[test]
fn game_serde_roundtrip_preserves_state() {
    let mk = || Deck {
        main: distinct_deck(20),
        eggs: vec![],
    };
    let g = setup(mk(), mk(), 1, [false, true], 99);
    let json = serde_json::to_string(&g).unwrap();
    let g2: Game = serde_json::from_str(&json).unwrap();
    assert_eq!(g.players[0].hand, g2.players[0].hand);
    assert_eq!(g.players[1].security, g2.players[1].security);
    assert_eq!(g.turn, g2.turn);
    assert_eq!(g.memory, g2.memory);
}

#[test]
fn paying_play_cost_moves_memory_and_ends_turn() {
    // §7-1-3 / §4-2-2: p0 has 2 memory, plays a cost-3 Digimon → marker crosses to
    // the opponent's side → §6-1-4 the turn ends and p1's turn opens.
    let reg = Registry::new(vec![&D3]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.memory = 2;
    g.players[0].hand = vec!["E-D3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 1); // played
    assert_eq!(e.committed().memory, -1); // 2 - 3 (toward the opponent)
    assert_eq!(e.committed().turn, 1); // §6-1-4 the turn flipped
}

#[test]
fn non_turn_player_cannot_play() {
    // §6-5: only the turn player acts. p1 trying to play on p0's turn is a no-op.
    let reg = Registry::new(vec![&D3]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.players[1].hand = vec!["E-D3".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 1, idx: 0 });
    assert!(e.committed().players[1].battle.is_empty());
    assert_eq!(e.committed().players[1].hand.len(), 1); // card stays in hand
}

#[test]
fn cannot_play_outside_main_phase() {
    // §6-5: play is a Main-phase action; in the Draw phase it is a no-op.
    let reg = Registry::new(vec![&D3]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Draw;
    g.players[0].hand = vec!["E-D3".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert!(e.committed().players[0].battle.is_empty());
    assert_eq!(e.committed().players[0].hand.len(), 1);
}

#[test]
fn pause_resume_preserves_shuffle_rng() {
    // The deck shuffle a deck access triggers is identical across a snapshot→restore
    // at the tutor decision — i.e. the RNG is truly part of the serialized state and the replay
    // model re-runs from the same committed `rng`. With 2 [Tamer]s in the trash the tutor pauses;
    // the reshuffle that follows must match with or without the serialization round-trip.
    let reg = Registry::new(vec![&TUTOR, &TUT_TAMER, &FILLER]);
    let mk = || {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 10; // keep memory on p0's side (TUTOR is free anyway)
        g.players[0].hand = vec!["E-TUT".into()];
        g.players[0].trash = vec!["E-TMR".into(), "E-TMR".into()];
        g.players[0].deck = vec![
            "E-FIL".into(),
            "E-TMR".into(),
            "E-FIL".into(),
            "E-TMR".into(),
            "E-FIL".into(),
            "E-FIL".into(),
        ];
        g
    };
    // Path 1: play → pause (2 Tamers) → resume directly.
    let mut e1 = Engine::new(mk(), &reg);
    assert_eq!(
        e1.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    e1.answer_choice(Answer::Indices(vec![0])); // pick the first matching Tamer in the trash
    let deck1 = e1.committed().players[0].deck.clone();
    // Path 2: same up to the pause, then snapshot → JSON round-trip → restore → resume.
    let mut e2 = Engine::new(mk(), &reg);
    assert_eq!(
        e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let json = serde_json::to_string(&e2.snapshot()).unwrap();
    let cont: Continuation = serde_json::from_str(&json).unwrap();
    let mut e3 = Engine::restore(cont, &reg);
    e3.answer_choice(Answer::Indices(vec![0]));
    let deck2 = e3.committed().players[0].deck.clone();
    // The post-tutor shuffle is identical across the serialization boundary.
    assert_eq!(deck1.len(), 5, "the deck access really happened");
    assert_eq!(deck1, deck2);
    assert!(
        e1.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"E-TMR".to_string())
    ); // tutored
}

#[test]
fn bootstrap_to_winner_scripted() {
    // End-to-end: from §5-2 setup, drive a scripted action sequence to a winner with
    // ZERO panics. p1's deck has exactly 5 cards → its opening draw of 5 empties the
    // deck → §5-2-1-6 leaves it with 0 security. p0 then advances to Main, plays a
    // free <Rush> Digimon, and attacks the player; with 0 security the attacker's
    // controller wins (§11-5-1-2).
    let reg = Registry::new(vec![&RUSH0]);
    let d0 = Deck {
        main: (0..6).map(|_| "E-RUSH0".to_string()).collect(),
        eggs: vec![],
    };
    let d1 = Deck {
        main: (0..5).map(|_| "E-RUSH0".to_string()).collect(),
        eggs: vec![],
    };
    let g = setup(d0, d1, 0, [false, false], 1);
    // §5-2-1-6: p1 drew its whole 5-card deck → nothing left for security.
    assert!(g.players[1].security.is_empty());
    let mut e = Engine::new(g, &reg);
    // Unsuspend → Draw → Breeding → Main (each resolves with no decision).
    for _ in 0..3 {
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    }
    assert_eq!(e.committed().phase, Phase::Main);
    // Play a free <Rush> Digimon (cost 0 → memory stays on p0's side, no turn end).
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let atk = e.committed().players[0].battle[0].iid;
    // Attack the player: 0 security → §11-5-1-2 the attacker's controller wins.
    assert_eq!(
        e.act(Action::Attack {
            attacker: atk,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().winner(), Some(0));
}
