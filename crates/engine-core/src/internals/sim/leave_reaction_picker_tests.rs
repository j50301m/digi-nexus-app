//! The unified §15-8-5-4 reaction menu:
//! * ≥2 activatable reactions to ONE leave event raise ONE `ChooseReaction` menu
//!   (keyword + card-effect candidates side by side, today's poll order);
//! * picking one activates it with its gate pre-answered (other candidates uncharged);
//! * a picked reaction that doesn't resolve the cause is excluded from the re-raised
//!   menu (`fired`), while a NEW cause (the §17 DpZero re-check) re-offers everything;
//! * "activate none" lets the event proceed; a single candidate keeps the old
//!   single-gate flow (no menu); a pure prevent under DpZero is marked as one the next rule
//!   check undoes (carries that mark as a `ChoiceWarning`, not a `futile` field).

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    }
}

fn inst(iid: Iid, cards: &[&str], buffs: Vec<Buff>) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs,
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

static GATE: PromptRef = PromptRef::new("activate?", "activate?", "activate?", "activate?");

/// A vanilla under-card / filler play.
static UND: CardDef = dgm("T-UND", 3, 2000);

/// The leaver: ＜Fragment≪1≫＞ carrier (the ACE shape that motivated the spec).
static FRAG: CardDef = CardDef {
    properties: &[Property::Fragment { count: 1 }],
    ..dgm("T-FRAG", 4, 3000)
};

/// A board `When::WouldLeaveBoard` rescuer (the Kapurimon-style jogress stand-in): a
/// gated prevent whose cost draws 1 — the draw is the "this responder actually ran" canary.
static RESQ: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeaveBoard { .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    replace: crate::ReplaceData::PreventLeaves {
                        targets: match &ctx.event {
                            crate::LiveEvent::WouldLeaveBoard { members } => {
                                members.iter().map(|m| m.iid.clone()).collect()
                            }
                            _ => vec![],
                        },
                    },
                }))
            },
        },
    )],
    ..dgm("T-RSQ", 4, 4000)
};

/// A leaver carrying ＜Fragment≪1≫＞ AND its own `When::WouldLeave` OPS-arm box (the
/// EX10-052 shape: runs board ops, the leave still proceeds). Not `[Once Per Turn]`, so
/// only the §15-8-5-4 `fired` exclusion can stop it from re-offering on the SAME cause.
/// Fragment serves the menu's KEYWORD arm (left unpicked); the `WouldLeave` ops box
/// serves the EFFECT arm whose pick fires without resolving — the `fired` probe.
static OPSY: CardDef = CardDef {
    properties: &[Property::Fragment { count: 1 }],
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeave { .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-OPS", 4, 3000)
};

/// The opponent's removal: `[On Play]` delete the fixed instance 20.
static KILL: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(20),
                }]))
            },
        },
    )],
    ..dgm("T-KIL", 3, 2000)
};

/// Triage-1 victim: an OPTIONAL gated `WouldBeDeleted` prevent (effect 0, draw-1 cost
/// canary) PLUS a MANDATORY gate-less `WouldBeDeleted` replacement (effect 1 — §15-8-5
/// gives no way to skip it, so the menu's decline must still fire it).
static MANDY: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldBeDeleted { .. } = ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }],
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                },
            },
        ),
        Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // Gate-less mandatory body: never asks, always replaces.
                run: |_| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![],
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                },
            },
        ),
    ],
    ..dgm("T-MDY", 4, 3000)
};

/// A ＜Guard＞ carrier (the §16 sacrifice-another protector, opponent-effect leaves).
static GRD: CardDef = CardDef {
    properties: &[Property::Guard],
    ..dgm("T-GRD", 4, 4000)
};

/// A ＜Decoy (Red)＞ carrier — its colour spec matches the red T-FRAG victim.
static DCY: CardDef = CardDef {
    properties: &[Property::Decoy {
        colors: &[Color::Red],
        traits: &[],
    }],
    ..dgm("T-DCY", 4, 4000)
};

/// A BLUE victim, for the ＜Decoy (Red)＞ colour question. `dgm` mints red cards, so
/// this one is spelled out.
static BLUEV: CardDef = CardDef {
    number: "T-BLUEV",
    name: "T-BLUEV",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

/// Tactimon-style `WouldTrashDigivolution` redirect (the BT10-084 `Outcome` shape):
/// gate, then `Prevent` whose cost reproduces the Bottom trash on THIS card's own stack.
/// Fixture-scoped to the fixed victim iid 20 so the picked responder's own redirected
/// trash can't chain a second redirect poll onto the other responder.
const fn redirector(number: &'static str) -> CardDef {
    CardDef {
        effects: &const {
            [Effect::new(
                When::WouldTrashDigivolution,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::WouldTrashDigivolution {
                            ref targets,
                            shape: TrashDigivolutionShape::Bottom(n),
                        } = ctx.event
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if !targets.contains(&ctx.game.test_reference(20)) {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if !ctx.activation_gate(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::TrashBottomDigivolution {
                                iid: me,
                                count: n,
                            }],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )]
        },
        ..dgm(number, 4, 4000)
    }
}
static RD1: CardDef = redirector("T-RD1");
static RD2: CardDef = redirector("T-RD2");

/// The opponent's digivolution-trash: `[On Play]` trash the bottom under-card of iid 20.
static TRS: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashBottomDigivolution {
                        iid: ctx.game.test_reference(20),
                        count: Declared::Fixed(1),
                    },
                ]))
            },
        },
    )],
    ..dgm("T-TRS", 3, 2000)
};

/// Triage-5 victim: its OWN gated `When::WouldLeave` prevent — cost draws 2, a canary
/// distinct from RESQ's draw 1, so the final hand size names which responder ran.
static SLF: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeave { .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("T-SLF", 4, 3000)
};

/// The opponent's bounce: `[On Play]` return the fixed instance 20 to its owner's hand.
static BNC: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(20),
                    },
                ]))
            },
        },
    )],
    ..dgm("T-BNC", 3, 2000)
};

fn reg() -> Registry {
    Registry::new(vec![
        &UND, &FRAG, &RESQ, &OPSY, &KILL, &MANDY, &GRD, &DCY, &RD1, &RD2, &TRS, &SLF, &BNC, &BLUEV,
    ])
}

/// p0 mid-Main about to play `hand`; p1 defends `p1_battle` with a 2-card deck.
fn game(hand: Vec<CardId>, p1_battle: Vec<Instance>) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = (hand).into_iter().map(Into::into).collect();
    g.players[1].battle = p1_battle;
    g.players[1].deck = vec!["T-UND".into(), "T-UND".into()];
    g
}

// ≥2 activatable reactions (＜Fragment＞ + the board rescuer) to one effect deletion ⇒
// ONE ChooseReaction menu for the leaver's controller, in today's poll order (keyword
// before board). Revert the menu (always-serial) → a bare Fragment YesNo pops → fails.
#[test]
fn two_candidates_raise_one_menu() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-RSQ"], vec![]),
            ],
        ),
        &r,
    );
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::AwaitDecision);
    let d = e.decision().expect("decision");
    assert_eq!(d.chooser, 1, "the leaver's controller picks");
    match d.kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(
                options[0].label,
                ReactionLabel::Keyword("Fragment".to_string())
            );
            assert!(matches!(options[1].label, ReactionLabel::Effect(_)));
            assert_eq!(options[1].card, "T-RSQ");
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    // Moved the mark off the option and into the shared warning list; an Effect
    // deletion is never one the §17 check undoes, so the menu carries no mark at all.
    assert!(
        d.prompt.warnings.is_empty(),
        "an Effect deletion's prevent is not undone by the next rule check"
    );
}

// Picking the board rescuer resolves the leave WITHOUT charging ＜Fragment＞: the
// digivolution card stays, the rescuer's cost (draw 1) ran, the Digimon survives.
#[test]
fn picking_board_rescuer_spares_fragment() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-RSQ"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    // The other immediate remains pending even after prevention.
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    let c = e.committed();
    let leaver = c.players[1].battle.iter().find(|i| i.iid == 20);
    assert_eq!(
        leaver.map(|i| i.stack().len()),
        Some(2),
        "survived with the digivolution card intact — Fragment was NOT charged"
    );
    assert_eq!(c.players[1].hand.len(), 1, "the rescuer's draw cost ran");
    assert_eq!(c.players[1].deck.len(), 1);
}

// Picking ＜Fragment＞ prevents (the single qualifying under-card is a forced pick — no
// extra question after the menu click) and the rescuer is untouched (no draw).
#[test]
fn picking_fragment_prevents_without_second_confirmation() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-RSQ"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    // The other immediate remains pending even after prevention.
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    let c = e.committed();
    let leaver = c.players[1].battle.iter().find(|i| i.iid == 20);
    assert_eq!(
        leaver.map(|i| i.stack().len()),
        Some(1),
        "survived as a bare top — the Fragment cost trashed the under-card"
    );
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-UND".to_string())
    );
    assert_eq!(
        c.players[1].hand.len(),
        0,
        "the rescuer never ran (no draw)"
    );
}

// "Activate none" lets the deletion proceed — and the declined rescuer's gate is
// pre-answered NO (no stray YesNo popup after the menu).
#[test]
fn decline_all_lets_the_deletion_proceed() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-RSQ"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 20),
        "declining every reaction deletes the Digimon"
    );
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-FRAG".to_string())
    );
    assert_eq!(
        c.players[1].hand.len(),
        0,
        "the declined rescuer never drew"
    );
}

// A single live candidate keeps today's flow: the keyword's OWN yes/no gate, no menu.
#[test]
fn single_candidate_keeps_the_direct_gate() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![inst(20, &["T-UND", "T-FRAG"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert!(
        matches!(
            d.kind,
            DecisionKind::ChooseCards {
                min: 1,
                max: 1,
                allow_none: true,
                ..
            }
        ),
        "one candidate ⇒ its own gate, not a menu (got {:?})",
        d.kind
    );
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 20));
}

/// The DpZero board: the ＜Fragment＞ carrier debuffed to 0 DP (3 face-up digivolution
/// cards, so Fragment stays payable across re-checks) + the board rescuer.
fn dpzero_game() -> Game {
    let mut g = game(
        vec!["T-UND".into(), "T-UND".into()],
        vec![
            inst(
                20,
                &["T-UND", "T-UND", "T-UND", "T-FRAG"],
                vec![Buff::rule(
                    BuffKind::Dp(-3000),
                    crate::DurationData::Permanent,
                )],
            ),
            inst(21, &["T-RSQ"], vec![]),
        ],
    );
    g.memory = 8;
    g
}

// Under a DpZero deletion the pure ＜Fragment＞ prevent is marked as one the next rule check
// undoes (DP stays 0 — the §17 re-check deletes again); the board rescuer is not (it replaces
// the outcome). Revert the futile computation → option 0 carries no warning → fails.
//
// Changed only WHERE the mark rides: a `futile: bool` on each `ReactionOption` became
// a `NoEffect(UndoneImmediately)` entry in `prompt.warnings` keyed by option index, so a player
// meets ONE kind of "this accomplishes nothing" marker wherever it comes from. What the engine
// detects, and for which option, is unchanged.
#[test]
fn futile_marks_pure_prevents_under_dpzero() {
    let r = reg();
    let mut e = Engine::new(dpzero_game(), &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    match d.kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(
                options[0].label,
                ReactionLabel::Keyword("Fragment".to_string())
            );
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    let undone = |i: usize| {
        d.prompt.warnings.iter().any(|w| {
            w.option == Some(i)
                && w.kind == WarningKind::NoEffect(NoEffectReason::UndoneImmediately)
        })
    };
    assert!(undone(0), "a DpZero pure prevent is undone immediately");
    assert!(!undone(1), "the rescuer changes the outcome");
}

// A successful prevent ends THIS event; the §17 re-check is a NEW cause, so the menu re-raises
// with EVERYTHING re-offered (nothing stays "fired" across causes).
//
// Re-derived WHEN that new cause arrives. This test used to spend a second
// `Action::PlayFromHand` to reach it, and read "the NEXT action hits the §17 re-check" — the
// engine's old shape, not the rule. §17-1-2-1: "isn't deleted until the next rule check after the
// current one resolves" — the prevent cost is rule PROCESSING, and the check that answers it comes
// straight after, inside this same action. iid 20 never got its DP back, so it is doomed again
// immediately and the menu re-raises before the action can commit. (The sibling
// `futile_marks_pure_prevents_under_dpzero` is the player-facing half of the same fact.)
#[test]
fn new_dpzero_check_reoffers_everything() {
    let r = reg();
    let mut e = Engine::new(dpzero_game(), &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Pick Fragment: 3 qualifying under-cards for a 1-card cost → a real pick follows.
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    match e.decision().expect("decision").kind.selection_kind() {
        DecisionKind::ChooseCards { options, .. } => assert_eq!(options.len(), 3),
        other => panic!("expected the Fragment trash pick, got {other:?}"),
    }
    // Paying it prevents THIS deletion — and the action does NOT end there.
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
    assert_eq!(
        e.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    );
    match e.decision().expect("decision").kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2, "a new cause re-offers every reaction");
        }
        other => panic!("expected the reaction menu again, got {other:?}"),
    }
    // Decline the second offer and the 0-DP Digimon goes — one digivolution card poorer for it.
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 20),
        "the re-check deleted it: preventing a 0-DP deletion does not raise the DP"
    );
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                prevent_kw: Some(kw),
                ..
            } if kw == "Fragment"
        )),
        "…and the ＜Fragment≪1≫＞ payment really happened before that second offer"
    );
}

// §15-8-5-4 fired-exclusion WITHIN one cause: a picked reaction that runs without
// resolving the leave (the EX10-052 ops-arm shape) is NOT re-offered — the re-collected
// single survivor falls back to its own direct gate. Revert the `fired` exclusion →
// the menu re-raises with both → fails.
#[test]
fn fired_reaction_is_excluded_within_one_cause() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![inst(20, &["T-UND", "T-OPS"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().expect("decision").kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2, "Fragment + the ops-arm box");
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    // Pick the ops-arm box (index 1): it draws 1 and the leave STILL stands.
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert!(
        matches!(
            d.kind,
            DecisionKind::ChooseCards {
                min: 1,
                max: 1,
                allow_none: true,
                ..
            }
        ),
        "the fired box is excluded — the lone Fragment asks its own gate (got {:?})",
        d.kind
    );
    // Decline Fragment: the deletion proceeds; the ops-arm draw happened exactly once.
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    let c = e.committed();
    assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
    assert_eq!(c.players[1].hand.len(), 1, "the picked ops-arm drew once");
}

// §15-8-5: the menu's "activate none" declines OPTIONAL reactions only — a gate-less
// MANDATORY `WouldBeDeleted` replacement still fires from the declined serial tail.
// Mutation that fails this: make `SerialMode::Declined` skip the responder loop (treat
// decline as "skip mandatory replacements too") → the victim dies.
#[test]
fn decline_still_fires_mandatory_replacement() {
    let r = reg();
    let mut e = Engine::new(
        game(vec!["T-KIL".into()], vec![inst(20, &["T-MDY"], vec![])]),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert_eq!(d.chooser, 1);
    match d.kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(
                options.len(),
                2,
                "the optional AND the mandatory box are live"
            );
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    // Decline everything: goes straight to Idle — the optional's gate never pops (it
    // was pre-answered NO), and the mandatory replacement fires unasked.
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 20),
        "the mandatory gate-less replacement still prevented the deletion"
    );
    assert_eq!(
        c.players[1].hand.len(),
        0,
        "the declined optional's draw cost never ran (cost/OPT untouched)"
    );
    assert_eq!(c.players[1].deck.len(), 2);
}

// ＜Guard＞ (another card's sacrifice) and ＜Fragment＞ (the leaver's own cost) are BOTH
// activatable against one opponent-effect deletion ⇒ one menu lists both; picking Guard
// sacrifices the protector and never charges Fragment. Mutation that fails this: drop
// the Guard candidate from `collect_leave_reactions` (or revert the menu entirely) →
// no 2-option menu / no Guard row.
#[test]
fn guard_in_menu_alongside_fragment() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-GRD"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().expect("decision").kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(
                options[0].label,
                ReactionLabel::Keyword("Fragment".to_string())
            );
            assert_eq!(
                options[1].label,
                ReactionLabel::Keyword("Guard".to_string())
            );
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    // Pick ＜Guard＞: the single protector is a forced sacrifice — no second question.
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    // The other immediate remains pending even after prevention.
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .map(|i| i.stack().len()),
        Some(2),
        "the victim survived with its digivolution card — Fragment was NOT charged"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 21),
        "the ＜Guard＞ protector was deleted as the cost"
    );
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-GRD".to_string())
    );
}

// Same shape with ＜Decoy (Red)＞ covering the red victim: the menu lists Fragment +
// Decoy; picking Decoy sacrifices the protector, the victim (and its Fragment source)
// stays. Mutation that fails this: drop the Decoy candidate from
// `collect_leave_reactions` → single candidate ⇒ Fragment's own YesNo, no menu.
#[test]
fn decoy_in_menu_alongside_fragment() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![
                inst(20, &["T-UND", "T-FRAG"], vec![]),
                inst(21, &["T-DCY"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    match e.decision().expect("decision").kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(
                options[0].label,
                ReactionLabel::Keyword("Fragment".to_string())
            );
            assert_eq!(
                options[1].label,
                ReactionLabel::Keyword("Decoy".to_string())
            );
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    // The other immediate remains pending even after prevention.
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .map(|i| i.stack().len()),
        Some(2),
        "the victim survived with its digivolution card — Fragment was NOT charged"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 21),
        "the ＜Decoy＞ protector was deleted as the cost"
    );
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-DCY".to_string())
    );
}

// ＜Decoy (Red)＞ asks whether the DELETED Digimon is red RIGHT NOW. A blue victim
// that an effect also made red IS a red Digimon (Q1728/Q1729 — "now treated as having two colors",
// Q2080 for the general rule), so the Decoy covers it. The engine used to read the victim's printed
// colours off its top card and answer about a card that was not the one on the table.
//
// Revert proof: put the printed read back in `Sim::decoy_covers` (`sim/deletion.rs`) —
//   `dcolors.iter().any(|c| card.printed_colors().contains(c))`
// in place of
//   `dcolors.iter().any(|c| card.has_color(*c))`
// — and `decoy_covers_a_victim_an_effect_made_red` goes red (no Decoy candidate, so the deletion
// resolves with no menu at all).
#[test]
fn decoy_covers_a_victim_an_effect_made_red() {
    let r = reg();
    let mut victim = inst(20, &["T-BLUEV"], vec![]);
    victim.buffs.push(Buff::rule(
        BuffKind::AddColor(Color::Red),
        crate::DurationData::Permanent,
    ));
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![victim, inst(21, &["T-DCY"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision,
        "the ＜Decoy＞ is offered — the victim is red on the board"
    );
    let mut r = e.answer_choice(Answer::Bool(true));
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = e.answer_choice(Answer::Iids(vec![21]));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 20),
        "the victim survived — the ＜Decoy＞ took the deletion"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 21),
        "the ＜Decoy＞ protector was deleted as the cost"
    );
}

// Control: the same blue victim WITHOUT the colour grant is not covered — the Decoy is not
// offered at all and the victim dies. Pins that the test above turns on the grant, not on the
// board shape.
#[test]
fn decoy_does_not_cover_a_plain_blue_victim() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KIL".into()],
            vec![inst(20, &["T-BLUEV"], vec![]), inst(21, &["T-DCY"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle,
        "no reaction is offered for a blue victim"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 20),
        "the blue victim was deleted"
    );
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 21),
        "the ＜Decoy＞ protector is untouched"
    );
}

// The digivolution-trash REDIRECT family gets its own §15-8-5-4 menu: two live
// Tactimon-style responders to one bottom-trash ⇒ ONE ChooseReaction; picking one runs
// only THAT redirect (gate pre-answered) and the original trash is skipped. Mutation
// that fails this: revert `poll_would_trash_digivolution` to always-serial → the first
// responder's own YesNo gate pops instead of the 2-option menu.
#[test]
fn redirect_menu_two_candidates() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-TRS".into()],
            vec![
                inst(20, &["T-UND", "T-UND"], vec![]),
                inst(21, &["T-UND", "T-RD1"], vec![]),
                inst(22, &["T-UND", "T-RD2"], vec![]),
            ],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert_eq!(d.chooser, 1, "the trashed Digimon's controller picks");
    match d.kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(options[0].card, "T-RD1");
            assert_eq!(options[1].card, "T-RD2");
        }
        other => panic!("expected the redirect menu, got {other:?}"),
    }
    // Pick the first redirect: ITS bottom under-card is trashed instead; the target and
    // the unpicked responder are untouched.
    assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
    let c = e.committed();
    let stack_len = |iid: Iid| {
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .map(|i| i.stack().len())
    };
    assert_eq!(stack_len(20), Some(2), "the original trash was skipped");
    assert_eq!(stack_len(21), Some(1), "only the picked redirect's ops ran");
    assert_eq!(
        stack_len(22),
        Some(2),
        "the unpicked responder is untouched"
    );
    assert_eq!(c.players[1].trash, vec!["T-UND".to_string()]);
}

// A direct bounce (`Op::ReturnToHand`) reaches the menu through
// `general_leave_with_menu`: the victim's own gated `WouldLeave` prevent + a board
// `WouldLeaveBoard` responder ⇒ one menu; picking the board responder applies ITS
// prevent (draw 1), the victim stays, the self responder is uncharged (no draw 2).
// Mutation that fails this: make the general-leave path always-serial (bypass
// `general_leave_with_menu`'s menu) → the self responder's YesNo pops, no menu.
#[test]
fn bounce_menu_via_general_leave() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-BNC".into()],
            vec![inst(20, &["T-SLF"], vec![]), inst(21, &["T-RSQ"], vec![])],
        ),
        &r,
    );
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision");
    assert_eq!(d.chooser, 1);
    match d.kind.selection_kind() {
        DecisionKind::ChooseReaction { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(options[0].card, "T-SLF", "the leaver's own box first");
            assert_eq!(options[1].card, "T-RSQ", "the board responder second");
        }
        other => panic!("expected the reaction menu, got {other:?}"),
    }
    // Pick the board responder: its prevent applies, the bounce is skipped.
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    // The other immediate remains pending even after prevention.
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 20),
        "the bounce was prevented — the victim never left"
    );
    assert_eq!(
        c.players[1].hand,
        vec!["T-UND".to_string()],
        "exactly the board responder's draw-1 ran (self's draw-2 uncharged, nothing bounced)"
    );
    assert_eq!(c.players[1].deck.len(), 1);
}
