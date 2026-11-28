//! A rule check that does not admit it changed the board.
//!
//! §17-1-2-1 (`docs/rules/comprehensive-rules-ja.txt`), verbatim:
//!
//! > Rule processing (e.g. a 0-DP Digimon played mid-rule-check isn't deleted until the **next**
//! > rule check after the current one resolves).
//!
//! The clause names a *next* rule check and makes it answer whatever rule processing changed. Two
//! defects follow from `Sim::rule_check_step` reporting `changed` as "the outer `delete` succeeded"
//! rather than "the board is different from the one this check was computed on":
//!
//! * **Defect A** — a §15-8-5 prevent cost paid inside the `doomed` loop mutates the board and
//!   leaves `any == false`, so `settle` stops and the *next* rule check §17-1-2-1 promises never
//!   runs inside this action. A card the cost surfaced at 0 DP survives to commit.
//! * **Defect B** — the same early stop commits with a non-empty `game.pending`: triggers the
//!   prevent cost queued (a sacrifice's `[On Deletion]`, a security add, …) are drained by the NEXT
//!   action's settle instead of this one. Not lost — mis-ordered (§15-4).
//!
//! Both are written here as boards, not as arguments: each test states the §17-1-2-1 outcome and
//! was observed RED against the pre-fix engine.

use crate::sim::Sim;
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

/// The card underneath the stack: an ordinary Lv.3 at 3000 DP. Under the same −12000 the top card
/// is carrying (§15-12 modifiers ride the INSTANCE, so they survive the peel) it is at 0 DP the
/// moment it surfaces — a §17-1-3-1 deletion target for the next rule check.
static LV3: CardDef = dgm("S430-LV3", 3, 3000);

/// The BT9-044 Magnamon (X Antibody) shape at its printed 11000 DP: a `When::WouldBeDeleted` whose
/// §15-8-5 cost peels its OWN top card onto security face-down. Q1840's "unpayable below 2 stack
/// cards" gate is not modelled — what is under test is the ordering, not BT9-044's conditions.
static SHED: CardDef = CardDef {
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
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if *iid != me {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::PlaceTopOfThisOnSecurityFacedown {
                        iid: me,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("S430-SHED", 6, 11000)
};

/// p0's `[Main]`: −12000 DP on iid 10 for the turn — the mass debuff of the board,
/// narrowed to the one instance so no other variable moves.
static DEBUFF: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(10),
                        delta: -12000,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..dgm("S430-DEB", 4, 4000)
};

/// §16-32 ＜Scapegoat＞ at 11000 DP: "when this would be deleted other than by your own effects, by
/// deleting 1 of your OTHER Digimon, prevent that deletion". A §17-1-3-1 DpZero deletion carries
/// `by_player == None`, so the carve-out lets it fire — and paying it DELETES another instance,
/// which queues that instance's `[On Deletion]` from inside the `doomed` loop.
static GOAT: CardDef = CardDef {
    properties: &[Property::Scapegoat],
    ..dgm("S430-GOAT", 6, 11000)
};

/// The ＜Scapegoat＞ sacrifice — its `[On Deletion]` is the pending Defect B strands.
static SACRIFICE: CardDef = CardDef {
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
    ..dgm("S430-SAC", 3, 3000)
};

/// §16-22 ＜Evade＞ at 11000 DP: "when this Digimon would be deleted, by suspending it, prevent
/// that deletion". The one member of this family whose board change is not a card leaving a zone
/// but a single boolean flipping — `Instance::suspended`, false → true. Everything else here is
/// caught by a stack, a zone or a buff list moving; only this board notices if `suspended` ever
/// stops counting as "the board changed".
static EVADER: CardDef = CardDef {
    properties: &[Property::Evade],
    ..dgm("S430-EVADE", 6, 11000)
};

fn reg() -> Registry {
    Registry::new(vec![
        &LV3,
        &SHED,
        &DEBUFF,
        &GOAT,
        &SACRIFICE,
        &EVADER,
        &TREADMILL,
        &TREADMILL_DOWN,
        &LAST_ROUND_VICTIM,
        &FINITE_AT_BUDGET,
        &FINITE_OVER_BUDGET,
    ])
}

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

/// p0 acts with the debuff at iid 1 on its own victim at iid 10 — one side, so no immunity or
/// targeting variable enters.
fn board(victim_stack: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = vec![("S430-LV3".to_string()).into(); 20];
    g.players[1].deck = vec![("S430-LV3".to_string()).into(); 20];
    g.players[0].battle.push(inst(1, &[DEBUFF.number]));
    g.players[0].battle.push(inst(10, victim_stack));
    g
}

fn drive(e: &mut Engine, action: Action) {
    drive_preferring(e, action, None)
}

/// `prefer` = the iid to answer every Digimon pick with when it is on offer (the ＜Scapegoat＞
/// sacrifice is a real player choice, and which one they pick is what the test is about).
fn drive_preferring(e: &mut Engine, action: Action, prefer: Option<Iid>) {
    assert_eq!(drive_result(e, action, prefer), StepResult::Idle);
}

fn drive_result(e: &mut Engine, action: Action, prefer: Option<Iid>) -> StepResult {
    let mut r = e.act(action);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 40 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                let pick = prefer
                    .filter(|p| options.contains(p))
                    .or_else(|| options.first().copied());
                e.answer_choice(Answer::Iids(pick.into_iter().collect()))
            }
            DecisionKind::ChooseCards { options, max, .. } => {
                let take = (max as usize).min(options.len());
                e.answer_choice(Answer::Indices((0..take).collect()))
            }
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    r
}

use crate::sim::deletion::SETTLE_ROUNDS_CAP;

/// Rounds elapsed, read off the bystander the treadmill costs stamp once per round.
fn buff_count(g: &Game, iid: Iid) -> usize {
    g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map_or(0, |i| i.buffs.len())
}

fn on_field(g: &Game, p: usize, iid: Iid) -> bool {
    g.players
        .get(p)
        .is_some_and(|side| side.battle.iter().any(|i| i.iid == iid))
}

#[test]
fn a_prevent_cost_that_surfaces_a_zero_dp_card_gets_a_next_rule_check() {
    // The board. p0's stack is [Lv.3 3000, Magnamon 11000]; −12000 puts the top at 0 DP,
    // §17-1-3-1 dooms it, and its §15-8-5 prevent pays by peeling itself onto security. That peel
    // is rule PROCESSING, and §17-1-2-1 answers it with the NEXT rule check: the Lv.3 now on top is
    // at 3000 − 12000 = 0 DP and is deleted before this action commits.
    //
    // Pre-fix the peel left `any == false`, `settle` returned, and a 0-DP Lv.3 reached the commit —
    // attackable, blockable, targetable for a whole action.
    let reg = reg();
    let g = board(&["S430-LV3", "S430-SHED"]);
    let sec_before = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        sec_before + 1,
        "the prevent cost was really paid — the peeled top went to security face down"
    );
    assert!(
        !on_field(c, 0, 10),
        "§17-1-2-1: the next rule check ran on the post-peel board and took the 0-DP Lv.3 the cost \
         surfaced"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "S430-LV3"),
        "…by DELETION (§17-1-3-1), so the stack reached the trash"
    );
}

#[test]
fn no_zero_dp_digimon_survives_the_action_that_created_it() {
    // The same board read as the property that matters to a player rather than as a stack trace:
    // when the dust settles, nothing in either battle area is standing at 0 DP. Stated separately
    // because it is the invariant §17-1-3-1 exists to hold, and it is checkable without knowing
    // which card did what.
    let reg = reg();
    let g = board(&["S430-LV3", "S430-SHED"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed().clone();
    let mut probe = c.clone();
    let sim = Sim::new(&mut probe, &reg, &[]);
    for p in 0..2 {
        for i in &c.players[p].battle {
            assert!(
                !(sim.reader().is_field_digimon(i.iid)
                    && sim.reader().has_dp(i.iid)
                    && sim.reader().effective_dp(i.iid) == 0),
                "iid {} is a 0-DP Digimon on a committed board",
                i.iid
            );
        }
    }
}

// ────────────── Defect B: the triggers the prevent cost stranded ──────────────

#[test]
fn a_trigger_queued_by_a_prevent_cost_is_drained_by_this_settle() {
    // ＜Scapegoat＞'s cost is `delete(sacrifice)`, which queues the sacrifice's `[On Deletion]`
    // from inside the `doomed` loop. §15-4: a triggered effect resolves at the timing it was
    // triggered on, not at the next action the player happens to take.
    //
    // Pre-fix `settle` returned with that `[On Deletion]` still in `game.pending` — and `pending`
    // is part of `Game`, so it SERIALIZED into the committed board and resolved one action later.
    let reg = reg();
    let mut g = board(&["S430-GOAT"]);
    g.players[0].battle.push(inst(2, &["S430-SAC"]));
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive_preferring(&mut e, Action::ActivateMain { iid: 1 }, Some(2));
    let c = e.committed();
    assert!(
        !on_field(c, 0, 2),
        "the ＜Scapegoat＞ cost was paid: the sacrifice left the field"
    );
    assert!(
        c.pending.is_empty(),
        "settle committed with {} pending triggered effect(s) — §15-4 mis-ordering, they resolve \
         on the NEXT action",
        c.pending.len()
    );
    assert_eq!(
        c.players[0].hand.len(),
        hand_before + 1,
        "the sacrifice's `[On Deletion]` resolved inside the action that deleted it"
    );
}

#[test]
fn a_scapegoat_with_no_sacrifice_left_is_deleted_by_the_next_rule_check() {
    // The termination half of Defect A, on the same board: after the sacrifice is spent, the
    // ＜Scapegoat＞ Digimon is STILL at 0 DP. §17-1-2-1's next rule check finds its cost unpayable
    // (no other Digimon) and deletes it — the loop converges instead of running forever.
    let reg = reg();
    let mut g = board(&["S430-GOAT"]);
    g.players[0].battle.push(inst(2, &["S430-SAC"]));
    let mut e = Engine::new(g, &reg);
    drive_preferring(&mut e, Action::ActivateMain { iid: 1 }, Some(2));
    let c = e.committed();
    assert!(
        !on_field(c, 0, 10),
        "the second rule check deleted the ＜Scapegoat＞ Digimon: 0 DP, nothing left to sacrifice"
    );
}

// ────────────── termination: the loop that only the §18-3 cap can stop ──────────────

/// A 0-DP Digimon whose `When::WouldBeDeleted` prevent is MANDATORY (no gate, so nothing asks the
/// player to stop) and whose cost is genuinely renewable: +1000 DP to a bystander, which changes
/// the board every single time without ever changing the victim's own 0 DP. Nothing consumes, so
/// the §17-1-2-1 re-check chain never converges — the shape `SETTLE_ROUNDS_CAP` exists for. No real
/// card looks like this; the point is that a board CAN, and the engine must stop rather than hang.
static TREADMILL: CardDef = CardDef {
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
                if Some(iid) != ctx.self_iid.as_ref() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(2),
                        delta: 1000,
                        duration: crate::DurationData::ThisTurn,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("S430-TREAD", 6, 11000)
};

#[test]
fn an_evade_paid_at_zero_dp_still_dies_to_the_next_rule_check() {
    // ＜Evade＞ on a Digimon a debuff has already put at 0 DP. Suspending is a real §15-8-5 payment
    // and it really stops THIS deletion — what it cannot do is give the DP back, so §17-1-2-1's
    // next check finds the same Digimon at 0 DP with ＜Evade＞ now unpayable (`keyword_payable`
    // requires an unsuspended body) and deletes it. it survived the whole action
    // suspended at 0 DP, and could be attacked, blocked with, and targeted in that state.
    //
    // This is the board that pins the boolean: the prevention moved no card anywhere, so the only
    // difference between the two boards is `Instance::suspended`.
    let reg = reg();
    let g = board(&["S430-EVADE"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                prevent_kw: Some(kw),
                ..
            } if kw == "Evade"
        )),
        "the ＜Evade＞ really fired — this is a PREVENTED deletion, not a missing one"
    );
    let c = e.committed();
    assert!(
        !on_field(c, 0, 10),
        "…and the next rule check took it anyway: suspending is not DP"
    );
    assert!(c.players[0].trash.iter().any(|x| x == "S430-EVADE"));
}

/// The downward treadmill: same renewable-cost shape as [`TREADMILL`], but it spends −1000 DP a
/// round on iid 2 instead of +1000, so the board can be tuned to make the LAST round the cap
/// allows also be the round that queues a trigger.
static TREADMILL_DOWN: CardDef = CardDef {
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
                if Some(iid) != ctx.self_iid.as_ref() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![
                        // Counts the victim down toward its 0-DP round…
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(2),
                            delta: -1000,
                            duration: crate::DurationData::ThisTurn,
                        },
                        // …and counts the ROUNDS up, on a bystander that survives the whole chain.
                        // One buff per round (`collect_modifiers` folds at read time, never at write
                        // time — the same proxy, and the same standing assumption, as the sibling
                        // termination test above).
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(3),
                            delta: 1000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("S430-TREAD2", 6, 11000)
};

/// Printed at `1000 × (SETTLE_ROUNDS_CAP − 1)`, so [`TREADMILL_DOWN`]'s per-round −1000 brings it
/// to exactly 0 DP at the entry to the LAST rule check the cap allows. Its `[On Deletion]` is the
/// trigger that then has to be drained on the way out — and it STAMPS the round it ran on, by
/// reading the bystander's buff count and parking it on iid 4. That stamp is the test's only real
/// proof that the deletion landed in the final round; everything else about this board is equally
/// true of a deletion twenty rounds early.
static LAST_ROUND_VICTIM: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let rounds = find_instance(ctx.runtime_board(), 3)
                    .map(|(p, ix)| ctx.runtime_board().raw().players[p].battle[ix].buffs.len())
                    .unwrap_or(0);
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    },
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(4),
                        delta: rounds as i32,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..dgm(
        "S430-LAST",
        7,
        1000 * (crate::sim::deletion::SETTLE_ROUNDS_CAP as i32 - 1),
    )
};

#[test]
fn over_budget_rule_checks_do_not_commit_queued_deletion_triggers() {
    let reg = reg();
    let mut g = board(&["S430-TREAD2"]);
    g.players[0].battle.push(inst(2, &["S430-LAST"]));
    g.players[0].battle.push(inst(3, &["S430-LV3"]));
    g.players[0].battle.push(inst(4, &["S430-LV3"]));
    let mut e = Engine::new(g, &reg);
    let before = serde_json::to_value(e.committed()).unwrap();
    assert_eq!(
        drive_result(&mut e, Action::ActivateMain { iid: 1 }, None),
        StepResult::Failed(EngineFault::RuleChecksTooLong {
            limit: SETTLE_ROUNDS_CAP
        })
    );
    assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
    assert!(e.events().is_empty());
    assert!(e.decision().is_none());
}

#[test]
fn over_budget_rule_checks_abandon_the_whole_action_and_its_events() {
    let reg = reg();
    let mut g = board(&["S430-TREAD"]);
    g.players[0].battle.push(inst(2, &["S430-LV3"]));
    let mut e = Engine::new(g, &reg);
    let before = serde_json::to_value(e.committed()).unwrap();
    assert_eq!(
        drive_result(&mut e, Action::ActivateMain { iid: 1 }, None),
        StepResult::Failed(EngineFault::RuleChecksTooLong {
            limit: SETTLE_ROUNDS_CAP
        })
    );
    assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
    assert!(e.events().is_empty());
    assert!(e.decision().is_none());
    assert_eq!(e.committed().winner(), None);
}

fn finite_prevent(ctx: &ActivationCtx, repeats: usize) -> RunResult {
    let crate::LiveEvent::WouldBeDeleted { ref iid, .. } = ctx.event else {
        return Ok(crate::OutcomeData::Nothing);
    };
    if Some(iid) != ctx.self_iid.as_ref() || buff_count(ctx.runtime_board().raw(), 2) >= repeats {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
        cost_sequence: vec![crate::OpData::ModifyDp {
            iid: ctx.game.test_reference(2),
            delta: 1000,
            duration: crate::DurationData::ThisTurn,
        }],
        replace: crate::ReplaceData::PreventLeave,
    }))
}

static FINITE_AT_BUDGET: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| finite_prevent(ctx, SETTLE_ROUNDS_CAP - 1),
        },
    )],
    ..dgm("S531-FINITE", 6, 11000)
};

static FINITE_OVER_BUDGET: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| finite_prevent(ctx, SETTLE_ROUNDS_CAP),
        },
    )],
    ..dgm("S531-LONG", 6, 11000)
};

#[test]
fn a_finite_chain_that_settles_at_the_budget_can_commit() {
    let reg = reg();
    let mut g = board(&["S531-FINITE"]);
    g.players[0].battle.push(inst(2, &["S430-LV3"]));
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    assert!(!on_field(e.committed(), 0, 10));
    assert_eq!(buff_count(e.committed(), 2), SETTLE_ROUNDS_CAP - 1);
    assert!(e.committed().pending.is_empty());
    assert!(!e.events().is_empty());
    assert_eq!(e.committed().winner(), None);
}

#[test]
fn a_long_finite_chain_exceeds_an_engine_budget_without_becoming_a_draw() {
    let reg = reg();
    let mut g = board(&["S531-LONG"]);
    g.players[0].battle.push(inst(2, &["S430-LV3"]));
    let mut e = Engine::new(g, &reg);
    let before = serde_json::to_value(e.committed()).unwrap();
    assert_eq!(
        drive_result(&mut e, Action::ActivateMain { iid: 1 }, None),
        StepResult::Failed(EngineFault::RuleChecksTooLong {
            limit: SETTLE_ROUNDS_CAP
        })
    );
    assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
    assert_eq!(e.committed().winner(), None);
}
