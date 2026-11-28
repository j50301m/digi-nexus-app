//! (BT25) Batch D — QA-driven mechanism tests (D3/D4/D6/D7/D8). Each builds
//! throwaway `CardDef` statics and drives them through the REAL engine path
//! (`Engine::act` / `resume`), failing if the mechanism is reverted. Mirrors
//! `effect_battle_and_free_play_tests.rs` (Batch C + D1/D2).
//!
//! D3  picked link trashes (Q6370/Q4583): the §17-1-3-2-5 excess trim AND a
//!     `crate::OpData::TrashLinks { picked: true }` cost ask the host's OWNER which link card pays
//!     (the §17 trim's engine test lives beside the trim —
//!     `deletion::tests::rule_check_trims_excess_links_player_chosen_with_event`).
//! D4  batch would-leave prevention (Q6307/Q6314): ONE `crate::ReplaceData::PreventLeaves`
//!     activation covers every qualifier leaving in the SAME op batch (one cost, one OPT);
//!     scoped — a non-qualifier still leaves, and a SEPARATE resolution is a separate batch.
//!     A §17 0-DP sweep is one batch too (`rule_check_step`'s frame).
//! D6  no attack declaration during an attack (Q6408): the effect-driven declaration ops
//!     (`EndOfTurnAttack` / `OptionalDigimonAttack` / `ForceAttack`) no-op while
//!     `Game::current_attack` is in flight.
//! D7  DUAL Option-side source typing (Q6496/Q6497/Q6498): Option-side ops (a §9-1 use or an
//!     `crate::OpData::ActivateOptionSideMain`) are OPTION-card effects — `OpponentDigimonEffects`
//!     immunity does NOT block them, `OpponentOptionEffects` does.
//! D8  effect-driven PAYING plays open the `WouldBePlayed` window (Q6306): the played card's
//!     reducers stack with the playing effect's discount; a FREE effect play never polls.

use crate::card_def::identity::CardIdentity;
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

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards.iter().map(|c| c.to_string().into()).collect(),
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
    g.turn_count = 5;
    g.memory = 10;
    g.next_iid = 100;
    g
}

static FILL: CardDef = dgm("T-FILL", &[Color::Red], 3, 3000);
static PROMPT: crate::PromptRef = crate::PromptRef::new("test", "test", "test", "test");

// ══════════════════ D3: `crate::OpData::TrashLinks { picked: true }` (Q4583 family) ══════════════════

// Two DISTINCT linkable cards so the pick is a real choice.
static D3_LINK_A: CardDef = dgm("T-D3A", &[Color::Red], 3, 3000);
static D3_LINK_B: CardDef = dgm("T-D3B", &[Color::Red], 3, 3000);
// The [Main] driver: trash 1 link card of iid 5, the owner picking WHICH.
static D3_TAMER: CardDef = CardDef {
    number: "T-D3TAMER",
    name: "T-D3TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                    crate::OpData::TrashLinks {
                        iid: ctx.game.test_reference(5),
                        amount: LinkTrashAmount::Exact(1),
                        picked: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// D3: the picked cost pauses on the owner's ChooseCards and trashes exactly the chosen link
// (revert-proof: the oldest-first executor would trash T-D3A without asking).
#[test]
fn d3_picked_trash_links_trashes_the_chosen_link() {
    let reg = Registry::new(vec![&D3_LINK_A, &D3_LINK_B, &D3_TAMER, &FILL]);
    let mut g = main_game();
    let mut host = on_field(5, &["T-FILL"]);
    host.links = vec!["T-D3A".into(), "T-D3B".into()];
    g.players[0].battle.push(host);
    g.players[0].battle.push(on_field(1, &["T-D3TAMER"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    match e.decision().map(|d| d.kind.clone()) {
        Some(DecisionKind::ChooseCards { options, .. }) => {
            assert_eq!(options, vec!["T-D3A".to_string(), "T-D3B".to_string()]);
        }
        other => panic!("expected the link pick, got {other:?}"),
    }
    // Pick the NEWEST (index 1): the oldest must SURVIVE (the reverted oldest-first executor
    // would trash T-D3A without asking). One link remains (≤ the §4-9-5 limit) → no §17 trim.
    assert_eq!(e.resume(Answer::Indices(vec![1])), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.links,
        vec!["T-D3A".to_string()],
        "the UNCHOSEN (oldest) link card survives — the pick decides, not age"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"T-D3B".to_string())
    );
}

// ═════════ D4: batch would-leave prevention (Q6307/Q6314) — mechanism boundaries ═════════

// The qualifier family the saver protects ("your [T-Q*] Digimon").
static Q1: CardDef = dgm("T-Q1", &[Color::Yellow], 4, 3000);
static Q2: CardDef = dgm("T-Q2", &[Color::Yellow], 4, 3000);
// A 039/043-shape batch saver: when another of YOUR "T-Q*" Digimon would leave, by trashing
// your top security card, they don't leave (batch — Q6307's "doesn't choose" shape).
static SAVER: CardDef = CardDef {
    number: "T-SAVER",
    name: "T-SAVER",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let targets: Vec<InstanceRef> = members
                    .iter()
                    .filter(|m| {
                        m.facts.as_ref().is_some_and(|d| d.owner == ctx.controller)
                            && ctx
                                .game
                                .live_top(ctx.registry.raw(), &m.iid)
                                .is_some_and(|d| d.number().starts_with("T-Q"))
                    })
                    .map(|m| m.iid.clone())
                    .collect();
                if targets.is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                if ctx.game.security_len(ctx.controller) == 0 || !ctx.pick_yesno_prompt(&PROMPT)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }],
                    replace: crate::ReplaceData::PreventLeaves { targets },
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
// The opponent's one-effect mass delete: both qualifiers (10, 11) in ONE op batch.
static MASS_DELETER: CardDef = CardDef {
    number: "T-MASSDEL",
    name: "T-MASSDEL",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(10), ctx.game.test_reference(11)],
                    }
                    .into_ops(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
// Deletes ONE qualifier (iid given by the top card's number suffix — two separate copies
// drive two SEPARATE resolutions).
static SINGLE_DELETER_10: CardDef = CardDef {
    number: "T-DEL10",
    name: "T-DEL10",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static SINGLE_DELETER_11: CardDef = CardDef {
    number: "T-DEL11",
    name: "T-DEL11",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(11),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// The opponent's one-effect mass DEBUFF: both qualifiers to 0 DP → ONE §17 rule-check sweep.
static MASS_DEBUFFER: CardDef = CardDef {
    number: "T-MASSDBF",
    name: "T-MASSDBF",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(10),
                        delta: -9000,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(11),
                        delta: -9000,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn d4_registry() -> Registry {
    Registry::new(vec![
        &Q1,
        &Q2,
        &SAVER,
        &MASS_DELETER,
        &SINGLE_DELETER_10,
        &SINGLE_DELETER_11,
        &MASS_DEBUFFER,
        &FILL,
    ])
}

// P1 acts with `driver` on their board against P0's SAVER + two qualifiers; answers every
// yes/no with `true`. Returns the committed game.
fn d4_run(driver: &str, extra_p0: Option<(Iid, &str)>) -> Game {
    let reg = d4_registry();
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3; // p0-signed: player 1 acts
    g.players[1].battle.push(on_field(1, &[driver]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    g.players[0].battle.push(on_field(10, &["T-Q1"]));
    g.players[0].battle.push(on_field(11, &["T-Q2"]));
    if let Some((iid, card)) = extra_p0 {
        g.players[0].battle.push(on_field(iid, &[card]));
    }
    g.players[0].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = e.resume(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    e.committed().clone()
}

// D4 core (Q6307/Q6314): ONE opponent effect deletes both qualifiers — ONE payment (one
// security card) protects BOTH. Revert-proof: without the batch shield the second qualifier
// dies (the saver would need — and pay — a second activation, or none at all if OPT'd).
#[test]
fn d4_one_payment_protects_all_simultaneous_qualifiers() {
    let c = d4_run("T-MASSDEL", None);
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 10),
        "qualifier #1 stayed"
    );
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 11),
        "qualifier #2 stayed (covered by the SAME payment)"
    );
    assert_eq!(
        c.players[0].security.len(),
        1,
        "exactly ONE security card paid for the whole batch"
    );
}

// D4 scope: a NON-qualifier leaving in the same batch is NOT covered.
#[test]
fn d4_batch_coverage_does_not_extend_to_non_qualifiers() {
    // The mass deleter aims at 10 (T-Q1) and 11 — here 11 is a plain FILL (no "T-Q" prefix).
    let reg = d4_registry();
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3;
    g.players[1].battle.push(on_field(1, &["T-MASSDEL"]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    g.players[0].battle.push(on_field(10, &["T-Q1"]));
    g.players[0].battle.push(on_field(11, &["T-FILL"]));
    g.players[0].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = e.resume(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle.iter().any(|i| i.iid == 10), "saved");
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 11),
        "the non-qualifier is NOT covered by the batch shield"
    );
}

// D4 boundary: two SEPARATE resolutions (two actions) are two batches — the second leaver
// needs (and pays) its OWN activation.
#[test]
fn d4_separate_resolutions_are_separate_batches() {
    let reg = d4_registry();
    let mut g = main_game();
    g.turn = 1;
    g.memory = -6;
    g.players[1].battle.push(on_field(1, &["T-DEL10"]));
    g.players[1].battle.push(on_field(2, &["T-DEL11"]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    g.players[0].battle.push(on_field(10, &["T-Q1"]));
    g.players[0].battle.push(on_field(11, &["T-Q2"]));
    g.players[0].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    for iid in [1, 2] {
        let mut r = e.act(Action::ActivateMain { iid });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.resume(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
    }
    let c = e.committed();
    assert!(c.players[0].battle.iter().any(|i| i.iid == 10), "saved #1");
    assert!(c.players[0].battle.iter().any(|i| i.iid == 11), "saved #2");
    assert_eq!(
        c.players[0].security.len(),
        0,
        "two separate resolutions = two separate payments (no cross-batch shield)"
    );
}

// D4 rule-check batch (the Q6314 mass-debuff shape): ONE §17 0-DP sweep polls both qualifiers
// inside one §15-8 simultaneity frame, so ONE payment covers both.
//
// Re-derived this test from §17-1-2-1, and the survival half had to go. It used to end
// "both stayed, one security card left", which states what the engine did, not what the rules say:
// preventing a §17-1-3-1 deletion does not give the Digimon its DP back, and §17-1-2-1 answers the
// prevention with the NEXT rule check — which finds the same two Digimon at 0 DP and, once the
// shield's security is gone, deletes them. (`futile` flag says the same thing to the
// player's face: "the DP stays ≤0 after preventing, so the next rule check deletes again".) A
// board that is permanently at 0 DP can only end one way, so survival cannot carry the batch claim.
//
// What still carries it is the payment arithmetic, and ONE security card makes it decisive: the
// saver is asked ONCE and spends that one card, yet TWO prevents are granted — the paid one for
// iid 10 and the cost-free covered re-run for iid 11. Revert the batch shield and iid 11 finds an
// empty security stack, gets no prevent, and is deleted a whole sweep before iid 10 — one activation
// instead of two.
#[test]
fn d4_zero_dp_rule_sweep_is_one_batch() {
    let reg = d4_registry();
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3;
    g.players[1].battle.push(on_field(1, &["T-MASSDBF"]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    g.players[0].battle.push(on_field(10, &["T-Q1"]));
    g.players[0].battle.push(on_field(11, &["T-Q2"]));
    g.players[0].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut gates = 0;
    while r == StepResult::AwaitDecision && gates < 10 {
        gates += 1;
        r = e.resume(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    assert_eq!(gates, 1, "the saver was asked once for the whole sweep");
    let prevents = e
        .events()
        .iter()
        .filter(|ev| {
            matches!(
                ev,
                ClientEvent::EffectActivated {
                    source,
                    timing: Some(EffectTiming::Prevent),
                    ..
                } if source.card.as_deref() == Some("T-SAVER")
            )
        })
        .count();
    assert_eq!(prevents, 1, "one activation protects both members");
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        0,
        "and exactly one payment came out of security"
    );
    // §17-1-2-1: the shield stopped the deletion, not the 0 DP — the next rule check
    // runs inside this same action and takes both.
    assert!(
        !c.players[0]
            .battle
            .iter()
            .any(|i| i.iid == 10 || i.iid == 11),
        "both were re-checked at 0 DP with no security left to pay again"
    );
}

// A plain 5000-DP battler for the battle-boundary probes below.
static BRUTE: CardDef = dgm("T-BRUTE", &[Color::Red], 4, 5000);
// The BT20-017 Jesmon shape: delete one qualifier, THEN battle another — ONE op batch.
static DEL_THEN_BATTLE: CardDef = CardDef {
    number: "T-DELBTL",
    name: "T-DELBTL",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    },
                    crate::OpData::BattleByEffect {
                        attacker: ctx.game.test_reference(2),
                        target: ctx.game.test_reference(11),
                        comparison: BattleComparison::Rules,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// D4 boundary: a battle deletion is NOT simultaneous with the invoking effect's own leaves —
// a battle is not an effect (Q5956), and the §14-2-2 deletions are their own §15-8 batch.
// One effect deletes qualifier #1 (paid save) THEN battles qualifier #2: the second leave is
// a SEPARATE prevention window, so the saver must activate (and pay) AGAIN. Revert-proof:
// with `battle()` running inside the effect's op frame, the first payment's shield covers
// the battle loser for free and a security card survives.
#[test]
fn d4_battle_deletion_is_its_own_batch_not_the_invoking_effects() {
    let reg = Registry::new(vec![&Q1, &Q2, &SAVER, &DEL_THEN_BATTLE, &BRUTE, &FILL]);
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3;
    g.players[1].battle.push(on_field(1, &["T-DELBTL"]));
    g.players[1].battle.push(on_field(2, &["T-BRUTE"]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    g.players[0].battle.push(on_field(10, &["T-Q1"]));
    g.players[0].battle.push(on_field(11, &["T-Q2"]));
    g.players[0].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = e.resume(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle.iter().any(|i| i.iid == 10), "saved #1");
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 11),
        "the battle loser is saved by its OWN activation"
    );
    assert_eq!(
        c.players[0].security.len(),
        0,
        "the battle loser needed a SECOND payment — no shield leaks across the battle boundary"
    );
}

// D4 battle boundary, declared-attack side: a plain `Action::Attack` battle loss is a
// preventable leave exactly like the effect-initiated one (the §14-2-2 frame is virgin —
// no shield exists, the saver's normal gate+payment runs). Coexistence check only, NOT
// revert-proof: a declared attack held no frame pre-fix either, so this passes both ways —
// the frame-boundary pin is the test above.
#[test]
fn d4_declared_attack_battle_loss_is_preventable() {
    let reg = Registry::new(vec![&Q1, &SAVER, &BRUTE, &FILL]);
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3;
    g.players[1].battle.push(on_field(2, &["T-BRUTE"]));
    g.players[0].battle.push(on_field(5, &["T-SAVER"]));
    let mut q = on_field(10, &["T-Q1"]);
    q.suspended = true; // a legal attack target
    g.players[0].battle.push(q);
    g.players[0].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Digimon(10),
    });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r = e.resume(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 10),
        "the battle loser was saved by the paid prevent"
    );
    assert_eq!(c.players[0].security.len(), 0, "the save was paid");
}

// ═══════════ D6: no attack declaration while an attack is in flight (Q6408) ═══════════

// A [When Attacking] rider that grants ANOTHER Digimon (iid 6) an end-of-turn attack — it
// resolves MID-ATTACK, so the granted declaration must be a no-op.
static D6_ATTACKER: CardDef = CardDef {
    number: "T-D6ATK",
    name: "T-D6ATK",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Subject-keyed: only this Digimon's own attack.
                let crate::LiveEvent::Attacking { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if ctx.self_iid.clone() != Some(iid.clone()) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EndOfTurnAttack {
                        attacker: ctx.game.test_reference(6),
                        suspend: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// D6 (Q6408): the mid-attack `crate::OpData::EndOfTurnAttack` grant is a silent no-op — no target
// decision appears, the second Digimon never attacks (one security check total).
// Revert-proof: without the gate the op offers its target mode pick mid-attack.
#[test]
fn d6_no_new_attack_declaration_mid_attack() {
    let reg = Registry::new(vec![&D6_ATTACKER, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D6ATK"]));
    g.players[0].battle.push(on_field(6, &["T-FILL"]));
    g.players[1].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle,
        "the mid-attack granted declaration must not surface a target pick"
    );
    let c = e.committed();
    assert_eq!(
        c.players[1].security.len(),
        1,
        "exactly ONE security check — the granted second attack never declared"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.iid == 6 && !i.suspended),
        "the would-be second attacker never declared (still unsuspended)"
    );
}

// ═══════ D7: DUAL Option-side activation source typing (Q6496/Q6497/Q6498) ═══════

// An opponent Digimon printing "isn't affected by your opponent's Digimon effects".
static D7_IMMUNE: CardDef = CardDef {
    number: "T-D7IMMUNE",
    name: "T-D7IMMUNE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..CardDef::EMPTY
};
// The same, but immune to opponent's OPTION effects — an Option-side activation MUST be
// blocked by this one (Q6496: "treated as Option card effects").
static D7_OPT_IMMUNE: CardDef = CardDef {
    number: "T-D7OIMM",
    name: "T-D7OIMM",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
        }),
    }],
    ..CardDef::EMPTY
};
// A BT25-104-shape DUAL Digimon: a [Main]-activation box (Digimon side) that runs its Option
// side, whose [Main] deletes the opponent's Digimon iid 10.
static D7_DUAL: CardDef = CardDef {
    number: "T-D7DUAL",
    name: "T-D7DUAL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(6),
    dual: Some(DualSide {
        name: "Test Option",
        colors: &[Color::Red],
        use_cost: CardNumber::new(6),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        })],
    }),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ActivateOptionSideMain {
                        card: "T-D7DUAL".into(),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// The control: a plain DIGIMON effect deleting iid 10 (must stay blocked by the immunity).
static D7_PLAIN_DIGIMON: CardDef = CardDef {
    number: "T-D7PLAIN",
    name: "T-D7PLAIN",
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
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn d7_game(opp_top: &str) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-D7DUAL"]));
    g.players[0].battle.push(on_field(2, &["T-D7PLAIN"]));
    g.players[1].battle.push(on_field(10, &[opp_top]));
    g
}

// D7 (Q6498): the Option-side activation is an OPTION-card effect — the opponent's
// Digimon-effect immunity does NOT block its deletion. Revert-proof: typed by the printed
// `card_type` (Digimon) the immunity wrongly blocks it.
#[test]
fn d7_option_side_activation_bypasses_digimon_effect_immunity() {
    let reg = Registry::new(vec![&D7_DUAL, &D7_PLAIN_DIGIMON, &D7_IMMUNE, &FILL]);
    let mut e = Engine::new(d7_game("T-D7IMMUNE"), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert!(
        !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "Q6498: an Option-card effect — the Digimon-effect immunity must not block it"
    );
}

// `EffectProvenance` became a SET of card types, and the temptation a set invites is
// "well, it's a set — put the printed Digimon in as well". This pins that it must NOT: a DUAL
// card's Option side is EXACTLY `{option}` (Q6496/Q6498). Unioning the print in would make
// `d7_option_side_activation_bypasses_digimon_effect_immunity` above start failing — a bar the
// official answer never gives — so the shape is fixed here in code, not in a comment.
#[test]
fn d7_option_side_source_types_are_exactly_option() {
    let reg = Registry::new(vec![&D7_DUAL, &D7_PLAIN_DIGIMON, &D7_IMMUNE, &FILL]);
    let g = d7_game("T-D7IMMUNE");
    assert_eq!(
        reg.get("T-D7DUAL").map(|d| d.card_type),
        Some(CardType::Digimon),
        "the DUAL card PRINTS Digimon — that is what must not leak in"
    );
    let src = crate::sim::EffectSource::option_side("T-D7DUAL", crate::sim::BoxIdx::DualOption(0));
    assert_eq!(
        src.card_types(crate::Board::full(&g, g.turn), &reg),
        crate::EffectTypeSet::of(EffectType::Option),
        "Q6496/Q6498: the Option side is an Option card's effect — exactly, not additionally"
    );
}

// D7 control (a): a PLAIN Digimon effect from the same board stays blocked.
#[test]
fn d7_plain_digimon_effect_is_still_blocked() {
    let reg = Registry::new(vec![&D7_DUAL, &D7_PLAIN_DIGIMON, &D7_IMMUNE, &FILL]);
    let mut e = Engine::new(d7_game("T-D7IMMUNE"), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert!(
        e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "a Digimon effect is still blocked by the Digimon-effect immunity"
    );
}

// D7 control (b): the Option-side activation IS an Option effect — `OpponentOptionEffects`
// immunity blocks it.
#[test]
fn d7_option_side_activation_is_blocked_by_option_effect_immunity() {
    let reg = Registry::new(vec![&D7_DUAL, &D7_PLAIN_DIGIMON, &D7_OPT_IMMUNE, &FILL]);
    let mut e = Engine::new(d7_game("T-D7OIMM"), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert!(
        e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "Q6496: an Option-card effect — the Option-effect immunity blocks it"
    );
}

// D7 (the §9-1 use path): USING a DUAL card as an Option types its [Main] as an Option effect
// too — the Digimon-effect-immune target is deleted (the same `use_option_card` fix).
#[test]
fn d7_dual_option_use_bypasses_digimon_effect_immunity() {
    let reg = Registry::new(vec![&D7_DUAL, &D7_IMMUNE, &FILL]);
    let mut g = main_game();
    g.players[0].hand = vec!["T-D7DUAL".into()];
    g.players[0].battle.push(on_field(1, &["T-FILL"])); // red §4-22 colour source
    g.players[1].battle.push(on_field(10, &["T-D7IMMUNE"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    assert!(
        !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
        "a DUAL card USED as an Option is an Option effect (Q6313 family)"
    );
}

// ═══════════ D8: effect-driven PAYING plays open the WouldBePlayed window (Q6306) ═══════════

// The BT25-059 Ceresmon shape: play 12, own `WouldBePlayed @ Hand` self-reducer −5 while 2+
// suspended Digimon are in play (either side).
static D8_CERES: CardDef = CardDef {
    number: "T-D8CERES",
    name: "T-D8CERES",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    effects: &[Effect::hand(
        HandTiming::WouldBePlayed,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let suspended = (0..2)
                    .flat_map(|p| ctx.game.battle(p))
                    .filter(|i| i.suspended())
                    .count();
                if suspended < 2 {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReducePlayCost(5),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
// The BT25-039 Sirenmon shape: [Main] plays the hand card at index 0 with the cost reduced
// by 7 (a PAYING effect play).
static D8_SIREN: CardDef = CardDef {
    number: "T-D8SIREN",
    name: "T-D8SIREN",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: 0,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::PrintedCost { discount: 7 },
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn d8_game(suspended_opponents: usize) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-D8SIREN"]));
    g.players[0].hand = vec!["T-D8CERES".into()];
    for k in 0..suspended_opponents {
        let mut i = on_field(10 + k as u32, &["T-FILL"]);
        i.suspended = true;
        g.players[1].battle.push(i);
    }
    g
}

// D8 (Q6306, JA: "−12 total"): the effect-driven PAYING play polls the window — the played
// card's own −5 self-reducer stacks with the effect's −7, so the 12-cost play pays 0.
// Revert-proof: without the poll the play pays 12 − 7 = 5.
#[test]
fn d8_effect_play_stacks_discount_with_would_be_played_reducer() {
    let reg = Registry::new(vec![&D8_CERES, &D8_SIREN, &FILL]);
    let mut e = Engine::new(d8_game(2), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("T-D8CERES")),
        "the card was played"
    );
    assert_eq!(
        c.memory, 10,
        "paid (12 − 7 − 5).max(0) = 0 — Q6306's −12 total"
    );
}

// D8 boundary: with the reducer's condition unmet the play pays the plain remainder (the
// window opened but contributed nothing).
#[test]
fn d8_effect_play_without_reducer_pays_the_discounted_remainder() {
    let reg = Registry::new(vec![&D8_CERES, &D8_SIREN, &FILL]);
    let mut e = Engine::new(d8_game(1), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        10 - 5,
        "paid 12 − 7 = 5 (the self-reducer's condition is unmet)"
    );
}
