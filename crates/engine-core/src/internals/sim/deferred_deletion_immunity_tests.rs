//! The two `sim/turn.rs` gaps (l3 H10 and H8).
//!
//! **H10 — one phase, one verdict.** A plain `BuffKind::SkipUnsuspend` marker is spent at the
//! unsuspend phase its printed text names ("its owner's NEXT unsuspend phase"), even when an A3
//! `Restriction::Unsuspend` is what actually kept the Digimon suspended there. the
//! restriction branch was tested FIRST, so the marker rode on to a later phase — a phase no card
//! named — while the DP-conditioned marker (G6) and the dormant sweep already spent
//! unconditionally at the same instant. No official ruling exists (see the spec); the rules analogy
//! is §15-14-1's "counts as used even if the processing can't be carried out".
//!
//! **H8 — a delayed deletion keeps its acting player.** The end-of-turn delete drains
//! (`apply_pending_eot_deletes`, and the `FutureLeaveKind::Delete` arm of `drain_future_leaves`)
//! used to pass `by_player: None`, so §15-1-3's opponent-scoped `Immunity::DeletionByOpponentEffects`
//! could not see an OPPONENT-scheduled end-of-turn deletion for what it was. The scheduling effect's
//! controller now rides the pending entry into the drain.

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

/// Drive the engine to `Idle`, answering any incidental decision pessimistically (the
/// `own_turn_scheduled_leave_tests` convention).
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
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

// ══════════════════════ H10: the skip marker and the "can't unsuspend" branch ══════════════════

static CARRIER: CardDef = dgm("T395-CAR", 5000);

fn h10_reg() -> Registry {
    Registry::new(vec![&CARRIER])
}

/// The ST9-11 marker as a real effect lands it: an OPPONENT (p0) effect's one-shot on p1's
/// Digimon. No immunity on the board, so dormancy question answers "live".
fn live_marker() -> Buff {
    Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        Some(EffectProvenance {
            source_iid: None,
            granter: 0,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        }),
    )
}

/// The A3 "can't unsuspend" restriction (ST17-08/12), as a rule buff — a restriction is a
/// continuous `Modifier`, never itself immunity-gated, so its provenance is irrelevant here.
fn cant_unsuspend() -> Buff {
    Buff::rule(
        BuffKind::Restrict(Restriction::Unsuspend),
        crate::DurationData::Permanent,
    )
}

/// p1's turn, about to run p1's unsuspend phase — the phase the marker's window names.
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
    let r = h10_reg();
    let mut e = Engine::new(g, &r);
    let step = e.act(Action::AdvancePhase);
    assert_eq!(drive(&mut e, step), StepResult::Idle);
    e.committed().clone()
}

fn carrier_of(g: &Game) -> &Instance {
    g.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("carrier")
}

fn skip_markers(i: &Instance) -> usize {
    i.buffs
        .iter()
        .filter(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        .count()
}

/// Take the board a phase left behind and set it up to run ANOTHER unsuspend phase, with the A3
/// restriction lifted (its "until …" window has ended). The point of the second phase is what the
/// marker does there — nothing, if it was spent at the first.
fn next_phase_without_restriction(mut g: Game) -> Game {
    g.phase = Phase::Unsuspend;
    g.turn = 1;
    g.turn_count += 2;
    for i in g.players[1].battle.iter_mut() {
        i.buffs
            .retain(|b| !matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)));
    }
    g
}

#[test]
fn a_live_skip_marker_is_spent_at_a_phase_a_restriction_kept_it_suspended_through() {
    // The H10 pair, leg 1: marker + "can't unsuspend" on the same carrier. The phase its text
    // names happened; the marker is spent there whichever of the two decided the suspend.
    let mut carrier = inst(10, "T395-CAR", true);
    carrier.buffs.push(live_marker());
    carrier.buffs.push(cant_unsuspend());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the A3 restriction still keeps it suspended");
    assert_eq!(
        skip_markers(c),
        0,
        "and the marker is spent at that same phase — it does not ride on to a later one"
    );

    // Leg 2: the restriction's window ends, the next unsuspend phase arrives — and finds nothing
    // left to skip. (the marker was still here and stole this phase too.)
    let later = run_unsuspend_phase(next_phase_without_restriction(after));
    let c = carrier_of(&later);
    assert!(
        !c.suspended,
        "no marker survives to skip a phase the card never named"
    );
    assert_eq!(skip_markers(c), 0);
}

#[test]
fn a_live_skip_marker_without_a_restriction_skips_exactly_one_phase() {
    // The control: same marker, no restriction. Unchanged behaviour — skip once, spent, and the
    // NEXT phase unsuspends normally. (This is what the pair above must converge on.)
    let mut carrier = inst(10, "T395-CAR", true);
    carrier.buffs.push(live_marker());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the marker skipped this phase");
    assert_eq!(skip_markers(c), 0, "one-shot: consumed");

    let later = run_unsuspend_phase(next_phase_without_restriction(after));
    assert!(
        !carrier_of(&later).suspended,
        "the phase after the marker's is a normal unsuspend"
    );
}

#[test]
fn a_restriction_alone_is_not_consumed_by_the_phase() {
    // The other half of the branch: the restriction is a TIMED continuous modifier, not a
    // one-shot — the phase must not eat it (it ages on its own duration).
    let mut carrier = inst(10, "T395-CAR", true);
    carrier.buffs.push(cant_unsuspend());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "can't unsuspend");
    assert!(
        c.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
        "the restriction survives the phase — only the one-shot markers are spent here"
    );
}

// ══════════════════════ H8: the end-of-turn delete drains name their actor ══════════════════════

/// The victim: "can't be deleted by your opponent's effects" (§15-1-3's opponent-scoped form).
static VICTIM: CardDef = dgm("T395-VIC", 3000);

/// p0's `[Main]` scheduling an end-of-turn deletion of the OPPONENT's Digimon (iid 9).
static SCHED_OPP: CardDef = CardDef {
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
                        iid: _ctx.game.test_reference(9),
                    },
                ]))
            },
        },
    )],
    ..dgm("T395-SOP", 6000)
};

/// p0's `[Main]` scheduling an end-of-turn deletion of its OWN side's Digimon (iid 2) — the
/// BT6-087/088 shape.
static SCHED_OWN: CardDef = CardDef {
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
                        iid: _ctx.game.test_reference(2),
                    },
                ]))
            },
        },
    )],
    ..dgm("T395-SOW", 6000)
};

fn h8_reg() -> Registry {
    Registry::new(vec![&VICTIM, &SCHED_OPP, &SCHED_OWN])
}

fn immune_to_opponent_deletion() -> Buff {
    Buff::rule(
        BuffKind::Immune(Immunity::DeletionByOpponentEffects),
        crate::DurationData::Permanent,
    )
}

/// p0's main phase, turn_count 4, with decks stocked so the handover's draw is safe.
fn p0_turn_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].deck = vec!["T395-VIC".into(); 8];
    g.players[1].deck = vec!["T395-VIC".into(); 8];
    g
}

fn alive(g: &Game, p: Pid, iid: Iid) -> bool {
    g.players[p].battle.iter().any(|i| i.iid == iid)
}

#[test]
fn an_opponent_scheduled_end_of_turn_delete_is_barred_by_the_opponent_scoped_immunity() {
    // p0's effect schedules the deletion of p1's Digimon. A turn's delay does not launder whose
    // effect it is: at the drain the deletion is still p0's, and p1's "can't be deleted by your
    // opponent's effects" stops it.
    let reg = h8_reg();
    let mut g = p0_turn_game();
    g.players[0].battle.push(inst(1, "T395-SOP", false));
    let mut victim = inst(9, "T395-VIC", false);
    victim.buffs.push(immune_to_opponent_deletion());
    g.players[1].battle.push(victim);
    let mut e = Engine::new(g, &reg);

    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(
            c.pending_eot_deletes.len(),
            1,
            "the deletion is queued, not run mid-turn"
        );
        assert_eq!(
            c.pending_eot_deletes[0].by_player,
            Some(0),
            "and the queue records WHOSE effect scheduled it"
        );
    }

    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert!(
        alive(c, 1, 9),
        "the opponent-scheduled end-of-turn deletion is barred by §15-1-3"
    );
    assert!(
        c.pending_eot_deletes.is_empty(),
        "the queue is drained either way — a barred deletion is not retried later"
    );
}

#[test]
fn an_own_side_scheduled_end_of_turn_delete_still_deletes_through_that_immunity() {
    // The other direction of the same immunity, on an identical victim: p0's effect scheduling
    // the deletion of p0's OWN Digimon (the BT6-087/088 "delete that Digimon at end of turn"
    // drawback) is not "your opponent's effects", so it goes through.
    let reg = h8_reg();
    let mut g = p0_turn_game();
    g.players[0].battle.push(inst(1, "T395-SOW", false));
    let mut victim = inst(2, "T395-VIC", false);
    victim.buffs.push(immune_to_opponent_deletion());
    g.players[0].battle.push(victim);
    let mut e = Engine::new(g, &reg);

    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().pending_eot_deletes[0].by_player,
        Some(0),
        "own-side schedule: the actor is the victim's own controller"
    );

    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    assert!(
        !alive(e.committed(), 0, 2),
        "an own-side scheduled deletion is not barred by the opponent-scoped immunity"
    );
}

// ── the same pair for the `pending_future_leaves` delete drain ──

/// p0's turn about to end, with an immune victim (iid 9) on p0's field.
fn future_leave_board() -> Game {
    let mut g = p0_turn_game();
    let mut victim = inst(9, "T395-VIC", false);
    victim.buffs.push(immune_to_opponent_deletion());
    g.players[0].battle.push(victim);
    g
}

#[test]
fn an_opponent_scheduled_future_leave_delete_is_barred_by_the_opponent_scoped_immunity() {
    // The `OpponentTurnEnd` shape: p1 scheduled it, and it fires at the end of p1's opponent's
    // (p0's) turn — against p0's Digimon, i.e. an opponent's effect.
    let reg = h8_reg();
    let mut g = future_leave_board();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 1,
        when_turn_count: 4,
        iid: 9,
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OpponentTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert!(
        alive(c, 0, 9),
        "the opponent-scheduled leave is barred by §15-1-3"
    );
    assert!(
        c.pending_future_leaves.is_empty(),
        "the entry still fired (and was drained) — the immunity stopped the deletion, not the drain"
    );
}

#[test]
fn an_own_side_scheduled_future_leave_delete_still_deletes_through_that_immunity() {
    // The `OwnTurnEnd` shape (EX10-072 ＜Delay＞): the controller IS the victim's owner.
    let reg = h8_reg();
    let mut g = future_leave_board();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 0,
        when_turn_count: 4,
        iid: 9,
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OwnTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    assert!(
        !alive(e.committed(), 0, 9),
        "an own-side scheduled leave is not barred by the opponent-scoped immunity"
    );
}

// ══════════ H8 triage: the SAME actor question on the other three consumers ══════════
//
// `by_player` is not only §15-1-3's channel. Three §16 keywords read it to decide whether a leave
// is "by an opponent's effect" (＜Guard＞ §16-45) or "other than by one of your own effects"
// (＜Partition＞ §16-29, ＜Scapegoat＞ §16-32) — and none of them consults `source`, so the
// `source: None` the drains pass does NOT make the actor moot.

/// A protector: ＜Guard＞ (§16-45) lets its controller delete IT to stop another of their Digimon
/// leaving the battle area by an OPPONENT's effect.
static GUARDIAN: CardDef = CardDef {
    properties: &[Property::Guard],
    ..dgm("T395-GRD", 4000)
};

/// §16-32 ＜Scapegoat＞: prevents THIS Digimon's deletion by deleting another of its controller's
/// Digimon — but only "other than by one of your effects".
static SCAPEGOAT: CardDef = CardDef {
    properties: &[Property::Scapegoat],
    ..dgm("T395-SCP", 3000)
};

/// A red Lv.3 under-card, the specified card of the ＜Partition＞ slot below.
static UNDER: CardDef = CardDef {
    level: CardNumber::new(3),
    ..dgm("T395-UND", 2000)
};

/// §16-29 ＜Partition (red Lv.3)＞: on leaving other than by battle or one of ITS controller's own
/// effects, its controller may play the specified digivolution card for free.
static PARTITIONER: CardDef = CardDef {
    properties: &[Property::Partition {
        specs: &[PartitionSpec {
            colors: &[Color::Red],
            level: Some(3),
            name: None,
        }],
    }],
    ..dgm("T395-PRT", 5000)
};

fn kw_reg() -> Registry {
    Registry::new(vec![
        &VICTIM,
        &SCHED_OPP,
        &SCHED_OWN,
        &GUARDIAN,
        &SCAPEGOAT,
        &UNDER,
        &PARTITIONER,
    ])
}

/// Drive to `Idle` while RECORDING every decision the engine asked. What these tests assert is
/// which reactions were OFFERED, so the answers stay uniformly declining.
fn drive_recording(e: &mut Engine<'_>, mut r: StepResult) -> (StepResult, Vec<DecisionKind>) {
    let mut seen: Vec<DecisionKind> = Vec::new();
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        if let Some(k) = kind.clone() {
            seen.push(k);
        }
        r = match kind {
            Some(DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseCards { .. }) => {
                e.answer_choice(Answer::Indices(vec![]))
            }
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    (r, seen)
}

/// Was `iid` offered as a pickable Digimon in any window (the sacrifice/protector prompts)?
fn offered(seen: &[DecisionKind], iid: Iid) -> bool {
    seen.iter()
        .any(|k| matches!(k, DecisionKind::ChooseDigimon { options, .. } if options.contains(&iid)))
}

// ── ＜Guard＞ × the `ReturnTopToHand` drain ──

/// p1's turn, about to end, with p0's victim (iid 9) and p0's ＜Guard＞ protector (iid 10) out.
fn guard_board() -> Game {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = -3; // §16-16: p1 is the acting player on p1's turn
    g.next_iid = 100;
    g.players[0].battle.push(inst(9, "T395-VIC", false));
    g.players[0].battle.push(inst(10, "T395-GRD", false));
    g.players[0].deck = vec!["T395-VIC".into(); 8];
    g.players[1].deck = vec!["T395-VIC".into(); 8];
    g
}

#[test]
fn an_own_side_scheduled_return_does_not_offer_guard() {
    // The BT16-084/085/088 shape: p0's own effect scheduled "at the next end of your opponent's
    // turn, return it to the hand" against p0's own Digimon. §16-45 ＜Guard＞ answers only an
    // OPPONENT's effect, so no protector may be offered — even though the drain runs on p1's turn.
    let reg = kw_reg();
    let mut g = guard_board();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 0,
        when_turn_count: 4,
        iid: 9,
        kind: FutureLeaveKind::ReturnTopToHand,
        at: FutureLeaveAt::OpponentTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    let (r, seen) = drive_recording(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert!(
        !offered(&seen, 10),
        "＜Guard＞ must not be offered against the controller's OWN scheduled return, got {seen:?}"
    );
    assert!(!alive(e.committed(), 0, 9), "and the return still happened");
}

#[test]
fn an_opponent_scheduled_return_still_offers_guard() {
    // The other direction on the same drain: p1 scheduled the return of p0's Digimon, so it IS an
    // opponent's effect and p0's ＜Guard＞ protector must be offered.
    let reg = kw_reg();
    let mut g = guard_board();
    g.pending_future_leaves.push(FutureLeave {
        repeat: false,
        controller: 1,
        when_turn_count: 4,
        iid: 9,
        kind: FutureLeaveKind::ReturnTopToHand,
        at: FutureLeaveAt::OwnTurnEnd,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(r, StepResult::AwaitDecision);
    assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 9));
    assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 10));
}

// ── ＜Scapegoat＞ / ＜Partition＞ × the `pending_eot_deletes` drain ──

/// p0's turn, about to end, with p0's ＜Scapegoat＞ Digimon (iid 2), a sacrifice candidate (iid 3)
/// and a ＜Partition＞ Digimon (iid 4) whose stack carries the specified red Lv.3 under-card.
fn own_keyword_board() -> Game {
    let mut g = p0_turn_game();
    g.players[0].battle.push(inst(2, "T395-SCP", false));
    g.players[0].battle.push(inst(3, "T395-VIC", false));
    let mut part = inst(4, "T395-PRT", false);
    *part.stack_mut() = vec!["T395-UND".into(), "T395-PRT".into()];
    g.players[0].battle.push(part);
    g
}

fn run_eot_delete(iid: Iid, by_player: Option<Pid>) -> (Game, Vec<DecisionKind>) {
    let reg = kw_reg();
    let mut g = own_keyword_board();
    g.pending_eot_deletes.push(PendingEotDelete {
        expires_turn: None,
        iid,
        by_player,
        by: None,
    });
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    let (r, seen) = drive_recording(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    (e.committed().clone(), seen)
}

#[test]
fn an_own_side_scheduled_eot_delete_does_not_offer_scapegoat() {
    // §16-32 fires "other than by one of YOUR effects". the drain said `None`
    // (a rule deletion), so an own-side scheduled deletion — the BT6-087/088 drawback — could be
    // paid off with an ally. It is the controller's own effect; ＜Scapegoat＞ must stay silent.
    let (c, seen) = run_eot_delete(2, Some(0));
    assert!(
        !offered(&seen, 3),
        "no ＜Scapegoat＞ sacrifice window against your own scheduled deletion, got {seen:?}"
    );
    assert!(!alive(&c, 0, 2), "the scheduled deletion went through");
    assert!(alive(&c, 0, 3), "and no ally was sacrificed");
}

#[test]
fn an_opponent_scheduled_eot_delete_still_offers_scapegoat() {
    // The paired direction: the same drain, the same victim, an OPPONENT's schedule → §16-32 does
    // answer, and the sacrifice candidate is offered.
    let (_, seen) = run_eot_delete(2, Some(1));
    assert!(
        offered(&seen, 3),
        "＜Scapegoat＞ must still answer an opponent's scheduled deletion, got {seen:?}"
    );
}

#[test]
fn an_own_side_scheduled_eot_delete_does_not_fire_partition() {
    // §16-29's cause carve-out is the same shape: "other than by a battle or one of your own
    // effects". An own-side scheduled deletion is one of your own effects.
    let (c, seen) = run_eot_delete(4, Some(0));
    assert!(
        seen.is_empty(),
        "＜Partition＞ must not even ask against your own scheduled deletion, got {seen:?}"
    );
    assert!(!alive(&c, 0, 4), "the scheduled deletion went through");
}

#[test]
fn an_opponent_scheduled_eot_delete_still_fires_partition() {
    // The paired direction: an opponent's schedule DOES open the ＜Partition＞ window.
    let (_, seen) = run_eot_delete(4, Some(1));
    assert!(
        !seen.is_empty(),
        "＜Partition＞ must still answer an opponent's scheduled deletion"
    );
}
