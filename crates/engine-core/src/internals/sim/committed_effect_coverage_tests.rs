//! -00/C-01 — trace records are provisional until the run that made them commits.
//!
//! The engine resolves every action on a clone of the committed game; a paused run's clone is
//! discarded and replayed from scratch on resume. A trace record that lands the moment it is
//! made therefore outlives drafts the player never completed — and `Engine::probe_choice_warnings`
//! replays (and commits) candidate answers the player never chose at all. These tests pin the
//! two acceptance criteria: a paused, never-resumed run lands nothing, and a probe is silent.
//!
//! They observe the trace's LANDING site (`trace::capture`), not its buffer: a buffer-only
//! assertion would stay green under the exact mutation ("append immediately at `record`") this
//! coverage exists to catch.

use crate::*;

static GATE_PROMPT: PromptRef = PromptRef::new("draw?", "draw?", "draw?", "draw?");

/// `[Main]` "you may draw 1": the pick pauses the first run (nothing has committed), the
/// answered replay produces a card-attributed op (`TRC1#0`).
static TRACE_CARD: CardDef = CardDef {
    number: "TRC1",
    name: "TRC1",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let yes = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                if !yes {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn paused_engine(reg: &Registry) -> Engine<'_> {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.players[0].deck = vec!["D1".into(), "D2".into()];
    g.players[0].battle.push(Instance {
        iid: 1,
        stack: vec!["TRC1".into()],
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    });
    let mut e = Engine::new(g, reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    e
}

#[test]
fn a_paused_never_resumed_run_lands_no_trace() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&TRACE_CARD]);
    let e = paused_engine(&reg);
    // Never resumed: the activation never completed, the board never changed.
    drop(e);
    assert!(
        cap.lines().is_empty(),
        "a paused run's records must die with its draft, but these landed: {:?}",
        cap.lines()
    );
}

#[test]
fn a_committed_run_lands_its_card_attributed_records() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&TRACE_CARD]);
    let mut e = paused_engine(&reg);
    assert!(cap.lines().is_empty(), "nothing may land while paused");
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let lines = cap.lines();
    assert!(
        lines.iter().any(|l| l.contains("TRC1#0")),
        "the committed run must land the card's op record: {lines:?}"
    );
}

///  shape: `CardDef::persistent` only, no `run` handler. `Scope::This` +1000 DP, so
/// any fold over its own instance is a fold it contributes to.
static PASSIVE_CARD: CardDef = CardDef {
    number: "TRM1",
    name: "TRM1",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![]),
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        },
    ],
    ..CardDef::EMPTY
};

/// `[Main]` "delete the Digimon at iid 2" — the deletion's §15-1-3 immunity check folds the
/// target's modifiers INSIDE the run, which is the consultation the MOD record attests.
static DELETER_CARD: CardDef = CardDef {
    number: "TRD1",
    name: "TRD1",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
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

fn instance(iid: Iid, card: &str) -> Instance {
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

fn passive_board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.players[0].battle.push(instance(1, "TRD1"));
    g.players[0].battle.push(instance(2, "TRM1"));
    g
}

/// Acceptance, negative half: the exact reads the server does BETWEEN runs
/// — `legal_actions` and a direct `collect_modifiers` on the committed game — land no MOD record,
/// even though the persistent demonstrably contributes to them. Coverage no action consulted is
/// the false positive `record_mod`'s buffer-only landing exists to remove.
#[test]
fn idle_reads_on_a_committed_game_land_no_mod() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&PASSIVE_CARD, &DELETER_CARD]);
    let g = passive_board();
    let _ = legal_actions(&g, &reg).expect("board query settles");
    let mods = crate::collect_modifiers(&g, &reg, 2);
    assert!(
        mods.contains(&Modifier::Dp(1000)),
        "the persistent IS consulted and contributes to the idle read: {mods:?}"
    );
    assert!(
        cap.lines().is_empty(),
        "an idle read must not land coverage, but these did: {:?}",
        cap.lines()
    );
}

/// Positive half: the same board driven through `Engine` — the deletion's immunity check folds
/// the passive's modifiers inside a run that commits, so its MOD record lands.
#[test]
fn a_committed_run_lands_the_contributing_passives_mod() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&PASSIVE_CARD, &DELETER_CARD]);
    let mut e = Engine::new(passive_board(), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert!(
        e.committed().players[0].battle.iter().all(|i| i.iid != 2),
        "the deletion must actually have resolved"
    );
    assert!(
        cap.lines().iter().any(|l| l.contains("\tMOD\tTRM1#p1\t")),
        "the committed run must land the passive's MOD record: {:?}",
        cap.lines()
    );
    assert!(
        !cap.lines().iter().any(|l| l.contains("\tMOD\tTRM1#p0\t")),
        "an empty sibling entry must not borrow coverage"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// `play_cost_mods` earns its FLD record only when the card's own reduction CHANGED
// what was paid. The old criterion ("this card's reduction > 0") was satisfiable by a discount
// another window's §1-3-9 floor swallowed whole.
// ─────────────────────────────────────────────────────────────────────────────

/// Printed 5, own always-on −2 (the ST9-04 / BT2-099 field shape).
static PC_MODDED: CardDef = CardDef {
    number: "TPM1",
    name: "TPM1",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
    ..CardDef::EMPTY
};

/// A battle-area `WouldBePlayed` reducer: −5 off ANY play, no "by" cost (the ST20-12 window
/// shape, minus the suspend so the poll never pauses).
static PC_REDUCER: CardDef = CardDef {
    number: "TPR1",
    name: "TPR1",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WouldBePlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReducePlayCost(5),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn play_board(with_reducer: bool) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].hand = vec!["TPM1".into()];
    if with_reducer {
        g.players[0].battle.push(instance(1, "TPR1"));
    }
    g
}

/// Negative acceptance (the spec's own example): printed 5, own −2, the window's −5 → paid 0 —
/// and paid 0 without the −2 too. The card's field changed nothing, so it earns nothing.
#[test]
fn a_discount_swallowed_by_another_windows_floor_earns_no_coverage() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&PC_MODDED, &PC_REDUCER]);
    let mut e = Engine::new(play_board(true), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        10,
        "5 − 2 − 5 floors at 0: the play must have been free"
    );
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["TPM1".to_string()]),
        "the play itself completed"
    );
    assert!(
        !cap.lines().iter().any(|l| l.contains("\tFLD\tTPM1\t")),
        "a reduction the floor swallowed changed nothing and must earn no FLD record: {:?}",
        cap.lines()
    );
}

/// Positive control: the same card with no other window — its −2 IS the difference between
/// paying 5 and paying 3, so the record lands.
#[test]
fn a_discount_that_changed_the_paid_amount_earns_coverage() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&PC_MODDED, &PC_REDUCER]);
    let mut e = Engine::new(play_board(false), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 10 - 3, "printed 5 − own 2 = paid 3");
    assert!(
        cap.lines()
            .iter()
            .any(|l| l.contains("\tFLD\tTPM1\t") && l.contains("play_cost_mods")),
        "a reduction that moved the paid amount must land its FLD record: {:?}",
        cap.lines()
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Integration point 1 (/ Lens 2 F6): the `digivolve_cost` attribution now
// emits at EVERY paying mechanism's completion point, not just the standard §8-1 executor.
// One smoke per new emit site: the priced-by card's FLD record lands once the digivolution
// completes through `Engine`.
// ─────────────────────────────────────────────────────────────────────────────

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(1000 * level as i32),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

/// A digivolve source carrying "[Your Turn] reduce the digivolution cost by 2" (ST10-04's shape).
static DCM_SRC: CardDef = CardDef {
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |_| true,
    }],
    ..dgm("TDM1", 3)
};
static PLAIN_SRC: CardDef = dgm("TDS1", 3);
static DNA_INTO: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        cost: 4,
    }],
    ..dgm("TDNA1", 4)
};

fn digivolve_board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].deck = vec!["TDS1".into(); 2];
    g
}

#[test]
fn a_completed_dna_digivolve_lands_the_pricing_sources_fld() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&DCM_SRC, &PLAIN_SRC, &DNA_INTO]);
    let mut g = digivolve_board();
    g.players[0].battle.push(instance(1, "TDM1"));
    g.players[0].battle.push(instance(2, "TDS1"));
    g.players[0].hand = vec!["TDNA1".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::OrderCards { .. }
    ));
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 10 - 2, "DnaReq 4 − source mod 2");
    assert!(
        cap.lines()
            .iter()
            .any(|l| l.contains("\tFLD\tTDM1\t") && l.contains("digivolve_cost")),
        "the completed DNA digivolve must credit the cost-mod source: {:?}",
        cap.lines()
    );
}

static BURST_TAMER: CardDef = CardDef {
    number: "TBT1",
    name: "TBT1",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static BURST_INTO: CardDef = CardDef {
    burst: Some(BurstReq {
        return_tamer: "TBT1",
        from_name: "TDM1",
        cost: 4,
    }),
    ..dgm("TBI1", 7)
};

#[test]
fn a_completed_burst_digivolve_lands_the_pricing_sources_fld() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&DCM_SRC, &PLAIN_SRC, &BURST_TAMER, &BURST_INTO]);
    let mut g = digivolve_board();
    g.players[0].battle.push(instance(1, "TDM1"));
    g.players[0].battle.push(instance(2, "TBT1"));
    g.players[0].hand = vec!["TBI1".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 10 - 2, "burst cost 4 − source mod 2");
    assert!(
        cap.lines()
            .iter()
            .any(|l| l.contains("\tFLD\tTDM1\t") && l.contains("digivolve_cost")),
        "the completed burst digivolve must credit the cost-mod source: {:?}",
        cap.lines()
    );
}

static AF_LINK: CardDef = dgm("TAL1", 4);
static AF_INTO: CardDef = CardDef {
    app_fusion: &[AppFusionReq {
        link_card: "TAL1",
        from_name: "TDM1",
        cost: 4,
    }],
    ..dgm("TAI1", 7)
};

#[test]
fn a_completed_app_fusion_lands_the_pricing_sources_fld() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&DCM_SRC, &PLAIN_SRC, &AF_LINK, &AF_INTO]);
    let mut g = digivolve_board();
    let mut host = instance(1, "TDM1");
    host.links = vec!["TAL1".into()];
    g.players[0].battle.push(host);
    g.players[0].hand = vec!["TAI1".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::AppFusion {
            player: 0,
            hand_idx: 0,
            target: 1,
            link_from: 1,
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        10 - 2,
        "app-fusion cost 4 − source mod 2"
    );
    assert!(
        cap.lines()
            .iter()
            .any(|l| l.contains("\tFLD\tTDM1\t") && l.contains("digivolve_cost")),
        "the completed app fusion must credit the cost-mod source: {:?}",
        cap.lines()
    );
}

#[test]
fn probe_choice_warnings_stays_trace_silent() {
    let cap = crate::trace::capture();
    let reg = Registry::new(vec![&TRACE_CARD]);
    let mut e = paused_engine(&reg);
    // The probe replays the paused action and commits the yes-candidate on a throwaway
    // clone — a "completed action" the player never chose.
    let _ = e.probe_choice_warnings();
    assert!(
        cap.lines().is_empty(),
        "a probe's replay/commit must leave no trace, but these landed: {:?}",
        cap.lines()
    );
    // Suppression is scoped to the probe: the real resume still lands.
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        cap.lines().iter().any(|l| l.contains("TRC1#0")),
        "the real resume must still land after a probe: {:?}",
        cap.lines()
    );
}
