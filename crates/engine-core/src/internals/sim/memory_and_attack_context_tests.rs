//! (1) §1-4-2 memory-gauge cap and §1-3-11 full payment: a payable play can reach
//! the opposite ten; an unaffordable play is rejected. Memory gains still clamp at the gauge
//! boundary. Both paths run through the public `Engine`.
//! (2) `Engine::pause` post-fills `DecisionPrompt::attack` from the in-flight attack so every
//! mid-attack decision (not just blocks) tells the UI who is attacking what.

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

fn on_field(iid: Iid, card: &str) -> Instance {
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

static COSTLY: CardDef = CardDef {
    play_cost: CardNumber::new(15),
    ..dgm("CST7", 7, 11000)
};

#[test]
fn full_play_cost_must_fit_before_memory_can_reach_opponents_ten() {
    // §1-3-11: the full printed 15 must fit. An insufficient payment cannot be clamped.
    let reg = Registry::new(vec![&COSTLY]);
    for (memory, payable) in [(1, false), (5, true)] {
        let mut g = main_game();
        g.memory = memory;
        g.players[0].hand = vec!["CST7".into()];
        g.players[1].deck = vec!["CST7".into(); 3];
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert_eq!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            payable
        );
        g.ensure_card_ids();
        let before = serde_json::to_string(&g).expect("before");
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(action), StepResult::Idle);
        if payable {
            assert_eq!(crate::memory_from(e.committed(), 1), 10, "5 minus 15");
            assert_eq!(e.committed().players[0].battle.len(), 1);
        } else {
            assert_eq!(serde_json::to_string(e.committed()).expect("after"), before);
        }
    }
}

// An opponent-Tamer-play reactor gaining 15 — far past the gauge.
static BIG_GAINER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx
                    .event
                    .tamer_plays()
                    .any(|play| play.player != ctx.controller)
                {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 15,
                    },
                ]))
            },
        },
    )],
    ..dgm("GNR5", 5, 7000)
};

static A_TAMER: CardDef = CardDef {
    number: "TMR",
    name: "TMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

#[test]
fn gain_memory_caps_at_10() {
    let reg = Registry::new(vec![&BIG_GAINER, &A_TAMER]);
    let mut g = main_game();
    g.next_iid = 10;
    g.turn = 1;
    g.memory = -3; // 3 on player 1's side — player 1 may act
    g.players[0].battle.push(on_field(1, "GNR5"));
    g.players[1].hand = vec!["TMR".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 1, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        10,
        "−3 + 15 = 12 must clamp to 10 (§1-4-2), not overshoot"
    );
}

// ═══════════ Engine::pause post-fill: mid-attack decisions carry the attack context ═══════════

static GATE_PROMPT: PromptRef = PromptRef::new("fire?", "fire?", "fire?", "fire?");

// A [When Attacking] optional gate — pauses on a yes/no mid-attack (retarget/counter shape).
static PAUSING_ATTACKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("PAT6", 6, 12000)
};

#[test]
fn mid_attack_pause_carries_the_attack_context() {
    let reg = Registry::new(vec![&PAUSING_ATTACKER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "PAT6"));
    g.players[1].security = vec!["PAT6".into(), "PAT6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("paused on the yes/no");
    assert_eq!(
        d.prompt.attack,
        Some(AttackContext {
            attacker: 1,
            target: crate::AttackTargetData::Player,
            attacker_card: Some("PAT6".into()),
            target_card: None,
            security_battle: None,
            security_battle_dp: None,
            original_target: None,
            original_target_card: None,
        }),
        "a mid-attack pause names the in-flight attack (Engine::pause post-fill)"
    );
}

// The prompting shape used mid-attack, raised OUTSIDE an attack — no attack context invented.
static MAIN_GATED: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("MGT4", 4, 5000)
};

#[test]
fn non_attack_pause_carries_no_attack_context() {
    let reg = Registry::new(vec![&MAIN_GATED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "MGT4"));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::AwaitDecision);
    let d = e.decision().expect("paused on the yes/no");
    assert_eq!(
        d.prompt.attack, None,
        "no attack in flight → nothing post-filled"
    );
}

// ═══════════ Round 2: §1-2 game-over halts resolution; granted boxes name their donor ═══════════

// A winner-side [End of Attack] gate — must NOT ask once the game is already decided.
static EOA_GATED: CardDef = CardDef {
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("EOA6", 6, 12000)
};

#[test]
fn no_decisions_after_the_game_is_decided() {
    // §1-2: attacking an empty security wins at once — the attacker's own [End of Attack]
    // gate must not pause a finished game.
    let reg = Registry::new(vec![&EOA_GATED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "EOA6"));
    g.players[1].security = Vec::new(); // 0 security → the attack decides the game
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::Idle, "no decision may pause a decided game");
    assert_eq!(
        e.committed().winner(),
        Some(0),
        "the attacker's controller won"
    );
}

#[test]
fn granted_box_pick_names_the_donor_as_cause() {
    // EX12-016's granted [Start of Your Main Phase] force-attack: the target pick must name
    // the DONOR card as its cause (the run acts as the recipient's own, so the ordinary
    // controller≠chooser stamping can't see it), and the activation event carries `granted`.
    let reg = crate::card_registry();
    let mut g = main_game();
    g.memory = 2;
    g.next_iid = 100;
    g.players[0].hand = vec!["EX12-016".into()];
    // The recipient (>6000 DP: never a delete candidate) and a suspended P0 Digimon, so the
    // forced attack has TWO targets (player + Digimon) and must pause on the mode pick.
    let mut mine = on_field(1, "ST1-11");
    mine.suspended = true;
    g.players[0].battle.push(mine);
    g.players[1].battle.push(on_field(10, "ST1-11"));
    g.players[1].deck = vec!["ST1-03".into(); 4];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the curse pick pauses");
    r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "turn hands over → forced attack target pick"
    );
    let d = e.decision().expect("forced-attack mode pick");
    assert!(
        matches!(d.kind, DecisionKind::ChooseMode { .. }),
        "the pause is the forced-attack target offer, got {:?}",
        d.kind
    );
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("EX12-016"),
        "the granted box's pick names the donor card as its cause"
    );
    // Answer "player" and let the attack run out; the committed events must carry the
    // granted-flagged activation attributing the box to its donor.
    while e.decision().is_some() {
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                inherited_from: Some(f),
                granted: true,
                ..
            } if f.card.as_deref() == Some("EX12-016")
        )),
        "the granted activation is flagged and attributed to the donor"
    );
}

// §16-30 ＜Collision＞ half (a) is ENGINE-level: the defender's Digimon gain ＜Blocker＞ during a
// ＜Collision＞ attack even with no printed/granted Blocker anywhere (every post-BT16 Collision
// card missed the per-card aura copy — the block below must be offered regardless).
static COLLIDING: CardDef = CardDef {
    properties: &[Property::Collision],
    ..dgm("CLD6", 6, 12000)
};

#[test]
fn collision_forces_block_without_printed_blocker() {
    let reg = Registry::new(vec![&COLLIDING]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "CLD6"));
    g.players[1].battle.push(on_field(10, "CLD6")); // plain body: NO printed ＜Blocker＞
    g.players[1].security = vec!["CLD6".into(), "CLD6".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the §12 block decision must be offered (defender gained ＜Blocker＞ from §16-30)"
    );
    let d = e.decision().expect("block pick");
    match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, min, .. } => {
            assert_eq!(options, &vec![10], "the plain defender is a legal blocker");
            assert_eq!(*min, 1, "＜Collision＞ forces the block (§16-30 half b)");
        }
        other => panic!("expected the block ChooseDigimon, got {other:?}"),
    }
}

// A mid-security-battle pause must name the revealed card being battled (§13-1-8-3) — the
// stale "attacking the player" line told the user nothing they didn't already know.
static BARRIER_GATED: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("BAR5", 5, 5000)
};

#[test]
fn security_battle_pause_names_the_revealed_card() {
    // The 5000-DP checker ties the revealed 5000-DP Security Digimon → would be deleted →
    // its prevent gate pauses MID-battle; the context must carry the revealed card.
    let reg = Registry::new(vec![&BARRIER_GATED, &COSTLY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "BAR5"));
    g.players[1].battle.push(on_field(10, "CST7")); // keeps the game undecided post-attack
    g.players[1].security = vec!["BAR5".into(), "BAR5".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the prevent gate pauses mid-battle"
    );
    let d = e.decision().expect("gate");
    let atk = d.prompt.attack.as_ref().expect("attack context");
    assert_eq!(
        atk.security_battle.as_deref(),
        Some("BAR5"),
        "the context names the revealed Security Digimon being battled"
    );
}

// ═══════════ Round 5: the digivolve-cost pick names itself + its cause ═══════════

// An into-card with TWO qualifying lines at distinct costs (3 and 1) — forces the §8-1-2-1
// cost pick.
static TWO_LINE_INTO: CardDef = CardDef {
    digivolve: &[
        DigivolveReq {
            level: Some(3),
            cost: 3,
            colors: &[Color::Red],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 1,
            traits: &["XX"],
            ..DigivolveReq::EMPTY
        },
    ],
    ..dgm("TLI4", 4, 5000)
};

static XX_BASE: CardDef = CardDef {
    traits: &[crate::TypeTrait::TEST_XX],
    ..dgm("XXB3", 3, 3000)
};

#[test]
fn digivolve_cost_pick_names_itself_and_its_into_card() {
    let reg = Registry::new(vec![&TWO_LINE_INTO, &XX_BASE]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "XXB3"));
    g.players[0].hand = vec!["TLI4".into()];
    g.players[0].deck = vec!["XXB3".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "two distinct costs → the pick pauses"
    );
    let d = e.decision().expect("cost pick");
    assert_eq!(
        d.prompt.intent,
        PickIntent::DigivolveCost,
        "the pick is titled as a digivolve-cost choice, not a generic mode"
    );
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("TLI4"),
        "the card being digivolved INTO is the prompt source"
    );
}

// An Option-style [Main] effect that lets a Digimon digivolve (the EX12-074 shape): the cost
// pick inside ITS ops must name it as the cause — the player otherwise can't tell what
// enabled the out-of-nowhere digivolve offer.
static DV_ENABLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("DVE4", 4, 5000)
};

#[test]
fn effect_driven_digivolve_cost_pick_names_the_enabler_as_cause() {
    let reg = Registry::new(vec![&TWO_LINE_INTO, &XX_BASE, &DV_ENABLER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "XXB3"));
    g.players[0].battle.push(on_field(2, "DVE4"));
    g.players[0].hand = vec!["TLI4".into()];
    g.players[0].deck = vec!["XXB3".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the effect-driven cost pick pauses"
    );
    let d = e.decision().expect("cost pick");
    assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("DVE4"),
        "the enabling effect's card is stamped as the cause"
    );
}

// The face-up-security [When You Attack] sweep must log its activation — without it the log
// shows the box's board facts (a digivolve out of nowhere) with no line naming the enabler.
static SEC_SWEEP_BOX: CardDef = CardDef {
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
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("SSB4", 4, 4000)
};

#[test]
fn security_attack_sweep_logs_its_activation() {
    let reg = Registry::new(vec![&SEC_SWEEP_BOX, &COSTLY]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(on_field(1, "CST7"));
    g.players[0].security = vec![SecCard::up("SSB4".into())]; // face-up: the sweep fires
    g.players[1].battle.push(on_field(10, "CST7"));
    g.players[1].security = vec!["CST7".into(), "CST7".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated { source, .. }
                if source.card.as_deref() == Some("SSB4")
        )),
        "the sweep emits the activation naming the face-up security card"
    );
}

// ═══════════ Round 6: the TARGET's face is frozen too ═══════════

// An [End of Attack] gate on the attacker: by the time it pauses, a Digimon target that
// lost the battle has already left the field — the context must still name it (the live
// hit: ＜Piercing＞'s post-battle security check pausing with "attacking #10").
static EOA_NAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE_PROMPT)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("EON6", 6, 12000)
};

#[test]
fn dead_target_still_named_in_the_attack_context() {
    let reg = Registry::new(vec![&EOA_NAMER, &COSTLY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "EON6"));
    let mut prey = on_field(10, "CST7");
    prey.suspended = true; // §11-2-7-1: a Digimon target must be suspended
    g.players[1].battle.push(prey);
    g.players[1].battle.push(on_field(11, "CST7")); // keeps the game undecided
    g.players[1].security = vec!["CST7".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Digimon(10),
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the [End of Attack] gate pauses"
    );
    let d = e.decision().expect("gate");
    let atk = d.prompt.attack.as_ref().expect("attack context");
    assert!(
        matches!(atk.target, crate::AttackTargetData::Digimon(10)),
        "the context still points at the (now dead) target"
    );
    assert_eq!(
        atk.target_card.as_deref(),
        Some("CST7"),
        "the dead target's face was frozen at declaration — never a bare #iid"
    );
}
