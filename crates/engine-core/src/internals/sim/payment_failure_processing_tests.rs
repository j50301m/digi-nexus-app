//! §15-7 "by X, Y": a cost that was not executed buys nothing, and the log says so.
//!
//! Pinned here, through the public API only:
//! (a) `Outcome::PaidSequence` — a barred cost ends the effect with `ProcessingConditionUnmet`; a cost
//!     that lands runs the benefit;
//! (b) `Declared` — a fixed ＜Digi-Burst N＞ short of N is incomplete and does not broadcast its
//!     activation (rulings 85 / 88); typed up-to payments fix the chosen quantity, while direct
//!     ordinary up-to opcodes retain their separate compatibility behavior;
//! (c) the same unmet line for a card's `Outcome::Prevent` cost and for ＜Fragment≪n≫＞ short pay;
//! (d) the per-card "unaffected" line for a partly guarded pick (§15-15-5);
//! (e) the fail path of each COST FAMILY a board can actually bar today. The gate itself is
//!     family-blind (it reads `crate::AppliedData::cost_paid`), so what differs per family is whether any
//!     board can make the report incomplete:
//!     * self-suspend — yes: `Restriction::Suspend` (`Prohibited`);
//!     * digivolution-card trash — yes: an under-card trash guard (`Immune`), pinned on the
//!       ＜Digi-Burst＞ cards themselves;
//!     * face-down placement from the deck top — yes: an empty deck (`NothingToPlace`);
//!     * security-top trash — yes: an empty security stack (`Gone`).
//!     No board refuses a player trashing their OWN hand card, placing their own Digimon under
//!     another of their own, or trashing their own ＜Delay＞ Option; those families are pinned on
//!     the shape of the outcome instead, in the card files.

use crate::*;

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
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

fn drive(e: &mut Engine<'_>, mut r: StepResult, pick: &[usize]) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 12 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(pick.to_vec())),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

fn unmet_by<'a>(events: &'a [ClientEvent], card: &str) -> Vec<&'a ClientEvent> {
    events
        .iter()
        .filter(|ev| {
            matches!(ev, ClientEvent::ProcessingConditionUnmet { source, .. }
                if source.card.as_deref() == Some(card))
        })
        .collect()
}

// ───────────────────────────── fixtures ─────────────────────────────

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
/// `[Main]` "by suspending this Digimon, gain 1 memory" in the shape the engine guarantees.
static PAYER: CardDef = CardDef {
    number: "T-PAYER",
    name: "Payermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
                let p = ctx.controller;
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::Suspend { iid: me.clone() }],
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// `[Main]` "by trashing 1 Option card …, gain 1 memory" on a board that never has one: the
/// card answers an EMPTY `Paid` — the cost could not be assembled.
static EMPTY_PAYER: CardDef = CardDef {
    number: "T-EMPTYPAY",
    name: "Emptypaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                Ok(crate::OutcomeData::paid_sequence(
                    Vec::new(),
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A `[Main]` host whose single op is a ＜Digi-Burst＞ trash on ITSELF, declared as given.
macro_rules! burster {
    ($ident:ident, $number:literal, $declared:expr) => {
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
                                count: $declared,
                                digiburst: true,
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
burster!(BURST_FIXED2, "T-FIXED2", Declared::Fixed(2));
burster!(BURST_UPTO2, "T-UPTO2", Declared::UpTo(2));

/// The BT5-056 shape: gains 1 memory when its controller's ＜Digi-Burst＞ activates.
static WATCHER: CardDef = CardDef {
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

/// "When this Digimon would be deleted, by suspending it, it isn't deleted."
static SHIELD_PAY: CardDef = CardDef {
    number: "T-SHPAY",
    name: "Shieldpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldBeDeleted { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if ctx.self_iid.clone() != Some(iid.clone()) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Suspend { iid: iid.clone() }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A ＜Fragment≪1≫＞ carrier.
static FRAG1: CardDef = CardDef {
    number: "T-FRAG1",
    name: "Fragmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Fragment { count: 1 }],
    ..CardDef::EMPTY
};

/// `[Main]` delete the opponent's iid 10.
static DELETER: CardDef = CardDef {
    number: "T-DELR",
    name: "Deletermon",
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
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// `[Main]` "by placing your deck's top card face down under this Digimon, gain 1 memory".
static PLACER: CardDef = CardDef {
    number: "T-PLACER",
    name: "Placermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
                let p = ctx.controller;
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::PlaceFacedownAsDigivolution {
                        player: p,
                        host: me.clone(),
                        source: FacedownSource::DeckTop,
                    }],
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// `[Main]` "by trashing the top card of your security stack, gain 1 memory".
static SECPAYER: CardDef = CardDef {
    number: "T-SECPAY",
    name: "Secpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashSecurityTop { player: p, n: 1 }],
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn cannot_suspend(mut i: Instance) -> Instance {
    i.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::Suspend),
        crate::DurationData::ThisTurn,
    ));
    i
}

// ───────────────────────────── (a) Outcome::PaidSequence ─────────────────────────────

/// The cost is prohibited (§15-1-3), so the "by suspending" content is not executed and the
/// memory never comes (§15-7-2). The activation is logged, then the line that says why the rest
/// did not happen.
#[test]
fn a_paid_cost_that_is_barred_buys_nothing_and_says_so() {
    let reg = Registry::new(vec![&PAYER]);
    let mut g = game();
    g.players[0]
        .battle
        .push(cannot_suspend(inst(1, &["T-PAYER"])));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        crate::memory_from(c, 0),
        before,
        "no memory for a cost that was not paid"
    );
    assert!(
        !c.players[0].battle[0].suspended,
        "the prohibited suspend did not happen"
    );
    let events = e.events();
    let activated = events.iter().position(|ev| {
        matches!(ev, ClientEvent::EffectActivated { source, .. }
            if source.card.as_deref() == Some("T-PAYER"))
    });
    let unmet = events.iter().position(|ev| {
        matches!(ev, ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
            if source.iid == Some(1) && source.card.as_deref() == Some("T-PAYER"))
    });
    assert!(
        activated.is_some_and(|a| unmet.is_some_and(|u| u > a)),
        "activated, then unmet, in that order: {events:?}"
    );
    assert_eq!(
        e.refusals(),
        [Refusal::new(Some(1), FailReason::Prohibited)],
        "the cost op refused for the reason the board holds"
    );
}

/// The control: the same card with nothing prohibiting the suspend pays and is paid.
#[test]
fn a_paid_cost_that_lands_runs_its_benefit() {
    let reg = Registry::new(vec![&PAYER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-PAYER"]));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(crate::memory_from(c, 0), before + 1, "the benefit came");
    assert!(c.players[0].battle[0].suspended, "the cost was paid");
    assert!(
        unmet_by(e.events(), "T-PAYER").is_empty(),
        "a paid cost is not reported unmet: {:?}",
        e.events()
    );
}

/// The two empty-batch rules are mirrors: an empty `Then` step is an authoring error (the test
/// build refuses it — `actual_operation_outcomes_tests::an_empty_first_step_fails_the_test_build`), an empty `Paid`
/// cost is a cost that could not be assembled — §15-7-2 reads it as not executed: the
/// activation is logged, the cost line follows, and the benefit never comes. `cost_paid()`'s
/// vacuous truth on an empty batch must not reach the gate.
#[test]
fn an_empty_paid_cost_is_unpaid_where_an_empty_then_step_is_an_error() {
    assert!(
        crate::Applied::from_reports(vec![]).cost_paid(),
        "the report of an empty batch is vacuously paid — which is why the gate decides the empty case itself"
    );
    let reg = Registry::new(vec![&EMPTY_PAYER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-EMPTYPAY"]));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        before,
        "a cost that could not be assembled buys nothing"
    );
    let events = e.events();
    let activated = events.iter().position(|ev| {
        matches!(ev, ClientEvent::EffectActivated { source, .. }
            if source.card.as_deref() == Some("T-EMPTYPAY"))
    });
    let unmet = events.iter().position(|ev| {
        matches!(ev, ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
            if source.card.as_deref() == Some("T-EMPTYPAY"))
    });
    assert!(
        activated.is_some_and(|a| unmet.is_some_and(|u| u > a)),
        "activated, then the cost line: {events:?}"
    );
}

// ───────────────────────────── (b) Declared ─────────────────────────────

#[test]
fn the_declaration_says_what_complete_means() {
    assert!(Declared::Fixed(2).complete(2));
    assert!(!Declared::Fixed(2).complete(1));
    assert!(Declared::UpTo(4).complete(1));
    assert!(!Declared::UpTo(4).complete(0));
    assert!(
        Declared::AtLeast {
            min: 7,
            declared: 8
        }
        .complete(7)
    );
    assert!(
        !Declared::AtLeast {
            min: 7,
            declared: 8
        }
        .complete(6)
    );
    assert_eq!(
        Declared::AtLeast {
            min: 7,
            declared: 8
        }
        .declared(),
        8
    );
    assert_eq!(Declared::UpTo(4).declared(), 4);
    // §16-14: a declaration of zero is not a payment — it never reads as complete, so it never
    // broadcasts an activation.
    assert!(!Declared::Fixed(0).complete(0));
    // "all of them" is judged by what the pile still holds, not by a number.
    assert!(Declared::All.complete_with(3, 0));
    assert!(!Declared::All.complete_with(3, 1));
    assert!(Declared::All.complete_with(0, 0));
}

/// Board for both ＜Digi-Burst＞ cases: [BT9-109][T-A][host] with the BT5-056 watcher beside it;
/// the player declares over both digivolution cards, and the guard keeps BT9-109.
fn burst_board(host: &str) -> Game {
    let mut g = game();
    g.players[0].battle.push(inst(1, &["BT9-109", "T-A", host]));
    g.players[0].battle.push(inst(2, &["T-WATCH"]));
    g
}

/// Rulings 84 / 85 / 88: ＜Digi-Burst 2＞ that really trashed 1 did not meet its processing
/// condition — no "when a ＜Digi-Burst＞ activates" reactor fires. What went stays gone, and the
/// card the guard kept gets its own line (§15-15-5).
#[test]
fn a_fixed_digi_burst_short_of_its_count_does_not_broadcast() {
    let reg = Registry::new(vec![
        &BURST_FIXED2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &WATCHER,
    ]);
    let g = burst_board("T-FIXED2");
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[0, 1]), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].trash.iter().any(|x| x == "T-A"),
        "the trashable card went"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        before,
        "1 of 2 is not an activation: the watcher must not fire"
    );
    assert!(
        e.events().iter().any(|ev| matches!(ev, ClientEvent::EffectUnaffected { card, source }
            if card.card.as_deref() == Some("BT9-109") && source.card.as_deref() == Some("T-FIXED2"))),
        "the card the guard kept is named even though the other went: {:?}",
        e.events()
    );
}

/// A direct ordinary up-to opcode retains its legacy broadcast behavior; typed keyword
/// payments instead fix the selected quantity before applying it.
#[test]
fn a_direct_up_to_opcode_retains_its_legacy_broadcast() {
    let reg = Registry::new(vec![
        &BURST_UPTO2,
        &crate::cards::card_bt9_109::CARD,
        &FILL_A,
        &WATCHER,
    ]);
    let g = burst_board("T-UPTO2");
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[0, 1]), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].trash.iter().any(|x| x == "T-A"),
        "the trashable card went"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        before + 1,
        "one card going meets an \"up to N\" declaration: the watcher fires"
    );
}

/// Board for ruling 97: [BT9-109][BT4-008][host] — the guard keeps the X Antibody, so a fixed
/// ＜Digi-Burst 2＞ moves only Agumon, whose own text returns it "when it was trashed by this
/// Digimon's ＜Digi-Burst＞".
fn burst_board_with_agumon(host: &str) -> Game {
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["BT9-109", "BT4-008", host]));
    g.players[0].battle.push(inst(2, &["T-WATCH"]));
    g
}

/// Ruling 97 (Q1155 / Q1567): a fixed ＜Digi-Burst 2＞ that moved one card never activated, so
/// the card it moved was not trashed BY the keyword — BT4-008 has nothing to return on, and
/// stays in the trash. The same predicate answers the broadcast, so neither fires.
#[test]
fn a_card_a_short_fixed_digi_burst_moved_is_not_returned_by_it() {
    let reg = Registry::new(vec![
        &BURST_FIXED2,
        &crate::cards::card_bt9_109::CARD,
        &crate::cards::card_bt4_008::CARD,
        &WATCHER,
    ]);
    let g = burst_board_with_agumon("T-FIXED2");
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[0, 1]), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].trash.iter().any(|x| x == "BT4-008"),
        "1 of 2 never activated the keyword, so Agumon stays in the trash: {:?}",
        c.players[0].trash
    );
    assert!(
        !c.players[0].hand.iter().any(|x| x == "BT4-008"),
        "it did not come back to the hand"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        before,
        "and the broadcast is judged by the same predicate — the watcher stays quiet"
    );
}

/// A card moved by the direct up-to opcode retains its legacy return notification.
/// This is not a typed keyword-payment declaration.
#[test]
fn a_card_the_direct_up_to_opcode_moved_is_returned() {
    let reg = Registry::new(vec![
        &BURST_UPTO2,
        &crate::cards::card_bt9_109::CARD,
        &crate::cards::card_bt4_008::CARD,
        &WATCHER,
    ]);
    let g = burst_board_with_agumon("T-UPTO2");
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[0, 1]), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].hand.iter().any(|x| x == "BT4-008"),
        "an activated ＜Digi-Burst＞ is what its own text names: {:?}",
        c.players[0].hand
    );
}

// ───────────────────────────── (c) the other payers ─────────────────────────────

/// A card's own `Outcome::Prevent` cost that is barred: the deletion goes on, and the same line
/// says the "by suspending" content was not executed.
#[test]
fn a_prevent_cost_that_is_barred_lets_the_deletion_through_and_says_so() {
    let reg = Registry::new(vec![&DELETER, &SHIELD_PAY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1]
        .battle
        .push(cannot_suspend(inst(10, &["T-SHPAY"])));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[]), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the replacement was not bought, so the deletion happened"
    );
    let events = e.events();
    // Two lines: the activation (without the `Prevent` marker — nothing was prevented),
    // then why nothing followed, in that order, against the shield.
    let activated = events.iter().position(|ev| {
        matches!(ev,
        ClientEvent::EffectActivated { source, timing: None, prevent_kw: None, .. }
            if source.iid == Some(10) && source.card.as_deref() == Some("T-SHPAY"))
    });
    let unmet = events.iter().position(|ev| {
        matches!(ev,
        ClientEvent::ProcessingConditionUnmet { source, owner: 1 } if source.iid == Some(10))
    });
    assert!(
        activated.is_some_and(|a| unmet.is_some_and(|u| u == a + 1)),
        "the shield's activation line, then its unmet-cost line: {events:?}"
    );
    assert!(
        !events.iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                timing: Some(EffectTiming::Prevent),
                ..
            }
        )),
        "no prevention is logged for a cost that was not paid"
    );
}

/// The control: with the suspend allowed, the shield pays and the deletion is prevented.
#[test]
fn a_prevent_cost_that_lands_prevents_the_deletion() {
    let reg = Registry::new(vec![&DELETER, &SHIELD_PAY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(inst(10, &["T-SHPAY"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[]), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.iid == 10 && i.suspended),
        "the shield paid and stayed"
    );
    assert!(unmet_by(e.events(), "T-SHPAY").is_empty());
}

/// The common cost plan excludes a prohibited suspend before offering Nokia's reduction.
/// The payable control still suspends the Tamer and reduces the actual digivolution cost.
#[test]
fn a_printed_prevent_cost_that_is_barred_is_not_offered() {
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREY: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // `barred` is the only difference between the two runs: same cards, same answers.
    let run = |barred: bool| {
        let reg = Registry::new(vec![&BASE3, &GREY, &crate::cards::card_bt5_092::CARD]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-B3"]));
        let tamer = inst(2, &["BT5-092"]);
        g.players[0]
            .battle
            .push(if barred { cannot_suspend(tamer) } else { tamer });
        g.players[0].hand = vec!["T-GREY".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        if barred {
            assert_eq!(r, StepResult::Idle, "no question for an unpayable cost");
        }
        assert_eq!(drive(&mut e, r, &[]), StepResult::Idle);
        let paid = before - crate::memory_from(e.committed(), 0);
        let suspended = e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.iid == 2 && i.suspended);
        let events: Vec<ClientEvent> = e.events().to_vec();
        (paid, suspended, events)
    };

    let (paid_free, suspended_free, free_events) = run(false);
    assert!(suspended_free, "the Tamer paid by suspending");
    assert_eq!(
        paid_free, 1,
        "the suspend went through, so the cost is 2 − 1"
    );
    assert!(
        unmet_by(&free_events, "BT5-092").is_empty(),
        "a cost that was paid says nothing: {free_events:?}"
    );

    let (paid_barred, suspended_barred, events) = run(true);
    assert_eq!(
        paid_barred, 2,
        "the suspend was prohibited, so nothing was reduced"
    );
    assert!(!suspended_barred, "the prohibited Tamer never suspended");
    let activated = events.iter().position(|ev| {
        matches!(ev,
        ClientEvent::EffectActivated { source, timing: None, prevent_kw: None, .. }
            if source.card.as_deref() == Some("BT5-092"))
    });
    let unmet = events.iter().position(|ev| {
        matches!(ev,
        ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
            if source.card.as_deref() == Some("BT5-092"))
    });
    assert!(
        activated.is_none(),
        "an unpayable optional cost did not activate: {events:?}"
    );
    assert!(unmet.is_none(), "no payment was attempted: {events:?}");
}

/// ＜Fragment≪1≫＞ whose only digivolution card is BT9-109: the pick is declared (§15-7-4), the
/// guard keeps the card, the payment is short — the Digimon is deleted and the log carries both
/// the per-card line and the unmet line (ruling 86).
#[test]
fn a_fragment_with_only_protected_sources_cannot_be_paid() {
    let reg = Registry::new(vec![&DELETER, &FRAG1, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(inst(10, &["BT9-109", "T-FRAG1"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive(&mut e, r, &[0]), StepResult::Idle);
    assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    assert!(
        !e.events().iter().any(|ev| matches!(ev,
            ClientEvent::ProcessingConditionUnmet { source, .. } if source.iid == Some(10)
        )),
        "an unpayable Fragment cost is never declared"
    );
}

// ───────────── (e) the fail path of each barrable cost family ─────────────

/// An empty deck has no top card to place, so the placement reports short and buys nothing.
#[test]
fn a_placement_cost_with_an_empty_deck_buys_nothing_and_says_so() {
    let reg = Registry::new(vec![&PLACER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-PLACER"]));
    g.players[0].deck = vec![];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        crate::memory_from(c, 0),
        before,
        "no memory for an unpaid cost"
    );
    assert_eq!(c.players[0].battle[0].facedown_digivolution().len(), 0);
    assert_eq!(
        unmet_by(e.events(), "T-PLACER").len(),
        1,
        "{:?}",
        e.events()
    );
    assert_eq!(
        e.refusals(),
        [Refusal::new(Some(1), FailReason::NothingToPlace)]
    );
}

/// The control: with a deck to draw the placement from, the cost lands and the benefit follows.
#[test]
fn a_placement_cost_that_lands_runs_its_benefit() {
    let reg = Registry::new(vec![&PLACER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-PLACER"]));
    g.players[0].deck = vec!["T-PLACER".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(crate::memory_from(c, 0), before + 1);
    assert_eq!(c.players[0].battle[0].facedown_digivolution().len(), 1);
    assert!(unmet_by(e.events(), "T-PLACER").is_empty());
}

/// An empty security stack has no top card to trash, so the cost reports short.
#[test]
fn a_security_trash_cost_with_an_empty_stack_buys_nothing_and_says_so() {
    let reg = Registry::new(vec![&SECPAYER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-SECPAY"]));
    g.players[0].security = vec![];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        crate::memory_from(c, 0),
        before,
        "no memory for an unpaid cost"
    );
    assert_eq!(
        unmet_by(e.events(), "T-SECPAY").len(),
        1,
        "{:?}",
        e.events()
    );
}

/// The control: one security card is trashed and the benefit follows.
#[test]
fn a_security_trash_cost_that_lands_runs_its_benefit() {
    let reg = Registry::new(vec![&SECPAYER]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-SECPAY"]));
    g.players[0].security = vec!["T-SECPAY".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(crate::memory_from(c, 0), before + 1);
    assert!(c.players[0].security.is_empty(), "the security card paid");
    assert!(unmet_by(e.events(), "T-SECPAY").is_empty());
}
