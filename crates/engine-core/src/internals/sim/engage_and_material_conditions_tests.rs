//! (EX12) mechanism tests. Each builds throwaway `CardDef` statics exercising the new
//! engine primitives and drives them through the REAL engine path (`Engine::act` / `Sim` steps),
//! failing if the mechanism is reverted. Mirrors `blind_placement_and_leave_reactions_tests.rs`.
//!
//! NEW-1  `Property::Engage` — the unrestricted end-of-turn attack window (`Sim::engage_step`):
//!        player + SUSPENDED opponent Digimon targets, no self-deletion (contrast ＜Execute＞).
//! NEW-2  ＜Guard＞ (`Property::Guard` + `Kw::Guard`) — sacrifice a Guard holder to stop another
//!        Digimon's opponent-effect leave; batch-wide shield; own-effect leaves never trigger.
//! NEW-4  `OptionUseSource::UnderInstance` — use an Option stored under a DIGIMON host.
//! NEW-5  `When::WhenAnyDigimonAttacks` — the any-side attack union under ONE OPT key.
//! NEW-6  `Op::DnaDigivolve { then }` — the result-bound riders (`DnaThen::MayAttack` /
//!        `DnaThen::MaySwitchAttackTargetToYours`).
//! NEW-7  `Sim::security_attack_sweep` — `{Security}[Your Turn] when you attack` boxes on
//!        FACE-UP security cards (face-down copies stay dormant; §15-14-1 OPT honoured).
//! NEW-8  `DecodeSpec.is` — the free-form ＜Decode＞ spec predicate.
//! NEW-9  `Kw::Execute` — a GRANTED ＜Execute＞ opens the end-of-turn window.
//! NEW-10 `XrosMaterialSpec.is` — the free-form DigiXros material predicate.

use crate::*;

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

fn suspended(mut i: Instance) -> Instance {
    i.suspended = true;
    i
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.next_iid = 100;
    g
}

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}

// ════════════════════════════════ NEW-1 — ＜Engage＞ ════════════════════════════════

static ENGAGER: CardDef = CardDef {
    properties: &[Property::Engage],
    ..dgm("ENGAGER", &[Color::Black], 5, 7000)
};
static SMALL: CardDef = dgm("SMALL", &[Color::Red], 3, 2000);

#[test]
fn new1_engage_attacks_suspended_digimon_and_survives() {
    let reg = Registry::new(vec![&ENGAGER, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["ENGAGER"]));
    g.players[1].battle.push(suspended(inst(2, &["SMALL"])));
    // targets = [Player, Digimon(2)] (legal_attack_targets order); labels = [decline, player, "2"].
    let answers = [Answer::Number(2)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.queue_end_turn_keywords(0)
        .expect("queue end-turn keywords");
    sim.settle().expect("resolve end-turn keywords");
    let engage = sim.events.iter().position(|event| {
        matches!(
            event,
            ClientEvent::KeywordActivated {
                keyword: Kw::Engage,
                ..
            }
        )
    });
    let attack = sim
        .events
        .iter()
        .position(|event| matches!(event, ClientEvent::AttackDeclared { .. }));
    assert!(
        engage.is_some() && attack.is_some() && engage < attack,
        "＜Engage＞ must announce before its attack declaration; got {:?}",
        sim.events
    );
    let engage_id = sim.events.iter().find_map(|event| match event {
        ClientEvent::KeywordActivated {
            keyword: Kw::Engage,
            attack_id,
            ..
        } => *attack_id,
        _ => None,
    });
    let attack_id = sim.events.iter().find_map(|event| match event {
        ClientEvent::AttackDeclared { attack_id, .. } => *attack_id,
        _ => None,
    });
    assert!(engage_id.is_some(), "＜Engage＞ carries an attack id");
    assert_eq!(
        engage_id, attack_id,
        "＜Engage＞ belongs to its announced attack"
    );
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "the suspended opponent Digimon was attacked and deleted in battle"
    );
    assert!(
        crate::find_instance(&g, 1).is_some(),
        "＜Engage＞ has NO post-attack self-deletion (contrast ＜Execute＞)"
    );
}

static PIERCER: CardDef = CardDef {
    properties: &[Property::Piercing],
    ..dgm("PIERCER", &[Color::Black], 5, 7000)
};

#[test]
fn piercing_announces_before_its_security_check() {
    let reg = Registry::new(vec![&PIERCER, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["PIERCER"]));
    g.players[1].battle.push(suspended(inst(2, &["SMALL"])));
    g.players[1].security = vec![SecCard::down("SMALL".into())];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        }),
        StepResult::Idle
    );
    let piercing = e.events().iter().position(|event| {
        matches!(
            event,
            ClientEvent::KeywordActivated {
                keyword: Kw::Piercing,
                ..
            }
        )
    });
    let security = e
        .events()
        .iter()
        .position(|event| matches!(event, ClientEvent::SecurityChecked { .. }));
    assert!(
        piercing.is_some() && security.is_some() && piercing < security,
        "＜Piercing＞ must announce before the security check; got {:?}",
        e.events()
    );
    let piercing_id = e.events().iter().find_map(|event| match event {
        ClientEvent::KeywordActivated {
            keyword: Kw::Piercing,
            attack_id,
            ..
        } => *attack_id,
        _ => None,
    });
    let security_id = e.events().iter().find_map(|event| match event {
        ClientEvent::SecurityChecked { attack_id, .. } => *attack_id,
        _ => None,
    });
    assert!(piercing_id.is_some(), "＜Piercing＞ carries an attack id");
    assert_eq!(
        piercing_id, security_id,
        "＜Piercing＞ belongs to its security check"
    );
}

#[test]
fn new1_engage_cannot_target_unsuspended_digimon() {
    // An UNSUSPENDED opponent Digimon is NOT a legal ＜Engage＞ target (ordinary §11-2-7-1 —
    // contrast ＜Execute＞'s waiver): the only target is the player.
    let reg = Registry::new(vec![&ENGAGER, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["ENGAGER"]));
    g.players[1].battle.push(inst(2, &["SMALL"])); // unsuspended
    g.players[1].security = vec![SecCard::down("SMALL".into()), SecCard::down("SMALL".into())];
    // targets = [Player] only; labels = [decline, player]. Mode 1 attacks the player — a mode 2
    // (the Digimon) would be out of range and decline (revert-proof: with the ＜Execute＞ waiver
    // the Digimon would be offered and this test's security assert would fail).
    let answers = [Answer::Number(1)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.queue_end_turn_keywords(0)
        .expect("queue end-turn keywords");
    sim.settle().expect("resolve end-turn keywords");
    assert_eq!(
        g.players[1].security.len(),
        1,
        "the ＜Engage＞ attack hit the player (one security check)"
    );
    assert!(
        crate::find_instance(&g, 2).is_some(),
        "the unsuspended Digimon was never a legal target"
    );
}

#[test]
fn new1_engage_window_opens_through_the_real_turn_end() {
    // The END-TO-END wiring test (P2-1): the ＜Engage＞ window must open via the REAL §6-6
    // turn-end dispatch (`turn.rs` → `engage_step`), not only when `engage_step` is called
    // directly — deleting the `turn.rs` call site must fail THIS test.
    let reg = Registry::new(vec![&ENGAGER, &SMALL]);
    let mut g = main_game();
    g.memory = 0; // Pass pushes memory to p1's side, ending p0's turn
    g.players[0].battle.push(inst(1, &["ENGAGER"]));
    g.players[1].battle.push(suspended(inst(2, &["SMALL"])));
    g.players[1].security = vec![SecCard::down("SMALL".into())];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Pass);
    let mut offered = false;
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 6 {
        guard += 1;
        let d = e.decision().expect("decision").clone();
        r = match d.kind.selection_kind() {
            DecisionKind::ChooseMode { labels, .. } if labels.iter().any(|l| l.en == "2") => {
                offered = true;
                // labels = [decline, player, "2"] → mode 2 = the suspended Digimon.
                e.answer_choice(Answer::Number(2))
            }
            DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(false)),
        };
    }
    assert_eq!(r, StepResult::Idle);
    assert!(
        offered,
        "the ＜Engage＞ end-of-turn window offered the attack via turn.rs"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 2),
        "the ＜Engage＞ attack resolved through the real turn end"
    );
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1),
        "no ＜Execute＞-style self-deletion"
    );
}

// ════════════════════════════════ NEW-2 — ＜Guard＞ ════════════════════════════════

static GUARDIAN: CardDef = CardDef {
    properties: &[Property::Guard],
    ..dgm("GUARDIAN", &[Color::Yellow], 4, 6000)
};
// A p1 Tamer whose [Main] deletes p0's battle iid 1 (an OPPONENT effect from p0's view).
static OPP_DELETER: CardDef = CardDef {
    number: "T-OPPDEL",
    name: "T-OPPDEL",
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
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// A p1 Tamer whose [Main] deletes BOTH p0 battle iids 1 and 3 in one resolution (one frame).
static OPP_MASS_DELETER: CardDef = CardDef {
    number: "T-OPPMASS",
    name: "T-OPPMASS",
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
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(3)],
                    }
                    .into_ops(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new2_guard_sacrifices_to_prevent_opponent_effect_deletion() {
    let reg = Registry::new(vec![&SMALL, &GUARDIAN, &OPP_DELETER]);
    let mut g = main_game();
    g.turn = 1; // the opponent's turn — their Tamer activates
    g.players[0].battle.push(inst(1, &["SMALL"]));
    g.players[0].battle.push(inst(2, &["GUARDIAN"]));
    g.players[1].battle.push(inst(10, &["T-OPPDEL"]));
    let mut e = Engine::new(g, &reg);
    // The ＜Guard＞ offer is an optional pick over the protectors — accept iid 2.
    let r = e.act(Action::ActivateMain { iid: 10 });
    assert_eq!(r, StepResult::AwaitDecision, "the ＜Guard＞ offer pauses");
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1),
        "the protected Digimon did NOT leave"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 2),
        "the ＜Guard＞ holder was deleted as the cost"
    );
}

#[test]
fn new2_guard_never_triggers_on_own_effect_leave() {
    // The leave cause is the LEAVER's own controller's effect — ＜Guard＞'s "by your opponent's
    // effects" gate must not fire (no pause, the deletion resolves).
    static SELF_DELETER: CardDef = CardDef {
        number: "T-SELFDEL",
        name: "T-SELFDEL",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&SMALL, &GUARDIAN, &SELF_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["SMALL"]));
    g.players[0].battle.push(inst(2, &["GUARDIAN"]));
    g.players[0].battle.push(inst(3, &["T-SELFDEL"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 3 }),
        StepResult::Idle,
        "no ＜Guard＞ pause on an own-effect deletion"
    );
    let c = e.committed();
    assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 2),
        "the ＜Guard＞ holder stayed put"
    );
}

#[test]
fn new2_one_guard_shields_the_whole_batch() {
    // One Guard sacrifice protects both members of the same leave event.
    let reg = Registry::new(vec![&SMALL, &GUARDIAN, &OPP_MASS_DELETER]);
    let mut g = main_game();
    g.turn = 1;
    g.players[0].battle.push(inst(1, &["SMALL"]));
    g.players[0].battle.push(inst(2, &["GUARDIAN"]));
    g.players[0].battle.push(inst(3, &["SMALL"]));
    g.players[1].battle.push(inst(10, &["T-OPPMASS"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 10 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1)
            && c.players[0].battle.iter().any(|i| i.iid == 3),
        "BOTH simultaneous leavers were shielded by the one sacrifice"
    );
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 2),
        "exactly one ＜Guard＞ deletion paid for the batch"
    );
}

#[test]
fn new2_granted_guard_via_kw_mirror() {
    // A GRANTED ＜Guard＞ (`Kw::Guard`, the EX12-072 aura path) is read through the single
    // `has_keyword` — a plain Digimon carrying the buff offers the sacrifice.
    let reg = Registry::new(vec![&SMALL, &OPP_DELETER]);
    let mut g = main_game();
    g.turn = 1;
    g.players[0].battle.push(inst(1, &["SMALL"]));
    let mut holder = inst(2, &["SMALL"]);
    holder.buffs.push(Buff::rule(
        BuffKind::Keyword(Kw::Guard),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(holder);
    g.players[1].battle.push(inst(10, &["T-OPPDEL"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 10 }),
        StepResult::AwaitDecision,
        "the granted ＜Guard＞ opens the offer"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
}

// ════════════════════════════════ NEW-4 — UnderInstance option use ════════════════════════════════

static STORED_OPT: CardDef = CardDef {
    number: "T-STOREDOPT",
    name: "T-STOREDOPT",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 4,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};
// A p0 Tamer whose [Main] uses the Option stored UNDER the DIGIMON host iid 1 (stack idx 0).
static UNDER_USER: CardDef = CardDef {
    number: "T-UNDERUSE",
    name: "T-UNDERUSE",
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
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::UseOptionFree {
                        player: ctx.controller,
                        source: crate::OptionUseSourceData::UnderInstance {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(1),
                                0,
                            ),
                        },
                        payment: Payment::WithoutPaying,
                        used_to_security: false,
                        waive_color: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static BLACK_DGM: CardDef = dgm("BLACKDGM", &[Color::Black], 4, 5000);

#[test]
fn new4_use_option_from_under_a_digimon_host() {
    let reg = Registry::new(vec![&STORED_OPT, &UNDER_USER, &BLACK_DGM]);
    let mut g = main_game();
    // The Option sits BELOW the Digimon top (a digivolution-stack storage slot).
    g.players[0]
        .battle
        .push(inst(1, &["T-STOREDOPT", "BLACKDGM"]));
    g.players[0].battle.push(inst(2, &["T-UNDERUSE"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 4, "the stored Option's [Main] resolved");
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["BLACKDGM"],
        "the used Option left the stack"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "T-STOREDOPT"),
        "§9-1-5: the used Option was trashed"
    );
}

// ════════════════════════════════ NEW-5 — WhenAnyDigimonAttacks ════════════════════════════════

// A p0 board observer: "[All Turns] [Once Per Turn] when a Digimon attacks, gain 2 memory."
static ANY_ATK_OBS: CardDef = CardDef {
    number: "T-ANYATK",
    name: "T-ANYATK",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::WhenAnyDigimonAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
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
static ATTACKER: CardDef = dgm("ATTACKER", &[Color::Red], 4, 5000);

#[test]
fn new5_fires_on_your_own_attack() {
    let reg = Registry::new(vec![&ANY_ATK_OBS, &ATTACKER, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["ATTACKER"]));
    g.players[0].battle.push(inst(2, &["T-ANYATK"]));
    g.players[1].battle.push(suspended(inst(10, &["SMALL"])));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        2,
        "the union trigger fired on OUR attack"
    );
}

#[test]
fn new5_fires_on_the_opponents_attack() {
    let reg = Registry::new(vec![&ANY_ATK_OBS, &ATTACKER, &SMALL]);
    let mut g = main_game();
    g.turn = 1; // the OPPONENT attacks
    g.players[0].battle.push(inst(2, &["T-ANYATK"]));
    g.players[0].battle.push(suspended(inst(3, &["SMALL"])));
    g.players[1].battle.push(inst(10, &["ATTACKER"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(3),
        }),
        StepResult::Idle
    );
    // p0-axis memory: the p0 observer gained 2 → memory moves toward p0 (+2).
    assert_eq!(
        e.committed().memory,
        2,
        "the union trigger fired on the OPPONENT's attack too"
    );
}

#[test]
fn new5_once_per_turn_is_one_key_across_attacks() {
    let reg = Registry::new(vec![&ANY_ATK_OBS, &ATTACKER, &SMALL]);
    let mut g = main_game();
    g.memory = 6; // stay in Main after the first attack
    g.players[0].battle.push(inst(1, &["ATTACKER"]));
    g.players[0].battle.push(inst(4, &["ATTACKER"]));
    g.players[0].battle.push(inst(2, &["T-ANYATK"]));
    g.players[1].battle.push(suspended(inst(10, &["SMALL"])));
    g.players[1].battle.push(suspended(inst(11, &["SMALL"])));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 8, "first attack: +2");
    assert_eq!(
        e.act(Action::Attack {
            attacker: 4,
            target: crate::AttackTargetData::Digimon(11),
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        8,
        "[Once Per Turn]: the SECOND attack of the turn does not fire the box again"
    );
}

// ════════════════════════════════ NEW-6 — DnaThen riders ════════════════════════════════

static DNA_TOP: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        cost: 0,
    }],
    ..dgm("DNATOP", &[Color::Red], 5, 9000)
};
static RED4: CardDef = dgm("RED4", &[Color::Red], 4, 4000);
// A p0 Tamer whose [Main] DNA-digivolves iids 1+2 into hand idx 0 with the MayAttack rider.
static DNA_ATTACK_GRANTER: CardDef = CardDef {
    number: "T-DNAATK",
    name: "T-DNAATK",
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
                    crate::OpData::DnaDigivolve {
                        hand_idx: 0,
                        sources: [ctx.game.test_reference(1), ctx.game.test_reference(2)],
                        then: Some(DnaThen::MayAttack),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new6_dna_then_may_attack_offers_the_result() {
    let reg = Registry::new(vec![&DNA_TOP, &RED4, &SMALL, &DNA_ATTACK_GRANTER]);
    let mut g = main_game();
    g.players[0].hand = vec!["DNATOP".into()];
    g.players[0].deck = vec!["SMALL".into(); 4]; // the §8-2-3 DNA draw
    g.players[0].battle.push(inst(1, &["RED4"]));
    g.players[0].battle.push(inst(2, &["RED4"]));
    g.players[0].battle.push(inst(3, &["T-DNAATK"]));
    g.players[1].battle.push(suspended(inst(10, &["SMALL"])));
    let mut e = Engine::new(g, &reg);
    // The rider's optional attack: targets = [Player, Digimon(10)]; labels = [decline, player, "10"].
    let r = e.act(Action::ActivateMain { iid: 3 });
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::OrderCards { .. }
    ));
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Indices(vec![0, 1]));
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the MayAttack rider offers a target"
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the DNA RESULT attacked and deleted the suspended opponent Digimon"
    );
    let result = c.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().is_some_and(|t| t == "DNATOP"))
        .expect("the DNA result is on the field");
    assert!(result.suspended, "the granted attack suspended on declare");
}

// A p0 REACTOR: when the opponent attacks, DNA-digivolve 1+2 into hand 0 and MAY switch the
// attack target to one of ours (the EX12-017 [Counter]-shape, driven off WhenOpponentAttacks
// for test simplicity — the rider only needs an IN-FLIGHT attack).
static DNA_SWITCHER: CardDef = CardDef {
    number: "T-DNASW",
    name: "T-DNASW",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolve {
                        hand_idx: 0,
                        sources: [ctx.game.test_reference(1), ctx.game.test_reference(2)],
                        then: Some(DnaThen::MaySwitchAttackTargetToYours),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new6_dna_then_switch_retargets_the_inflight_attack() {
    let reg = Registry::new(vec![&DNA_TOP, &RED4, &SMALL, &ATTACKER, &DNA_SWITCHER]);
    let mut g = main_game();
    g.turn = 1;
    g.players[0].hand = vec!["DNATOP".into()];
    g.players[0].deck = vec!["SMALL".into(); 4];
    g.players[0].battle.push(inst(1, &["RED4"]));
    g.players[0].battle.push(inst(2, &["RED4"]));
    g.players[0].battle.push(inst(3, &["T-DNASW"]));
    g.players[0].battle.push(suspended(inst(4, &["SMALL"]))); // the declared target
    g.players[1].battle.push(inst(10, &["ATTACKER"]));
    let mut e = Engine::new(g, &reg);
    // p1 attacks the SMALL (iid 4); the reactor DNA-digivolves (result iid = 100) and the rider
    // pick offers the controller's Digimon (100 included) — choose the DNA result: the 9000-DP
    // DNATOP then wins the battle against the 5000-DP attacker.
    let r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Digimon(4),
    });
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::OrderCards { .. }
    ));
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Indices(vec![0, 1]));
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the switch rider offers a pick"
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![100])), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 4),
        "the ORIGINAL target survived (the attack was re-aimed)"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the attacker lost the battle against the 9000-DP DNA result"
    );
}

// ════════════════════════════════ NEW-7 — {Security} attack sweep ════════════════════════════════

// "{Security} [Your Turn] [Once Per Turn] when you attack, gain 3 memory."
static SEC_ATK_BOX: CardDef = CardDef {
    number: "T-SECATK",
    name: "T-SECATK",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::WhenYouAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 3,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new7_faceup_security_attack_box_fires_facedown_stays_dormant() {
    let reg = Registry::new(vec![&SEC_ATK_BOX, &ATTACKER, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["ATTACKER"]));
    // One FACE-UP copy (fires) + one FACE-DOWN copy (dormant, §15-14-5).
    g.players[0].security = vec![
        SecCard::up("T-SECATK".into()),
        SecCard::down("T-SECATK".into()),
    ];
    g.players[1].battle.push(suspended(inst(10, &["SMALL"])));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        3,
        "exactly the FACE-UP box fired (+3); the face-down copy stayed dormant"
    );
}

#[test]
fn new7_security_attack_box_honours_once_per_turn() {
    let reg = Registry::new(vec![&SEC_ATK_BOX, &ATTACKER, &SMALL]);
    let mut g = main_game();
    g.memory = 4; // stay in Main after the first attack (+3 keeps it ours)
    g.players[0].battle.push(inst(1, &["ATTACKER"]));
    g.players[0].battle.push(inst(2, &["ATTACKER"]));
    g.players[0].security = vec![SecCard::up("T-SECATK".into())];
    g.players[1].battle.push(suspended(inst(10, &["SMALL"])));
    g.players[1].battle.push(suspended(inst(11, &["SMALL"])));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 7, "first attack: +3");
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(11),
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        7,
        "[Once Per Turn]: the second attack does not re-fire the security box"
    );
}

// ════════════════════════════════ NEW-8 — DecodeSpec.is ════════════════════════════════

static DEC_PRED: DecodeSpec = DecodeSpec {
    is: Some(|d| d.definition().name.contains("RED")),
    ..DecodeSpec::EMPTY
};
static DECODER_PRED: CardDef = CardDef {
    properties: &[Property::Decode { spec: &DEC_PRED }],
    ..dgm("DECPRED", &[Color::Red], 5, 7000)
};

#[test]
fn new8_decode_spec_is_predicate_gates_the_play() {
    // The holder leaves by an opponent effect; ＜Decode＞ may play the under-card matching the
    // `is` predicate (RED4) — the non-matching SMALL under-card is not offered.
    let reg = Registry::new(vec![&DECODER_PRED, &RED4, &SMALL, &OPP_DELETER]);
    let mut g = main_game();
    g.turn = 1;
    g.players[0]
        .battle
        .push(inst(1, &["SMALL", "RED4", "DECPRED"]));
    g.players[1].battle.push(inst(10, &["T-OPPDEL"]));
    let mut e = Engine::new(g, &reg);
    // Decode gate (yes/no) → the qualifying-card pick is FORCED (single candidate) or offered.
    let r = e.act(Action::ActivateMain { iid: 10 });
    assert_eq!(r, StepResult::AwaitDecision, "the ＜Decode＞ gate pauses");
    let r = e.answer_choice(Answer::Indices(vec![0]));
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|t| t == "RED4")),
        "the predicate-matching under-card was played"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "SMALL"),
        "the non-matching under-card went to the trash with the leave"
    );
}

// ════════════════════════════════ NEW-9 — granted ＜Execute＞ ════════════════════════════════

#[test]
fn new9_granted_execute_opens_the_end_of_turn_window() {
    let reg = Registry::new(vec![&ATTACKER, &SMALL]);
    let mut g = main_game();
    let mut holder = inst(1, &["ATTACKER"]);
    holder.buffs.push(Buff::rule(
        BuffKind::Keyword(Kw::Execute),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(holder);
    g.players[1].battle.push(inst(10, &["SMALL"])); // UNSUSPENDED — legal only under ＜Execute＞
    let answers = [Answer::Number(2)]; // [decline, player, "10"] → the Digimon
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.queue_end_turn_keywords(0)
        .expect("queue end-turn keywords");
    sim.settle().expect("resolve end-turn keywords");
    assert!(
        crate::find_instance(&g, 10).is_none(),
        "the granted ＜Execute＞ attacked the unsuspended opponent Digimon"
    );
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "§16-38: the ＜Execute＞ Digimon self-deletes after the attack"
    );
}

// ════════════════════════════════ NEW-10 — XrosMaterialSpec.is ════════════════════════════════

static XROS_PRED: CardDef = CardDef {
    number: "XROSPRED",
    name: "XROSPRED",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            // The EX12-015-shape OR: name-contains OR a trait, with a level maximum.
            is: Some(|d| {
                d.is_level_at_most(4)
                    && (d.matches_name(&crate::NameRef::test_contains("RED"))
                        || d.matches_trait(&crate::TraitRef::test_exact("SW")))
            }),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    ..CardDef::EMPTY
};
static PLAIN5: CardDef = dgm("PLAIN5", &[Color::Red], 5, 6000);

#[test]
fn new10_xros_material_is_predicate_gates_the_slot() {
    let reg = Registry::new(vec![&XROS_PRED, &RED4, &PLAIN5, &SMALL]);
    let mut g = main_game();
    g.memory = 8;
    g.players[0].hand = vec!["XROSPRED".into(), "RED4".into(), "PLAIN5".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // A matching material (RED4: level 4, name contains "RED") — accepted, cost 8-2=6.
    sim.digixros(0, 0, &[crate::XrosMaterialData::Hand(1)])
        .expect("no pause");
    drop(sim);
    assert!(
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|t| t == "XROSPRED")),
        "the predicate-matching material completed the DigiXros"
    );
    assert_eq!(g.memory, 8 - 6, "one filled slot: cost 8 − 2");

    // A NON-matching material (PLAIN5: level 5 — fails the `is` level cap): the slot rejects it,
    // the DigiXros pays the unreduced cost with the material unconsumed.
    let mut g2 = main_game();
    g2.memory = 9;
    g2.players[0].hand = vec!["XROSPRED".into(), "PLAIN5".into()];
    let mut sim2 = crate::sim::Sim::new(&mut g2, &reg, &[]);
    sim2.digixros(0, 0, &[crate::XrosMaterialData::Hand(1)])
        .expect("no pause");
    drop(sim2);
    assert!(
        g2.players[0].hand.iter().any(|x| x == "PLAIN5"),
        "the non-matching material was NOT consumed"
    );
}
