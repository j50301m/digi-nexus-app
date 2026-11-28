//! 「進化元を、選んでN枚破棄」: the player picks which digivolution cards go.
//!
//! `Op::TrashBottomDigivolution` used to serve two different printings at once and always took
//! the oldest cards. The split gives the 「選んで」 printings — every §16-14 ＜Digi-Burst x＞ payer
//! plus the five BT10/BT11 cards that print the same wording without the keyword — their own op
//! (`Op::TrashChosenDigivolution`), whose choice is made by the player inside the handler.
//!
//! Pinned here:
//! (a) the chosen trash ASKS, and trashes exactly what was answered;
//! (b) the positional trash still never asks and still takes the oldest (the 57 unchanged cards);
//! (c) + Q1920/Q1923: an [X Antibody] under-card IS a candidate — the player declares over
//!     it and it simply does not go — and it consumes none of the `count`; contrast the positional
//!     Q1922 window, which it does consume;
//! (d) the ＜Digi-Burst＞ cost's downstream reactors (`When::TrashedAsDigiBurstCost`) follow the
//!     card the player CHOSE, not the bottom one;
//! (e) the two shared prompts — the ＜Digi-Burst＞ one names the keyword;
//! (f) short stacks / unknown iids stay no-ops (zero panic).

use crate::*;

// ───────────────────────────── shared fixtures ─────────────────────────────

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack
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

fn game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 6;
    g.next_iid = 50;
    g
}

/// A plain under-card (three distinct ids so a test can name which one moved).
macro_rules! filler {
    ($ident:ident, $number:literal) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
    };
}
filler!(FILL_A, "T-A");
filler!(FILL_B, "T-B");
filler!(FILL_C, "T-C");

/// A `[Main]` host whose single op is `Op::TrashChosenDigivolution` on ITSELF.
macro_rules! chosen_truster {
    ($ident:ident, $number:literal, $count:literal, $digiburst:literal) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: "Burstmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashChosenDigivolution {
                                iid: me.clone(),
                                count: Declared::Fixed($count),
                                digiburst: $digiburst,
                                selected: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
chosen_truster!(BURST2, "T-BURST2", 2, true);
chosen_truster!(BURST1, "T-BURST1", 1, true);
chosen_truster!(CHOOSE1, "T-CHOOSE1", 1, false);
chosen_truster!(BURST3, "T-BURST3", 3, true);

/// The POSITIONAL sibling — the shape the 57 unchanged cards keep.
static BOTTOM2: CardDef = CardDef {
    number: "T-BOTTOM2",
    name: "Bottommon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashBottomDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(2),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn stack_of(g: &Game, iid: Iid) -> Vec<String> {
    g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map(|i| i.stack().clone())
        .unwrap_or_default()
}

// ─────────────────────────────────── (a) ───────────────────────────────────

// The whole point: ＜Digi-Burst 2＞ over THREE digivolution cards is a real choice, and the two the
// player named are the two that go — not the two oldest.
#[test]
fn digi_burst_trashes_the_two_digivolution_cards_the_player_chose() {
    let reg = Registry::new(vec![&BURST2, &FILL_A, &FILL_B, &FILL_C]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "T-B", "T-C", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "3 candidates for a count-2 cost is a real choice — the engine must ask"
    );
    let d = e.decision().expect("decision").clone();
    match d.kind.selection_kind() {
        DecisionKind::ChooseCards {
            options, min, max, ..
        } => {
            assert_eq!(
                options,
                &vec!["T-A".to_string(), "T-B".to_string(), "T-C".to_string()],
                "every digivolution card is a candidate, bottom-first"
            );
            assert_eq!((*min, *max), (2, 2), "exactly the printed count");
        }
        other => panic!("expected ChooseCards, got {other:?}"),
    }
    // Pick the two NEWEST (indices 1 and 2) — the two the old bottom-first default never took.
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![1, 2])),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec!["T-A".to_string(), "T-BURST2".to_string()],
        "the chosen cards left; the one the player kept is still under"
    );
    assert!(c.players[0].trash.iter().any(|x| x == "T-B"));
    assert!(c.players[0].trash.iter().any(|x| x == "T-C"));
    assert!(
        !c.players[0].trash.iter().any(|x| x == "T-A"),
        "the unchosen digivolution card must not be trashed"
    );
}

// ─────────────────────────────────── (b) ───────────────────────────────────

// The 57 positional cards: "trash the bottom 2" is not a choice — no pause, oldest two go.
#[test]
fn positional_bottom_trash_never_asks_and_still_takes_the_oldest() {
    let reg = Registry::new(vec![&BOTTOM2, &FILL_A, &FILL_B, &FILL_C]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "T-B", "T-C", "T-BOTTOM2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "a positional trash must not raise a pick"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec!["T-C".to_string(), "T-BOTTOM2".to_string()],
        "the two OLDEST digivolution cards went (§4-4-2 bottom = index 0)"
    );
}

// ─────────────────────────────────── (c) ───────────────────────────────────

// Q1923 + the 「選んで」 reading: the declaration is the player's over EVERY digivolution card, so
// [X Antibody] is offered like any other. Pick the two it is not, and both pay the count-2 cost in
// full — the guarded card ate no share of the count.
#[test]
fn x_antibody_is_offered_as_a_candidate_and_consumes_none_of_the_digi_burst_count() {
    let reg = Registry::new(vec![
        &BURST2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &FILL_B,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "T-A", "T-B", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "3 candidates for a count-2 cost is a real choice — the guarded card is one of them"
    );
    match e
        .decision()
        .expect("decision")
        .kind
        .selection_kind()
        .clone()
    {
        DecisionKind::ChooseCards { options, .. } => assert_eq!(
            options,
            vec!["BT9-109".to_string(), "T-A".to_string(), "T-B".to_string()],
            "the guarded card is shown, at its own position, like every other candidate"
        ),
        other => panic!("expected ChooseCards, got {other:?}"),
    }
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![1, 2])),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec!["BT9-109".to_string(), "T-BURST2".to_string()],
        "both unguarded digivolution cards paid — the guarded one ate no share of the count"
    );
    assert!(c.players[0].trash.iter().any(|x| x == "T-A"));
    assert!(c.players[0].trash.iter().any(|x| x == "T-B"));
    assert!(
        !c.players[0].trash.iter().any(|x| x == "BT9-109"),
        "the guarded card never reached the trash"
    );
}

// The other half of the same board: a pick that spends one of its two on the guarded card pays
// only one. §15-15-5 — a protected card may be chosen and is simply not affected — and the op
// reports the shortfall (the "by trashing N" gates read that count, Q2006).
#[test]
fn a_pick_that_includes_the_x_antibody_trashes_one_fewer() {
    let reg = Registry::new(vec![
        &BURST2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &FILL_B,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "T-A", "T-B", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec![
            "BT9-109".to_string(),
            "T-B".to_string(),
            "T-BURST2".to_string()
        ],
        "the guarded card stayed; only its partner in the pick went"
    );
    assert!(c.players[0].trash.iter().any(|x| x == "T-A"));
    assert!(!c.players[0].trash.iter().any(|x| x == "BT9-109"));
}

// The declaration flow is entered even when the guard holds the WHOLE pile: two guarded cards and
// a count of 1 is a real choice, so the player is asked which of the two to declare — and then
// neither goes. Narrowing the candidates would have refused this trash before the question.
#[test]
fn a_wholly_guarded_pile_is_still_offered_as_a_choice() {
    let reg = Registry::new(vec![&BURST1, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "BT9-109", "T-BURST1"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "2 candidates for a count-1 cost is a choice, guarded or not"
    );
    match e
        .decision()
        .expect("decision")
        .kind
        .selection_kind()
        .clone()
    {
        DecisionKind::ChooseCards { options, .. } => assert_eq!(
            options,
            vec!["BT9-109".to_string(), "BT9-109".to_string()],
            "both guarded cards are offered"
        ),
        other => panic!("expected ChooseCards, got {other:?}"),
    }
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(
        e.refusals(),
        [Refusal::new(Some(1), FailReason::Immune)],
        "the declared card could not be trashed, and the refusal says why"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec![
            "BT9-109".to_string(),
            "BT9-109".to_string(),
            "T-BURST1".to_string()
        ]
    );
    assert!(c.players[0].trash.is_empty());
}

/// The `ClientEvent::EffectUnaffected`s of a run, in the order they were pushed.
fn unaffected(e: &Engine) -> Vec<ClientEvent> {
    e.events()
        .iter()
        .filter(|ev| matches!(ev, ClientEvent::EffectUnaffected { .. }))
        .cloned()
        .collect()
}

/// `card` was chosen and not affected by `source`'s effect — §15-15-5's line, as the client
/// receives it. A guarded digivolution card has no field instance of its own, so it is named.
fn unaffected_card(card: &str, source: &str) -> ClientEvent {
    ClientEvent::EffectUnaffected {
        card: CardRef::named(card.to_string()),
        source: CardRef::named(source.to_string()),
    }
}

// The same board, asked of the EVENTS: the player picked and nothing moved, so the run owes a
// player-facing line. Refusals are engine-internal (no client reads them), so without this the
// whole action is silent — no `StackTrashed`, no ＜Digi-Burst＞ broadcast, nothing on screen.
// §15-15-5 decides WHICH card the line names: the one that was chosen and not affected is the
// guarded digivolution card, not the Digimon it sits under (which is also the effect's source, so
// naming the host reads as "T-BURST1 is unaffected by T-BURST1").
#[test]
fn a_wholly_guarded_pick_says_the_declared_card_was_unaffected() {
    let reg = Registry::new(vec![&BURST1, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "BT9-109", "T-BURST1"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(
        unaffected(&e),
        vec![unaffected_card("BT9-109", "T-BURST1")],
        "one line, naming the card that stayed and the effect it stayed against"
    );
}

// The per-card half of §15-15-5: a ＜Digi-Burst 2＞ over two guarded cards is one refusal but TWO
// cards that were chosen and not affected, so the player is told about each of them. (Two
// candidates for a count of two is a forced pick, so the run never pauses.)
#[test]
fn two_guarded_picks_are_two_unaffected_lines() {
    let reg = Registry::new(vec![&BURST2, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "BT9-109", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        unaffected(&e),
        vec![
            unaffected_card("BT9-109", "T-BURST2"),
            unaffected_card("BT9-109", "T-BURST2"),
        ],
        "one line per card the guard held, not one line for the op"
    );
    assert_eq!(
        e.refusals(),
        [Refusal::new(Some(1), FailReason::Immune)],
        "the op still refuses once"
    );
}

// The asymmetry, pinned so a change to it is a change someone made on purpose: when SOME of the
// declared cards really go, the 「選んで」 trash says nothing about the one the guard held. The
// ＜Fragment≪n≫＞ reaction over the same split DOES name it
// (`cards/BT9/BT9_109.rs::a_fragment_that_pays_one_of_two_names_only_the_guarded_card`), because
// its short payment is invisible on the board while a partial trash is not. Whether the partial
// 「選んで」 case should say it too is a wording decision, taken with the rest of the
// "the cost could not be completed" lines.
#[test]
fn a_partly_guarded_pick_names_the_card_that_stayed() {
    let reg = Registry::new(vec![
        &BURST2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &FILL_B,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "T-A", "T-B", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert!(
        e.committed().players[0].trash.iter().any(|x| x == "T-A"),
        "one of the two declared cards really went"
    );
    assert_eq!(
        unaffected(&e),
        vec![unaffected_card("BT9-109", "T-BURST2")],
        "§15-15-5 is per card: the pick the guard kept is named whether or not the other went"
    );
    assert!(
        e.refusals().is_empty(),
        "something went, so the op itself is not refused: {:?}",
        e.refusals()
    );
}

// The contrast that keeps the two readings apart (Q1922): the POSITIONAL window over the same
// board consumes the guarded position, so only ONE card is trashed. If someone ever "unifies" the
// two guard readings, this test and the one above cannot both pass.
#[test]
fn positional_window_still_consumes_the_x_antibody_position() {
    let reg = Registry::new(vec![
        &BOTTOM2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &FILL_B,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "T-A", "T-B", "T-BOTTOM2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec![
            "BT9-109".to_string(),
            "T-B".to_string(),
            "T-BOTTOM2".to_string()
        ],
        "Q1922: position 0 is guarded and skipped WITHOUT substitution, so only T-A went"
    );
}

// Every digivolution card guarded: the declaration still happens (§15-7-4 — the player may choose
// to execute regardless of whether it can be executed) and nothing is trashed. The refusal names
// the guard, so the player is told why the card they picked stayed.
#[test]
fn a_guarded_only_pile_is_still_declared_over_and_trashes_nothing() {
    let reg = Registry::new(vec![&BURST1, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["BT9-109", "T-BURST1"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.refusals(),
        [Refusal::new(Some(1), FailReason::Immune)],
        "the trash took nothing because of the guard, and says so"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1),
        vec!["BT9-109".to_string(), "T-BURST1".to_string()]
    );
    assert!(c.players[0].trash.is_empty());
}

// An observer of `Event::DigiBurstActivated` (the BT5-056 shape) — the witness that a
// non-happening cost really withheld the BROADCAST, not just the board change.
static BURST_WATCHER: CardDef = CardDef {
    number: "T-WATCH",
    name: "ウォッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenDigiBurstActivated,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::DigiBurstActivated { owner } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if owner != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The zero-payment case, asserted on everything it must NOT do — the board check alone would still
// pass if the handler named a `StackTrashed` display fact over an empty list, or told the board a
// ＜Digi-Burst＞ had been activated. §16-14 activates by TRASHING; with every picked card guarded
// (Q1920) nothing is trashed, the §15-7 processing condition does not hold, so nothing downstream
// may observe an activation either.
#[test]
fn a_guarded_only_burst_withholds_the_digi_burst_broadcast() {
    let reg = Registry::new(vec![
        &BURST1,
        &crate::cards::card_bt9_109::CARD,
        &BURST_WATCHER,
    ]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["BT9-109", "T-BURST1"]));
    g.players[0].battle.push(inst(2, &["T-WATCH"]));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "one candidate for a count-1 cost is forced — no question to ask"
    );
    assert!(e.decision().is_none(), "a forced pick raises no prompt");
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::StackTrashed { .. })),
        "a non-happening trash must name no display fact: {:?}",
        e.events()
    );
    let c = e.committed();
    assert_eq!(
        crate::memory_from(c, 0) - before,
        0,
        "no ＜Digi-Burst＞ was activated, so the WhenDigiBurstActivated observer must not fire"
    );
    assert_eq!(
        stack_of(c, 1),
        vec!["BT9-109".to_string(), "T-BURST1".to_string()]
    );
    assert!(c.players[0].trash.is_empty());
}

/// A ＜Digi-Burst 2＞ host with a §15-14-1 per-turn cap, to watch the use being spent.
static BURST2_ONCE: CardDef = CardDef {
    number: "T-BURST2ONCE",
    name: "Burstmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashChosenDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(2),
                        digiburst: true,
                        selected: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// ＜Digi-Burst 2＞ declared over two guarded cards: both are picked, neither goes, so the §15-7
// processing condition never holds and no "when a ＜Digi-Burst＞ is activated" reactor may see it.
// The §15-14-1 use is spent all the same — the activation happened, its processing did not — so
// the effect cannot be tried again this turn.
#[test]
fn a_burst_that_trashes_nothing_still_spends_its_once_per_turn_use() {
    let reg = Registry::new(vec![
        &BURST2_ONCE,
        &crate::cards::card_bt9_109::CARD,
        &BURST_WATCHER,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "BT9-109", "T-BURST2ONCE"]));
    g.players[0].battle.push(inst(2, &["T-WATCH"]));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "two candidates for a count-2 cost is forced — both guarded cards are picked"
    );
    let c = e.committed();
    assert_eq!(
        crate::memory_from(c, 0) - before,
        0,
        "nothing was trashed, so no ＜Digi-Burst＞ activation reached the observer"
    );
    assert_eq!(
        stack_of(c, 1),
        vec![
            "BT9-109".to_string(),
            "BT9-109".to_string(),
            "T-BURST2ONCE".to_string()
        ]
    );
    assert!(c.players[0].trash.is_empty());
    assert_eq!(
        c.used_counts
            .iter()
            .find(|((_, card, index), _)| card == "T-BURST2ONCE" && *index == 0)
            .map(|(_, count)| count)
            .copied(),
        Some(1),
        "§15-14-1: the activation counts as a use even when its processing cannot execute"
    );
    assert!(
        !crate::legal_actions(c, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 1 }),
        "the spent use is not offered again this turn"
    );
}

// Adds the engine's newest mid-op pause (the choice happens INSIDE `apply_op`, after the
// effect's own picks). The replay model must therefore carry it across a real serialize/restore
// boundary: pause at the `ChooseCards`, round-trip the `Continuation` through serde, restore into
// a fresh `Engine`, answer there, and land on exactly the board the unbroken run lands on.
#[test]
fn the_chosen_trash_survives_a_serialized_pause_resume_boundary() {
    let reg = Registry::new(vec![&BURST2, &FILL_A, &FILL_B, &FILL_C]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "T-B", "T-C", "T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        e.decision().expect("decision").kind,
        DecisionKind::ChooseCards { .. }
    ));
    let json = serde_json::to_string(&e.snapshot()).expect("continuation serializes");
    let cont: Continuation = serde_json::from_str(&json).expect("continuation deserializes");
    let mut e2 = Engine::restore(cont, &reg);
    assert_eq!(
        e2.decision().map(|d| d.kind.selection_kind().clone()),
        Some(DecisionKind::ChooseCards {
            locations: Vec::new(),
            hidden: Vec::new(),
            piles: vec![1, 1, 1],
            // The whole pile is offered here, so its real slots are 0,1,2 — the window numbers
            // the tiles from these, not from the options it was handed.
            positions: vec![0, 1, 2],
            options: vec!["T-A".to_string(), "T-B".to_string(), "T-C".to_string()],
            min: 2,
            max: 2,
            zones: Vec::new(),
            name_keys: Vec::new(),
            allow_none: false,
        }),
        "the restored engine re-raises the same pick"
    );
    assert_eq!(
        e2.answer_choice(Answer::Indices(vec![1, 2])),
        StepResult::Idle
    );
    let c = e2.committed();
    assert_eq!(
        stack_of(c, 1),
        vec!["T-A".to_string(), "T-BURST2".to_string()],
        "the same two chosen cards went across the restore boundary"
    );
    assert!(c.players[0].trash.iter().any(|x| x == "T-B"));
    assert!(c.players[0].trash.iter().any(|x| x == "T-C"));
}

// The batch a chosen trash reports is bottom-first — the order its positional sibling produces
// (both feed `settle_digivolution_cards_trashed`), so the trash pile and the ＜Digi-Burst＞ return
// window see one order, not two. Removal itself must still run high→low to keep indices valid.
#[test]
fn the_chosen_batch_is_reported_bottom_first_like_the_positional_one() {
    let reg = Registry::new(vec![&BURST2, &BOTTOM2, &FILL_A, &FILL_B, &FILL_C]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "T-B", "T-C", "T-BURST2"]));
    g.players[0]
        .battle
        .push(inst(2, &["T-A", "T-B", "T-C", "T-BOTTOM2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    // Answer HIGH-first: the reported order must come from the stack, not from the answer.
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![2, 1])),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].trash,
        vec!["T-B".to_string(), "T-C".to_string()],
        "the chosen batch reached the trash bottom-first"
    );
    let chosen_event = e
        .events()
        .iter()
        .find_map(|ev| match ev {
            ClientEvent::StackTrashed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .expect("the chosen trash names its display fact");
    assert_eq!(chosen_event, vec!["T-B".to_string(), "T-C".to_string()]);

    // The positional sibling over the same stack: same bottom-first order (T-A then T-B).
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let positional_event = e
        .events()
        .iter()
        .find_map(|ev| match ev {
            ClientEvent::StackTrashed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .expect("the positional trash names its display fact");
    assert_eq!(
        positional_event,
        vec!["T-A".to_string(), "T-B".to_string()],
        "the positional batch is bottom-first too — one order out of the shared tail"
    );
}

// ─────────────────────────────────── (d) ───────────────────────────────────

// BT4-008 Agumon: "[Inherited] when this card is trashed by this Digimon's ＜Digi-Burst＞, return it
// to the hand." The window belongs to the card the PLAYER picked — under the old bottom-first
// default the oldest card paid and Agumon (sitting above it) never returned.
#[test]
fn digi_burst_return_window_follows_the_card_the_player_chose() {
    let reg = Registry::new(vec![
        &BURST1,
        &crate::cards::card_bt4_008::CARD,
        &FILL_A,
        &crate::cards::card_bt4_012::CARD,
    ]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "BT4-008", "T-BURST1"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    // index 1 = Agumon (the NEWER digivolution card), not the bottom one.
    let mut r = e.answer_choice(Answer::Indices(vec![1]));
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].hand.iter().any(|x| x == "BT4-008"),
        "the chosen card's ＜Digi-Burst＞ return window fired: hand = {:?}",
        c.players[0].hand
    );
    assert_eq!(
        stack_of(c, 1),
        vec!["T-A".to_string(), "T-BURST1".to_string()],
        "the card the player did NOT choose is still a digivolution card"
    );
}

// ─────────────────────────────────── (e) ───────────────────────────────────

// Both pauses carry a four-language label, and the ＜Digi-Burst＞ one names the keyword so
// the player can tell a cost pick from an ordinary one.
#[test]
fn the_two_shared_prompts_are_labeled_and_the_digi_burst_one_names_the_keyword() {
    let reg = Registry::new(vec![&BURST1, &CHOOSE1, &FILL_A, &FILL_B]);

    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["T-A", "T-B", "T-BURST1"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let burst = e
        .decision()
        .expect("decision")
        .prompt
        .label
        .clone()
        .expect("a ＜Digi-Burst＞ cost pick must be labeled");
    assert!(burst.en.contains("Digi-Burst"), "en = {}", burst.en);
    assert!(burst.ja.contains("デジバースト"), "ja = {}", burst.ja);
    assert!(burst.zh_hant.contains("數碼爆裂"), "zh_hant");
    assert!(burst.zh_hans.contains("数码爆裂"), "zh_hans");
    // Official terms (docs/official-terms.md): 進化元 / 進化元 / 进化源.
    assert!(burst.ja.contains("進化元") && burst.ja.contains("破棄"));
    assert!(burst.zh_hant.contains("進化元") && burst.zh_hant.contains("廢除"));
    assert!(burst.zh_hans.contains("进化源") && burst.zh_hans.contains("丢弃"));

    let mut g2 = game();
    g2.players[0]
        .battle
        .push(inst(2, &["T-A", "T-B", "T-CHOOSE1"]));
    let mut e2 = Engine::new(g2, &reg);
    assert_eq!(
        e2.act(Action::ActivateMain { iid: 2 }),
        StepResult::AwaitDecision
    );
    let plain = e2
        .decision()
        .expect("decision")
        .prompt
        .label
        .clone()
        .expect("a non-keyword 「選んで」 pick must be labeled too");
    assert!(
        !plain.en.contains("Digi-Burst"),
        "the five non-keyword cards must not claim a keyword they do not print: {}",
        plain.en
    );
    assert!(plain.zh_hant.contains("進化元") && plain.zh_hant.contains("廢除"));
}

// ─────────────────────────────────── (f) ───────────────────────────────────

// Fewer candidates than the printed count: trash what exists, no panic, no pick (it is forced).
#[test]
fn a_chosen_trash_short_of_candidates_takes_what_exists() {
    let reg = Registry::new(vec![&BURST3, &FILL_A]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-A", "T-BURST3"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(stack_of(c, 1), vec!["T-BURST3".to_string()]);
    assert_eq!(c.players[0].trash, vec!["T-A".to_string()]);
}

// A bare Digimon (no digivolution cards) and an unknown iid are both no-ops, not panics.
#[test]
fn a_chosen_trash_with_nothing_to_take_is_a_no_op() {
    let reg = Registry::new(vec![&BURST2, &FILL_A]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-BURST2"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(stack_of(e.committed(), 1), vec!["T-BURST2".to_string()]);

    // An out-of-range iid must be a no-op, not an index panic.
    static GHOST: CardDef = CardDef {
        number: "T-GHOST",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: ctx.game.test_reference(9999),
                            count: Declared::Fixed(2),
                            digiburst: true,
                            selected: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg2 = Registry::new(vec![&GHOST, &FILL_A]);
    let mut g2 = game();
    g2.players[0].battle.push(inst(1, &["T-A", "T-GHOST"]));
    let mut e2 = Engine::new(g2, &reg2);
    assert_eq!(e2.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        stack_of(e2.committed(), 1),
        vec!["T-A".to_string(), "T-GHOST".to_string()],
        "an unknown iid touches nothing"
    );
}
