//! The pending-effect picker (§15-4-3) + the `activation_gate` pre-answer:
//! * ≥2 simultaneously-pending effects with DISTINCT display identities raise
//!   [`DecisionKind::ChoosePendingEffect`]; a lone pending / all-identical copies do not.
//! * Picking an option resolves it at once with its activation gate pre-answered YES
//!   (no second confirmation); "skip all" pre-answers every gated optional NO without
//!   burning §15-14-1 once-per-turn uses; mandatory effects can never be skipped.
//! * The "ask each" sentinel reproduces the pre-picker default order bit-for-bit.
//! * A derived batch (§15-4-5) resolves first and re-raises the picker for its own
//!   controller; a pre-answer never leaks into a nested/derived run, and never applies
//!   after the run already consumed an answer (`used_start` guard).

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance {
        iid,
        stack: vec![StackCard::up((card.to_string()).into())],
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
    g.turn_count = 1;
    g.memory = 3;
    g.next_iid = 100;
    g
}

static A_TAMER: CardDef = CardDef {
    number: "TMR",
    name: "TMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

static GATE: PromptRef = PromptRef::new("activate?", "activate?", "activate?", "activate?");

// Two DISTINCT gated once-per-turn reactors — the canonical picker batch.
static GATED_A: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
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
    ..dgm("GTA4", 4, 4000)
};
static GATED_B: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 3,
                    },
                ]))
            },
        },
    )],
    ..dgm("GTB4", 4, 4000)
};

/// Board: GTA4 (iid 1) + GTB4 (iid 2) on P0; P0's hand holds `tamers` copies of TMR.
fn picker_game(tamers: usize) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    g.players[0].battle.push(on_field(2, "GTB4"));
    g.players[0].hand = vec!["TMR".into(); tamers];
    g
}

#[test]
fn two_distinct_pendings_raise_the_picker() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut e = Engine::new(picker_game(1), &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "two distinct pendings → picker"
    );
    let d = e.decision().expect("picker");
    assert_eq!(d.chooser, 0);
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(options[0].card, "GTA4");
            assert_eq!(options[0].iid, Some(1));
            assert_eq!(options[1].card, "GTB4");
            assert_eq!(options[1].iid, Some(2));
        }
        other => panic!("expected ChoosePendingEffect, got {other:?}"),
    }
}

// A GRANTED box's picker option names its donor's SIDE — the `Installed.granter`
// record is surfaced as `PendingEffectView::granter` so the UI can tint a hostile curse.
static DONOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..dgm("DNR5", 5, 5000)
};

#[test]
fn granted_option_carries_its_granter_side() {
    let reg = Registry::new(vec![&GATED_A, &DONOR, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    let mut host = on_field(2, "GTA4");
    // The OPPONENT (p1) installed DONOR's box on p0's Digimon — a cross-side grant.
    host.installed.push(Installed {
        display_origin: None,
        id: 0,
        source: "DNR5".into(),
        effect_idx: 0,
        expires: crate::DurationData::ThisTurn,
        granter: Some(1),
        granted_source: None,
    });
    g.players[0].battle.push(host);
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "two distinct pendings → picker"
    );
    let d = e.decision().expect("picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            let granted = options
                .iter()
                .find(|o| o.granted)
                .expect("the granted box is one of the options");
            assert_eq!(
                granted.inherited_from.as_deref(),
                Some("DNR5"),
                "names its donor"
            );
            assert_eq!(
                granted.granter,
                Some(1),
                "the donor's SIDE rides the option (revert the installed_granter lookup → None)"
            );
            let printed = options
                .iter()
                .find(|o| !o.granted)
                .expect("the printed box is the other option");
            assert_eq!(printed.granter, None, "a printed box has no granter");
        }
        other => panic!("expected ChoosePendingEffect, got {other:?}"),
    }
}

#[test]
fn lone_pending_asks_no_picker() {
    let reg = Registry::new(vec![&GATED_A, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("the effect's own gate");
    assert!(
        matches!(d.kind, DecisionKind::YesNo),
        "a single pending goes straight to its gate, got {:?}",
        d.kind
    );
}

// Separate printed effects keep their own choices even when their actor is the same.
static TWIN_BOX: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&GATE)? {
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
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        ),
    ],
    ..dgm("TWB4", 4, 4000)
};

#[test]
fn distinct_effects_on_the_same_card_offer_a_choice() {
    let reg = Registry::new(vec![&TWIN_BOX, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "TWB4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision);
    let Some(Decision {
        kind: DecisionKind::ChoosePendingEffect { options },
        ..
    }) = e.decision()
    else {
        panic!("different printed effects require separate choices");
    };
    assert_eq!(options.len(), 2);
    assert_eq!(options[0].iid, options[1].iid);
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        e.decision().map(|decision| &decision.kind),
        Some(DecisionKind::YesNo)
    ));
    assert_eq!(
        e.game().memory,
        6,
        "the selected second effect gained 3 memory first"
    );
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        6,
        "declining the first effect preserves only the selected gain"
    );
}

#[test]
fn overlapping_registrations_of_one_printed_effect_do_not_offer_two_choices() {
    static CARD: CardDef = CardDef {
        effect_texts: &[EffectText {
            passive: &[],
            id: "memory",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: None,

            text: PromptText::new("Gain 1 memory", "メモリー+1", "記憶體+1", "内存值+1"),
        }],
        effects: {
            static BOX_0: EffectBox = EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: GATED_A.effects[0].definition().run,
            };
            &[
                BOX_0.at(When::WhenTamerPlayed),
                BOX_0.at(When::WhenTamerPlayed),
            ]
        },
        ..dgm("SHARED", 4, 4000)
    };
    let registry = Registry::new(vec![&CARD, &A_TAMER]);
    let mut game = main_game();
    game.players[0].battle.push(on_field(1, "SHARED"));
    game.players[0].hand = vec!["TMR".into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert!(
        matches!(engine.decision().unwrap().kind, DecisionKind::YesNo),
        "one printed effect asks only its activation gate"
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        engine.committed().memory,
        4,
        "one printed once-per-turn use"
    );
}

#[test]
fn picking_an_effect_pre_answers_its_gate() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut e = Engine::new(picker_game(1), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Pick GTB4 (option 1): its gate must NOT ask again — the next pause is the batch
    // remainder (GTA4, now a lone pending) asking its OWN gate.
    let r = e.answer_choice(Answer::Number(1));
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("GTA4's gate");
    assert!(matches!(d.kind, DecisionKind::YesNo));
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("GTA4"),
        "the picked GTB4 resolved without a second confirmation; the remainder asks"
    );
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        6,
        "GTB4's +3 applied (gate pre-answered yes), GTA4 declined: 3 + 3"
    );
}

#[test]
fn skip_all_declines_gated_optionals_without_burning_opt() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut e = Engine::new(picker_game(2), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Decline both sequences, then choose their default order.
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        3,
        "both optionals declined — no memory moved"
    );
    // §15-14-1: declining must NOT burn [Once Per Turn] — the second Tamer play re-raises
    // the picker with BOTH reactors still offered (a burned use would have pruned them).
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().expect("second picker").kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert_eq!(options.len(), 2, "skip-all burned no once-per-turn use");
        }
        other => panic!("expected the picker again, got {other:?}"),
    }
}

// A MANDATORY reactor (no gate) — skip-all cannot skip it (§15-4: pending effects resolve;
// only optional activation is declinable).
static MANDO: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 5,
                    },
                ]))
            },
        },
    )],
    ..dgm("MND4", 4, 4000)
};

#[test]
fn skip_all_still_resolves_mandatory_effects() {
    let reg = Registry::new(vec![&GATED_A, &MANDO, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    g.players[0].battle.push(on_field(2, "MND4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        8,
        "the mandatory +5 resolved (3 + 5); only the gated optional was skipped"
    );
}

#[test]
fn ask_each_reproduces_the_default_order() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut e = Engine::new(picker_game(1), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // "Ask each" (len = 2): the pre-picker flow — GTA4's gate first (queue order), then GTB4's.
    assert_eq!(
        e.answer_choice(Answer::Number(2)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("first gate");
    assert!(matches!(d.kind, DecisionKind::YesNo));
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("GTA4"),
        "queue order head first"
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("second gate");
    assert_eq!(d.prompt.source.as_deref(), Some("GTB4"));
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        7,
        "both activated in order: 3 + 1 + 3"
    );
}

#[test]
fn opponent_batch_hands_the_picker_to_the_opponent() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut g = main_game();
    // The reactors sit on P1's board; P0 (turn player) plays the Tamer.
    g.players[1].battle.push(on_field(11, "GTA4"));
    g.players[1].battle.push(on_field(12, "GTB4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("picker");
    assert!(matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }));
    assert_eq!(
        d.chooser, 1,
        "the batch's controller chooses, not the turn player"
    );
}

// A mandatory reactor that DELETES the victim — its resolution spawns a derived
// [On Deletion] batch (§15-4-5) which must resolve before the original batch remainder.
static DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx;
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(50),
                }]))
            },
        },
    )],
    ..dgm("DLT4", 4, 4000)
};
// The victim: a GATED [On Deletion] — the derived run must ASK its gate (a picker
// pre-answer must never leak into a derived/nested run).
static VICTIM: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..dgm("VIC3", 3, 3000)
};

#[test]
fn derived_batch_resolves_first_and_gets_no_leaked_preanswer() {
    let reg = Registry::new(vec![&DELETER, &GATED_B, &VICTIM, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "DLT4"));
    g.players[0].battle.push(on_field(2, "GTB4"));
    g.players[0].battle.push(on_field(50, "VIC3"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // 3 distinct pendings (DLT4 / GTB4 / VIC3's tamer reaction? no — VIC3 has no tamer box):
    // the batch is {DLT4, GTB4}. Pick DLT4 (option 0) → it deletes VIC3 → the derived
    // [On Deletion] batch resolves FIRST: VIC3's gate must ASK (no pre-answer leak).
    let d = e.decision().expect("picker");
    let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
        panic!("expected picker, got {:?}", d.kind);
    };
    assert_eq!(options.len(), 2);
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("VIC3's derived gate");
    assert!(matches!(d.kind, DecisionKind::YesNo));
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("VIC3"),
        "the derived [On Deletion] resolves before the original batch remainder, and its \
         gate asks (the pick's pre-answer must not leak into a derived run)"
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    // Back to the original batch remainder: GTB4's own gate.
    let d = e.decision().expect("GTB4's gate");
    assert_eq!(d.prompt.source.as_deref(), Some("GTB4"));
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        5,
        "VIC3's +2 applied, GTB4 declined: 3 + 2"
    );
}

// A mis-structured shape (the contract violation the `used_start` guard defends against):
// a consuming pick BEFORE the activation_gate. The pre-answer must not apply to that gate.
static LATE_GATE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // A real consuming pick first (choose any of your Digimon)…
                let _target = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                // …then a (mis-placed) activation_gate: the guard must make it ASK.
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 4,
                    },
                ]))
            },
        },
    )],
    ..dgm("LTG4", 4, 4000)
};

#[test]
fn preanswer_does_not_apply_after_an_earlier_consuming_pick() {
    let reg = Registry::new(vec![&LATE_GATE, &GATED_B, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "LTG4"));
    g.players[0].battle.push(on_field(2, "GTB4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Pick LTG4 (option 0): its FIRST question is the Digimon pick (asks normally)…
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("LTG4's inner pick");
    assert!(
        matches!(d.kind, DecisionKind::ChooseDigimon { .. }),
        "the picked run's first consuming ask goes through, got {:?}",
        d.kind
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![1])),
        StepResult::AwaitDecision
    );
    // …and the LATE gate must still ASK: the pre-answer expired with the first consumption.
    let d = e.decision().expect("LTG4's late gate");
    assert!(matches!(d.kind, DecisionKind::YesNo));
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("LTG4"),
        "used_start guard: a gate after a consuming pick never eats the pre-answer"
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("GTB4's gate");
    assert_eq!(d.prompt.source.as_deref(), Some("GTB4"));
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        3,
        "everything declined"
    );
}

// P0's gated board observer — reacts to ANY deletion (used to pin §15-4-3 ordering).
static OBS_GATED: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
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
    ..dgm("OBG4", 4, 4000)
};
// A [Main] that deletes iid 50 — spawns a MIXED-controller same-generation batch: the
// victim's own [On Deletion] (controller 1, queued FIRST by `enqueue_deletion_triggers`)
// plus P0's OnAnyDeletion observer (controller 0, queued after).
static MAIN_DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(50),
                }]))
            },
        },
    )],
    ..dgm("MDL4", 4, 4000)
};

#[test]
fn mixed_controller_batch_serves_the_turn_player_first() {
    // §15-4-3: the turn player resolves ALL their pendings before the non-turn player —
    // even when the non-turn player's entry sits EARLIER in the queue (the victim's own
    // [On Deletion] is enqueued before the reactive scan reaches P0's observer). Reverting
    // `pending_batch`'s turn-player priority to "first max-gen entry's controller" flips
    // the ask order to P1-first and this fails.
    let reg = Registry::new(vec![&OBS_GATED, &MAIN_DELETER, &VICTIM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "MDL4"));
    g.players[0].battle.push(on_field(2, "OBG4"));
    g.players[1].battle.push(on_field(50, "VIC3"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("first gate");
    assert_eq!(
        d.chooser, 0,
        "the turn player's (P0 observer's) gate asks FIRST (§15-4-3), even though the \
         victim's own [On Deletion] sits earlier in the queue"
    );
    assert_eq!(d.prompt.source.as_deref(), Some("OBG4"));
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("second gate");
    assert_eq!(d.chooser, 1, "then the non-turn player's pendings resolve");
    assert_eq!(d.prompt.source.as_deref(), Some("VIC3"));
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        2,
        "one marker: P0's observer +1, then VIC3's +2 for P1 — 3 + 1 − 2"
    );
}

#[test]
fn out_of_range_picker_answer_re_raises() {
    let reg = Registry::new(vec![&GATED_A, &GATED_B, &A_TAMER]);
    let mut e = Engine::new(picker_game(1), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // len + 2 = 4 is out of range (0..=3): the picker must re-raise, not resolve.
    assert_eq!(
        e.answer_choice(Answer::Number(4)),
        StepResult::AwaitDecision
    );
    assert!(
        matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChoosePendingEffect { .. })
        ),
        "an out-of-range answer re-raises the same picker"
    );
}

// A [Once Per Turn] reactor to ANY deletion. Two opponents deleted in one op-batch queue
// it TWICE (one pending per `Event::Deleted`); the §15-14-1 cap makes all but the first
// resolve as a no-op, so the picker must list it ONCE, not once-per-trigger.
static REACT_DUP: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("RDUP", 4, 4000)
};
// A second, DISTINCT deletion reactor — so ≥2 identities raise the picker at all.
static REACT_OTHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("ROTH", 4, 4000)
};
// [On Play]: delete BOTH opponent Digimon (iid 3 + 4) in one op-batch → two `Event::Deleted`.
static KILLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(3),
                    },
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(4),
                    },
                ]))
            },
        },
    )],
    ..dgm("KILL", 3, 3000)
};
static PREY: CardDef = dgm("PREY", 3, 3000);

#[test]
fn capped_reactor_hit_twice_lists_once_in_picker() {
    let reg = Registry::new(vec![&REACT_DUP, &REACT_OTHER, &KILLER, &PREY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "RDUP"));
    g.players[0].battle.push(on_field(2, "ROTH"));
    g.players[0].hand = vec!["KILL".into()];
    g.players[1].battle.push(on_field(3, "PREY"));
    g.players[1].battle.push(on_field(4, "PREY"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision,
        "playing KILLER deletes both opponents → the deletion reactors raise the picker"
    );
    let d = e.decision().expect("picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            // Two DISTINCT reactors, each triggered twice: 4 raw pendings collapse to 2 rows.
            assert_eq!(
                options.len(),
                2,
                "a twice-triggered [Once Per Turn] reactor must appear once, not per-trigger"
            );
            let mut ids: Vec<(&str, Option<Iid>)> =
                options.iter().map(|o| (o.card.as_str(), o.iid)).collect();
            ids.sort_unstable();
            assert_eq!(ids, vec![("RDUP", Some(1)), ("ROTH", Some(2))]);
        }
        other => panic!("expected ChoosePendingEffect, got {other:?}"),
    }
}

// An effect whose LEADING step is an optional `pick_yesno` (NOT an activation_gate, because a
// mandatory follow-up runs regardless — the ST24-13/14 "you may place …, then gain memory"
// shape). #3 gave the skip's NO the reach to answer a LEADING `pick_yesno` at all;
// Then filed this shape under the picker's MANDATORY section (declining it still
// gains memory), and the round-5 user ruling scoped the skip button to its OWN section — so
// this row keeps its question. `LEAD_OPTIONAL` below is the same mechanism on a row the
// button really does cover.
static LEAD_YESNO: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let mut ops = Vec::new();
                if ctx.pick_yesno_prompt(&GATE)? {
                    ops.push(crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 5,
                    }); // optional
                }
                ops.push(crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }); // mandatory tail
                Ok(crate::OutcomeData::Sequence(ops))
            },
        },
    )],
    ..dgm("LDY4", 4, 4000)
};

/// The same leading-`pick_yesno` mechanism on a FULLY optional effect: declining the head
/// leaves nothing behind, so the row sits in the skippable section and the skip button really
/// does answer it. This is what #3 pinned (revert the `Some(false)` arm of
/// `Ctx::yesno` and this asks a question instead of resolving).
static LEAD_OPTIONAL: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 5,
                    },
                ]))
            },
        },
    )],
    ..dgm("LDO4", 4, 4000)
};

#[test]
fn the_skip_answers_a_leading_pick_yesno_of_a_row_it_covers() {
    // The batch decline reaches semantic optional questions as well as activation gates.
    let reg = Registry::new(vec![&GATED_A, &LEAD_OPTIONAL, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    g.players[0].battle.push(on_field(2, "LDO4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { .. } => {}
        other => panic!("expected ChoosePendingEffect, got {other:?}"),
    }
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(2)),
        StepResult::Idle,
        "the skip must not ask the leading yes/no of a row it covers"
    );
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        3,
        "both rows declined — memory is untouched"
    );
}

#[test]
fn the_skip_declines_optional_head_but_keeps_mandatory_tail() {
    // Declining optional processing preserves the unconditional memory gain.
    let reg = Registry::new(vec![&GATED_A, &LEAD_YESNO, &A_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "GTA4"));
    g.players[0].battle.push(on_field(2, "LDY4"));
    g.players[0].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert_eq!(options.len(), 2);
        }
        other => panic!("expected ChoosePendingEffect, got {other:?}"),
    }
    // Decline both sequences, retaining the necessary order choice.
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision,
        "the picker still asks order"
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        4,
        "the optional head declined; the mandatory +1 still applies"
    );
}
