//! (BT6) — engine-level mechanism tests for M1–M6. Each builds throwaway `CardDef`
//! statics with the new declarative fields / ops and drives them through the public `Engine` surface
//! (or, where it tests a pure board read, the shared helpers directly). Mirrors `conditional_grants_tests.rs`.

use super::Reader;
use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

const fn tamer(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors,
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

fn stack(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

/// Drive the engine to `Idle`, answering any incidental engine decision pessimistically (decline
/// blocks / mode 0 / empty pick). For tests whose handover triggers incidental prompts.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

// ═══════════════════════════ M1: deferred end-of-turn delete (Op::DeleteAtEndOfTurn) ═══════════════════════════
//
// BT6-087/088 shape: a Tamer `[Main]` schedules "at the end of the turn, delete that Digimon" (the
// §15-3/Q1474 security snapshot lives in the run). The scheduled delete must (a) NOT fire mid-turn,
// (b) fire at the genuine handover through the normal delete path so it co-orders with other EOT
// pendings (§15-4 / Q5525), and (c) fire `[On Deletion]` / `When::OnAnyDeletion`.

// A Tamer whose `[Main]` schedules the end-of-turn deletion of a specific Digimon (iid 1).
static M1_SCHEDULER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                // The card's run owns the condition snapshot (BT6-087 checks security ≥ 1); the op
                // pushes unconditionally. Here we always schedule deleting iid 1.
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeleteAtEndOfTurn {
                        duration: EndOfTurnDuration::ThisTurn,
                        iid: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("M1SCHED", &[Color::Red])
};

// The Digimon scheduled for deletion: its `[On Deletion]` DRAWS 1 — proof the scheduled delete runs
// through the NORMAL delete path (not a silent removal). (Draw is used instead of GainMemory because
// the `Pass` that triggers the handover itself moves the memory marker, which would mask a memory
// signal; the just-passed player does NOT draw at their own turn's handover, so a draw is clean.)
static M1_VICTIM: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
    ..dgm("M1VICT", &[Color::Red], 4, 5000)
};

// A bystander Digimon with `When::OnAnyDeletion` — draws when ANOTHER of the controller's Digimon is
// deleted, proving the EOT delete also fires the broadcast deletion observers.
static M1_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(crate::DeletionData { owner, iid, .. }) = ctx.event.single_deletion()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // "your other Digimon was deleted" — own side, not self.
                if *owner != ctx.controller || ctx.self_iid.clone() == Some(iid.clone()) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("M1OBS", &[Color::Red], 5, 6000)
};

#[test]
fn m1_scheduled_delete_fires_at_handover_not_midturn() {
    let reg = Registry::new(vec![&M1_SCHEDULER, &M1_VICTIM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1VICT")); // the victim
    g.players[0].battle.push(on_field(2, "M1SCHED")); // the Tamer scheduler
    g.players[0].deck = vec!["M1VICT".into(); 3];
    g.players[1].deck = vec!["M1VICT".into(); 3];
    let mut e = Engine::new(g, &reg);
    // Activate the scheduler's [Main]: it pushes the EOT delete, but the victim is STILL on the field.
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    {
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the victim is NOT deleted mid-turn — only scheduled"
        );
        assert_eq!(
            c.pending_eot_deletes
                .iter()
                .map(|d| d.iid)
                .collect::<Vec<_>>(),
            vec![1],
            "the deletion is queued for the genuine end of turn"
        );
    }
    // Pass to the real handover → the scheduled deletion fires.
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "at the genuine handover the scheduled Digimon was deleted"
    );
    assert!(
        c.pending_eot_deletes.is_empty(),
        "the delete queue is drained at the handover"
    );
}

#[test]
fn m1_scheduled_delete_fires_on_deletion_and_on_any_deletion() {
    // The victim's own [On Deletion] (draw 1) AND a bystander's When::OnAnyDeletion (draw 1) must
    // both fire at the handover — proof the EOT delete runs the NORMAL delete path. Player 0 (the
    // passing player) does not draw at their own turn's handover, so player 0's hand growth isolates
    // the two on-deletion draws.
    let reg = Registry::new(vec![&M1_SCHEDULER, &M1_VICTIM, &M1_OBSERVER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1VICT")); // victim (its [On Deletion] draws)
    g.players[0].battle.push(on_field(2, "M1SCHED")); // scheduler
    g.players[0].battle.push(on_field(3, "M1OBS")); // bystander observer (draws on any other deletion)
    g.players[0].deck = vec!["M1VICT".into(); 4]; // enough for the two on-deletion draws
    g.players[1].deck = vec!["M1VICT".into(); 4];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let before = e.committed().players[0].hand.len();
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let after = e.committed().players[0].hand.len();
    assert_eq!(
        after - before,
        2,
        "both the victim's [On Deletion] (draw 1) and the observer's When::OnAnyDeletion (draw 1) fired"
    );
}

#[test]
fn m1_out_of_range_scheduled_iid_is_a_noop_at_drain() {
    // Scheduling a non-existent iid must be a harmless no-op at the handover (zero-panic contract).
    static SCHED_BAD: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::DeleteAtEndOfTurn {
                            duration: EndOfTurnDuration::ThisTurn,
                            iid: _ctx.game.test_reference(999),
                        },
                    ]))
                },
            },
        )],
        ..tamer("M1BAD", &[Color::Red])
    };
    let reg = Registry::new(vec![&SCHED_BAD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(2, "M1BAD"));
    g.players[0].deck = vec!["M1BAD".into(); 3];
    g.players[1].deck = vec!["M1BAD".into(); 3];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(
        r,
        StepResult::Idle,
        "an out-of-range scheduled delete is a no-op (no panic)"
    );
    assert!(e.committed().pending_eot_deletes.is_empty());
}

// ═══════════════════════════ M2: trait-keyed DigivolveGrant (into_pred) ═══════════════════════════
//
// BT6-060 shape: "[Your Turn] this Digimon can digivolve into a Digimon card WITH [Three Musketeers]
// in its type from your hand for cost 6, ignoring its requirements." The legal target is identified
// by a TRAIT predicate, not an exact name.

fn is_three_musketeers(d: &CardDef) -> bool {
    d.traits
        .iter()
        .copied()
        .map(crate::TypeTrait::as_str)
        .collect::<Vec<_>>()
        .contains(&"三銃士")
}

// The source Digimon carrying the predicate grant.
static M2_SOURCE: CardDef = CardDef {
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "", // unused — a predicate identifies the target
        into_pred: Some(|card| is_three_musketeers(card.definition())),
        cost: 6,
        condition: |_| true,
    }],
    ..dgm("M2SRC", &[Color::Black], 4, 4000)
};

// A hand TARGET with [Three Musketeers] in its type but a normally-unsatisfiable printed requirement
// (Lv.6, exact name "Nobody") — only the predicate grant can bring it up.
static M2_TARGET_MUSK: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(6),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: Some("Nobody"),
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::THREE_MUSKETEERS],
    ..dgm("M2MUSK", &[Color::Black], 5, 7000)
};

// A hand target WITHOUT the trait — the predicate grant must NOT offer it.
static M2_TARGET_PLAIN: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(6),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: Some("Nobody"),
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..dgm("M2PLN", &[Color::Black], 5, 7000)
};

#[test]
fn m2_predicate_grant_offers_and_completes_at_fixed_cost() {
    let reg = Registry::new(vec![&M2_SOURCE, &M2_TARGET_MUSK]);
    let mut g = main_game();
    g.memory = 6;
    g.players[0].battle.push(on_field(1, "M2SRC"));
    g.players[0].hand = vec!["M2MUSK".into()];
    g.players[0].deck = vec!["M2SRC".into(); 3]; // for the §8-1-3 bonus draw
    // The grant offers the trait-matching hand card at the fixed cost 6 (ignoring its printed Lv.6
    // req). Scoped so the `Reader` borrow of `g` ends before `Engine::new` takes `g` by value.
    {
        let sim = Reader::new(&g, &reg);
        assert_eq!(
            super::digivolve::line_costs(&sim.digivolve_costs(
                0,
                0,
                1,
                crate::sim::LineQuery::PLAIN
            )),
            vec![6],
            "the predicate grant offers a [三銃士] hand card at the fixed cost 6"
        );
    }
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("alive");
    assert_eq!(
        inst.stack_top().map(String::as_str),
        Some("M2MUSK"),
        "the trait-matching card is now the top (digivolved via the predicate grant)"
    );
    // memory 6 − 6 (grant cost) + 1 (§8-1-3 draw does not change memory) = 0.
    assert_eq!(c.memory, 0, "paid the fixed grant cost 6");
}

#[test]
fn m2_predicate_grant_rejects_non_matching_target() {
    // A hand card lacking [Three Musketeers] is NOT offered by the predicate grant (its printed
    // Lv.6 / exact-name req can't be met either), so no line qualifies.
    let reg = Registry::new(vec![&M2_SOURCE, &M2_TARGET_PLAIN]);
    let mut g = main_game();
    g.memory = 6;
    g.players[0].battle.push(on_field(1, "M2SRC"));
    g.players[0].hand = vec!["M2PLN".into()];
    let sim = Reader::new(&g, &reg);
    assert!(
        sim.digivolve_costs(0, 0, 1, crate::sim::LineQuery::PLAIN)
            .is_empty(),
        "a non-[三銃士] hand card is not offered by the predicate grant"
    );
}

#[test]
fn m2_name_grant_still_works_with_into_pred_none() {
    // Regression: a classic name-keyed grant (`into_pred: None`) must still match by exact name.
    static NAME_TARGET: CardDef = dgm("デュークモン", &[Color::Red], 6, 11000);
    static NAME_SOURCE: CardDef = CardDef {
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            into_name: "デュークモン",
            into_pred: None,
            cost: 4,
            condition: |_| true,
        }],
        ..dgm("NMSRC", &[Color::Red], 5, 7000)
    };
    let reg = Registry::new(vec![&NAME_SOURCE, &NAME_TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "NMSRC"));
    g.players[0].hand = vec!["デュークモン".into()];
    let sim = Reader::new(&g, &reg);
    assert_eq!(
        super::digivolve::line_costs(&sim.digivolve_costs(0, 0, 1, crate::sim::LineQuery::PLAIN)),
        vec![4],
        "the name-keyed grant (into_pred: None) still matches by exact name"
    );
}

// ═══════════════════════════ M3: Op::PlaceTrashCardsUnder below_top flag ═══════════════════════════
//
// BT6-086 shape: place a trash card "at the TOP of this Digimon's digivolution cards" (directly
// below the active top, `below_top: true`) vs the default §4-4-2 BOTTOM (`below_top: false`).

// A `[Main]` Digimon that places trash card index 0 under itself, with a configurable position. We
// build two cards (top vs bottom) to exercise both polarities.
static M3_BELOW_TOP: CardDef = CardDef {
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
                    crate::OpData::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: me.clone(),
                        indices: vec![0],
                        below_top: true,
                    },
                ]))
            },
        },
    )],
    ..dgm("M3TOP", &[Color::Yellow], 6, 13000)
};

static M3_BOTTOM: CardDef = CardDef {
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
                    crate::OpData::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: me.clone(),
                        indices: vec![0],
                        below_top: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("M3BOT", &[Color::Yellow], 6, 13000)
};

static M3_FILLER: CardDef = dgm("M3FILL", &[Color::Yellow], 3, 2000);
static M3_PLACED: CardDef = dgm("M3PLCD", &[Color::Yellow], 3, 2000);

#[test]
fn m3_below_top_places_directly_below_the_active_top() {
    let reg = Registry::new(vec![&M3_BELOW_TOP, &M3_FILLER, &M3_PLACED]);
    let mut g = main_game();
    // Stack: [under, TOP] (index 0 = bottom-most, last = active top).
    g.players[0].battle.push(stack(1, &["M3FILL", "M3TOP"]));
    g.players[0].trash = vec!["M3PLCD".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("alive");
    // below_top → inserted at stack.len()-1: [under, PLACED, TOP].
    assert_eq!(
        inst.stack(),
        vec![
            "M3FILL".to_string(),
            "M3PLCD".to_string(),
            "M3TOP".to_string()
        ],
        "the placed card sits directly BELOW the active top"
    );
    assert!(c.players[0].trash.is_empty(), "the card left the trash");
}

#[test]
fn m3_bottom_places_at_the_stack_bottom() {
    let reg = Registry::new(vec![&M3_BOTTOM, &M3_FILLER, &M3_PLACED]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M3FILL", "M3BOT"]));
    g.players[0].trash = vec!["M3PLCD".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("alive");
    // bottom (the §4-4-2 default) → inserted at index 0: [PLACED, under, TOP].
    assert_eq!(
        inst.stack(),
        vec![
            "M3PLCD".to_string(),
            "M3FILL".to_string(),
            "M3BOT".to_string()
        ],
        "the placed card sits at the BOTTOM of the stack (existing default)"
    );
}

// ═══════════════════════════ M4: Op::owned reveal routing to_security_offsets route ═══════════════════════════
//
// BT6-100 shape: reveal the top 2 of your deck, place 1 face down on the security top, add the other
// to your hand.

static M4_REVEALER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Offset 0 (deck top) → security top face down; offset 1 → hand. (A real card would let
                // the player pick which; this fixed routing is enough to test the new bucket.)
                Ok(crate::OutcomeData::reveal(
                    ctx.controller,
                    2,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![
                                    crate::RevealRouteData::Hand(vec![DeckOffset(1)]),
                                    crate::RevealRouteData::Security(vec![DeckOffset(0)]),
                                ],
                                rest: RevealRemainder::DeckBottom,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("M4REV", &[Color::Yellow], 4, 4000)
};

#[test]
fn m4_reveal_routes_one_to_security_top_one_to_hand() {
    let reg = Registry::new(vec![&M4_REVEALER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4REV"));
    // Deck top = the LAST element. Offset 0 = the very top = "S0"; offset 1 = "H1".
    g.players[0].deck = vec!["DEEP".into(), "H1".into(), "S0".into()];
    let sec_before = g.players[0].security.len();
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // One card went face down to the security top.
    assert_eq!(
        c.players[0].security.len(),
        sec_before + 1,
        "one revealed card was placed onto the security stack"
    );
    let top = c.players[0].security.last().expect("a security card");
    assert_eq!(
        top.card, "S0",
        "offset 0 (deck top) routed to the security top"
    );
    assert!(
        !top.faceup,
        "the security-routed card is FACE DOWN (§3-1-3-5)"
    );
    // The other card went to the hand.
    assert_eq!(c.players[0].hand.len(), hand_before + 1);
    assert!(
        c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"H1".to_string()),
        "offset 1 routed to the hand"
    );
    // Neither routed card stayed in the deck; the unrevealed deep card remains.
    assert_eq!(c.players[0].deck, vec!["DEEP".to_string()]);
}

#[test]
fn m4_empty_security_route_preserves_existing_behaviour() {
    // `to_security_offsets: vec![]` (the default for every existing caller) → no security routing:
    // the unselected card goes to the deck bottom, exactly as before.
    static PLAIN_REV: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::reveal(
                        ctx.controller,
                        2,
                        RevealRemainder::DeckBottom,
                        move |_ctx, batch| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::RouteRevealed {
                                    batch,
                                    routes: vec![crate::RevealRouteData::Hand(vec![DeckOffset(0)])],
                                    rest: RevealRemainder::DeckBottom,
                                },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..dgm("M4PLN", &[Color::Yellow], 4, 4000)
    };
    let reg = Registry::new(vec![&PLAIN_REV]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4PLN"));
    g.players[0].deck = vec!["B".into(), "A".into()]; // top = "A" (offset 0), then "B" (offset 1)
    let sec_before = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        sec_before,
        "no security routing when to_security_offsets is empty"
    );
    assert!(
        c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"A".to_string()),
        "offset 0 → hand"
    );
    // "B" (the rest) went to the deck bottom (index 0).
    assert_eq!(c.players[0].deck, vec!["B".to_string()]);
}

// ═══════════════════════════ M5: self-in-trash HandTrashedByEffect reactor ═══════════════════════════
//
// BT6-078 shape: "when you trash THIS card in your hand by effect, you may place IT under 1 of your
// purple Digimon." The reactor is on the JUST-TRASHED card itself (now in the trash), via
// `ActiveAt::Hand`.

// A `[Main]` Digimon that trashes hand card index 0 (the choke that fires HandTrashedByEffect).
static M5_TRASHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    },
                ]))
            },
        },
    )],
    ..dgm("M5TRSH", &[Color::Purple], 4, 4000)
};

// A host Digimon the self-in-trash reactor places itself under.
static M5_HOST: CardDef = dgm("M5HOST", &[Color::Purple], 5, 6000);

// The reactive card: its OWN `ActiveAt::Hand` `When::HandTrashedByEffect` finds itself (the last
// card in the trash) and places it under the host (iid 1) as a bottom digivolution card.
static M5_SELF: CardDef = CardDef {
    effects: &[Effect::hand(
        HandTiming::TrashedByEffect,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // The just-trashed card is now the trash tail. Place it under the purple host (iid 1).
                let trash_top = ctx.game.trash(ctx.controller).len().saturating_sub(1);
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: ctx.game.test_reference(1),
                        indices: vec![trash_top],
                        below_top: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("M5SELF", &[Color::Purple], 3, 2000)
};

#[test]
fn m5_self_in_trash_reactor_fires_and_places_under_digimon() {
    let reg = Registry::new(vec![&M5_TRASHER, &M5_HOST, &M5_SELF]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5HOST")); // the purple host
    g.players[0].battle.push(on_field(2, "M5TRSH")); // the [Main] trasher
    g.players[0].hand = vec!["M5SELF".into()]; // the reactive card in hand
    let mut e = Engine::new(g, &reg);
    // Activate the trasher: it trashes M5SELF from hand → M5SELF's self-in-trash reactor fires →
    // M5SELF moves from the trash UNDER the host.
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("alive");
    assert_eq!(
        host.stack(),
        vec!["M5SELF".to_string(), "M5HOST".to_string()],
        "the self-in-trash reactor placed THIS card under the host (bottom digivolution card)"
    );
    assert!(
        !c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"M5SELF".to_string()),
        "the card left the trash (it is now a digivolution card)"
    );
}

#[test]
fn m5_field_reactor_still_fires_on_hand_trash() {
    // Regression: the ORIGINAL field-broadcast shape (ActiveAt::Top) must still fire (ST16-13/14).
    static M5_FIELD: CardDef = CardDef {
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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
        ..dgm("M5FLD", &[Color::Purple], 4, 5000)
    };
    let reg = Registry::new(vec![&M5_TRASHER, &M5_FIELD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5FLD")); // the field reactor
    g.players[0].battle.push(on_field(2, "M5TRSH")); // the trasher
    g.players[0].hand = vec!["FILLER".into()]; // a non-reactive card to trash
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        1,
        "the field-broadcast HandTrashedByEffect reactor still fires (ST16 unbroken)"
    );
}

// ═══════════════════════════ M6: Ctx::pick_zone_cards_for cross-seat pick ═══════════════════════════
//
// BT6-083 shape: an `[On Play]` lets "your opponent play 1 Tamer card from their hand for free." The
// OPPONENT is the chooser, picking from their own (private) hand.

// Player 0's Digimon: its `[On Play]` lets the OPPONENT (player 1) pick a Tamer from THEIR hand. We
// assert the produced Decision routes to the opponent seat (chooser == 1).
static M6_TARGET_PROMPT: PromptRef = PromptRef::new(
    "Your opponent may play 1 Tamer card from their hand",
    "相手は手札からテイマー1枚をプレイできる",
    "對方可從手牌登場 1 張馴獸師卡",
    "对方可从手牌登场 1 张驯兽师卡牌",
);

static M6_ONPLAY: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let opp = 1 - ctx.controller;
                // The opponent picks ≤1 Tamer from THEIR OWN hand (chooser == owner == opp: no leak).
                let chosen = ctx.pick_zone_cards_for_prompt(
                    opp,
                    opp,
                    CardZone::Hand,
                    CardFilter::any().card_type(CardType::Tamer),
                    0,
                    1,
                    &M6_TARGET_PROMPT,
                )?;
                let Some(&idx) = chosen.first() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: opp,
                        zone: Zone::Hand,
                        index: idx,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("M6ONP", &[Color::White], 4, 4000)
};

static M6_OPP_TAMER: CardDef = tamer("M6TAM", &[Color::White]);

#[test]
fn m6_cross_seat_zone_pick_routes_decision_to_opponent() {
    let reg = Registry::new(vec![&M6_ONPLAY, &M6_OPP_TAMER]);
    let mut g = main_game();
    g.memory = 5;
    // Player 0 plays M6ONP from hand; player 1 (the opponent) has a Tamer in hand.
    g.players[0].hand = vec!["M6ONP".into()];
    g.players[1].hand = vec!["M6TAM".into()];
    g.players[0].deck = vec!["M6ONP".into(); 3];
    g.players[1].deck = vec!["M6ONP".into(); 3];
    let mut e = Engine::new(g, &reg);
    // Playing M6ONP fires its [On Play], which pauses on the OPPONENT's pick.
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the [On Play] pauses on the opponent's pick"
    );
    let d = e.decision().expect("a pending decision");
    assert_eq!(
        d.chooser, 1,
        "the cross-seat zone pick routes the Decision to the OPPONENT seat (chooser == 1)"
    );
    // The opponent picks their Tamer (index 0 in their hand) → it is played for free.
    let r = e.answer_choice(Answer::Indices(vec![0]));
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("M6TAM")),
        "the opponent's Tamer was played to their field for free"
    );
    // It was played free: player 0 paid only M6ONP's own play cost (4); the Tamer cost nothing.
    // memory started 5, M6ONP play cost 4 → 1 (the free opponent play moves no memory).
    assert_eq!(
        c.memory, 1,
        "the opponent's Tamer play was free (no memory moved for it)"
    );
}

#[test]
fn m6_default_pick_zone_cards_still_uses_controller_as_chooser() {
    // Regression: the existing `pick_zone_cards` (no explicit chooser) still routes to the
    // controller — the refactor must not change single-seat picks.
    static M6_SELF_PICK: CardDef = CardDef {
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let _ = ctx.pick_zone_cards(
                        ctx.controller,
                        CardZone::Hand,
                        CardFilter::any().card_type(CardType::Tamer),
                        0,
                        1,
                    )?;
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..dgm("M6SELF", &[Color::White], 4, 4000)
    };
    let reg = Registry::new(vec![&M6_SELF_PICK, &M6_OPP_TAMER]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].hand = vec!["M6SELF".into(), "M6TAM".into()]; // a Tamer to make the pick non-forced
    g.players[0].deck = vec!["M6SELF".into(); 3];
    g.players[1].deck = vec!["M6SELF".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision);
    assert_eq!(
        e.decision().expect("a decision").chooser,
        0,
        "the default pick_zone_cards still routes to the controller (single-seat unchanged)"
    );
}
