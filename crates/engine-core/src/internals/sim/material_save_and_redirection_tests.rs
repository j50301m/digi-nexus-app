//! (BT10 "Xros Encounter") — Batch B engine-mechanism tests: M1 / M2 / M7. Each builds
//! throwaway `CardDef` statics and drives them through the public `Engine` surface (or the shared
//! `Sim` helpers directly for a pure board read). Mirrors `deletion_cap_and_zone_locks_tests.rs`.
//!
//! M1  `When::ThisDigivolutionCardTrashed` — a buried card's inherited reactor fires when an EFFECT
//!     trashes it from under a Digimon, and NOT on a rule/battle leave (Q1931 "by an effect").
//! M2  `Property::MaterialSave` + `common::material_save` + `Op::SaveDigivolutionCardsUnderTamer` —
//!     ＜Material Save N＞ gates the whole processing, then places as many matching under-cards as
//!     possible up to N under a Tamer, and the Digimon is STILL deleted; DarkKnightmon-shape custom
//!     `When::WouldBeDeletedSelf` body (optional cost + play).
//! M7  `When::WouldTrashDigivolution` redirect — bottom-N / choose-N redirect onto the responder's
//!     OWN stack; declined → the original target's cards are trashed. (a ＜De-Digivolve＞
//!     never reaches this window — Q4563 puts a top peel outside "would trash digivolution cards".)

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
    g.memory = 5;
    g.next_iid = 100;
    g
}

fn drive_idle(e: &mut Engine, action: Action) {
    let mut r = crate::cards::common::act_with_placement_order(e, action);
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::YesNo | DecisionKind::Confirm => {
                crate::cards::common::resume_with_placement_order(e, Answer::Bool(true))
            }
            kind @ DecisionKind::ChooseMaterials { .. } => {
                let answer = crate::card_test_choices::first_complete_selection(&kind);
                crate::cards::common::resume_with_placement_order(e, answer)
            }
            DecisionKind::ChooseCards { options, max, .. } => {
                // Pick up to `max` (capped to what exists) — index 0.. — so an "up to N" mass pick
                // saves as many as offered.
                let take = (max as usize).min(options.len());
                crate::cards::common::resume_with_placement_order(
                    e,
                    Answer::Indices((0..take).collect()),
                )
            }
            DecisionKind::ChooseDigimon { options, .. } => {
                crate::cards::common::resume_with_placement_order(
                    e,
                    Answer::Iids(options.into_iter().take(1).collect()),
                )
            }
            DecisionKind::ChoosePendingEffect { options } => {
                crate::cards::common::resume_with_placement_order(
                    e,
                    Answer::Number(options.len() as i32),
                )
            }
            // §16-12: declare the full peel (what the engine used to do on its own).
            DecisionKind::ChooseNumber { max, .. } => {
                crate::cards::common::resume_with_placement_order(e, Answer::Number(max))
            }
            _ => crate::cards::common::resume_with_placement_order(e, Answer::Iids(vec![])),
        };
    }
}

// ═══════════════════════════ M1: this-digivolution-card-trashed self reactor ═══════════════════════════

static M1_DRAW_PROMPT: PromptRef = PromptRef::new("d", "d", "d", "d");

// A buried card whose INHERITED reactor draws 1 when an effect trashes it from under a Digimon.
static M1_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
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
    ..dgm("M1REACT", &[Color::Purple], 3, 3000)
};

// A plain host the reactor rides UNDER (so the reactor is a digivolution card).
static M1_HOST: CardDef = dgm("M1HOST", &[Color::Purple], 4, 5000);

static M1_TRASH_PROMPT: PromptRef = PromptRef::new("t", "t", "t", "t");

// A `[Main]` that trashes the bottom digivolution card of a chosen Digimon (an EFFECT trash).
static M1_TRASHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::any_digimon(),
                        false,
                        &M1_TRASH_PROMPT,
                    )? {
                        Some(iid) => crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid,
                                count: Declared::Fixed(1),
                            },
                        ]),
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("M1TRASH", &[Color::Red], 3, 2000)
};

fn m1_reg() -> Registry {
    Registry::new(vec![&M1_REACTOR, &M1_HOST, &M1_TRASHER])
}

#[test]
fn m1_effect_trash_fires_self_reactor() {
    // p0 trashes the bottom digivolution card (M1REACT) of p0's own [M1REACT, M1HOST] stack via an
    // effect → the reactor's inherited `ThisDigivolutionCardTrashed` fires and draws 1.
    let _ = &M1_DRAW_PROMPT;
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1TRASH"));
    g.players[0].battle.push(stack(2, &["M1REACT", "M1HOST"])); // M1REACT buried under M1HOST
    g.players[0].deck = vec!["M1HOST".into(); 3]; // draw source
    let before_hand = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            // §16-12: declare the full peel (what the engine used to do on its own).
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        before_hand + 1,
        "the buried reactor drew 1 when its card was effect-trashed"
    );
    // The reactor card is now in the trash, the host survives as a lone top.
    assert!(c.players[0].trash.iter().any(|x| x == "M1REACT"));
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .map(|i| i.stack().len()),
        Some(1)
    );
}

#[test]
fn m1_battle_leave_does_not_fire_self_reactor() {
    // The whole [M1REACT, M1HOST] Digimon is deleted in BATTLE (a §14 loss). The under-card M1REACT
    // reaches the trash as a §4-7-8 consequence, but that is NOT "an effect trashes this digivolution
    // card" (Q1931 by_effect = false) → the reactor must NOT fire (no draw).
    let reg = m1_reg();
    let mut g = main_game();
    // p0's [M1REACT(under), M1HOST(top)] vs a bigger p1 Digimon → p0 loses the battle and is deleted.
    g.players[0].battle.push(stack(2, &["M1REACT", "M1HOST"]));
    g.players[1].battle.push(on_field(10, "M1HOST")); // same 5000 DP → mutual? use a bigger one
    let before_hand = g.players[0].hand.len();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Delete the stack directly as a BATTLE loss.
    sim.delete(2, Cause::Battle, None, None, 0)
        .expect("battle delete");
    sim.settle().expect("settle");
    assert!(g.players[0].trash.iter().any(|x| x == "M1REACT"));
    assert_eq!(
        g.players[0].hand.len(),
        before_hand,
        "a battle leave is not 'an effect trashes this digivolution card' — no draw"
    );
}

// ═══════════════════════════ M2: ＜Material Save N＞ + DarkKnightmon-shape ═══════════════════════════

static M2_SAVE_GATE: PromptRef = PromptRef::new("save?", "save?", "save?", "save?");
static M2_SAVE_PROMPT: PromptRef = PromptRef::new("save", "save", "save", "save");

// A ＜Material Save 2＞ DigiXros Digimon: its digixros specs match the under-cards, so on deletion it
// may save up to 2 matching under-cards under a Tamer. The card is STILL deleted afterwards.
static M2_SAVER: CardDef = CardDef {
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            traits: &["Mat"],
            max: 9,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 0,
        distinct_numbers: false,
        distinct_names: false,
    }],
    properties: &[Property::MaterialSave(2)],
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| crate::cards::common::material_save(ctx, 2, &M2_SAVE_GATE, &M2_SAVE_PROMPT),
        },
    )],
    ..dgm("M2SAVER", &[Color::Black], 6, 11000)
};

// The matching materials sit UNDER the saver (a [Mat]-trait under-card).
static M2_MAT: CardDef = CardDef {
    traits: &[crate::TypeTrait::TEST_MAT],
    ..dgm("M2MAT", &[Color::Black], 4, 4000)
};
// A non-matching under-card (no [Mat] trait) — must NOT be saveable.
static M2_OTHER: CardDef = dgm("M2OTHER", &[Color::Black], 3, 2000);
static M2_TAMER: CardDef = tamer("M2TAMER", &[Color::Black]);

// A `[Main]` that deletes a chosen Digimon (an EFFECT deletion → opens `WouldBeDeletedSelf`). The
// filter `min_dp(11000)` narrows the target to the saver (the deleter itself is 2000 DP), so the
// test's pick is unambiguous.
static M2_DEL_PROMPT: PromptRef = PromptRef::new("del", "del", "del", "del");
static M2_DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::any_digimon().min_dp(11000),
                        false,
                        &M2_DEL_PROMPT,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("M2DEL", &[Color::Red], 3, 2000)
};

#[test]
fn m2_material_save_saves_matching_under_cards_and_still_deletes() {
    // The saver [M2MAT, M2MAT, M2OTHER, M2SAVER] is deleted by an effect → ＜Material Save 2＞ saves
    // the 2 matching [Mat] under-cards under the Tamer, the rest (M2OTHER) is trashed with the
    // deletion, and the saver itself is deleted (not on the field).
    let reg = Registry::new(vec![&M2_SAVER, &M2_MAT, &M2_OTHER, &M2_TAMER, &M2_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2DEL"));
    g.players[0].battle.push(on_field(2, "M2TAMER"));
    g.players[0]
        .battle
        .push(stack(3, &["M2MAT", "M2MAT", "M2OTHER", "M2SAVER"]));
    let mut e = Engine::new(g, &reg);
    drive_idle(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    // The saver is deleted (gone from the battle area).
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 3),
        "the ＜Material Save＞ Digimon is STILL deleted"
    );
    // The Tamer now holds the 2 saved [Mat] under-cards beneath it.
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("tamer survives");
    assert_eq!(
        tamer.stack().iter().filter(|x| *x == "M2MAT").count(),
        2,
        "both matching under-cards were saved under the Tamer"
    );
    // The non-matching under-card AND the saver top went to the trash.
    assert!(c.players[0].trash.iter().any(|x| x == "M2OTHER"));
    assert!(c.players[0].trash.iter().any(|x| x == "M2SAVER"));
    // Only the 2 matching cards were saved — M2OTHER was not.
    assert!(!tamer.stack().iter().any(|x| x == "M2OTHER"));
}

/// §16-21: ＜Material Save x＞ is "optional, but if processed, place the specified number whenever
/// possible". So the window is one yes/no over the whole processing and the pick that follows is
/// locked to min(x, matching) — a player who accepts cannot then save just one of two.
#[test]
fn m2_material_save_is_all_or_nothing_at_the_specified_number() {
    let reg = Registry::new(vec![&M2_SAVER, &M2_MAT, &M2_OTHER, &M2_TAMER, &M2_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2DEL"));
    g.players[0].battle.push(on_field(2, "M2TAMER"));
    // THREE matching under-cards, so a free pick would have a real range to choose from.
    g.players[0]
        .battle
        .push(stack(3, &["M2MAT", "M2MAT", "M2MAT", "M2SAVER"]));
    let mut e = Engine::new(g, &reg);
    let mut r =
        crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
    let mut bounds: Option<(usize, usize, usize)> = None;
    let mut gate_seen = false;
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        let d = e.decision().expect("decision").clone();
        r = match d.kind.selection_kind().clone() {
            DecisionKind::YesNo | DecisionKind::Confirm => {
                if d.prompt.label.as_ref() == Some(&M2_SAVE_GATE) {
                    gate_seen = true;
                }
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
            }
            DecisionKind::ChooseMaterials {
                options,
                constraints,
                min,
                ..
            } => {
                assert!(matches!(d.kind, DecisionKind::Optional { .. }));
                gate_seen = true;
                assert_eq!(min, 3, "two source cards and one Tamer");
                bounds = Some((
                    constraints.capacities[0],
                    constraints.capacities[0],
                    options
                        .iter()
                        .filter(|card| card.as_str() == "M2MAT")
                        .count(),
                ));
                let selected = constraints
                    .complete_selection(&[], min)
                    .expect("two sources and destination");
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(selected))
            }
            DecisionKind::ChooseDigimon { options, .. } => {
                crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(options.into_iter().take(1).collect()),
                )
            }
            DecisionKind::ChoosePendingEffect { options } => {
                crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Number(options.len() as i32),
                )
            }
            _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![])),
        };
    }
    assert!(gate_seen, "the whole processing is gated once");
    assert_eq!(
        bounds,
        Some((2, 2, 3)),
        "all 3 matching cards are offered, and exactly 2 must be taken"
    );
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("tamer survives");
    assert_eq!(
        tamer.stack().iter().filter(|x| *x == "M2MAT").count(),
        2,
        "the specified number was placed"
    );
}

/// The gate's "no" is the only zero: declining saves nothing and the deletion takes the lot.
#[test]
fn m2_material_save_declined_saves_nothing() {
    let reg = Registry::new(vec![&M2_SAVER, &M2_MAT, &M2_OTHER, &M2_TAMER, &M2_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2DEL"));
    g.players[0].battle.push(on_field(2, "M2TAMER"));
    g.players[0]
        .battle
        .push(stack(3, &["M2MAT", "M2MAT", "M2SAVER"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::ChooseMaterials { .. } => e.answer_choice(Answer::Bool(false)),
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
            DecisionKind::ChooseDigimon { options, .. } => {
                e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("tamer survives");
    assert!(
        !tamer.stack().iter().any(|x| x == "M2MAT"),
        "nothing was saved"
    );
    assert_eq!(
        c.players[0].trash.iter().filter(|x| *x == "M2MAT").count(),
        2,
        "both matching cards went to the trash with the deletion"
    );
}

#[test]
fn m2_material_save_no_tamer_just_deletes() {
    // No Tamer in play → ＜Material Save＞ has nowhere to save; the whole stack is trashed.
    let reg = Registry::new(vec![&M2_SAVER, &M2_MAT, &M2_OTHER, &M2_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2DEL"));
    g.players[0].battle.push(stack(3, &["M2MAT", "M2SAVER"]));
    let mut e = Engine::new(g, &reg);
    drive_idle(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(!c.players[0].battle.iter().any(|i| i.iid == 3));
    assert!(c.players[0].trash.iter().any(|x| x == "M2MAT"));
    assert!(c.players[0].trash.iter().any(|x| x == "M2SAVER"));
}

// DarkKnightmon-shape: a CUSTOM `WouldBeDeletedSelf` body that, by returning a Lv≤4 black under-card
// to hand, may play a named card from its own digivolution cards free (optional cost + play). Here a
// simplified body proves the window supports custom ops: it gains 2 memory unconditionally and the
// Digimon is still deleted.
static M2_CUSTOM: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..dgm("M2CUSTOM", &[Color::Black], 6, 11000)
};

#[test]
fn m2_custom_would_be_deleted_self_runs_then_deletes() {
    let reg = Registry::new(vec![&M2_CUSTOM, &M2_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2DEL"));
    g.players[0].battle.push(on_field(3, "M2CUSTOM"));
    g.memory = 0;
    let mut e = Engine::new(g, &reg);
    drive_idle(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 3),
        "the Digimon is still deleted after its WouldBeDeletedSelf body runs"
    );
    // p0 gained 2 memory (marker moved toward p0 = positive).
    assert_eq!(
        c.memory, 2,
        "the custom WouldBeDeletedSelf body's ops applied"
    );
}

// ═══════════════════════════ M7: would-trash-digivolution redirect (Tactimon) ═══════════════════════════

static M7_REDIRECT_GATE: PromptRef = PromptRef::new("r", "r", "r", "r");

// Tactimon-shape responder: when an effect would trash one of your OTHER Digimon's digivolution
// cards, you MAY trash THIS Digimon's digivolution cards instead. The redirect reproduces the shape
// on its own stack: it reads the event `shape` and emits the matching trash on itself as the
// `Outcome::Prevent` cost, signalling opt-in with `Replace::PreventLeave`.
static M7_TACTIMON: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldTrashDigivolution,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let crate::LiveEvent::WouldTrashDigivolution { shape, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Optional (§15-7): yes/no opt-in.
                if !ctx.pick_yesno_prompt(&M7_REDIRECT_GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Reproduce the shape on THIS Digimon's own stack.
                let redirect = match shape {
                    TrashDigivolutionShape::Bottom(n) => {
                        crate::OpData::TrashBottomDigivolution { iid: me, count: n }
                    }
                    TrashDigivolutionShape::Top(n) => {
                        crate::OpData::TrashTopDigivolution { iid: me, count: n }
                    }
                    TrashDigivolutionShape::Choose(n) => {
                        // Trash the bottom `n` of THIS Digimon (the test's stand-in for the player pick).
                        crate::OpData::TrashBottomDigivolution { iid: me, count: n }
                    }
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![redirect],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("M7TACT", &[Color::Black], 6, 11000)
};

static M7_UNDER: CardDef = dgm("M7UNDER", &[Color::Black], 4, 4000);
static M7_VICTIM_TOP: CardDef = dgm("M7VICTIM", &[Color::Black], 5, 6000);

// A p1 `[Main]` that trashes the bottom digivolution card of a chosen p0 Digimon.
static M7_TRASH_PROMPT: PromptRef = PromptRef::new("t", "t", "t", "t");
static M7_OPP_TRASHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::any_digimon(),
                        false,
                        &M7_TRASH_PROMPT,
                    )? {
                        Some(iid) => crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid,
                                count: Declared::Fixed(1),
                            },
                        ]),
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("M7OPP", &[Color::Red], 3, 2000)
};

fn m7_reg() -> Registry {
    Registry::new(vec![
        &M7_TACTIMON,
        &M7_UNDER,
        &M7_VICTIM_TOP,
        &M7_OPP_TRASHER,
    ])
}

#[test]
fn m7_redirect_bottom_to_responder() {
    // p1's effect would trash the bottom digivolution card of p0's victim [M7UNDER, M7VICTIM]. p0's
    // Tactimon [M7UNDER, M7UNDER, M7TACT] opts in → the trash hits TACTIMON's bottom card instead;
    // the victim keeps its under-card.
    let reg = m7_reg();
    let mut g = main_game();
    g.turn = 1; // p1's turn (Tactimon is [Opponent's Turn] in real cards; here unconditional)
    g.players[1].battle.push(on_field(10, "M7OPP")); // the trasher (p1)
    g.players[0].battle.push(stack(1, &["M7UNDER", "M7VICTIM"])); // p0 victim
    g.players[0]
        .battle
        .push(stack(2, &["M7UNDER", "M7UNDER", "M7TACT"])); // p0 Tactimon
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 10 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // target the victim
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // Tactimon opts in
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            // §16-12: declare the full peel (what the engine used to do on its own).
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    // The victim KEPT its under-card (the trash was redirected away from it).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(2),
        "the victim's digivolution card survived (redirected)"
    );
    // Tactimon lost one bottom under-card (3 → 2).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .map(|i| i.stack().len()),
        Some(2),
        "Tactimon's bottom digivolution card was trashed instead"
    );
}

#[test]
fn m7_declined_trashes_original_target() {
    // Tactimon DECLINES → the original victim's bottom digivolution card is trashed normally.
    let reg = m7_reg();
    let mut g = main_game();
    g.turn = 1;
    g.players[1].battle.push(on_field(10, "M7OPP"));
    g.players[0].battle.push(stack(1, &["M7UNDER", "M7VICTIM"]));
    g.players[0]
        .battle
        .push(stack(2, &["M7UNDER", "M7UNDER", "M7TACT"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 10 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // Tactimon declines
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            // §16-12: declare the full peel (what the engine used to do on its own).
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(1),
        "declined → the victim's digivolution card was trashed"
    );
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .map(|i| i.stack().len()),
        Some(3),
        "Tactimon's stack is untouched when it declines"
    );
}

// A p1 `[Main]` that trashes a CHOSEN digivolution card (index 0) of a chosen p0 Digimon — the
// `Op::TrashDigivolutionAt` (Choose) shape.
static M7_CHOOSE_PROMPT: PromptRef = PromptRef::new("c", "c", "c", "c");
static M7_OPP_CHOOSER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::any_digimon(),
                        false,
                        &M7_CHOOSE_PROMPT,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::TrashDigivolutionAt {
                                iid: iid.clone(),
                                stack_indices: vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            iid.clone(),
                                            position,
                                        )
                                    })
                                    .collect(), // "choose 1 of its digivolution cards",
                                count: None,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("M7CHOOSE", &[Color::Red], 3, 2000)
};

#[test]
fn m7_redirect_choose_to_responder() {
    // A `TrashDigivolutionAt` (Choose) on the victim is redirected to Tactimon — Tactimon opts in
    // and reproduces the Choose shape on its own stack (the test responder trashes its bottom-1).
    let reg = Registry::new(vec![
        &M7_TACTIMON,
        &M7_UNDER,
        &M7_VICTIM_TOP,
        &M7_OPP_CHOOSER,
    ]);
    let mut g = main_game();
    g.turn = 1;
    g.players[1].battle.push(on_field(10, "M7CHOOSE"));
    g.players[0].battle.push(stack(1, &["M7UNDER", "M7VICTIM"]));
    g.players[0]
        .battle
        .push(stack(2, &["M7UNDER", "M7UNDER", "M7TACT"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 10 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            // §16-12: declare the full peel (what the engine used to do on its own).
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    // Victim kept its under-card; Tactimon lost one (redirected Choose).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(2),
        "the victim's digivolution card survived the redirected Choose"
    );
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .map(|i| i.stack().len()),
        Some(2),
        "Tactimon lost a digivolution card to the redirected Choose"
    );
}
