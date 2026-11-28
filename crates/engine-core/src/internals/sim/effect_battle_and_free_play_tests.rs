//! (BT25) Batch C — ops & misc mechanism tests. Each builds throwaway `CardDef`
//! statics with the new `Op`/scope/lock shapes and drives them through the REAL engine path
//! (`Engine::act` / `resume`), failing if the mechanism is reverted. Mirrors
//! `ascension_and_link_provenance_tests.rs` (Batch A) / `link_cost_and_self_placement_tests.rs` (Batch B).
//!
//! C1  `crate::OpData::BattleByEffect` — the §14 battle core WITHOUT the §11 attack shell (no suspend,
//!     no `[When Attacking]`, no block/counter, no security check, no ＜Piercing＞); tie =
//!     double KO (§14-2-1/-2), deletions are `Cause::Battle`, ＜Retaliation＞ (§16-13) and
//!     `crate::LiveEvent::WonBattle` fire from the one `Sim::battle` emit point.
//! C2  `OptionalAttackScope::Any` — the player AND Digimon pools combined (§11-2-7-1),
//!     decline allowed.
//! C3  granted ＜Link +x＞ raises `Sim::link_limit` (§16-40 — granted copies SUM), read by
//!     the §17-1-3-2-5 trim.
//! C4  the owned reveal batch — `Some(d)` pays cost − d floored at 0 (§1-3-9); `None`
//!     stays the original free play.
//! C5  `RuleLock::MemoryGain` — the SYMMETRIC "Players can't gain memory other than by Tamer
//!     effects" (BT25-079): binds both players; Tamer gains and rule processing stay exempt.
//! D1  `crate::LiveEvent::BattleWinDetermined` (Q6282/Q6283/Q6286) — the "wins a battle" family fires at
//!     the WIN DETERMINATION: a §13-1-8-3 Security-Digimon battle win and a prevented-deletion
//!     win both count; the winner must still be on the field (Q6337). `crate::LiveEvent::WonBattle`
//!     (actual-deletion family) is untouched.
//! D2  ＜Piercing＞ counts an effect-battle win by the attacker mid-attack (Q6280/Q6281) —
//!     `AttackState::piercing_pending`; max ONE security check per attack.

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

// A no-effect filler Digimon.
static FILL: CardDef = dgm("T-FILL", &[Color::Red], 3, 3000);
// A no-effect Tamer (a NON-Digimon battle "target" for the C1 fail-closed test).
static PLAIN_TAMER: CardDef = CardDef {
    number: "T-PTAMER",
    name: "T-PTAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// ═══════════════════════ C1: `crate::OpData::BattleByEffect` (§14 core only) ═══════════════════════
//
// BT25-020 Marsmon: "Then, 1 of your Digimon may battle 1 of your opponent's Digimon." /
// BT25-057/058: "this Digimon may battle 1 of your opponent's Digimon."

// The [Main] driver Tamer: battle iid 5 (ours) against iid 10 (the opponent's).
static C1_TAMER: CardDef = CardDef {
    number: "T-C1TAMER",
    name: "T-C1TAMER",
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
                    crate::OpData::BattleByEffect {
                        attacker: ctx.game.test_reference(5),
                        target: ctx.game.test_reference(10),
                        comparison: BattleComparison::Rules,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A 5000-DP battler with BOTH a `[When Attacking]` box (must NOT fire — no attack shell) and a
// battle-win box (`WhenWinningBattle`, MUST fire from the op-driven battle), each drawing 1.
// It also carries ＜Piercing＞ — which must NOT trigger a security check (§16-7 is attack-scoped).
static C1_WINNER: CardDef = CardDef {
    properties: &[Property::Piercing],
    effects: &[
        Effect::new(
            When::WhenAttacking,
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
        ),
        Effect::new(
            When::WhenWinningBattle,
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
        ),
    ],
    ..dgm("T-C1WIN", &[Color::Red], 6, 5000)
};

// A 3000-DP loser carrying ＜Retaliation＞ (for the §16-13 test).
static C1_RETAL: CardDef = CardDef {
    properties: &[Property::Retaliation],
    ..dgm("T-C1RETAL", &[Color::Blue], 4, 3000)
};

// C1: the winner deletes the loser as a BATTLE deletion, survives unsuspended, its
// `[When Attacking]` never fires, its battle-win box DOES, ＜Piercing＞ does NOT check
// security, and the log carries the `BattleByEffect` fact. Revert the op → the whole
// battle is a no-op and every assertion below fails.
#[test]
fn c1_battle_by_effect_runs_the_battle_core_without_the_attack_shell() {
    let reg = Registry::new(vec![&C1_TAMER, &C1_WINNER, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C1TAMER"]));
    g.players[0].battle.push(on_field(5, &["T-C1WIN"]));
    g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    g.players[1].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let battle_fact = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. }));
    assert!(battle_fact, "the effect battle is a visible log fact");
    let battle_deletion = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::Deleted { cause, .. } if *cause == Cause::Battle));
    assert!(
        battle_deletion,
        "the loser died as a §14-2-2 BATTLE deletion"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "5000 vs 3000: the target lost the battle"
    );
    let winner = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("the winner survived");
    assert!(!winner.suspended, "no §11-2 declaration suspend");
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the battle-win box drew 1; the [When Attacking] box did NOT fire"
    );
    assert_eq!(
        c.players[1].security.len(),
        1,
        "＜Piercing＞ is attack-scoped — no security check"
    );
}

// C1 §14-2-1/-2: equal DP ⇒ BOTH battlers are deleted simultaneously (and with no survivor,
// no `WonBattle` fires — the winner's draw box stays silent).
#[test]
fn c1_battle_by_effect_tie_is_a_double_ko() {
    static C1_TIE: CardDef = dgm("T-C1TIE", &[Color::Red], 4, 3000);
    static TIE_TAMER: CardDef = CardDef {
        number: "T-TIETAMER",
        name: "T-TIETAMER",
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
                        crate::OpData::BattleByEffect {
                            attacker: ctx.game.test_reference(5),
                            target: ctx.game.test_reference(10),
                            comparison: BattleComparison::Rules,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&TIE_TAMER, &C1_TIE, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-TIETAMER"]));
    g.players[0].battle.push(on_field(5, &["T-C1TIE"]));
    g.players[1].battle.push(on_field(10, &["T-C1TIE"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "equal DP: our battler is deleted too"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "equal DP: the target is deleted"
    );
}

// C1 §16-13 ＜Retaliation＞: the losing retaliator drags the op-battle winner down with it —
// proof the op runs THE `Sim::battle` core (not a DP-compare fork).
#[test]
fn c1_battle_by_effect_retaliation_fires() {
    let reg = Registry::new(vec![&C1_TAMER, &C1_WINNER, &C1_RETAL, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C1TAMER"]));
    g.players[0].battle.push(on_field(5, &["T-C1WIN"]));
    g.players[0].deck = vec!["T-FILL".into()];
    g.players[1].battle.push(on_field(10, &["T-C1RETAL"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the ＜Retaliation＞ carrier still lost the battle"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "§16-13: the deleted loser deletes the winner back"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the turn-player winner draws before the opposing Retaliation activates"
    );
}

// C1 fail-closed: a Tamer target / a vanished iid / attacker == target are silent no-ops —
// no battle fact, no deletion, never a panic.
#[test]
fn c1_battle_by_effect_is_a_noop_for_non_digimon_or_missing_iids() {
    static BAD_TAMER: CardDef = CardDef {
        number: "T-BADTAMER",
        name: "T-BADTAMER",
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
                        // target is a TAMER → no-op
                        crate::OpData::BattleByEffect {
                            attacker: ctx.game.test_reference(5),
                            target: ctx.game.test_reference(11),
                            comparison: BattleComparison::Rules,
                        },
                        // target vanished / never existed → no-op
                        crate::OpData::BattleByEffect {
                            attacker: ctx.game.test_reference(5),
                            target: ctx.game.test_reference(999),
                            comparison: BattleComparison::Rules,
                        },
                        // attacker == target → no-op
                        crate::OpData::BattleByEffect {
                            attacker: ctx.game.test_reference(5),
                            target: ctx.game.test_reference(5),
                            comparison: BattleComparison::Rules,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&BAD_TAMER, &C1_WINNER, &PLAIN_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-BADTAMER"]));
    g.players[0].battle.push(on_field(5, &["T-C1WIN"]));
    g.players[1].battle.push(on_field(11, &["T-PTAMER"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. })),
        "no battle fact for an invalid pairing"
    );
    let c = e.committed();
    assert!(c.players[0].battle.iter().any(|i| i.iid == 5));
    assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
}

// ═══════════════════ C2: `OptionalAttackScope::Any` (player OR Digimon) ═══════════════════
//
// BT25-057 Monarchlizamon DUAL [Main]: "…Then, it may attack." — no target restriction.

// The [Main] driver Tamer: iid 5 may attack anything.
static C2_TAMER: CardDef = CardDef {
    number: "T-C2TAMER",
    name: "T-C2TAMER",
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
                    crate::OpData::OptionalDigimonAttack {
                        attacker: ctx.game.test_reference(5),
                        scope: OptionalAttackScope::Any,
                        end_of_turn: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The C2 attacker: 5000 DP, a `[When Attacking]` draw box, NO ＜Piercing＞ (so a Digimon
// attack never touches security — keeping the player-vs-Digimon outcomes distinguishable).
static C2_ATK: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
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
    ..dgm("T-C2ATK", &[Color::Red], 6, 5000)
};

fn c2_board(opp_suspended: bool) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C2TAMER"]));
    g.players[0].battle.push(on_field(5, &["T-C2ATK"]));
    g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
    let mut opp = on_field(10, &["T-FILL"]);
    opp.suspended = opp_suspended; // §11-2-7-1: only a SUSPENDED Digimon is a target
    g.players[1].battle.push(opp);
    g.players[1].security = vec![SecCard::down("T-FILL".into())];
    g
}

// C2: the offer combines "player" AND the suspended opponent Digimon behind a decline slot;
// picking the player runs a real §11 attack (security checked). Revert the `Any` arm → the
// scope falls in no arm / doesn't compile.
#[test]
fn c2_any_scope_offers_player_and_suspended_digimon() {
    let reg = Registry::new(vec![&C2_TAMER, &C2_ATK, &FILL]);
    let mut e = Engine::new(c2_board(true), &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    match &e.decision().expect("paused").kind {
        DecisionKind::ChooseMode { labels, .. } => {
            let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
            assert_eq!(
                slugs,
                vec!["decline", "player", "10"],
                "decline + the player + the suspended Digimon are offered"
            );
        }
        other => panic!("expected ChooseMode, got {other:?}"),
    }
    // Mode 1 = the player → a real §11 attack: declaration suspend + security check. The
    // [When Attacking] box (C1_WINNER) fires and draws 1 — this IS an attack, unlike C1.
    assert_eq!(e.resume(Answer::Number(1)), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].security.len(),
        0,
        "the player attack checked security"
    );
    let attacker = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("attacker on field");
    assert!(
        attacker.suspended,
        "a granted attack still suspends on declaration"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "[When Attacking] fired on the attack path"
    );
}

// C2 §11-2-7-1: an UNSUSPENDED opponent Digimon is not a legal target — the pool degrades to
// the player only.
#[test]
fn c2_any_scope_excludes_unsuspended_digimon() {
    let reg = Registry::new(vec![&C2_TAMER, &C2_ATK, &FILL]);
    let mut e = Engine::new(c2_board(false), &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    match &e.decision().expect("paused").kind {
        DecisionKind::ChooseMode { labels, .. } => {
            let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
            assert_eq!(
                slugs,
                vec!["decline", "player"],
                "the unsuspended Digimon is not offered"
            );
        }
        other => panic!("expected ChooseMode, got {other:?}"),
    }
    assert_eq!(e.resume(Answer::Number(0)), StepResult::Idle);
}

// C2: picking the Digimon target fights the §14 battle; declining (mode 0) does nothing.
#[test]
fn c2_any_scope_digimon_pick_battles_and_decline_is_a_noop() {
    let reg = Registry::new(vec![&C2_TAMER, &C2_ATK, &FILL]);
    // Decline first: nothing happens.
    let mut e = Engine::new(c2_board(true), &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.resume(Answer::Number(0)), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
    assert_eq!(c.players[1].security.len(), 1);
    assert!(c.players[0].battle.iter().all(|i| !i.suspended));
    // Then the Digimon pick: 5000 vs 3000 → the target dies, security untouched.
    let mut e = Engine::new(c2_board(true), &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.resume(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the Digimon attack fought the battle"
    );
    assert_eq!(c.players[1].security.len(), 1, "no player attack happened");
}

// ═══════════════ C3: granted ＜Link +x＞ raises `link_limit` (§16-40 / §17 trim) ═══════════════
//
// BT25-075 Vulcanusmon: "All of your [TS] trait Digimon gain ＜Rush＞ and ＜Link +1＞" /
// BT25-102 Factorial Area: "…they also gain ＜Link +1＞".

// A linkable card: Link cost 1.
static C3_LINK: CardDef = CardDef {
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 1000,
    ..dgm("T-C3LINK", &[Color::Green], 3, 2000)
};

fn grant_link_plus(_ctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Keyword(Property::LinkPlus(1))]
}

// A board granter: `[All Turns]` your OTHER Digimon gain ＜Link +1＞.
static C3_GRANTER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOther,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(grant_link_plus),
    }],
    ..dgm("T-C3GRANT", &[Color::Black], 6, 12000)
};

fn c3_board(granters: usize) -> Game {
    let mut g = main_game();
    let mut host = on_field(5, &["T-FILL"]);
    host.links = vec!["T-C3LINK".into()]; // already holding 1 link
    g.players[0].battle.push(host);
    for k in 0..granters {
        g.players[0]
            .battle
            .push(on_field(20 + k as u32, &["T-C3GRANT"]));
    }
    g.players[0].hand = vec!["T-C3LINK".into(), "T-C3LINK".into()];
    g
}

// Baseline (no granter): the host's limit is the §4-9-5 default 1, so linking a 2nd card
// discards the only old Link (§4-9-5); the host ends with exactly 1 Link.
#[test]
fn c3_without_grant_the_second_link_is_trimmed() {
    let reg = Registry::new(vec![&C3_LINK, &C3_GRANTER, &FILL]);
    let mut e = Engine::new(c3_board(0), &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.links.len(),
        1,
        "over-limit excess trimmed to the default 1"
    );
}

// C3: a GRANTED ＜Link +1＞ raises the limit to 2 — both links stay. Revert the granted fold
// in `link_limit` → the §17 trim fires and this fails.
#[test]
fn c3_granted_link_plus_raises_the_limit() {
    let reg = Registry::new(vec![&C3_LINK, &C3_GRANTER, &FILL]);
    let mut e = Engine::new(c3_board(1), &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.links.len(),
        2,
        "granted ＜Link +1＞ raised the limit to 2"
    );
}

// C3 §16-40: two granted ＜Link +1＞ instances SUM (+2, "aren't combined" into a max) —
// the host legally holds 3 links.
#[test]
fn c3_two_granted_link_plus_sum_per_16_40() {
    let reg = Registry::new(vec![&C3_LINK, &C3_GRANTER, &FILL]);
    let mut e = Engine::new(c3_board(2), &reg);
    for _ in 0..2 {
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 5,
            }),
            StepResult::Idle
        );
    }
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.links.len(),
        3,
        "two granted ＜+1＞ = +2 on the default 1"
    );
}

// ═══════════════ C4: the owned reveal batch (pay cost − d, floor 0) ═══════════════
//
// BT25-074 Tankdramon: "You may play 1 … among them with the cost reduced by 5."

fn c4_tamer_effect(payment: Payment) -> Outcome {
    crate::OutcomeData::reveal(0, 1, RevealRemainder::Trash, move |_, batch| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayRevealedCardWithPayment {
                batch,
                offset: DeckOffset(0),
                payment,
                trigger_on_play: true,
                enters_suspended: false,
            },
            crate::OpData::TrashRevealed { batch },
        ]))
    })
}

static C4_COST5: CardDef = dgm("T-C4COST5", &[Color::Black], 5, 7000);

static C4_TAMER_D3: CardDef = CardDef {
    number: "T-C4D3",
    name: "T-C4D3",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.test_expose_outcome(c4_tamer_effect(Payment::PrintedCost { discount: 3 })))
            },
        },
    )],
    ..CardDef::EMPTY
};
static C4_TAMER_D9: CardDef = CardDef {
    number: "T-C4D9",
    name: "T-C4D9",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.test_expose_outcome(c4_tamer_effect(Payment::PrintedCost { discount: 9 })))
            },
        },
    )],
    ..CardDef::EMPTY
};
static C4_TAMER_FREE: CardDef = CardDef {
    number: "T-C4FREE",
    name: "T-C4FREE",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(ctx.test_expose_outcome(c4_tamer_effect(Payment::WithoutPaying))),
        },
    )],
    ..CardDef::EMPTY
};

fn c4_run(tamer: &'static CardDef) -> Game {
    let reg = Registry::new(vec![tamer, &C4_COST5, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &[tamer.number]));
    g.players[0].deck = vec!["T-C4COST5".into()]; // top = the revealed play target
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    e.committed().clone()
}

// C4: `Some(3)` on a cost-5 card pays the remainder 2 (§7-1-3).
#[test]
fn c4_discount_pays_the_remainder() {
    let c = c4_run(&C4_TAMER_D3);
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == ["T-C4COST5"]),
        "the revealed card was played"
    );
    assert_eq!(c.memory, 8, "paid 5 − 3 = 2");
}

// C4 §1-3-9: an over-discount floors at 0 — played for free, memory untouched.
#[test]
fn c4_over_discount_floors_at_zero() {
    let c = c4_run(&C4_TAMER_D9);
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == ["T-C4COST5"])
    );
    assert_eq!(c.memory, 10, "max(5 − 9, 0) = 0 paid");
}

// C4 serde-default: `None` is EXACTLY the original free play (no behaviour change for the
// entire pre-BT25 reveal-and-play family).
#[test]
fn c4_none_stays_the_original_free_play() {
    let c = c4_run(&C4_TAMER_FREE);
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == ["T-C4COST5"])
    );
    assert_eq!(c.memory, 10, "None = free, the pre-C4 behaviour");
}

// ═══════════ C5: `RuleLock::MemoryGain` — symmetric both-players memory-gain lock ═══════════
//
// BT25-079 Hyemon: "[All Turns] Players can't gain memory other than by Tamer effects."

// The lock carrier (a Digimon — its own controller is BOUND too, unlike ST21-02's one-sided lock).
static C5_LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::MemoryGain,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("T-C5LOCK", &[Color::Purple], 3, 2000)
};

// A non-Tamer gainer: [Main] +2 memory to its controller (the LOCK HOLDER's own side).
static C5_DGM_GAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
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
    ..dgm("T-C5GAIN", &[Color::Purple], 4, 4000)
};

// A TAMER gainer: the printed "other than by Tamer effects" exemption.
static C5_TAMER_GAIN: CardDef = CardDef {
    number: "T-C5TGAIN",
    name: "T-C5TGAIN",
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
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// C5: the lock binds the HOLDER'S OWN gain (the delta vs the one-sided
// `RuleLock::OpponentMemoryGain`, which never binds its controller). Revert the
// `RuleLock::MemoryGain` arm in `memory_gain_suppressed` → the gain lands and this fails.
#[test]
fn c5_memory_gain_lock_binds_the_holders_own_side() {
    let reg = Registry::new(vec![&C5_LOCK, &C5_DGM_GAIN, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C5LOCK"]));
    g.players[0].battle.push(on_field(2, &["T-C5GAIN"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        10,
        "the symmetric lock suppresses the holder's own non-Tamer gain"
    );
}

// C5: a Tamer-sourced gain stays exempt under the symmetric lock ("other than by Tamer effects").
#[test]
fn c5_tamer_effect_gain_is_exempt() {
    let reg = Registry::new(vec![&C5_LOCK, &C5_TAMER_GAIN, &FILL]);
    let mut g = main_game();
    g.memory = 0; // below the §1-4-2 cap so the exempt gain is observable
    g.players[0].battle.push(on_field(1, &["T-C5LOCK"]));
    g.players[0].battle.push(on_field(2, &["T-C5TGAIN"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(e.committed().memory, 2, "Tamer effects still gain");
}

// C5: RULE processing is not an effect — the turn-handover marker reset still moves memory
// under the lock (the `source == None` boundary shared with G1).
#[test]
fn c5_rule_processing_still_moves_memory() {
    let reg = Registry::new(vec![&C5_LOCK, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C5LOCK"]));
    g.players[1].deck = vec!["T-FILL".into()]; // p1's turn-draw
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.turn, 1, "the turn handed over");
    assert_eq!(
        c.memory, -3,
        "the §6-5-1 handover set memory to 3 on p1's side (rule, not an effect)"
    );
}

// ═══════════════ D1: `crate::LiveEvent::BattleWinDetermined` (win-determination family) ═══════════════
//
// Q6282/Q6283/Q6286 (+ the Q6317-21/Q6323-27/Q6332-36 duplicates): "when this Digimon wins a
// battle" fires at the WIN DETERMINATION — a §13-1-8-3 Security-Digimon battle win and a win
// whose loser's deletion was PREVENTED both count. The winner must still be on the field
// (Q6337: a simultaneous winner deletion never fires it). The older actual-deletion
// `crate::LiveEvent::WonBattle` family is untouched (Q5355).

// A 5000-DP battler whose `WhenBattleWinDetermined` box draws 1 (the BT25-048/051 shape).
static D1_WINBOX: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenBattleWinDetermined,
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
    ..dgm("T-D1WIN", &[Color::Red], 5, 5000)
};

// A 2000-DP loser whose deletion is ALWAYS prevented (mandatory, cost-free `PreventLeave`) —
// it loses the battle but stays on the field (the Q6286 scenario).
static D1_PREV: CardDef = CardDef {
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
                if ctx.self_iid.clone() != Some(iid.clone()) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("T-D1PREV", &[Color::Blue], 3, 2000)
};

// D1 (Q6283): winning the §13-1-8-3 battle against a Security Digimon fires the
// win-determination box. Revert the `security.rs` emit → no draw → this fails.
#[test]
fn d1_security_battle_win_fires_win_determination() {
    let reg = Registry::new(vec![&D1_WINBOX, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1WIN"]));
    g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
    g.players[1].security = vec![SecCard::down("T-FILL".into())]; // a 3000-DP Security Digimon
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 5),
        "5000 > 3000: the checker won the security battle and survived"
    );
    assert_eq!(
        c.players[1].security.len(),
        0,
        "the checked card left security"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "Q6283: the Security-Digimon battle win fired the win-determination draw"
    );
}

// D1 control: LOSING the security battle (checker deleted) must NOT fire the box.
#[test]
fn d1_security_battle_loss_stays_silent() {
    static D1_BIGSEC: CardDef = dgm("T-D1BIGSEC", &[Color::Black], 6, 12000);
    let reg = Registry::new(vec![&D1_WINBOX, &D1_BIGSEC, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1WIN"]));
    g.players[0].deck = vec!["T-FILL".into()];
    g.players[1].security = vec![SecCard::down("T-D1BIGSEC".into())];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "5000 < 12000: the checker lost the §13-1-8-3 battle"
    );
    assert_eq!(c.players[0].hand.len(), 0, "no win, no draw");
}

// D1 (Q6286): a §14 win whose loser's deletion is PREVENTED still fires the box — the win
// DETERMINATION happened even though nothing was deleted. Revert the `Sim::battle` emit →
// no draw → this fails. (The old `WonBattle` staying silent here is the Q5355 rule.)
#[test]
fn d1_prevented_deletion_win_still_fires_win_determination() {
    let reg = Registry::new(vec![&D1_WINBOX, &D1_PREV, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1WIN"]));
    g.players[0].deck = vec!["T-FILL".into()];
    let mut target = on_field(10, &["T-D1PREV"]);
    target.suspended = true; // a legal §11-2-7 attack target
    g.players[1].battle.push(target);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the loser's deletion was prevented — it stays on the field"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "Q6286: the win determination fired even though the deletion was prevented"
    );
}

// Q6337 excludes simultaneous double KO; Q6334 orders later Retaliation after the winner.
#[test]
fn d1_tie_has_no_winner_but_later_retaliation_does_not_erase_a_win() {
    // (a) tie: two 5000s — both lose, nobody "wins".
    let reg = Registry::new(vec![&D1_WINBOX, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1WIN"]));
    g.players[0].deck = vec!["T-FILL".into()];
    let mut t = on_field(10, &["T-D1WIN"]);
    t.suspended = true;
    g.players[1].battle.push(t);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(c.players[0].battle.is_empty() && c.players[1].battle.is_empty());
    assert_eq!(c.players[0].hand.len(), 0, "a tie has no winner — no event");
    assert_eq!(c.players[1].hand.len(), 0, "a tie has no winner — no event");
    // (b) Retaliation waits for the turn-player winner's triggered effect (Q6334).
    let reg = Registry::new(vec![&D1_WINBOX, &C1_RETAL, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1WIN"]));
    g.players[0].deck = vec!["T-FILL".into()];
    let mut t = on_field(10, &["T-C1RETAL"]);
    t.suspended = true;
    g.players[1].battle.push(t);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "§16-13: the winner was deleted back"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "Q6334: the win-determination effect activates before opposing Retaliation"
    );
}

// D1 ally sweep (BT25-020): a SEPARATE instance's `WhenAllyBattleWinDetermined` box sees the
// winner controller's win — INCLUDING a §13-1-8-3 security-battle win (the sweep is called
// from both chokes). Revert the `security.rs` sweep call → no draw → this fails.
#[test]
fn d1_ally_observer_sweep_covers_security_battle_win() {
    static D1_PLAIN: CardDef = dgm("T-D1PLAIN", &[Color::Red], 5, 5000);
    static D1_ALLY_OBS: CardDef = CardDef {
        number: "T-D1OBS",
        name: "T-D1OBS",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WhenAllyBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::BattleWinDetermined { ref winner, .. } = ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    // Scope like BT25-020: the winner must be a field Digimon of ours (it is —
                    // the sweep only scans the winner controller's board).
                    if crate::find_instance(ctx.game, winner).is_none() {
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
    let reg = Registry::new(vec![&D1_PLAIN, &D1_ALLY_OBS, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D1PLAIN"]));
    g.players[0].battle.push(on_field(2, &["T-D1OBS"]));
    g.players[0].deck = vec!["T-FILL".into()];
    g.players[1].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].hand.len(),
        1,
        "the ally observer saw the security-battle win determination"
    );
}

// ═══════════ D2: ＜Piercing＞ counts an effect-battle win mid-attack (Q6280/Q6281) ═══════════
//
// §16-7 / Q6281: "＜Piercing＞ … triggers and activates if an opponent's Digimon is deleted in
// battle during the attack" — an `crate::OpData::BattleByEffect` win by the ATTACKER counts, even when
// the attack's own battle loser has its deletion prevented. Q6280: max ONE security check per
// attack, however many battles the attacker wins.

// The Piercing attacker: 5000 DP; its `[When Attacking]` box battles the fixed bystander
// (iid 20) by effect — the BT25-057 shape.
static D2_PIERCE: CardDef = CardDef {
    properties: &[Property::Piercing],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::BattleByEffect {
                        attacker: ctx.game.test_reference(5),
                        target: ctx.game.test_reference(20),
                        comparison: BattleComparison::Rules,
                    },
                ]))
            },
        },
    )],
    ..dgm("T-D2PIERCE", &[Color::Red], 6, 5000)
};
static D2_BYSTANDER: CardDef = dgm("T-D2BY", &[Color::Blue], 3, 1000);

// D2 (Q6281, the exact ruling scenario): the effect battle deletes the bystander; the attack's
// own battle is won but the target's deletion is PREVENTED (`target_deleted` = false) — the
// ＜Piercing＞ check still happens, exactly once. Revert the gate to `target_deleted` only →
// zero checks → this fails.
#[test]
fn d2_piercing_fires_from_effect_battle_win_when_target_deletion_prevented() {
    let reg = Registry::new(vec![&D2_PIERCE, &D2_BYSTANDER, &D1_PREV, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D2PIERCE"]));
    let mut target = on_field(10, &["T-D1PREV"]);
    target.suspended = true;
    g.players[1].battle.push(target);
    g.players[1].battle.push(on_field(20, &["T-D2BY"]));
    g.players[1].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    let checks = e
        .events()
        .iter()
        .filter(|ev| matches!(ev, ClientEvent::SecurityChecked { .. }))
        .count();
    assert_eq!(
        checks, 1,
        "Q6281: ＜Piercing＞ checked security exactly once"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 20),
        "the effect battle deleted the bystander"
    );
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the attack target's deletion was prevented — it stays"
    );
    assert_eq!(
        c.players[1].security.len(),
        1,
        "one security card checked (and trashed)"
    );
}

// D2 (Q6280): BOTH the effect battle AND the attack's own battle delete a Digimon — still
// exactly ONE ＜Piercing＞ security check for the whole attack.
#[test]
fn d2_piercing_caps_at_one_check_per_attack() {
    static D2_SOFT_TARGET: CardDef = dgm("T-D2SOFT", &[Color::Blue], 3, 2000);
    let reg = Registry::new(vec![&D2_PIERCE, &D2_BYSTANDER, &D2_SOFT_TARGET, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-D2PIERCE"]));
    let mut target = on_field(10, &["T-D2SOFT"]);
    target.suspended = true;
    g.players[1].battle.push(target);
    g.players[1].battle.push(on_field(20, &["T-D2BY"]));
    g.players[1].security = vec![
        SecCard::down("T-FILL".into()),
        SecCard::down("T-FILL".into()),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 5,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    let checks = e
        .events()
        .iter()
        .filter(|ev| matches!(ev, ClientEvent::SecurityChecked { .. }))
        .count();
    assert_eq!(
        checks, 1,
        "Q6280: two battle wins, still one security check"
    );
    assert_eq!(e.committed().players[1].security.len(), 1);
}

// D2 guard: OUTSIDE an attack, an effect battle still never checks security (＜Piercing＞ stays
// attack-scoped — the C1 test above asserts the same; this pins the flag's no-attack no-op).
#[test]
fn d2_effect_battle_outside_an_attack_never_checks_security() {
    let reg = Registry::new(vec![&C1_TAMER, &D2_PIERCE, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-C1TAMER"]));
    g.players[0].battle.push(on_field(5, &["T-D2PIERCE"]));
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    g.players[1].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "5000 vs 3000: the effect battle was won"
    );
    assert_eq!(
        c.players[1].security.len(),
        1,
        "no in-flight attack — the win never feeds a ＜Piercing＞ check"
    );
}
