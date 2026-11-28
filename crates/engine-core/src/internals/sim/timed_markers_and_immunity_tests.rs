//! Delayed unsuspend markers check source immunity when they execute.
//! Extra Alliance copies use the normal keyword modifier fold.
//!
//! Consumption differs by marker family because their printed WINDOWS differ:
//! * a skip marker names ONE moment — "doesn't unsuspend during its owner's NEXT unsuspend
//!   phase" — so a dormant marker is still SPENT at that phase; keeping it would fire it at a
//!   later unsuspend phase the card never named. (Q2416 corroborates the shape: the DP gate is
//!   re-judged at the phase and the marker goes either way.)
//! * an `AllianceExtra` grant runs "for the turn" and can serve several attacks, so §15-15-5's
//!   fourth bullet describes a stretch in which the attacker is not considered to HAVE it, not
//!   one in which it is spent: an attack under immunity neither fires nor consumes it, and it
//!   fires at a later attack if the immunity lapses first (Q6276 "immediately starts affecting").
//!   The `Duration::ThisTurn` / `Duration::Permanent` split mirrors the same difference.
//!
//! Fail-open contract: a marker with no provenance (a rule marker, or a save predating)
//! is never dormant — the legacy behaviour.

use crate::*;

fn inst(iid: Iid, stack: &[&str], suspended: bool) -> Instance {
    Instance {
        iid,
        stack: stack
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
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

/// The marker carrier in the unsuspend tests (5000 DP, i.e. AT the DP-conditioned cap).
static CARRIER: CardDef = dgm("T390-CAR", 5000);
/// ＜Alliance＞ attacker and its allies (ALNC_ATK / ALNC_ALLY fixtures).
static ATTACKER: CardDef = CardDef {
    properties: &[Property::Alliance],
    ..dgm("T390-ATK", 3000)
};
static ALLY: CardDef = dgm("T390-ALLY", 2000);
/// A small suspended defender, so the attack targets a Digimon (no security involved).
static TARGET: CardDef = dgm("T390-TGT", 1000);

fn reg() -> Registry {
    Registry::new(vec![&CARRIER, &ATTACKER, &ALLY, &TARGET])
}

/// The provenance of an effect run by `granter` from a source of effect type `ty` — exactly what
/// `Sim::effect_buff` records at the three markers' one landing site each.
fn prov(granter: Pid, ty: EffectType) -> Option<EffectProvenance> {
    Some(EffectProvenance {
        source_iid: None,
        granter,
        source_types: EffectTypeSet::of(ty),
    })
}

/// A source-independent rule protection for the marker fixtures.
fn immune_all() -> Buff {
    Buff::rule(
        BuffKind::Immune(Immunity::OpponentAllEffects),
        crate::DurationData::Permanent,
    )
}

// ───────────────────────────── unsuspend-loop execution point ─────────────────────────────

/// p1's turn about to run p1's unsuspend phase — the phase the markers' window names.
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
    let r = reg();
    let mut e = Engine::new(g, &r);
    let mut step = e.act(Action::AdvancePhase);
    let mut guard = 0;
    while step == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        step = e.answer_choice(Answer::Bool(true));
    }
    assert_eq!(step, StepResult::Idle);
    e.committed().clone()
}

fn carrier_of(g: &Game) -> &Instance {
    g.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("carrier")
}

fn skip_marker_count(i: &Instance) -> usize {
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

#[test]
fn a_dormant_skip_marker_does_not_keep_the_digimon_suspended() {
    // §15-15-5 first sentence: the carrier is unaffected by the opponent effect that landed the
    // marker, so the skip processing does not execute — it unsuspends like anyone else.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(0, EffectType::Digimon),
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(!c.suspended, "the barred marker cannot keep it suspended");
    assert_eq!(
        skip_marker_count(c),
        0,
        "the marker's window (this phase) is spent regardless — consumed, not deferred"
    );
}

#[test]
fn a_live_skip_marker_keeps_the_digimon_suspended_without_immunity() {
    // The other half of the pair: the same effect-landed marker, no immunity → it skips.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(0, EffectType::Digimon),
    ));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "no immunity → the marker skips this phase");
    assert_eq!(skip_marker_count(c), 0, "one-shot marker consumed");
}

#[test]
fn an_own_side_skip_marker_still_skips_under_opponent_scoped_immunity() {
    // The immunity's own PRINTED wording scopes it to the holder's OPPONENT's effects (a
    // per-card fact, not a general rule number) — an own-side drawback marker (granter ==
    // owner) is outside that scope and must still skip.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(1, EffectType::Digimon),
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "an own-side marker is never barred");
    assert_eq!(skip_marker_count(c), 0, "and is consumed as always");
}

#[test]
fn an_option_sourced_skip_marker_is_live_under_digimon_only_immunity() {
    // The source-type half of the criterion: "isn't affected by your opponent's DIGIMON" does
    // not bar an Option-sourced marker.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(0, EffectType::Option),
    ));
    carrier.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::OpponentDigimonEffects),
        crate::DurationData::Permanent,
    ));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    assert!(
        carrier_of(&after).suspended,
        "a Digimon-only immunity does not bar an Option-sourced marker"
    );
}

#[test]
fn a_live_marker_still_skips_beside_a_dormant_one() {
    // Per-marker verdicts on ONE carrier: the opponent's marker is dormant (spent without
    // effect), the own-side one is live (skips). Both are gone after the phase.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(0, EffectType::Digimon), // opponent's → dormant under the immunity
    ));
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent,
        prov(1, EffectType::Digimon), // own side → live
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "the live marker still skips");
    assert_eq!(
        skip_marker_count(c),
        0,
        "the dormant marker is spent at its phase too — it must not defer to a LATER phase"
    );
}

#[test]
fn a_dormant_dp_conditioned_marker_lets_a_low_dp_digimon_unsuspend() {
    // G6's marker with the DP gate HOLDING (5000 ≤ 5000) — only the §15-15-5 bar explains an
    // unsuspend here.
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspendIfDpAtMost(5000),
        crate::DurationData::Permanent,
        prov(0, EffectType::Digimon),
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(!c.suspended, "DP ≤ cap but the marker's effect is barred");
    assert_eq!(
        skip_marker_count(c),
        0,
        "spent at the one phase its text names, gate held or not (Q2416's shape)"
    );
}

#[test]
fn a_live_dp_conditioned_marker_still_skips_a_low_dp_digimon() {
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::from_effect(
        BuffKind::SkipUnsuspendIfDpAtMost(5000),
        crate::DurationData::Permanent,
        prov(0, EffectType::Digimon),
    ));
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(c.suspended, "no immunity → the DP-conditioned skip holds");
    assert_eq!(
        skip_marker_count(c),
        0,
        "spent at the one phase its text names, gate held or not (Q2416's shape)"
    );
}

// ───────────────────────────── alliance_step execution point ─────────────────────────────

/// p0's turn, main phase: attacker (iid 1) + two eligible allies (2, 3) vs p1's suspended
/// 1000-DP Digimon (iid 9). Returns the committed game plus how many ally picks were asked —
/// one per ＜Alliance＞ fire, the direct pump count.
fn run_alliance_attack(attacker_buffs: Vec<Buff>, ally_picks: &[Iid]) -> (Game, usize) {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 5;
    g.next_iid = 100;
    let mut atk = inst(1, &["T390-ATK"], false);
    atk.buffs = attacker_buffs;
    g.players[0].battle.push(atk);
    g.players[0].battle.push(inst(2, &["T390-ALLY"], false));
    g.players[0].battle.push(inst(3, &["T390-ALLY"], false));
    g.players[1].battle.push(inst(9, &["T390-TGT"], true));
    let mut e = Engine::new(g, &r);
    let mut step = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Digimon(9),
    });
    let mut picks = ally_picks.iter();
    let mut asked = 0usize;
    let mut guard = 0;
    while step == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        step = match kind {
            DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
            DecisionKind::ChooseDigimon { .. } => {
                asked += 1;
                e.answer_choice(Answer::Iids(
                    picks.next().map(|&i| vec![i]).unwrap_or_default(),
                ))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(step, StepResult::Idle);
    (e.committed().clone(), asked)
}

fn alliance_grant_count(g: &Game) -> usize {
    g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .map(|i| {
            i.buffs
                .iter()
                .filter(|b| matches!(b.kind, BuffKind::AllianceExtra(_)))
                .count()
        })
        .unwrap_or(0)
}

fn suspended_allies(g: &Game) -> usize {
    g.players[0]
        .battle
        .iter()
        .filter(|i| (i.iid == 2 || i.iid == 3) && i.suspended)
        .count()
}

#[test]
fn a_dormant_alliance_extra_grant_does_not_fire_and_is_not_consumed() {
    // §15-15-5 fourth bullet: while immune to the granter's effects the attacker "isn't
    // considered to have" the extra-fire grant — one pump only. The grant is NOT spent: it
    // stays (aging normally) and may fire at a later attack once the immunity lapses.
    let (g, asked) = run_alliance_attack(
        vec![
            Buff::from_effect(
                BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
                prov(1, EffectType::Digimon), // the OPPONENT's effect granted it
            ),
            immune_all(),
        ],
        &[2],
    );
    assert_eq!(asked, 1, "plain ＜Alliance＞ only — no extra fire");
    assert_eq!(suspended_allies(&g), 1, "one ally suspended, not two");
    assert_eq!(
        alliance_grant_count(&g),
        1,
        "the dormant grant is kept, not consumed by an attack it could not touch"
    );
}

#[test]
fn a_live_alliance_extra_grant_fires_twice_without_immunity() {
    // The same opponent-granted marker with no immunity: two fires, then consumed.
    let (g, asked) = run_alliance_attack(
        vec![Buff::from_effect(
            BuffKind::AllianceExtra(1),
            crate::DurationData::ThisTurn,
            prov(1, EffectType::Digimon),
        )],
        &[2, 3],
    );
    assert_eq!(asked, 2, "＜Alliance＞ fires twice");
    assert_eq!(suspended_allies(&g), 2, "both allies suspended");
    assert_eq!(
        alliance_grant_count(&g),
        1,
        "the grant remains for later attacks this turn"
    );
}

#[test]
fn an_own_side_alliance_extra_grant_fires_under_opponent_scoped_immunity() {
    // BT19-091's real shape: the grant is the attacker's OWN side's — outside the scope the
    // immunity's printed wording names ("your opponent's effects"), so nothing changes.
    let (g, asked) = run_alliance_attack(
        vec![
            Buff::from_effect(
                BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
                prov(0, EffectType::Option),
            ),
            immune_all(),
        ],
        &[2, 3],
    );
    assert_eq!(asked, 2, "an own-side grant is never barred");
    assert_eq!(suspended_allies(&g), 2, "both allies suspended");
    assert_eq!(alliance_grant_count(&g), 1, "the turn-long grant remains");
}

#[test]
fn alliance_duration_preserves_both_a_dormant_and_a_live_grant() {
    // Only the live copy can fire; both copies keep their declared duration.
    let (g, asked) = run_alliance_attack(
        vec![
            Buff::from_effect(
                BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
                prov(0, EffectType::Option), // own side → live
            ),
            Buff::from_effect(
                BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
                prov(1, EffectType::Digimon), // opponent's → dormant under the immunity
            ),
            immune_all(),
        ],
        &[2, 3],
    );
    assert_eq!(
        asked, 2,
        "1 base + 1 live extra — the dormant grant adds nothing"
    );
    assert_eq!(suspended_allies(&g), 2);
    assert_eq!(
        alliance_grant_count(&g),
        2,
        "both live and dormant grants retain their duration"
    );
}

#[test]
fn two_dormant_skip_markers_on_one_carrier_are_both_cleared() {
    // The retain is a SWEEP, not a "remove one": two barred markers — one from an opponent
    // Digimon, one from an opponent Option, i.e. distinct provenances, plus a third that
    // duplicates the first — all go at this phase. A per-position removal would leave the
    // extras behind to fire at a phase no card named.
    let mut carrier = inst(10, &["T390-CAR"], true);
    for p in [
        prov(0, EffectType::Digimon),
        prov(0, EffectType::Digimon),
        prov(0, EffectType::Option),
    ] {
        carrier.buffs.push(Buff::from_effect(
            BuffKind::SkipUnsuspend,
            crate::DurationData::Permanent,
            p,
        ));
    }
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(!c.suspended, "no barred marker can keep it suspended");
    assert_eq!(
        skip_marker_count(c),
        0,
        "all three barred markers are spent at their one named phase, not just the first"
    );
}

// ───────────── Q6275: the immunity arrives AFTER the marker, through real actions ─────────────

/// p0's aggressor: a `[Main]` box landing the ST9-11 marker on the opponent's only Digimon.
fn mark_opponent(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(
        ctx.all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|iid| crate::OpData::SkipNextUnsuspend { iid })
            .collect(),
    ))
}

static MARKER_MAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| mark_opponent(ctx),
        },
    )],
    ..dgm("T390-MRK", 6000)
};

/// p1's carrier: a `[Start of Your Turn]` box granting ITSELF "isn't affected by your opponent's
/// effects" — §6-2-1-1 puts it strictly after the marker landed and strictly before the
/// unsuspend loop reads it.
fn grant_self_immunity(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(crate::OutcomeData::Nothing);
    };
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GrantImmunity {
            targets: vec![self_iid.clone()],
            immunity: Immunity::OpponentAllEffects,
            duration: crate::DurationData::ThisTurn,
        },
    ]))
}

static LATE_IMMUNE: CardDef = CardDef {
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| grant_self_immunity(ctx),
        },
    )],
    ..dgm("T390-LATE", 5000)
};

#[test]
fn an_immunity_gained_after_the_marker_landed_still_bars_it_at_the_phase() {
    // Q6275 end to end: the marker lands on a carrier with NO immunity, the carrier acquires one
    // only at the start of its own turn, and the unsuspend loop — asking live rather than
    // reading a verdict stamped at apply time — lets it unsuspend anyway.
    let r = Registry::new(vec![
        &CARRIER,
        &ATTACKER,
        &ALLY,
        &TARGET,
        &MARKER_MAIN,
        &LATE_IMMUNE,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(inst(1, &["T390-MRK"], false));
    g.players[1].battle.push(inst(10, &["T390-LATE"], true));
    g.players[0].deck = vec!["T390-CAR".into(); 8];
    g.players[1].deck = vec!["T390-CAR".into(); 8];
    let mut e = Engine::new(g, &r);

    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let mid = carrier_of(e.committed());
    assert_eq!(skip_marker_count(mid), 1, "the marker landed (Q6274)");
    assert!(
        !mid.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Immune(_))),
        "and it landed on a carrier that is NOT yet immune — the immunity comes later"
    );

    // Hand the turn over (§6-5-1) — the engine then opens p1's turn, whose unsuspend phase
    // fires the `[Start of Your Turn]` grant first (§6-2-1-1) and only then reads the marker.
    let mut step = e.act(Action::Pass);
    let mut guard = 0;
    while step == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        step = match kind {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(step, StepResult::Idle);
    let c = carrier_of(e.committed());
    assert_eq!(e.committed().turn, 1, "p1's turn actually started");
    assert!(
        c.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentAllEffects))),
        "the [Start of Your Turn] grant did land before the unsuspend loop ran"
    );
    assert!(
        !c.suspended,
        "Q6275: an immunity acquired after the marker still bars it, because the question is \
         asked at the execution point"
    );
    assert_eq!(
        skip_marker_count(c),
        0,
        "and the marker is spent at that phase"
    );
}

// ───────────── the fail-OPEN half: a marker with NO provenance (`None`) ─────────────
//
// Every test above hands the judge a `Some(provenance)`, so all of them keep passing if
// `one_shot_marker_is_dormant`'s `prov.is_some_and(…)` is flipped to `prov.map_or(true, …)` —
// i.e. if a marker with nothing to attribute starts counting as DORMANT. The direction is a real
// decision, not a detail of the `Option` combinator: fail-CLOSED would silence every rule marker
// sitting on an immune carrier, which is the opposite of what "isn't affected by your opponent's
// EFFECTS" says about a marker no effect put there. These two tests are that direction's only
// coverage inside this module.

/// A rule-produced marker (`Buff::rule` — `by_effect: None`) on a carrier immune to ALL of the
/// opponent's effects. Nothing to attribute ⇒ nothing for §15-15-5 to bar ⇒ it still skips.
#[test]
fn a_rule_marker_with_no_provenance_still_skips_under_full_immunity() {
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::rule(
        BuffKind::SkipUnsuspend,
        crate::DurationData::Permanent, // one-shot: aging runs at end of turn, after this phase
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        c.suspended,
        "a marker with no effect behind it is never dormant — the immunity has nothing to bar"
    );
    assert_eq!(skip_marker_count(c), 0, "and it is spent at its one phase");
}

/// The same fail-open verdict at the OTHER call site — the G6 DP-conditioned marker, whose
/// branch asks the judge separately (its own `&&` beside the DP gate). The carrier is AT the cap
/// (5000 ≤ 5000), so only a dormancy verdict could let it unsuspend.
#[test]
fn a_rule_dp_conditioned_marker_with_no_provenance_still_skips_under_full_immunity() {
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(Buff::rule(
        BuffKind::SkipUnsuspendIfDpAtMost(5000),
        crate::DurationData::Permanent,
    ));
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        c.suspended,
        "DP ≤ cap and nothing to attribute — the marker holds despite the immunity"
    );
    assert_eq!(skip_marker_count(c), 0, "and is spent as always");
}

/// The other producer of `None`: a save written BEFORE `Buff::by_effect` existed, which
/// `#[serde(default)]` resumes as `None`. Constructible only through deserialization (the field
/// is private and has no `Default` to fall through to), and it must land on the same fail-open
/// verdict — otherwise loading an old paused match would silently unsuspend a marked Digimon.
#[test]
fn a_pre_provenance_save_resumes_its_marker_fail_open() {
    let legacy: Buff =
        serde_json::from_str(r#"{"keyword_id":0,"kind":"SkipUnsuspend","duration":"Permanent"}"#)
            .expect(
                "a buff stored before effect attribution (no `by_effect` key) still deserializes",
            );
    let mut carrier = inst(10, &["T390-CAR"], true);
    carrier.buffs.push(legacy);
    carrier.buffs.push(immune_all());
    let after = run_unsuspend_phase(unsuspend_board(carrier));
    let c = carrier_of(&after);
    assert!(
        c.suspended,
        "a resumed pre-provenance marker is never dormant either"
    );
    assert_eq!(skip_marker_count(c), 0, "and is spent at its one phase");
}
