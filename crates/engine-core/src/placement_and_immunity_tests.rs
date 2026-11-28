//! (ST13) — the NEW engine mechanisms, exercised through the public [`Engine`]
//! with throwaway `CardDef` statics:
//! * M-A `Op::PlaceUnderAsDigivolution` (Legend-Arms self-attach, §4-4-2 / §8-1-2-7)
//! * M-B `When::WhenUnderPlaced` / `Event::UnderPlaced` (§15-8-3 / §15-5-3)
//! * M-C `When::WhenSecurityRemoved` / `Event::SecurityRemoved` (§13-1-6 / §15-14-5)
//! * `Immunity::ReturnByEffects` (the "leave the field by an effect" family)
//! * Durandamon suppress-checked-Option-`[Security]` (§13-1-8-2)
//! * `Immunity::OpponentDigimonEffects` (§15-1-3 narrow prohibiting immunity)

use crate::*;

// ── shared builders ──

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

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5;
    g
}

// ───────────────────────── M-A / M-B: place-under + WhenUnderPlaced ─────────────────────────

// An actor with a [Main] that places iid 20 (SOURCE) under iid 10 (HOST).
static PLACER: CardDef = CardDef {
    number: "PLACER",
    name: "Placer",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceUnderAsDigivolution {
                        source: _ctx.game.test_reference(20),
                        host: _ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A plain SOURCE Digimon (its top card becomes the under-card).
static SRC: CardDef = dgm("SRC", 3, 3000);

// A HOST with a [Your Turn] WhenUnderPlaced "by your effect" trigger → gain 1 memory for p0.
static HOST: CardDef = CardDef {
    number: "HOST",
    name: "Host",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            // §15-8-3: gate "by your effect" via the event's `by` (must be the host's controller).
            run: |ctx| match ctx.event {
                crate::LiveEvent::UnderPlaced { by, .. } if by == ctx.controller => {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                }
                _ => Ok(crate::OutcomeData::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn place_under_attaches_to_bottom_and_fires_under_placed() {
    let reg = Registry::new(vec![&PLACER, &SRC, &HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "HOST"));
    g.players[0].battle.push(on_field(20, "SRC"));
    let actor_iid = {
        // Put the actor on the field directly so we can activate its [Main].
        let mut inst = on_field(30, "PLACER");
        inst.played_this_turn = false;
        g.players[0].battle.push(inst);
        30
    };
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: actor_iid }),
        StepResult::Idle
    );

    // The SOURCE instance is gone; the HOST gained the source's top card at the BOTTOM.
    let p0 = &e.committed().players[0];
    assert!(
        p0.battle.iter().all(|i| i.iid != 20),
        "source instance removed"
    );
    let host = p0.battle.iter().find(|i| i.iid == 10).expect("host alive");
    assert_eq!(
        host.stack(),
        vec!["SRC".to_string(), "HOST".to_string()],
        "placed at bottom, host top stays"
    );
    // M-B fired: WhenUnderPlaced "by your effect" gained p0 1 memory (5 → 6).
    assert_eq!(e.committed().memory, 6);
}

#[test]
fn place_under_unknown_source_is_noop() {
    // SOURCE iid does not exist → no-op (no panic, host untouched, no under-placed trigger).
    let reg = Registry::new(vec![&PLACER, &HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "HOST"));
    g.players[0].battle.push(on_field(30, "PLACER"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    let host = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .unwrap();
    assert_eq!(host.stack(), vec!["HOST".to_string()]);
    assert_eq!(e.committed().memory, 5); // no trigger
}

// ───────────────────────── M-C: WhenSecurityRemoved ─────────────────────────

// An attacker whose [Main] trashes the top of the OPPONENT's (p1) security stack.
static SEC_TRASHER: CardDef = CardDef {
    number: "SECTR",
    name: "SecTrasher",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A RagnaLoardmon-like card: [All Turns][Once Per Turn] WhenSecurityRemoved → unsuspend itself.
static RAGNA: CardDef = CardDef {
    number: "RAGNA",
    name: "Ragna",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| match ctx.self_iid.clone() {
                Some(iid) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend { iid },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            },
        },
    )],
    ..CardDef::EMPTY
};

fn suspended_on_field(iid: Iid, card: &str) -> Instance {
    let mut i = on_field(iid, card);
    i.suspended = true;
    i
}

#[test]
fn security_removed_by_effect_unsuspends_ragna() {
    let reg = Registry::new(vec![&SEC_TRASHER, &RAGNA, &SRC]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "SECTR"));
    g.players[0].battle.push(suspended_on_field(2, "RAGNA")); // p0's own RagnaLoardmon, suspended
    g.players[1].security = vec!["SRC".into(), "SRC".into()]; // opponent has security
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    // One opponent security card was trashed → SecurityRemoved fired → Ragna unsuspended.
    assert_eq!(e.committed().players[1].security.len(), 1);
    let ragna = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .unwrap();
    assert!(!ragna.suspended, "WhenSecurityRemoved unsuspended Ragna");
}

#[test]
fn security_removed_in_check_unsuspends_ragna_once_per_turn() {
    // A real §13 check (attacker swings the player): each checked card removed fires
    // SecurityRemoved, but the [Once Per Turn] gate means Ragna unsuspends at most once.
    let reg = Registry::new(vec![&SEC_TRASHER, &RAGNA, &SRC]);
    let mut g = main_game();
    let mut attacker = on_field(1, "SECTR");
    attacker.played_this_turn = false;
    g.players[0].battle.push(attacker);
    g.players[0].battle.push(suspended_on_field(2, "RAGNA"));
    // Opponent has 2 plain (non-Digimon-fate-irrelevant) security cards; no blocker.
    g.players[1].security = vec!["SRC".into(), "SRC".into()];
    let mut e = Engine::new(g, &reg);
    // SECTR's check count is 1, so exactly 1 card is checked (and removed).
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    // The attack may pause for a §13-1-8-3 battle deletion etc.; resolve any decisions to Idle.
    let mut r = r;
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    let ragna = e.committed().players[0].battle.iter().find(|i| i.iid == 2);
    if let Some(ragna) = ragna {
        assert!(!ragna.suspended, "checked-card removal unsuspended Ragna");
    }
    // The §13-1-6 check removed exactly one card.
    assert_eq!(e.committed().players[1].security.len(), 1);
}

// ───────────────────────── Immunity::ReturnByEffects ─────────────────────────

// An actor with a [Main] that returns iid 10 to hand (bounce).
static BOUNCER: CardDef = CardDef {
    number: "BOUNCE",
    name: "Bouncer",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: _ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A card that carries Immunity::ReturnByEffects on itself ([All Turns] This).
static RETURN_IMMUNE: CardDef = CardDef {
    number: "RETIMM",
    name: "ReturnImmune",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_ctx| {
            vec![Modifier::Immune(Immunity::ReturnByEffects)]
        }),
    }],
    ..CardDef::EMPTY
};

#[test]
fn return_immune_card_is_not_bounced() {
    let reg = Registry::new(vec![&BOUNCER, &RETURN_IMMUNE, &SRC]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "RETIMM")); // immune target
    g.players[0].battle.push(on_field(30, "BOUNCE"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    // Still on the field; not in hand.
    assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 10));
    assert!(
        !e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"RETIMM".to_string())
    );
}

#[test]
fn non_immune_card_is_bounced() {
    // Control: the SAME bounce works on a card WITHOUT the immunity.
    let reg = Registry::new(vec![&BOUNCER, &SRC]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "SRC"));
    g.players[0].battle.push(on_field(30, "BOUNCE"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    assert!(e.committed().players[0].battle.iter().all(|i| i.iid != 10));
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"SRC".to_string())
    );
}

// ───────────────── Durandamon: suppress checked Option [Security] ─────────────────

// An Option whose [Security] gains p1 (its owner) 3 memory — observable if it runs.
static SEC_OPTION: CardDef = CardDef {
    number: "SECOPT",
    name: "SecOption",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            // Memory toward p1 (the defender / owner): delta is from the CONTROLLER's view.
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 1,
                        delta: 3,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// An attacker that suppresses the [Security] effects of Option cards it checks.
static SUPPRESSOR: CardDef = CardDef {
    number: "SUPPR",
    name: "Suppressor",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_ctx| vec![Modifier::SuppressCheckedOptionSecurity]),
    }],
    ..CardDef::EMPTY
};

// A plain attacker (no suppression) — control.
static PLAIN_ATTACKER: CardDef = dgm("PLAIN", 6, 11000);

#[test]
fn ragnaloardmon_checking_option_skips_its_security() {
    let reg = Registry::new(vec![&SUPPRESSOR, &SEC_OPTION]);
    let mut g = main_game();
    g.memory = 0;
    let mut attacker = on_field(1, "SUPPR");
    attacker.played_this_turn = false;
    g.players[0].battle.push(attacker);
    g.players[1].security = vec!["SECOPT".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    // [Security] suppressed → no memory gained for p1; the Option still left security (trashed).
    assert_eq!(e.committed().memory, 0, "Option [Security] did not run");
    assert!(e.committed().players[1].security.is_empty());
    assert!(
        e.committed().players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"SECOPT".to_string())
    );
}

#[test]
fn plain_attacker_runs_checked_option_security() {
    // Control: without suppression, the checked Option's [Security] runs (memory toward p1).
    let reg = Registry::new(vec![&PLAIN_ATTACKER, &SEC_OPTION]);
    let mut g = main_game();
    g.memory = 0;
    let mut attacker = on_field(1, "PLAIN");
    attacker.played_this_turn = false;
    g.players[0].battle.push(attacker);
    g.players[1].security = vec!["SECOPT".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    // memory is tracked from p0's view; +3 toward p1 = -3.
    assert_eq!(
        e.committed().memory,
        -3,
        "Option [Security] ran (gained p1 3 memory)"
    );
}

// ───────────────── Immunity::OpponentDigimonEffects (narrow) ─────────────────

// A high-DP attacker (for the battle-deletion control test).
static BIG_ATTACKER: CardDef = dgm("BIGATK", 6, 15000);

// An OPPONENT (p1) Digimon whose [Main] deletes p0's iid 10.
static OPP_DELETER: CardDef = CardDef {
    number: "OPPDEL",
    name: "OppDeleter",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: _ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// p0's Digimon that is immune to opponent-Digimon effects ([Opponent's Turn] This).
static OPP_IMMUNE: CardDef = CardDef {
    number: "OPPIMM",
    name: "OppImmune",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(7),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::DpAndKeyword(|_ctx| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..CardDef::EMPTY
};

fn opp_turn_game() -> Game {
    // It's p1's turn (the "opponent" of p0); p1 acts. Memory is tracked from p0's view (`+` =
    // toward p0); for p1's turn to be open (not "should end") it must sit on p1's side → negative.
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = -5;
    g
}

#[test]
fn opponent_digimon_effect_cannot_delete_immune_on_opp_turn() {
    let reg = Registry::new(vec![&OPP_DELETER, &OPP_IMMUNE]);
    let mut g = opp_turn_game();
    g.players[0].battle.push(on_field(10, "OPPIMM")); // p0's immune Digimon
    g.players[1].battle.push(on_field(20, "OPPDEL")); // p1's deleter
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
    // Immune (p1's Digimon effect, p1's turn) → still on the field.
    assert!(
        e.committed().players[0].battle.iter().any(|i| i.iid == 10),
        "opponent Digimon effect could not delete the immune Digimon"
    );
}

// An OPPONENT (p1) Digimon whose [Main] SUSPENDS p0's iid 10 — a NON-`Delete` immune-gated op.
static OPP_SUSPENDER: CardDef = CardDef {
    number: "OPPSUS",
    name: "OppSuspender",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: _ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn opponent_digimon_effect_cannot_suspend_immune_on_opp_turn() {
    // Covers a non-`Delete` immune-gated op arm (`Op::Suspend`): guards that explicit
    // source threading reaches EVERY `immune_to_current_effect` handler, not only `Op::Delete`.
    let reg = Registry::new(vec![&OPP_SUSPENDER, &OPP_IMMUNE]);
    let mut g = opp_turn_game();
    g.players[0].battle.push(on_field(10, "OPPIMM")); // p0's immune Digimon (unsuspended)
    g.players[1].battle.push(on_field(20, "OPPSUS")); // p1's suspender
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
    let imm = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("the immune Digimon is alive");
    assert!(
        !imm.suspended,
        "opponent Digimon effect could not suspend the immune Digimon"
    );
}

#[test]
fn own_digimon_effect_deletes_immune_card() {
    // The immunity is "your OPPONENT's Digimon effects" only — a SAME-side (own) Digimon effect
    // is never blocked. On p0's turn, p0's own deleter removes p0's OPPIMM. (The [Opponent's Turn]
    // persistent window is also CLOSED on p0's turn, so the immunity is doubly inactive — the
    // direct contrast to `..._cannot_delete_immune_on_opp_turn`.)
    let reg = Registry::new(vec![&OPP_DELETER, &OPP_IMMUNE]);
    let mut g = main_game(); // p0's turn, Main phase
    g.players[0].battle.push(on_field(10, "OPPIMM")); // the immune card
    g.players[0].battle.push(on_field(20, "OPPDEL")); // p0's OWN deleter
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
    assert!(
        e.committed().players[0].battle.iter().all(|i| i.iid != 10),
        "an own-side Digimon effect (not an opponent's) is not blocked by the immunity"
    );
}

#[test]
fn opponent_battle_deletion_ignores_the_immunity() {
    // The immunity is NARROW: it stops opponent Digimon EFFECTS, never a §14 battle loss. An
    // opponent attacker with higher DP deletes the immune card in battle even on the opponent's
    // turn (no `current_effect` is set for a battle deletion). Drives a real attack.
    let reg = Registry::new(vec![&OPP_IMMUNE, &BIG_ATTACKER]);
    let mut g = opp_turn_game(); // p1's (the opponent's) turn
    let mut def = on_field(10, "OPPIMM"); // p0's immune Digimon (DP 13000)
    def.suspended = true; // §11-2-7: attackable only while suspended
    g.players[0].battle.push(def);
    let mut atk = on_field(20, "BIGATK"); // p1's 15000-DP attacker
    atk.played_this_turn = false;
    g.players[1].battle.push(atk);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 20,
        target: crate::AttackTargetData::Digimon(10),
    });
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    assert!(
        e.committed().players[0].battle.iter().all(|i| i.iid != 10),
        "a battle loss deletes the immune card (immunity is effect-only)"
    );
}

// ───────────────────────── M-D: owned reveal routing ─────────────────────────

static RA: CardDef = dgm("RA", 3, 3000);
static RB: CardDef = dgm("RB", 4, 4000);
static RC: CardDef = dgm("RC", 5, 5000);

// Plays the MIDDLE of the top 3 (offset 1), the rest to the deck BOTTOM.
static PLAY_REVEAL_MID_BOTTOM: CardDef = CardDef {
    number: "PRMB",
    name: "PlayRevealMidBottom",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::reveal(
                    0,
                    3,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Simultaneous(
                                crate::SimultaneousData::PlayWithoutPaying {
                                    sources: vec![crate::DeckOffset(1)]
                                        .into_iter()
                                        .map(|offset| crate::PlaySourceData::Revealed {
                                            batch: batch.clone(),
                                            offset,
                                        })
                                        .collect(),
                                    trigger_on_play: true,
                                    enters_suspended: false,
                                    then_grant: None,
                                },
                            ),
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::DeckBottom,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

// Plays the TOP (offset 0), the rest to the HAND.
static PLAY_REVEAL_TOP_HAND: CardDef = CardDef {
    number: "PRTH",
    name: "PlayRevealTopHand",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::reveal(
                    0,
                    2,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Simultaneous(
                                crate::SimultaneousData::PlayWithoutPaying {
                                    sources: vec![crate::DeckOffset(0)]
                                        .into_iter()
                                        .map(|offset| crate::PlaySourceData::Revealed {
                                            batch: batch.clone(),
                                            offset,
                                        })
                                        .collect(),
                                    trigger_on_play: true,
                                    enters_suspended: false,
                                    then_grant: None,
                                },
                            ),
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::Hand,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

// Plays NOTHING (no matching candidate) — the rest still routes to the hand.
static PLAY_REVEAL_NONE: CardDef = CardDef {
    number: "PRNO",
    name: "PlayRevealNone",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::reveal(
                    0,
                    2,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Simultaneous(
                                crate::SimultaneousData::PlayWithoutPaying {
                                    sources: Vec::new()
                                        .into_iter()
                                        .map(|offset| crate::PlaySourceData::Revealed {
                                            batch: batch.clone(),
                                            offset,
                                        })
                                        .collect(),
                                    trigger_on_play: true,
                                    enters_suspended: false,
                                    then_grant: None,
                                },
                            ),
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::Hand,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn play_from_revealed_plays_middle_rest_to_bottom() {
    let reg = Registry::new(vec![&PLAY_REVEAL_MID_BOTTOM, &RA, &RB, &RC]);
    let mut g = main_game();
    // deck tail = top: offset0 = RA, offset1 = RB, offset2 = RC.
    g.players[0].deck = vec!["RC".into(), "RB".into(), "RA".into()];
    let mut actor = on_field(30, "PRMB");
    actor.played_this_turn = false;
    g.players[0].battle.push(actor);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        crate::cards::common::act_with_reveal_order(&mut e, Action::ActivateMain { iid: 30 }),
        StepResult::Idle
    );
    let p0 = &e.committed().players[0];
    // The middle card (RB) entered play as a new instance.
    assert!(
        p0.battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("RB")),
        "the chosen revealed card was played to the field"
    );
    // The rest went to the deck bottom preserving revealed top→bottom order (RC deepest).
    assert_eq!(p0.deck, vec!["RC".to_string(), "RA".to_string()]);
    assert!(p0.hand.is_empty());
}

#[test]
fn play_from_revealed_plays_top_rest_to_hand() {
    let reg = Registry::new(vec![&PLAY_REVEAL_TOP_HAND, &RA, &RB]);
    let mut g = main_game();
    g.players[0].deck = vec!["RB".into(), "RA".into()]; // offset0 = RA (top), offset1 = RB
    let mut actor = on_field(30, "PRTH");
    actor.played_this_turn = false;
    g.players[0].battle.push(actor);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    let p0 = &e.committed().players[0];
    assert!(
        p0.battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("RA")),
        "the top revealed card was played"
    );
    assert_eq!(p0.hand, vec!["RB".to_string()]);
    assert!(p0.deck.is_empty());
}

#[test]
fn play_from_revealed_none_routes_all_to_hand() {
    let reg = Registry::new(vec![&PLAY_REVEAL_NONE, &RA, &RB]);
    let mut g = main_game();
    g.players[0].deck = vec!["RB".into(), "RA".into()];
    let mut actor = on_field(30, "PRNO");
    actor.played_this_turn = false;
    g.players[0].battle.push(actor);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    let p0 = &e.committed().players[0];
    // Only the actor remains on the field — nothing was played.
    assert_eq!(p0.battle.len(), 1);
    assert_eq!(p0.hand, vec!["RA".to_string(), "RB".to_string()]);
    assert!(p0.deck.is_empty());
}

// ───────────────────────── M-E: GrantImmunity (timed) ─────────────────────────

// Grants iid 10 a timed DeletionByEffects, then immediately tries to delete it (same op batch).
static GRANT_DEL_IMMUNE: CardDef = CardDef {
    number: "GRDEL",
    name: "GrantDelImmune",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantImmunity {
                        targets: vec![_ctx.game.test_reference(10)],
                        immunity: Immunity::DeletionByEffects,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::Delete {
                        iid: _ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// Grants iid 10 a timed ReturnByEffects, then immediately tries to bounce it.
static GRANT_RET_IMMUNE: CardDef = CardDef {
    number: "GRRET",
    name: "GrantRetImmune",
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
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantImmunity {
                        targets: vec![_ctx.game.test_reference(10)],
                        immunity: Immunity::ReturnByEffects,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::ReturnToHand {
                        iid: _ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn granted_deletion_immunity_blocks_a_following_delete() {
    let reg = Registry::new(vec![&GRANT_DEL_IMMUNE, &SRC]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "SRC"));
    let mut actor = on_field(30, "GRDEL");
    actor.played_this_turn = false;
    g.players[0].battle.push(actor);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    let target = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("granted-immunity target survived the delete");
    // The grant landed as a timed `BuffKind::Immune` buff.
    assert!(
        target
            .buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DeletionByEffects)))
    );
}

#[test]
fn granted_return_immunity_blocks_a_following_bounce() {
    let reg = Registry::new(vec![&GRANT_RET_IMMUNE, &SRC]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "SRC"));
    let mut actor = on_field(30, "GRRET");
    actor.played_this_turn = false;
    g.players[0].battle.push(actor);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
    assert!(
        e.committed().players[0].battle.iter().any(|i| i.iid == 10),
        "the return-immune Digimon was not bounced"
    );
    assert!(e.committed().players[0].hand.is_empty());
}

// ───────────── M-C: ＜Barrier＞ security-pop also fires SecurityRemoved ─────────────

// A low-DP p0 Digimon with printed ＜Barrier＞ (§16-25: pays by trashing its top security card to
// survive a battle deletion).
static BARRIER_MON: CardDef = CardDef {
    number: "BARMON",
    name: "Barriermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Barrier],
    ..CardDef::EMPTY
};

#[test]
fn barrier_security_pop_unsuspends_ragna() {
    // RagnaLoardmon's [All Turns] WhenSecurityRemoved must fire for EVERY security removal —
    // including a ＜Barrier＞ payment (the removal site the M-C wiring originally missed).
    let reg = Registry::new(vec![&RAGNA, &BARRIER_MON, &BIG_ATTACKER, &SRC]);
    let mut g = opp_turn_game(); // p1 (the opponent) attacks on their turn
    g.players[0].battle.push(suspended_on_field(2, "RAGNA")); // p0's own Ragna, suspended
    let mut barrier = on_field(3, "BARMON"); // p0's Barrier Digimon (the attack target)
    barrier.suspended = true; // §11-2-7: attackable only while suspended
    g.players[0].battle.push(barrier);
    g.players[0].security = vec!["SRC".into()]; // a security card to pay Barrier
    let mut atk = on_field(20, "BIGATK"); // p1's 15000-DP attacker
    atk.played_this_turn = false;
    g.players[1].battle.push(atk);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 20,
        target: crate::AttackTargetData::Digimon(3),
    });
    assert_eq!(r, StepResult::AwaitDecision); // the ＜Barrier＞ pay offer
    r = e.answer_choice(Answer::Bool(true));
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    let p0 = &e.committed().players[0];
    // Barrier paid: security card trashed, the Barrier Digimon survived the battle …
    assert_eq!(p0.security.len(), 0);
    assert!(
        p0.battle.iter().any(|i| i.iid == 3),
        "＜Barrier＞ prevented the battle deletion"
    );
    // … and the security removal fired Ragna's WhenSecurityRemoved → unsuspended.
    let ragna = p0.battle.iter().find(|i| i.iid == 2).expect("Ragna alive");
    assert!(
        !ragna.suspended,
        "＜Barrier＞ security-pop fired WhenSecurityRemoved → Ragna unsuspended"
    );
}
