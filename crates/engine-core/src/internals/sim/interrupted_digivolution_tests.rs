//! Q3350 (EX2-064 Alice McCoy): the digivolve pipeline aborts when a §15-8-5
//! `WouldDigivolve` window cost removes the digivolving SOURCE.
//!
//! Q3350: deleting the very Lv.5 that is digivolving means "you can't continue the digivolution,
//! and the level 6 Digimon card returns to your hand. The level 5 Digimon is deleted and no
//! digivolution cost is paid" — §8-1-2-6's "returns to origin, memory doesn't move" applied to a
//! window cost that removed the source. Before the fix the pipeline completed anyway: the Lv.6
//! went to the TRASH (`do_digivolve_stack`'s missing-target fallback) and the discounted cost was
//! still charged.
//!
//! Three mandated states: (1) the cost deletes ANOTHER Digimon → the digivolve completes as
//! before; (2) the cost deletes the SOURCE → abort (card back to origin, nothing paid, no bonus
//! draw); (3) the same abort through a serialized pause/restore boundary (the checkpoint sits
//! after `NeedDecision` pauses, so the replay model must reproduce it). A fourth test covers the
//! from-trash executor: origin there is the TRASH slot, not the hand.

use crate::*;

/// The real Alice McCoy — the one card in today's pool whose window cost can remove a field
/// Digimon (the registry audit found no other `WouldDigivolve` cost that does).
fn alice() -> &'static CardDef {
    crate::cards::card("EX2-064").expect("EX2-064 registered")
}

// A Lv.6 whose one printed line accepts a purple Lv.5 for 4 — mirrors EX2-064's own fixtures.
static LV6: CardDef = CardDef {
    number: "S386-LV6",
    name: "S386-LV6",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
static LV5: CardDef = CardDef {
    number: "S386-LV5",
    name: "S386-LV5",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    ..CardDef::EMPTY
};
static FODDER: CardDef = CardDef {
    number: "S386-FOD",
    name: "S386-FOD",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// A Tamer whose `[Main]` drives the FIXED-cost ignore-reqs from-trash executor
/// (`Sim::digivolve_from_trash`) at the fixture's source (iid 1).
static TRASH_EVOLVER: CardDef = CardDef {
    number: "S386-EVO",
    name: "S386-EVO",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromTrash {
                        target: ctx.game.test_reference(1),
                        trash_index: 0,
                        payment: Payment::Specified(4),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// Same skeleton, driving the FIXED-cost ignore-reqs from-hand executor
/// (`Sim::digivolve_from_hand`).
static HAND_EVOLVER: CardDef = CardDef {
    number: "S386-EVH",
    name: "S386-EVH",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromHand {
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::Specified(4),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// Same skeleton, driving the requirement-RESPECTING from-trash executor
/// (`Sim::digivolve_from_trash_normal_cost`).
static TRASH_NORMAL_EVOLVER: CardDef = CardDef {
    number: "S386-EVT",
    name: "S386-EVT",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: ctx.game.test_reference(1),
                        trash_index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn inst(iid: Iid, cards: &[&str]) -> Instance {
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

/// P0's board: the Lv.5 source (iid 1), a fodder (iid 2), Alice (iid 3); memory 5, deck ["D"].
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = 5;
    g.next_iid = 30;
    g.players[0].battle.push(inst(1, &["S386-LV5"]));
    g.players[0].battle.push(inst(2, &["S386-FOD"]));
    g.players[0].battle.push(inst(3, &["EX2-064"]));
    g.players[0].deck = vec!["D".into()];
    g
}

/// Drain the run, answering: every gate YES, every Digimon pick with `delete` (Alice's delete
/// target), the §15-4-3 pending picker with "ask each in order".
fn drain(e: &mut Engine, mut r: StepResult, delete: Iid) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![delete])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(false)),
        };
    }
    r
}

// State (1): the cost deletes ANOTHER Digimon — the digivolution completes exactly as before
// (4 − 3 = 1 paid, stack merged, §8-1-3 bonus draw taken, fodder deleted).
#[test]
fn deleting_another_digimon_completes_the_digivolution() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER]);
    let mut g = board();
    g.players[0].hand = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    assert_eq!(drain(&mut e, r, 2), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5 - 1, "paid 4 − 3 = 1");
    let src = c.players[0].battle.iter().find(|i| i.iid == 1);
    assert_eq!(
        src.map(|i| i.stack().clone()),
        Some(vec!["S386-LV5".to_string(), "S386-LV6".to_string()]),
        "the Lv.6 stacked onto the source"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 2),
        "fodder deleted as the window cost"
    );
    assert_eq!(c.players[0].hand, vec!["D".to_string()], "bonus draw taken");
}

// State (2): the cost deletes the SOURCE — Q3350's abort. The Lv.6 returns to the HAND (not the
// trash), the Lv.5 is deleted, memory does not move, and the §8-1-3 bonus draw never happens.
#[test]
fn deleting_the_source_aborts_card_to_hand_nothing_paid() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER]);
    let mut g = board();
    g.players[0].hand = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    assert_eq!(drain(&mut e, r, 1), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5, "no digivolution cost is paid");
    assert_eq!(
        c.players[0].hand,
        vec!["S386-LV6".to_string()],
        "the level 6 card returns to the hand"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the level 5 source stays deleted"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV5".to_string()),
        "the deleted source is in the trash"
    );
    assert_eq!(c.players[0].deck.len(), 1, "no §8-1-3 bonus draw");
}

// State (3): the abort checkpoint sits AFTER the window's `NeedDecision` pauses, so it must
// behave identically when the run crosses a real serialize/restore boundary — pause at the
// delete pick, round-trip the `Continuation` through serde, restore into a fresh `Engine`,
// answer, and land on the same Q3350 end state.
#[test]
fn abort_survives_a_serialized_pause_resume_boundary() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER]);
    let mut g = board();
    g.players[0].hand = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    // Walk to the ChooseDigimon pause (the delete pick) without answering it.
    let mut guard = 0;
    loop {
        assert_eq!(r, StepResult::AwaitDecision, "expected a pause on the way");
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        match kind {
            DecisionKind::ChooseDigimon { .. } => break,
            DecisionKind::YesNo | DecisionKind::Confirm => r = e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChoosePendingEffect { options } => {
                r = e.answer_choice(Answer::Number(options.len() as i32));
            }
            other => panic!("unexpected decision before the delete pick: {other:?}"),
        }
        guard += 1;
        assert!(guard < 10, "never reached the delete pick");
    }
    let json = serde_json::to_string(&e.snapshot()).expect("continuation serializes");
    let cont: Continuation = serde_json::from_str(&json).expect("continuation deserializes");
    let mut e2 = Engine::restore(cont, &reg);
    let r2 = e2.answer_choice(Answer::Iids(vec![1])); // delete the SOURCE
    assert_eq!(drain(&mut e2, r2, 1), StepResult::Idle);
    let c = e2.committed();
    assert_eq!(c.memory, 5, "no cost paid across the restore boundary");
    assert_eq!(
        c.players[0].hand,
        vec!["S386-LV6".to_string()],
        "the level 6 card still returns to the hand"
    );
    assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
    assert_eq!(c.players[0].deck.len(), 1, "no bonus draw");
}

// The from-trash executor: same abort, but origin = the TRASH slot — the Lv.6 goes back to the
// trash where the effect took it from, and nothing is paid.
#[test]
fn from_trash_abort_returns_the_card_to_the_trash() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER, &TRASH_EVOLVER]);
    let mut g = board();
    g.players[0].battle.push(inst(5, &["S386-EVO"]));
    g.players[0].trash = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 5 });
    assert_eq!(drain(&mut e, r, 1), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5, "no digivolution cost is paid");
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the source stays deleted"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV6".to_string()),
        "the level 6 card returns to the trash (its origin), never onto a stack"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV5".to_string()),
        "the deleted source is in the trash too"
    );
    assert_eq!(c.players[0].deck.len(), 1, "no §8-1-3 bonus draw");
}

// The fixed-cost from-HAND executor (`Op::EffectDigivolveFromHand`, the ST17-10 shape): same abort,
// origin = the hand slot — the card returns to the hand and nothing is paid.
#[test]
fn from_hand_op_abort_returns_the_card_to_the_hand() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER, &HAND_EVOLVER]);
    let mut g = board();
    g.players[0].battle.push(inst(6, &["S386-EVH"]));
    g.players[0].hand = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 6 });
    assert_eq!(drain(&mut e, r, 1), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5, "no digivolution cost is paid");
    assert_eq!(
        c.players[0].hand,
        vec!["S386-LV6".to_string()],
        "the level 6 card returns to the hand, never onto a stack"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the source stays deleted"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV5".to_string())
    );
    assert_eq!(c.players[0].deck.len(), 1, "no §8-1-3 bonus draw");
}

// The requirement-respecting from-trash executor (`Op::EffectDigivolveFromTrash`, the
// BT24-009 family shape): same abort, origin = the trash slot.
#[test]
fn from_trash_normal_cost_abort_returns_the_card_to_the_trash() {
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER, &TRASH_NORMAL_EVOLVER]);
    let mut g = board();
    g.players[0].battle.push(inst(7, &["S386-EVT"]));
    g.players[0].trash = vec!["S386-LV6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 7 });
    assert_eq!(drain(&mut e, r, 1), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5, "no digivolution cost is paid");
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the source stays deleted"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV6".to_string()),
        "the level 6 card returns to the trash (its origin), never onto a stack"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S386-LV5".to_string())
    );
    assert_eq!(c.players[0].deck.len(), 1, "no §8-1-3 bonus draw");
}

// The explicit waiver preserves Would's real cost and source-abort semantics across replay.
#[test]
fn waived_hand_and_trash_digivolution_restores_then_pays_cost_without_spending_discount() {
    static WAIVED: CardDef = CardDef {
        number: "S386-WAIVED",
        name: "Waived evolver",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let op = if ctx.game.own_hand().is_empty() {
                        crate::OpData::EffectDigivolveFromTrash {
                            controller: 0,
                            target: ctx.game.test_reference(1),
                            trash_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements: RequirementMode::RESPECT,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }
                    } else {
                        crate::OpData::EffectDigivolveFromHand {
                            controller: 0,
                            target: ctx.game.test_reference(1),
                            hand_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements: RequirementMode::RESPECT,
                            lines: LineScope::StandardActionRoutes,
                            line_cost_cap: None,
                        }
                    };
                    Ok(crate::OutcomeData::Sequence(vec![op]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![alice(), &LV6, &LV5, &FODDER, &WAIVED]);
    for from_hand in [false, true] {
        for delete in [1, 2] {
            let mut g = board();
            g.players[0].deck = vec!["S386-FOD".into()];
            g.players[0].battle.push(inst(7, &["S386-WAIVED"]));
            if from_hand {
                g.players[0].hand = vec!["S386-LV6".into()];
            } else {
                g.players[0].trash = vec!["S386-LV6".into()];
            }
            g.next_digivolve_discount = 2;
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 7 }),
                StepResult::AwaitDecision
            );

            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseDigimon { .. }
            ));
            let saved = serde_json::to_string(&e.snapshot()).unwrap();
            let mut e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            let r = e.answer_choice(Answer::Iids(vec![delete]));
            assert_eq!(drain(&mut e, r, delete), StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.memory, 5);
            assert_eq!(c.next_digivolve_discount, 2);
            assert!(c.players[0].battle.iter().all(|i| i.iid != delete));
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .filter(|c| *c == "S386-LV6")
                    .count(),
                usize::from(delete == 1 && !from_hand)
            );
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .filter(|c| *c == "S386-LV6")
                    .count(),
                usize::from(delete == 1 && from_hand),
            );
            assert_eq!(c.players[0].deck.len(), usize::from(delete == 1));
            if delete == 2 {
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some("S386-LV6")
                );
            }
        }
    }
}
