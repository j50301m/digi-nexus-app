//! §15-7-5: a "by X, Y" gate is offered even when Y is already known to do nothing, and the gate
//! says so.
//!
//! The optional-processing ruling (`docs/rulings/numbers-and-costs.md`, evidence A): "The player may
//! choose to execute the content regardless of whether the post-condition processing can be
//! executed (e.g. trashing a security card even when the opponent has no Digimon)." So the engine
//! keeps asking — and the board after such a run (the cost gone, nothing gained) is
//! indistinguishable from a cost that bought something invisible. The note channel is the only
//! place that difference exists, and the gate's warning is the player-facing half.
//!
//! Pinned here, through the public API only:
//! (a) the gate carries the warning, the cost really is paid, and the §15-7-2 "not executed" line
//!     is NOT emitted (that sentence belongs to a cost that failed);
//! (b) the same card with a candidate for Y carries no warning;
//! (c) a cost that turns a hidden card face up carries no warning either — the probe's
//!     hidden-information rule (§4-7-9) wins over the hint;
//! (d) a cost that cannot be paid keeps the path (the unmet line) and a cost that cannot
//!     be assembled is never offered at all — neither carries the warning;
//! (e) a chain whose MIDDLE step landed bought something, whatever its tail did;
//! (f) a mid-effect yes/no is not the gate, so it never carries the sentence;
//! (g) an OFF-FIELD gate (a `[Hand][Main]`) carries it too — the attribution problem is not solved
//!     by dropping that whole class;
//! (h) a note left by a DIFFERENT off-field run in the same resume does not reach it;
//! (i)/(j) a cost that removes the run's own source still marks the gate that asked — the note's
//!     identity is read where the prompt's is, at the start of the run.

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

static GATE: PromptRef = PromptRef::new(
    "Trash 1 card in your hand to delete 1 of your opponent's Digimon?",
    "手札を1枚破棄して、相手のデジモン1体を消滅させる？",
    "廢棄1張手牌，消滅對方的1隻數碼寶貝？",
    "废弃1张手牌，消灭对方的1只数码宝贝？",
);

static STEP: PromptRef = PromptRef::new(
    "Delete 1 of your opponent's Digimon?",
    "相手のデジモン1体を消滅させる？",
    "消滅對方的1隻數碼寶貝？",
    "消灭对方的1只数码宝贝？",
);

static FREE_GATE: PromptRef = PromptRef::new(
    "Delete that Digimon?",
    "そのデジモンを消滅させる？",
    "消滅那隻數碼寶貝？",
    "消灭那只数码宝贝？",
);

/// The continuation the payer fixtures share: delete the opponent's first Digimon, or — on a
/// board where they have none — nothing at all. The empty case is left to the POST-cost board on
/// purpose (§15-7-5): no candidate pre-check stands between the player and the gate.
fn delete_one_opposing(ctx: &Ctx<'_>) -> crate::CardOutcome {
    let opp = 1 - ctx.controller;
    match ctx.game.battle(opp).next() {
        Some(target) => {
            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid: target.iid() }])
        }
        None => crate::OutcomeData::Nothing,
    }
}

/// `[Main]` "by trashing 1 card in your hand, delete 1 of your opponent's Digimon." The only
/// pre-check is the COST's payability (§15-7-4): an empty hand cannot pay.
static HAND_PAYER: CardDef = CardDef {
    number: "T-HANDPAY",
    name: "Handpaymon",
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
                if ctx.game.own_hand().is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![0],
                    }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same effect with a cost that turns a face-down security card face up (§3-7): paying it
/// makes hidden information public, so the probe must stay silent about the whole candidate.
static FLIP_PAYER: CardDef = CardDef {
    number: "T-FLIPPAY",
    name: "Flippaymon",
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::FlipSecurityFaceUp { player: p }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same effect paying by suspending itself — the cost a `Restriction::Suspend` can bar.
static SUSPEND_PAYER: CardDef = CardDef {
    number: "T-SUSPAY",
    name: "Suspaymon",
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::Suspend { iid: me }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same effect whose cost cannot even be assembled — §15-7-2 reads an empty "by X" as content
/// that was not executed.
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    Vec::new(),
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The EX5-023 shape: "by trashing 1 card in your hand, unsuspend this Digimon. Then, [a second
/// step that finds nothing]." The cost is paid, the MIDDLE step really unsuspends, and only the
/// tail comes up empty — the player got exactly what the cost buys.
static MIDSTEP_PAYER: CardDef = CardDef {
    number: "T-MIDPAY",
    name: "Midpaymon",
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
                if ctx.game.own_hand().is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![0],
                    }],
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::Unsuspend { iid: me }],
                            move |ctx, _| Ok(delete_one_opposing(ctx)),
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A cost whose continuation asks a MID-EFFECT yes/no (`pick_yesno_prompt`, `OptionalStep`): the
/// cost is already spent by the time that question is put, so it is not a "do I pay?" gate.
static MIDSTEP_ASKER: CardDef = CardDef {
    number: "T-MIDASK",
    name: "Midaskmon",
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
                if ctx.game.own_hand().is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![0],
                    }],
                    move |ctx, _| {
                        if !ctx.pick_yesno_prompt(&STEP)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(delete_one_opposing(ctx))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// An OFF-FIELD "by X, Y": a `[Hand][Main]` box (§15-8-4 M7) runs with no acting instance, so its
/// run — and its note — carry `iid: None`. Costs a hand card that is not the activating one.
static HAND_MAIN_PAYER: CardDef = CardDef {
    number: "T-HMPAY",
    name: "Handmainpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let p = ctx.controller;
            if ctx.game.own_hand().len() < 2 {
                return Ok(crate::OutcomeData::Nothing);
            }
            if !ctx.activation_gate(&GATE)? {
                return Ok(crate::OutcomeData::Nothing);
            }
            Ok(crate::OutcomeData::paid_sequence(
                vec![crate::OpData::TrashFromHand {
                    player: p,
                    indices: vec![1],
                }],
                move |ctx, _| Ok(delete_one_opposing(ctx)),
            ))
        },
    })],
    ..CardDef::EMPTY
};

/// An off-field gate with NO cost of its own: it deletes iid 2, and whatever that deletion sets off
/// is somebody else's run.
static HAND_MAIN_DELETER: CardDef = CardDef {
    number: "T-HMDEL",
    name: "Handmaindeletermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            if !ctx.activation_gate(&FREE_GATE)? {
                return Ok(crate::OutcomeData::Nothing);
            }
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(2),
            }]))
        },
    })],
    ..CardDef::EMPTY
};

/// §15-3-4: an INHERITED `[On Deletion]` resolves after its host has left, so it too runs with
/// `iid: None` — the other half of the collision the note's `card` exists to break.
static DYING_PAYER: CardDef = CardDef {
    number: "T-DYING",
    name: "Dyingpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                if ctx.game.own_hand().len() < 2 {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![1],
                    }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// An INHERITED `[Main]` (the G3 ＜CS-cycle＞ surface) whose cost returns its HOST to the hand:
/// "by returning this Digimon to the hand, delete 1 of your opponent's Digimon". The run's display
/// source is the host's TOP card, and paying the cost takes that top card off the field — so the
/// note's identity has to be read before the cost, not after.
static INHERITED_PAYER: CardDef = CardDef {
    number: "T-INHPAY",
    name: "Inheritpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::ReturnToHand { iid: me }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same cost on a PRINTED top-card `[Main]`. Its run site DOES carry a printed-card fallback
/// (a `[Main]` pending names its own card), so this is the case where reading the identity early
/// and reading it late happen to agree — the control for the observer below.
static SELF_BOUNCE_PAYER: CardDef = CardDef {
    number: "T-BOUNCE",
    name: "Bouncepaymon",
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::ReturnToHand { iid: me }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A before-leave observer whose cost removes its own source.
static WATCHER_PAYER: CardDef = CardDef {
    number: "T-WATCH",
    name: "Watchpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::ReturnToHand { iid: me }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// `[Main]` delete iid 2 — the leave the observer above reacts to. No gate of its own, so the
/// observer's gate is the only pause.
static PLAIN_DELETER: CardDef = CardDef {
    number: "T-DELR",
    name: "Deletermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(2),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

fn paid_for_nothing(warnings: &[ChoiceWarning]) -> Vec<&ChoiceWarning> {
    warnings
        .iter()
        .filter(|w| w.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing))
        .collect()
}

fn unmet(events: &[ClientEvent]) -> bool {
    events
        .iter()
        .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
}

/// The §15-7-5 log lines in `events` — the player-facing half of the note.
fn paid_lines(events: &[ClientEvent]) -> Vec<&ClientEvent> {
    events
        .iter()
        .filter(|ev| matches!(ev, ClientEvent::PaidForNothing { .. }))
        .collect()
}

/// Open the gate of `card` on a board built by `setup`, and hand back the engine paused on it.
fn at_the_gate<'r>(reg: &'r Registry, card: &str, setup: impl Fn(&mut Game)) -> Engine<'r> {
    let mut g = game();
    g.players[0].battle.push(inst(1, &[card]));
    setup(&mut g);
    let mut e = Engine::new(g, reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "the effect asks its activation gate"
    );
    assert!(
        matches!(e.decision().map(|d| &d.kind), Some(DecisionKind::YesNo)),
        "the gate is a yes/no"
    );
    e
}

// ───────────────── (a) the gate says what answering yes buys ─────────────────

/// The opponent's board is empty, so the deletion after the cost has nothing to delete. §15-7-5
/// keeps the choice the player's: the gate is offered, the warning says the processing after the
/// condition cannot be executed, and answering yes really trashes the hand card.
#[test]
fn a_gate_whose_benefit_is_already_empty_says_so_and_still_pays() {
    let reg = Registry::new(vec![&HAND_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-HANDPAY", |g| {
        g.players[0].hand.push("T-PLAIN".into());
    });
    let warnings = e.probe_choice_warnings();
    let marks = paid_for_nothing(&warnings);
    assert_eq!(
        marks.len(),
        1,
        "exactly one §15-7-5 mark on the gate: {warnings:?}"
    );
    assert_eq!(marks[0].option, None, "a gate's mark names no option");
    assert_eq!(
        marks[0].card.as_deref(),
        Some("T-HANDPAY"),
        "the mark names the asking card"
    );

    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].hand.is_empty(), "the cost was really paid");
    assert_eq!(c.players[0].trash, vec!["T-PLAIN".to_string()]);
    assert!(
        !unmet(e.events()),
        "the §15-7-2 line belongs to a cost that FAILED; this one was executed in full: {:?}",
        e.events()
    );
    // The board shows the hand card gone and nothing gained; without this line the log would too.
    assert_eq!(
        paid_lines(e.events()),
        vec![&ClientEvent::PaidForNothing {
            source: CardRef {
                iid: Some(1),
                card: Some("T-HANDPAY".into())
            },
            owner: 0,
        }],
        "the §15-7-5 line names the asking card and its controller: {:?}",
        e.events()
    );
}

// ───────────────── (b) the control: a benefit with a candidate ─────────────────

/// The same card, one opposing Digimon on the board. Nothing to warn about — and the deletion
/// lands.
#[test]
fn a_gate_whose_benefit_has_a_candidate_carries_no_mark() {
    let reg = Registry::new(vec![&HAND_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-HANDPAY", |g| {
        g.players[0].hand.push("T-PLAIN".into());
        g.players[1].battle.push(inst(10, &["T-PLAIN"]));
    });
    assert!(
        paid_for_nothing(&e.probe_choice_warnings()).is_empty(),
        "the processing after the condition CAN be executed here"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        e.committed().players[1].battle.is_empty(),
        "the benefit landed"
    );
    assert!(
        paid_lines(e.events()).is_empty(),
        "the cost bought the deletion, so the log must not say it bought nothing: {:?}",
        e.events()
    );
}

/// EX5-023 / BT21-098 / BT25-101 / BT21-012: the cost is paid, a MIDDLE step of the chain really
/// lands, and only the tail finds nothing. The player got what the cost buys, so the gate must say
/// nothing — judging the chain by its terminal outcome alone would tell them the opposite.
#[test]
fn a_chain_whose_middle_step_landed_carries_no_mark() {
    let reg = Registry::new(vec![&MIDSTEP_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-MIDPAY", |g| {
        g.players[0].hand.push("T-PLAIN".into());
        g.players[0].battle[0].suspended = true;
    });
    assert!(
        paid_for_nothing(&e.probe_choice_warnings()).is_empty(),
        "the unsuspend after the cost is exactly what the cost buys"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].hand.is_empty(), "the cost was paid");
    assert!(
        !c.players[0].battle[0].suspended,
        "the middle step really landed"
    );
    assert!(
        e.notes().is_empty(),
        "a chain that bought something records no §15-7-5 note: {:?}",
        e.notes()
    );
}

/// A yes/no asked INSIDE the continuation (`pick_yesno_prompt`, `PickIntent::OptionalStep`) is not
/// a "do I pay?" gate — the cost is already spent when it is put. The sentence would be answering
/// a question the player is no longer being asked, so the probe keys on `MayActivate` rather than
/// on "a YesNo with no option".
#[test]
fn a_mid_effect_yes_no_is_not_a_gate_and_carries_no_mark() {
    let reg = Registry::new(vec![&MIDSTEP_ASKER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-MIDASK", |g| {
        g.players[0].hand.push("T-PLAIN".into());
    });
    // Answering the gate pays the cost; the run then stops on the mid-effect question.
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the mid-effect question");
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert_eq!(
        d.prompt.intent,
        PickIntent::OptionalStep,
        "the cost is already spent, so this is a step, not an activation"
    );
    assert!(
        paid_for_nothing(&e.probe_choice_warnings()).is_empty(),
        "the §15-7-5 sentence belongs to the gate that asked about paying"
    );
}

// ───────────────── (c) a cost that reveals stays unmarked ─────────────────

/// The cost turns a face-down security card face up. Whether the hint appears could then depend on
/// what the flip showed, so the probe suppresses the whole candidate (§4-7-9): the player sees NO
/// hint rather than a hint that leaks. The note is still recorded — it is the warning that is
/// withheld — so answering yes behaves exactly as in (a).
#[test]
fn a_cost_that_turns_a_card_face_up_is_never_hinted_about() {
    let reg = Registry::new(vec![&FLIP_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-FLIPPAY", |g| {
        g.players[0].security.push(SecCard::down("T-PLAIN".into()));
    });
    assert!(
        e.probe_choice_warnings().is_empty(),
        "a candidate whose run reveals a card is suppressed whole"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        e.committed().players[0].security[0].faceup,
        "the cost was really paid"
    );
    assert!(
        e.notes().iter().any(|n| n.iid == Some(1)
            && n.card.as_deref() == Some("T-FLIPPAY")
            && n.kind == NoteKind::PaidForNothing),
        "the fact is recorded; only the player-facing hint is withheld: {:?}",
        e.notes()
    );
}

// ───────────────── (g)/(h) off-field runs: kept, and kept apart ─────────────────

/// An off-field station is NOT sacrificed to the attribution problem: a `[Hand][Main]` "by X, Y"
/// whose Y is empty carries the sentence exactly like an on-field one, even though its run has no
/// acting instance to be identified by.
#[test]
fn an_off_field_gate_still_says_what_paying_buys() {
    let reg = Registry::new(vec![&HAND_MAIN_PAYER, &PLAIN]);
    let mut g = game();
    g.players[0].hand.push("T-HMPAY".into());
    g.players[0].hand.push("T-PLAIN".into());
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the gate");
    assert_eq!(
        d.prompt.source_iid, None,
        "an off-field run has no instance"
    );
    assert_eq!(d.prompt.source.as_deref(), Some("T-HMPAY"));

    let warnings = e.probe_choice_warnings();
    let marks = paid_for_nothing(&warnings);
    assert_eq!(marks.len(), 1, "the off-field gate is marked: {warnings:?}");
    assert_eq!(marks[0].card.as_deref(), Some("T-HMPAY"));

    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].trash,
        vec!["T-PLAIN".to_string()],
        "the cost was really paid"
    );
}

/// The collision the note's `card` exists to break: the asking gate is off-field (`source_iid:
/// None`) and so is the run that leaves the note — a §15-3-4 inherited `[On Deletion]` whose host
/// the gate's own effect just deleted. Matching on the missing instance alone would put "even if
/// the optional processing condition is executed …" on a gate that has no processing condition at
/// all.
#[test]
fn a_note_from_another_off_field_run_does_not_reach_this_gate() {
    let reg = Registry::new(vec![&HAND_MAIN_DELETER, &DYING_PAYER, &PLAIN]);
    let mut g = game();
    g.players[0].hand.push("T-HMDEL".into());
    g.players[0].hand.push("T-PLAIN".into());
    g.players[0].battle.push(inst(2, &["T-DYING", "T-PLAIN"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().expect("the gate").prompt.source_iid,
        None,
        "the asking gate is off-field too — that is the whole collision"
    );
    assert!(
        paid_for_nothing(&e.probe_choice_warnings()).is_empty(),
        "this gate has no cost; the note belongs to the inherited box that paid one"
    );

    // The note really is produced — what is under test is who it is attributed to, not whether it
    // exists. The display names the deleted bearer, not its inherited effect provider.
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let notes = e.notes();
    assert!(
        notes
            .iter()
            .any(|n| n.card.as_deref() == Some("T-PLAIN") && n.kind == NoteKind::PaidForNothing),
        "the inherited [On Deletion] paid and bought nothing: {notes:?}"
    );
    assert!(
        notes.iter().all(|n| n.iid.is_none()),
        "both runs are off-field, so the iid cannot tell them apart: {notes:?}"
    );
}

// ───────── (i)/(j) a cost that removes its own source: identity read at run START ─────────

/// BT23-082's shape ("by returning this Tamer to the hand, play …") on an INHERITED box. The gate
/// names the host's TOP card, and by the time the chain ends that card is in the hand: an identity
/// read at the end would file the note under the digivolution card the box is printed on, and the
/// warning would silently not match the gate that asked for it.
#[test]
fn a_cost_that_bounces_its_own_host_still_marks_the_gate_it_asked_from() {
    let reg = Registry::new(vec![&INHERITED_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-INHPAY", |g| {
        // The box is printed on the digivolution card; "T-PLAIN" is the top card the gate names.
        g.players[0].battle[0] = inst(1, &["T-INHPAY", "T-PLAIN"]);
    });
    assert_eq!(
        e.decision().expect("the gate").prompt.source.as_deref(),
        Some("T-PLAIN"),
        "the gate names the TOP card, not the card its box is printed on"
    );
    let warnings = e.probe_choice_warnings();
    assert_eq!(
        paid_for_nothing(&warnings).len(),
        1,
        "the gate is marked: {warnings:?}"
    );

    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle.is_empty(), "the cost was really paid");
    assert_eq!(
        e.notes()
            .iter()
            .map(|n| n.card.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("T-PLAIN")],
        "filed under the card the gate named"
    );
}

/// The same cost on a printed top-card box, where the run has no printed-card fallback: reading
/// the identity after the cost leaves the note with NO card at all, and a card-less note matches
/// no gate.
#[test]
fn a_cost_that_bounces_the_asking_digimon_still_marks_its_gate() {
    let reg = Registry::new(vec![&SELF_BOUNCE_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-BOUNCE", |_| {});
    let warnings = e.probe_choice_warnings();
    assert_eq!(
        paid_for_nothing(&warnings).len(),
        1,
        "the gate is marked: {warnings:?}"
    );
    assert_eq!(warnings[0].card.as_deref(), Some("T-BOUNCE"));

    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        e.committed().players[0].battle.is_empty(),
        "the cost was really paid"
    );
    assert_eq!(
        e.notes()
            .iter()
            .map(|n| n.card.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("T-BOUNCE")],
        "filed under the card the gate named, not under nothing"
    );
}

/// The class the two readings really disagree on: a run site with NO printed-card fallback (a
/// §15-8-5 leave observer) whose cost returns the observer itself to the hand. Read late, the note
/// has no card at all — and a card-less note matches no gate, so the warning the player was shown
/// nothing about simply never appears.
#[test]
fn a_fallback_less_observer_that_bounces_itself_still_marks_its_gate() {
    let reg = Registry::new(vec![&WATCHER_PAYER, &PLAIN_DELETER, &PLAIN]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-WATCH"]));
    g.players[0].battle.push(inst(2, &["T-PLAIN"]));
    g.players[0].battle.push(inst(3, &["T-DELR"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 3 }),
        StepResult::AwaitDecision,
        "the observer's gate opens inside the would-leave window"
    );
    let d = e.decision().expect("the gate");
    assert_eq!(d.prompt.source_iid, Some(1));
    assert_eq!(d.prompt.source.as_deref(), Some("T-WATCH"));

    let warnings = e.probe_choice_warnings();
    assert_eq!(
        paid_for_nothing(&warnings).len(),
        1,
        "the observer's gate is marked: {warnings:?}"
    );

    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-WATCH".to_string()),
        "the cost was really paid"
    );
    assert!(
        e.notes()
            .iter()
            .any(|n| n.card.as_deref() == Some("T-WATCH")),
        "filed under the card the gate named, not under nothing: {:?}",
        e.notes()
    );
}

// ───────────────── (d) an unpayable cost keeps the path ─────────────────

/// A `Restriction::Suspend` bars the cost, so §15-7-2 ends the effect: the unmet line, no mark.
/// The two sentences must not be confused — "you paid and got nothing" and "you did not pay" are
/// opposite facts.
#[test]
fn a_barred_cost_reports_unmet_and_carries_no_mark() {
    let reg = Registry::new(vec![&SUSPEND_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-SUSPAY", |g| {
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
    });
    assert!(
        paid_for_nothing(&e.probe_choice_warnings()).is_empty(),
        "the cost cannot go through, so nothing was paid for nothing"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        !e.committed().players[0].battle[0].suspended,
        "the prohibited suspend did not happen"
    );
    assert!(unmet(e.events()), "the §15-7-2 line: {:?}", e.events());
    assert!(
        paid_lines(e.events()).is_empty(),
        "\"you did not pay\" and \"you paid for nothing\" are opposite facts, never both: {:?}",
        e.events()
    );
    assert!(
        e.notes().is_empty(),
        "an unpaid cost leaves no §15-7-5 note: {:?}",
        e.notes()
    );
}

/// A cost that cannot even be ASSEMBLED (an empty "by X" batch) is a run where even a yes does
/// nothing at all, so `run_effect`'s viability probe pre-answers the gate NO and the player is
/// never asked — the long-standing behaviour, and the right one: §15-7-5 offers the choice of
/// PAYING, and here there is nothing to pay. No note either.
#[test]
fn an_unassemblable_cost_is_never_even_offered_and_leaves_no_mark() {
    let reg = Registry::new(vec![&EMPTY_PAYER, &PLAIN]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-EMPTYPAY"]));
    assert!(
        crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 1 }),
        "the box is activatable — what follows is about the GATE, not about legality"
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "a provably dead run never asks its gate"
    );
    assert!(
        e.notes().is_empty(),
        "nothing was paid, so nothing was paid for nothing: {:?}",
        e.notes()
    );
}

// ───────────────── (k) the §15-4-3 picker's rows say it too ─────────────────
//
// The gate above is only reachable once a row has been clicked. When two effects trigger at once
// the player picks the ORDER first, and clicking a row IS its activation (the gate is pre-answered
// yes) — so the row itself has to carry what its click buys, or the sentence arrives after the
// decision it was meant to inform.

/// `[When a Tamer is played]` "by trashing 1 card in your hand, delete 1 of your opponent's
/// Digimon" — the picker row §15-7-5 has something to say about.
static PICKER_PAYER: CardDef = CardDef {
    number: "T-PKPAY",
    name: "Pickerpaymon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                if ctx.game.own_hand().is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![0],
                    }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same row paying by turning a face-down security card face up (§3-7).
static PICKER_FLIP_PAYER: CardDef = CardDef {
    number: "T-PKFLIP",
    name: "Pickerflipmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::FlipSecurityFaceUp { player: p }],
                    move |ctx, _| Ok(delete_one_opposing(ctx)),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A row that opens with a plain `Then` and hides a "by X, Y" INSIDE its continuation. Clicking it
/// buys the first step whatever the nested cost does, so the row is not a cost gate and the picker
/// says nothing about it (the same line drawn at the gate: a nested cost is asked with
/// `pick_yesno_prompt`, mid-effect, and is not what the click decides).
static PICKER_NESTED_PAYER: CardDef = CardDef {
    number: "T-PKNEST",
    name: "Pickernestmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenTamerPlayed,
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Suspend { iid: me }],
                    move |ctx, _| {
                        if ctx.game.own_hand().is_empty() {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: p,
                                indices: vec![0],
                            }],
                            move |ctx, _| Ok(delete_one_opposing(ctx)),
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The second row every picker below needs: it always does something, so it is the control that
/// gives an unmarked row its meaning.
static PICKER_LIVE: CardDef = CardDef {
    number: "T-PKLIVE",
    name: "Pickerlivemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: me.clone(),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static PICKER_TAMER: CardDef = CardDef {
    number: "T-PKTMR",
    name: "Pickertamermon",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

static PICKER_REQUIRED_EMPTY: CardDef = CardDef {
    number: "T-PKEMPTY",
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Sequence(vec![])),
        },
    )],
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

#[test]
fn a_mandatory_empty_activation_keeps_its_picker_row() {
    let reg = Registry::new(vec![
        &PICKER_REQUIRED_EMPTY,
        &PICKER_LIVE,
        &PICKER_TAMER,
        &PLAIN,
    ]);
    let e = at_the_picker(&reg, PICKER_REQUIRED_EMPTY.number, |_| {});
    let row = rows(&e, PICKER_REQUIRED_EMPTY.number);
    let prompt = &e.decision().unwrap().prompt;
    assert_eq!(
        reason_at(&prompt.warnings, row),
        Some(NoEffectReason::ResolvesToNothing)
    );
    assert!(
        !prompt
            .pending_skip
            .as_ref()
            .unwrap()
            .ineffective_options
            .contains(&row)
    );
}

#[test]
fn cherubimon_can_decline_sacrificing_itself_for_no_benefit() {
    let reg = crate::card_registry();
    let mut g = game();
    g.players[0].hand = vec!["BT26-078".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let decision = e.decision().unwrap();
    assert!(
        matches!(decision.kind, DecisionKind::Optional { ref selection }
        if **selection == DecisionKind::Confirm)
    );
    assert_eq!(paid_for_nothing(&e.probe_choice_warnings()).len(), 1);
    e.answer_choice(Answer::Optional(None));
    assert!(
        e.game().players[0]
            .battle
            .iter()
            .any(|card| card.stack_top().is_some_and(|top| top == "BT26-078"))
    );
    assert!(e.game().players[0].trash.is_empty());
}

/// Two reactors on the field and a Tamer in hand: playing it triggers both, and §15-4-3 asks which
/// resolves first. Hand index 1 is the spare card the "by X" costs.
fn picker_board(row_card: &str) -> Game {
    let mut g = game();
    g.players[0].battle.push(inst(1, &[row_card]));
    g.players[0].battle.push(inst(2, &["T-PKLIVE"]));
    g.players[0].hand = vec!["T-PKTMR".into(), "T-PLAIN".into()];
    g
}

/// Raise the picker and hand back the engine paused on it.
fn at_the_picker<'r>(reg: &'r Registry, row_card: &str, setup: impl Fn(&mut Game)) -> Engine<'r> {
    let mut g = picker_board(row_card);
    setup(&mut g);
    let mut e = Engine::new(g, reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision,
        "both reactors trigger, so §15-4-3 asks for the order"
    );
    e
}

fn reason_at(warnings: &[ChoiceWarning], i: usize) -> Option<NoEffectReason> {
    warnings.iter().find_map(|w| match w.kind {
        WarningKind::NoEffect(r) if w.option == Some(i) => Some(r),
        _ => None,
    })
}

/// The index of the row showing `card`, and the assertion that the other row exists.
fn rows(e: &Engine<'_>, card: &str) -> usize {
    let d = e.decision().expect("the §15-4-3 picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert_eq!(options.len(), 2, "two rows: {options:?}");
            options
                .iter()
                .position(|o| o.card == card)
                .unwrap_or_else(|| panic!("no row for {card}: {options:?}"))
        }
        other => panic!("expected the §15-4-3 picker, got {other:?}"),
    }
}

/// The opponent has no Digimon, so clicking the payer's row pays the hand card for nothing. The
/// row says so BEFORE the click — the click is the activation (§15-4-3: its gate is pre-answered
/// yes), so a sentence shown at the gate afterwards would arrive too late to be a choice.
#[test]
fn a_picker_row_that_would_pay_for_nothing_says_so_on_the_row() {
    let reg = Registry::new(vec![&PICKER_PAYER, &PICKER_LIVE, &PICKER_TAMER, &PLAIN]);
    let mut e = at_the_picker(&reg, "T-PKPAY", |_| {});
    let pay = rows(&e, "T-PKPAY");
    let live = 1 - pay;
    let w = &e.decision().expect("the picker").prompt.warnings;
    assert_eq!(
        reason_at(w, pay),
        Some(NoEffectReason::PaidForNothing),
        "the paying row carries the §15-7-5 sentence: {w:?}"
    );
    assert_eq!(reason_at(w, live), None, "the other row buys something");

    assert_eq!(
        e.decision()
            .unwrap()
            .prompt
            .pending_skip
            .as_ref()
            .unwrap()
            .ineffective_options,
        vec![pay]
    );

    // And the row really does what it said: clicking it pays, and nothing is deleted.
    assert_eq!(
        e.answer_choice(Answer::Number(pay as i32)),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].hand, Vec::<String>::new(), "the cost was paid");
    assert_eq!(c.players[0].trash, vec!["T-PLAIN".to_string()]);
}

/// The same board with a target for Y: the cost buys the deletion, and the row is unmarked. The
/// control that keeps the test above from passing on a mark the engine hands to every paying row.
#[test]
fn a_picker_row_whose_benefit_has_a_target_is_unmarked() {
    let reg = Registry::new(vec![&PICKER_PAYER, &PICKER_LIVE, &PICKER_TAMER, &PLAIN]);
    let e = at_the_picker(&reg, "T-PKPAY", |g| {
        g.players[1].battle.push(inst(3, &["T-PLAIN"]));
    });
    let pay = rows(&e, "T-PKPAY");
    let w = &e.decision().expect("the picker").prompt.warnings;
    assert_eq!(reason_at(w, pay), None, "the cost buys a deletion: {w:?}");
    assert_eq!(reason_at(w, 1 - pay), None);
}

/// §4-7-9: the cost turns a face-down security card face up, so the row says NOTHING — whether the
/// mark appeared would itself report what is face down. The board is otherwise exactly the marked
/// one above.
#[test]
fn a_picker_row_whose_cost_reveals_is_never_marked() {
    let reg = Registry::new(vec![
        &PICKER_FLIP_PAYER,
        &PICKER_LIVE,
        &PICKER_TAMER,
        &PLAIN,
    ]);
    let e = at_the_picker(&reg, "T-PKFLIP", |g| {
        g.players[0].security.push(SecCard::down("T-PLAIN".into()));
    });
    let flip = rows(&e, "T-PKFLIP");
    let w = &e.decision().expect("the picker").prompt.warnings;
    assert_eq!(
        reason_at(w, flip),
        None,
        "a row whose cost reveals is suppressed whole: {w:?}"
    );
}

/// A row is probed for §15-7-5 only when its OWN first batch is the cost. This one opens with a
/// plain step and pays inside its continuation: clicking it buys that first step, so the row is
/// unmarked — and the deeper dry-run is never run for it.
#[test]
fn a_row_whose_cost_is_nested_is_not_probed_for_it() {
    let reg = Registry::new(vec![
        &PICKER_NESTED_PAYER,
        &PICKER_LIVE,
        &PICKER_TAMER,
        &PLAIN,
    ]);
    let e = at_the_picker(&reg, "T-PKNEST", |_| {});
    let nested = rows(&e, "T-PKNEST");
    let w = &e.decision().expect("the picker").prompt.warnings;
    assert_eq!(
        reason_at(w, nested),
        None,
        "the click decides the first step, not the nested cost: {w:?}"
    );
    assert_eq!(reason_at(w, 1 - nested), None);
}

// ───────── the deep probe is a dry-run of a CLICK: the row leaves the queue first ─────────

/// A MANDATORY "by trashing 1 card in your hand, delete the other reactor's Digimon" whose benefit
/// also forces this Digimon to attack. The §11-2 declaration settles in the middle of the run —
/// i.e. the run drains the pending queue while the picker's dry-run is inside it.
static PICKER_ATTACK_PAYER: CardDef = CardDef {
    number: "T-PKATK",
    name: "Pickerattackmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenTamerPlayed,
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
                if ctx.game.own_hand().is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: p,
                        indices: vec![0],
                    }],
                    move |_ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete {
                                iid: _ctx.game.test_reference(2),
                            },
                            crate::OpData::ForceAttack {
                                attacker: me.clone(),
                                end_of_turn: false,
                                suspend: true,
                                digimon_only: true,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// Clicking the payer's row deletes a Digimon and declares an attack, so the row carries no
/// §15-7-5 mark. The dry-run behind that mark resolves the row on a throwaway board, and the
/// attack it declares SETTLES mid-run — a pending drain. With the row still queued there, that
/// drain resolves it a SECOND time: the second resolution pays another hand card, finds its target
/// already deleted and files the §15-7-5 note, which the picker then reads as this row's. So the
/// probe dequeues its row exactly where the click does.
#[test]
fn a_probed_row_leaves_the_queue_before_its_dry_run() {
    let reg = Registry::new(vec![
        &PICKER_ATTACK_PAYER,
        &PICKER_LIVE,
        &PICKER_TAMER,
        &PLAIN,
    ]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["T-PKATK"]));
    g.players[0].battle.push(inst(2, &["T-PKLIVE"]));
    g.players[0].hand = vec!["T-PKTMR".into(), "T-PLAIN".into(), "T-PLAIN".into()];
    let mut target = inst(10, &["T-PLAIN"]);
    target.suspended = true; // §11-2-7-1: a Digimon attack needs a suspended target
    g.players[1].battle.push(target);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision,
        "both reactors trigger, so §15-4-3 asks for the order"
    );
    let pay = rows(&e, "T-PKATK");
    let w = &e.decision().expect("the picker").prompt.warnings;
    assert_eq!(
        reason_at(w, pay),
        None,
        "clicking this row deletes a Digimon and declares an attack: {w:?}"
    );

    // What the row really does when clicked — one hand card, one deletion. The second payment the
    // stale queue entry made existed only on the probe's board.
    assert_eq!(
        e.answer_choice(Answer::Number(pay as i32)),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().all(|i| i.iid != 2),
        "the row's deletion landed"
    );
    assert_eq!(
        c.players[0].hand,
        vec!["T-PLAIN".to_string()],
        "the cost was paid once"
    );
}

// Synthetic shapes isolate question attribution without depending on a card-pool coincidence.
static NESTED_QUESTION_PAYER: CardDef = CardDef {
    number: "T-NESTED-PAY",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&FREE_GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let me = ctx.self_iid.clone().unwrap();
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Suspend { iid: me }],
                    move |ctx, _| {
                        if !ctx.pick_yesno_prompt(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            }],
                            |ctx, _| Ok(delete_one_opposing(ctx)),
                        ))
                    },
                ))
            },
        },
    )],
    name: "Test payer",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    ..CardDef::EMPTY
};

#[test]
fn a_nested_payment_question_gets_its_own_hint_and_restores_it() {
    let reg = Registry::new(vec![&NESTED_QUESTION_PAYER, &PLAIN]);
    for has_target in [false, true] {
        let mut e = at_the_gate(&reg, "T-NESTED-PAY", |g| {
            g.players[0].hand.push("T-PLAIN".into());
            if has_target {
                g.players[1].battle.push(inst(9, &["T-PLAIN"]));
            }
        });
        assert!(paid_for_nothing(&e.probe_choice_warnings()).is_empty());
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::OptionalStep
        );
        assert_eq!(
            paid_for_nothing(&e.probe_choice_warnings()).len(),
            usize::from(!has_target)
        );
        let saved = serde_json::to_string(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
        assert_eq!(e.probe_choice_warnings(), restored.probe_choice_warnings());
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(paid_lines(e.events()).len(), usize::from(!has_target));
    }
}

static SELF_LEAVE_PAYER: CardDef = CardDef {
    number: "T-SELF-LEAVE-PAY",
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&FREE_GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.self_iid.clone().unwrap(),
                    }]))
                },
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        }],
                        |_, _| Ok(crate::OutcomeData::Nothing),
                    ))
                },
            },
        ),
    ],
    name: "Test payer",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    ..CardDef::EMPTY
};

#[test]
fn a_same_card_causal_child_cannot_label_its_parent_question() {
    let reg = Registry::new(vec![&SELF_LEAVE_PAYER, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-SELF-LEAVE-PAY", |g| {
        g.players[0].hand.push("T-PLAIN".into());
    });
    assert!(paid_for_nothing(&e.probe_choice_warnings()).is_empty());
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(e.committed().players[0].battle.is_empty());
    assert!(e.committed().players[0].hand.is_empty());
    assert_eq!(
        paid_lines(e.events()).len(),
        1,
        "the child's real result remains logged"
    );
}

static TWO_PAYMENTS: CardDef = CardDef {
    number: "T-TWO-PAY",
    name: "Two payments",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let player = ctx.controller;
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player,
                        indices: vec![0],
                    }],
                    move |ctx, _| {
                        if ctx.game.hand_len(player) == 2 {
                            return Ok(crate::OutcomeData::paid_sequence(
                                vec![crate::OpData::TrashFromHand {
                                    player,
                                    indices: vec![0],
                                }],
                                |_, _| Ok(crate::OutcomeData::Nothing),
                            ));
                        }
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::GainMemory { player, delta: 1 }],
                            move |ctx, _| {
                                // A public board fact selects either one question or two independent costs.
                                if ctx.game.battle(1 - player).next().is_some()
                                    && !ctx.pick_yesno_prompt(&GATE)?
                                {
                                    return Ok(crate::OutcomeData::Nothing);
                                }
                                Ok(crate::OutcomeData::paid_sequence(
                                    vec![crate::OpData::TrashFromHand {
                                        player,
                                        indices: vec![0],
                                    }],
                                    |_, _| Ok(crate::OutcomeData::Nothing),
                                ))
                            },
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn two_payments_keep_partial_success_but_a_new_question_has_its_own_result() {
    let reg = Registry::new(vec![&TWO_PAYMENTS, &PLAIN]);
    for separate in [false, true] {
        let mut e = at_the_gate(&reg, "T-TWO-PAY", |g| {
            g.players[0].hand = vec!["T-PLAIN".into(); 2];
            if separate {
                g.players[1].battle.push(inst(9, &["T-PLAIN"]));
            }
        });
        assert!(paid_for_nothing(&e.probe_choice_warnings()).is_empty());
        let next = e.answer_choice(Answer::Bool(true));
        if separate {
            assert_eq!(next, StepResult::AwaitDecision);
            assert_eq!(paid_for_nothing(&e.probe_choice_warnings()).len(), 1);
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        } else {
            assert_eq!(next, StepResult::Idle);
        }
        assert_eq!(paid_lines(e.events()).len(), usize::from(separate));
        assert_eq!(e.committed().memory, 7);
        assert!(e.committed().players[0].hand.is_empty());
    }
}

#[test]
fn two_costs_for_one_answer_do_not_count_as_a_benefit() {
    let reg = Registry::new(vec![&TWO_PAYMENTS, &PLAIN]);
    let mut e = at_the_gate(&reg, "T-TWO-PAY", |g| {
        g.players[0].hand = vec!["T-PLAIN".into(); 3];
    });
    assert_eq!(paid_for_nothing(&e.probe_choice_warnings()).len(), 1);
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(e.committed().players[0].hand.len(), 1);
    assert_eq!(e.committed().memory, 6);
    assert_eq!(paid_lines(e.events()).len(), 1);
}

#[test]
fn a_would_leave_payment_judges_its_terminal_batch() {
    static PAY_GATE: PromptRef = PromptRef::new(
        "Trash 1 hand card to suspend the opposing Digimon?",
        "手札を1枚破棄して、相手のデジモンをレストさせる？",
        "廢除 1 張手牌，使對方數碼寶貝休息？",
        "丢弃 1 张手牌，使对方数码宝贝休息？",
    );
    static PAYER: CardDef = CardDef {
        number: "T-LEAVE-TERMINAL-PAY",
        name: "Leave terminal payer",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        effects: &[
            Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            ),
            Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&PAY_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(9),
                                }]))
                            },
                        ))
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&PAYER, &PLAIN]);
    for already_suspended in [false, true] {
        let mut e = at_the_gate(&reg, PAYER.number, |g| {
            g.players[0].hand.push("T-PLAIN".into());
            let mut target = inst(9, &["T-PLAIN"]);
            target.suspended = already_suspended;
            g.players[1].battle.push(target);
        });
        assert_eq!(
            e.decision()
                .unwrap()
                .prompt
                .label
                .as_ref()
                .map(|p| p.en.as_ref()),
            Some(PAY_GATE.en.as_ref())
        );
        assert_eq!(
            paid_for_nothing(&e.probe_choice_warnings()).len(),
            usize::from(already_suspended)
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(e.committed().players[0].hand.is_empty());
        assert!(e.committed().players[0].battle.is_empty());
        assert!(e.committed().players[1].battle[0].suspended);
        assert!(!unmet(e.events()));
        assert_eq!(paid_lines(e.events()).len(), usize::from(already_suspended));
    }
}

fn poll_sequence_payment(ctx: &ActivationCtx<'_>) -> RunResult {
    if !ctx.activation_gate(&FREE_GATE)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::paid_sequence(
        vec![crate::OpData::Suspend {
            iid: ctx.self_iid.clone().unwrap(),
        }],
        |ctx, _| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                iid: ctx.game.test_reference(9),
            }]))
        },
    ))
}

static POLL_SEQUENCE_PAYER: CardDef = CardDef {
    number: "T-POLL-SEQUENCE-PAY",
    name: "Poll payer",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    effects: &[
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| poll_sequence_payment(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| poll_sequence_payment(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

fn assert_poll_terminal_sequence_result(digivolve: bool) {
    static INTO: CardDef = CardDef {
        number: "T-POLL-INTO",
        name: "Poll target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&POLL_SEQUENCE_PAYER, &INTO, &PLAIN]);
    for already_suspended in [false, true] {
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-POLL-SEQUENCE-PAY"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].hand.push("T-POLL-INTO".into());
        let mut target = inst(9, &["T-PLAIN"]);
        target.suspended = already_suspended;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        let action = if digivolve {
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }
        } else {
            Action::PlayFromHand { player: 0, idx: 0 }
        };
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert_eq!(
            paid_for_nothing(&e.probe_choice_warnings()).len(),
            usize::from(already_suspended),
            "digivolve={digivolve}, already_suspended={already_suspended}"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(e.committed().players[0].battle[0].suspended, "cost paid");
        assert!(
            e.committed().players[1].battle[0].suspended,
            "terminal op applied"
        );
        assert_eq!(paid_lines(e.events()).len(), usize::from(already_suspended));
        assert_eq!(e.committed().memory, if digivolve { 4 } else { 2 });
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "T-POLL-INTO"))
        );
    }
}

#[test]
fn play_poll_judges_the_terminal_sequence_result() {
    assert_poll_terminal_sequence_result(false);
}

#[test]
fn digivolve_poll_judges_the_terminal_sequence_result() {
    assert_poll_terminal_sequence_result(true);
}

#[test]
fn a_pending_row_does_not_inherit_its_same_card_child_payment_failure() {
    static PARENT: CardDef = CardDef {
        number: "T-PENDING-CHILD-PAY",
        name: "Pending parent",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        effects: &[
            Effect::new(
                When::WhenTamerPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&FREE_GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        let me = ctx.self_iid.clone().unwrap();
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::Suspend { iid: me.clone() }],
                            move |_, _| {
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: me,
                                }]))
                            },
                        ))
                    },
                },
            ),
            Effect::new(
                When::WouldLeaveSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            }],
                            |_, _| Ok(crate::OutcomeData::Nothing),
                        ))
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&PARENT, &PICKER_LIVE, &PICKER_TAMER, &PLAIN]);
    let mut e = at_the_picker(&reg, "T-PENDING-CHILD-PAY", |_| {});
    let parent = rows(&e, "T-PENDING-CHILD-PAY");
    assert_eq!(
        reason_at(&e.decision().unwrap().prompt.warnings, parent),
        None
    );
    assert_eq!(
        e.answer_choice(Answer::Number(parent as i32)),
        StepResult::Idle
    );
    assert!(e.committed().players[0].battle.iter().all(|i| i.iid != 1));
    assert!(e.committed().players[0].hand.is_empty());
    assert_eq!(
        paid_lines(e.events()).len(),
        1,
        "only the child paid for nothing"
    );
}
