//! One unsuspend phase spends EVERY skip marker on the carrier, and the carrier skips
//! at most once.
//!
//! Every marker in this family names the same single moment — plain `BuffKind::SkipUnsuspend` is
//! "doesn't unsuspend during its owner's NEXT unsuspend phase", `SkipUnsuspendIfDpAtMost` is
//! "during your opponent's next unsuspend phase, … don't unsuspend". Two markers therefore name
//! ONE phase between them, not two, so a phase that arrives spends all of them.
//! the live paths removed markers by `position()` + `remove()` — one per phase — so a second
//! marker rode on and stole the phase after, a phase no card ever named, while dormant
//! sweep already cleared all of its own. This is the user's ruling of 2026-08-13 (reading (a),
//! the same one applied to the `Restriction::Unsuspend` branch) pushed to its end; no
//! official ruling exists, and the closest rules analogy is §15-14-1 ("counts as one use even if
//! processing can't execute").
//!
//! What each test pins, and why it is not the same question twice:
//! * the SPEND — how many markers survive the phase (the fix);
//! * the SKIP — how many phases the carrier actually loses (must stay one, whatever the count);
//! * the NEXT phase — that nothing rode on (the observable consequence, and the leg that goes red
//!   on the revert).

use crate::sim::ops::events_of;
use crate::*;

// ────────────────────────────── shared fixtures ──────────────────────────────

const fn dgm(number: &'static str, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    }
}

/// 5000 DP, so a ≤5000 cap holds on it and a ≤3000 cap does not.
static CARRIER: CardDef = dgm("T396-CAR", 5000);

fn reg() -> Registry {
    Registry::new(vec![&CARRIER])
}

fn inst(iid: Iid, card: &str, suspended: bool) -> Instance {
    Instance {
        iid,
        stack: vec![StackCard::up((card.to_string()).into())],
        links: Vec::new(),
        suspended,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

/// A marker as a real effect lands it. `granter` decides dormancy against the carrier's
/// opponent-scoped immunity: p0 (the carrier's opponent) → dormant under it, p1 (own side) → live.
fn marker(kind: BuffKind, granter: Pid) -> Buff {
    Buff::from_effect(
        kind,
        crate::DurationData::Permanent,
        Some(EffectProvenance {
            source_iid: None,
            granter,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        }),
    )
}

fn plain(granter: Pid) -> Buff {
    marker(BuffKind::SkipUnsuspend, granter)
}

fn dp_capped(cap: i32, granter: Pid) -> Buff {
    marker(BuffKind::SkipUnsuspendIfDpAtMost(cap), granter)
}

/// "Isn't affected by your opponent's effects" for the carrier (p1), as a rule buff — immunity is
/// never itself gated, so a rule immunity is the same yardstick a printed one is.
fn immune_all() -> Buff {
    Buff::rule(
        BuffKind::Immune(Immunity::OpponentAllEffects),
        crate::DurationData::Permanent,
    )
}

/// p1's turn, about to run p1's unsuspend phase — the phase every marker's window names.
fn unsuspend_board(carrier: Instance) -> Game {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Unsuspend;
    g.turn_count = 4;
    g.next_iid = 100;
    g.players[1].battle.push(carrier);
    g
}

fn run_unsuspend_phase(g: Game) -> Game {
    run_unsuspend_phase_with_registry(g, &reg())
}

fn run_unsuspend_phase_with_registry(g: Game, r: &Registry) -> Game {
    let mut e = Engine::new(g, r);
    let mut step = e.act(Action::AdvancePhase);
    let mut guard = 0;
    while step == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        step = e.answer_choice(Answer::Iids(vec![]));
    }
    assert_eq!(step, StepResult::Idle);
    e.committed().clone()
}

/// Set the board a phase left behind up to run ANOTHER unsuspend phase for the same player. What
/// happens here is the point: nothing, if the first phase spent every marker.
fn next_unsuspend_phase(mut g: Game) -> Game {
    g.phase = Phase::Unsuspend;
    g.turn = 1;
    g.turn_count += 2;
    run_unsuspend_phase(g)
}

fn carrier_of(g: &Game) -> &Instance {
    g.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("carrier")
}

/// Both families at once — the phase spends them all, so one count is the whole answer.
fn skip_markers(i: &Instance) -> usize {
    i.buffs
        .iter()
        .filter(|b| {
            matches!(
                b.kind,
                BuffKind::SkipUnsuspend | BuffKind::SkipUnsuspendIfDpAtMost(_)
            )
        })
        .count()
}

// ══════════════════════════════ plain markers (F) ══════════════════════════════

#[test]
fn two_live_skip_markers_are_both_spent_at_one_phase() {
    // The headline case. Two opponent effects marked the same Digimon this turn; both named its
    // owner's NEXT unsuspend phase, and this is it. the second one survived and
    // took the phase after as well — two skipped phases from two markers that named one.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0));
    carrier.buffs.push(plain(0));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the markers keep it suspended — once");
    assert_eq!(
        skip_markers(c),
        0,
        "BOTH markers are spent at the one phase they both named"
    );

    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "and nothing rode on: the next phase is a normal unsuspend"
    );
}

#[test]
fn a_live_marker_beside_a_dormant_one_spends_both_and_skips_once() {
    // Mixed verdicts on one carrier: the opponent's marker is dormant under the carrier's
    // immunity (§15-15-5), the own-side one is live. Different reasons, same spending.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0)); // opponent's → dormant
    carrier.buffs.push(plain(1)); // own side → live
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the live marker skips this phase");
    assert_eq!(skip_markers(c), 0, "both markers are spent");

    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "the next phase unsuspends normally"
    );
}

#[test]
fn two_dormant_skip_markers_spend_without_skipping() {
    //  rule, restated on the code path: markers the carrier is unaffected by
    // cannot keep it suspended, and are spent anyway. (Regression guard — the sweep that used to
    // do this was deleted, its work now falling out of the unconditional spend.)
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0));
    carrier.buffs.push(plain(0));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(!c.suspended, "no dormant marker can keep it suspended");
    assert_eq!(skip_markers(c), 0, "and both are spent at their phase");
}

#[test]
fn two_live_markers_are_spent_through_a_restriction_that_kept_it_suspended() {
    // (the reason it stayed suspended is irrelevant to the spending) × (all of
    // them, not one). The A3 restriction is what holds it down; both markers still go.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0));
    carrier.buffs.push(plain(0));
    carrier.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::Unsuspend),
        crate::DurationData::Permanent,
    ));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the A3 restriction keeps it suspended");
    assert_eq!(
        skip_markers(c),
        0,
        "both markers are spent at the phase they named, restriction or not"
    );
    assert!(
        c.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
        "the restriction itself is NOT a one-shot — it survives and ages on its own duration"
    );
}

#[test]
fn one_live_marker_still_skips_exactly_one_phase() {
    // The control the multi-marker cases must converge on: single marker, unchanged behaviour.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    assert!(carrier_of(&after).suspended, "skips this phase");
    assert_eq!(skip_markers(carrier_of(&after)), 0, "one-shot: spent");
    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "the phase after the marker's is a normal unsuspend"
    );
}

// ══════════════════════════ DP-conditioned markers (G6) ══════════════════════════

#[test]
fn two_dp_conditioned_markers_are_both_spent_at_one_phase() {
    // BT14-047 twice on the same board. Same window, same argument as the plain family.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(dp_capped(5000, 0));
    carrier.buffs.push(dp_capped(5000, 0));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "5000 DP ≤ cap → it does not unsuspend");
    assert_eq!(skip_markers(c), 0, "both DP-conditioned markers are spent");

    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "and neither rode on to the phase after"
    );
}

#[test]
fn the_dp_gate_is_the_union_of_the_carriers_markers() {
    // Two caps on one carrier, and the FIRST one does not hold: 5000 DP is above the ≤3000
    // marker's cap and at the ≤5000 one's. Each marker is its own printed sentence, so the
    // verdict is the union — the ≤5000 marker keeps it suspended regardless of buff order.
    // (First-wins was unobservable while each marker got its own phase; spending them together
    // is what makes the order matter.)
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(dp_capped(3000, 0)); // does not hold at 5000 DP
    carrier.buffs.push(dp_capped(5000, 0)); // holds
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        c.suspended,
        "the ≤5000 marker holds even though the ≤3000 one, listed first, does not"
    );
    assert_eq!(skip_markers(c), 0, "both are spent either way");
}

#[test]
fn a_dp_gate_that_no_marker_meets_spends_them_and_unsuspends() {
    // The other side of the union: neither cap covers 5000 DP → normal unsuspend, markers gone
    // (Q2416 — the gate is re-judged at the phase, the marker goes whether or not it held).
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(dp_capped(3000, 0));
    carrier.buffs.push(dp_capped(4000, 0));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(!c.suspended, "no cap covers 5000 DP → it unsuspends");
    assert_eq!(skip_markers(c), 0, "and both markers are spent anyway");
}

#[test]
fn a_live_dp_conditioned_marker_beside_a_dormant_one_spends_both_and_skips_once() {
    // The G6 mirror of `a_live_marker_beside_a_dormant_one_spends_both_and_skips_once`: mixed
    // §15-15-5 verdicts inside ONE family. Both caps hold at 5000 DP, so only dormancy separates
    // them — the opponent's marker is barred and cannot be the reason it stays suspended, the
    // own-side one is what actually holds it down, and the phase spends the pair.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(dp_capped(5000, 0)); // opponent's → dormant under the immunity
    carrier.buffs.push(dp_capped(5000, 1)); // own side → live
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        c.suspended,
        "the live DP-conditioned marker skips this phase"
    );
    assert_eq!(skip_markers(c), 0, "both are spent");

    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "and neither rode on to the next phase"
    );
}

#[test]
fn two_dormant_dp_conditioned_markers_spend_without_skipping() {
    // The other leg: with no live marker left, the DP gate has nobody to speak for it — the cap
    // holds at 5000 DP but §15-15-5 bars both markers' processing, so it unsuspends normally.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(dp_capped(5000, 0));
    carrier.buffs.push(dp_capped(5000, 0));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        !c.suspended,
        "the cap holds, but no dormant marker can keep it suspended"
    );
    assert_eq!(skip_markers(c), 0, "and both are spent at their phase");
}

#[test]
fn a_plain_marker_and_a_dp_conditioned_one_are_spent_together() {
    // Cross-family: one phase, one skip, and nothing left over. The plain marker is what holds
    // it down (the DP cap misses), and the DP-conditioned one is spent beside it.
    let mut carrier = inst(10, "T396-CAR", true);
    carrier.buffs.push(plain(0));
    carrier.buffs.push(dp_capped(3000, 0)); // misses at 5000 DP
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the plain marker skips this phase");
    assert_eq!(skip_markers(c), 0, "both families spent at the same phase");

    let later = next_unsuspend_phase(after);
    assert!(
        !carrier_of(&later).suspended,
        "the next phase unsuspends normally"
    );
}

// ══════════════════════════════ breeding area ══════════════════════════════

fn breeding_board(egg: Instance) -> Game {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Unsuspend;
    g.turn_count = 4;
    g.next_iid = 100;
    g.players[1].breeding.push(egg);
    g
}

#[test]
fn breeding_markers_are_spent_together_too() {
    // §3-4-7 / Q4257: ordinary effect markers are dormant in breeding, but still reach their phase.
    let mut egg = inst(20, "T396-CAR", true);
    egg.buffs.push(plain(0));
    egg.buffs.push(plain(0));
    let after = run_unsuspend_phase(breeding_board(egg));
    let e = g_breeding(&after);
    assert!(!e.suspended, "ordinary markers do not affect breeding");
    assert_eq!(skip_markers(e), 0, "and both are spent at this phase");

    let later = next_unsuspend_phase(after);
    assert!(
        !g_breeding(&later).suspended,
        "nothing rode on to the next phase"
    );
}

#[test]
fn breeding_spends_the_dp_conditioned_family_too() {
    // The half the first version of this loop left behind: `SkipUnsuspendIfDpAtMost` must be
    // spent here as well, or the breeding path becomes exactly the "one path that did not get the
    // rule re-applied" that running the rule here was supposed to prevent. A mixed pair, so the
    // test fails on either family being forgotten.
    let mut egg = inst(20, "T396-CAR", true);
    egg.buffs.push(dp_capped(5000, 0));
    egg.buffs.push(dp_capped(5000, 0));
    egg.buffs.push(plain(0));
    let after = run_unsuspend_phase(breeding_board(egg));
    let e = g_breeding(&after);
    assert!(!e.suspended, "ordinary markers do not affect breeding");
    assert_eq!(
        skip_markers(e),
        0,
        "all three are spent — BOTH families, not just the plain one"
    );

    let later = next_unsuspend_phase(after);
    assert!(
        !g_breeding(&later).suspended,
        "nothing rode on to the next phase"
    );
}

#[test]
fn a_lone_breeding_dp_conditioned_marker_is_spent_without_blocking_unsuspend() {
    // A DP-conditioned marker alone is dormant too, and must be consumed at this phase.
    let mut egg = inst(20, "T396-CAR", true);
    egg.buffs.push(dp_capped(5000, 0));
    let after = run_unsuspend_phase(breeding_board(egg));
    let e = g_breeding(&after);
    assert!(!e.suspended, "ordinary markers do not affect breeding");
    assert_eq!(skip_markers(e), 0, "and is spent");

    let later = next_unsuspend_phase(after);
    assert!(
        !g_breeding(&later).suspended,
        "the phase after is a normal unsuspend"
    );
}

fn g_breeding(g: &Game) -> &Instance {
    g.players[1]
        .breeding
        .iter()
        .find(|i| i.iid == 20)
        .expect("breeding instance")
}

// BT12-106 Q2242: the player window is not an iid snapshot. Its actual root leaves an
// effect-driven unsuspend legal, but consumes at the named phase for later Digimon and Tamers.
#[test]
fn player_next_unsuspend_window_allows_effect_then_blocks_later_field_cards_once() {
    static TAMER: CardDef = CardDef {
        number: "T396-TAM",
        name: "T396-TAM",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    let mut g = unsuspend_board(inst(10, "T396-CAR", true));
    g.phase = Phase::Main;
    let r = Registry::new(vec![&CARRIER, &TAMER]);
    events_of(
        &mut g,
        &r,
        vec![crate::OpData::SetNextUnsuspendPhaseLock {
            max_dp: None,
            player: 1,
            digimon_only: false,
        }],
    );
    events_of(&mut g, &r, vec![crate::OpData::Unsuspend { iid: 10 }]);
    assert!(
        !carrier_of(&g).suspended,
        "BT12's phase window must not prohibit an effect-driven unsuspend"
    );
    carrier_of_mut(&mut g).suspended = true;
    // Both cards enter after the real root has registered the window, as Q2242 requires.
    g.players[1].battle.push(inst(11, "T396-TAM", true));
    g.players[1].battle.push(inst(12, "T396-CAR", true));

    g.turn_count += 2;
    g.phase = Phase::Unsuspend;
    let after = run_unsuspend_phase_with_registry(g, &r);
    assert!(carrier_of(&after).suspended);
    assert!(
        after.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .unwrap()
            .suspended
    );
    assert!(
        after.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 12)
            .unwrap()
            .suspended
    );
    assert!(
        after.next_unsuspend_phase_locks.is_empty(),
        "the named phase consumes the window"
    );

    let mut later = after;
    later.phase = Phase::Unsuspend;
    later.turn = 1;
    later.turn_count += 2;
    let later = run_unsuspend_phase_with_registry(later, &r);
    assert!(
        !carrier_of(&later).suspended,
        "the next phase restores the original card"
    );
    assert!(
        !later.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .unwrap()
            .suspended
    );
    assert!(
        !later.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 12)
            .unwrap()
            .suspended
    );
}

// BT13-060's root is a duration-bound restriction instead: it blocks effect unsuspends as well
// as the phase, reaches a later Tamer, and expires at the end of that opponent turn.
#[test]
fn timed_field_unsuspend_restriction_blocks_effects_until_opponent_turn_ends() {
    static TAMER: CardDef = CardDef {
        number: "T396-FIELD-TAM",
        name: "T396-FIELD-TAM",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    let mut g = unsuspend_board(inst(10, "T396-CAR", true));
    g.turn = 0;
    g.phase = Phase::Main;
    g.players[0].deck.push("T396-CAR".into());
    g.players[1].deck.push("T396-CAR".into());
    let r = Registry::new(vec![&CARRIER, &TAMER]);
    events_of(
        &mut g,
        &r,
        vec![crate::OpData::AddTimedFieldRestriction {
            controller: 0,
            restriction: Restriction::Unsuspend,
            side: AuraSide::Opponent,
            recipient: crate::FieldRecipient::All,
            duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
        }],
    );
    g.players[1].battle.push(inst(11, "T396-FIELD-TAM", true));
    events_of(
        &mut g,
        &r,
        vec![
            crate::OpData::Unsuspend { iid: 10 },
            crate::OpData::Unsuspend { iid: 11 },
        ],
    );
    assert!(
        carrier_of(&g).suspended,
        "the restriction blocks effect unsuspend"
    );
    assert!(
        g.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .unwrap()
            .suspended
    );

    let e = Engine::new(g, &r);
    // The restriction survives save/load before the opponent's turn opens.
    let mut e = Engine::restore(e.snapshot(), &r);
    assert!(restriction_active(
        e.committed(),
        &r,
        10,
        Restriction::Unsuspend
    ));
    let mut steps = 0;
    while (e.committed().turn != 1 || e.committed().phase != Phase::Main) && steps < 20 {
        steps += 1;
        let step = e.act(if e.committed().phase == Phase::Main {
            Action::Pass
        } else {
            Action::AdvancePhase
        });
        assert_eq!(
            step,
            StepResult::Idle,
            "unexpected decision while handing over"
        );
    }
    assert!(steps < 20, "reached the restricted opponent main phase");
    assert!(
        carrier_of(e.committed()).suspended,
        "the opponent phase was also blocked"
    );
    assert!(
        e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .unwrap()
            .suspended
    );

    while (e.committed().turn != 0 || e.committed().phase != Phase::Main) && steps < 40 {
        steps += 1;
        let step = e.act(if e.committed().phase == Phase::Main {
            Action::Pass
        } else {
            Action::AdvancePhase
        });
        assert_eq!(
            step,
            StepResult::Idle,
            "unexpected decision while handing over"
        );
    }
    assert!(
        steps < 40,
        "passed the opponent turn end that ages the restriction"
    );
    let mut restored = e.committed().clone();
    events_of(
        &mut restored,
        &r,
        vec![
            crate::OpData::Unsuspend { iid: 10 },
            crate::OpData::Unsuspend { iid: 11 },
        ],
    );
    assert!(
        !carrier_of(&restored).suspended,
        "effect unsuspend returns after expiration"
    );
    assert!(
        !restored.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .unwrap()
            .suspended
    );
}

fn carrier_of_mut(g: &mut Game) -> &mut Instance {
    g.players[1]
        .battle
        .iter_mut()
        .find(|i| i.iid == 10)
        .expect("carrier")
}
