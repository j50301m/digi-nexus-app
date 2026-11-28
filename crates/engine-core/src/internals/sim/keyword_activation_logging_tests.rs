//! The effect chain always says WHY. (1) A caused decision carries the causing
//! box's display context ON THE PROMPT (`cause_timing` / `cause_granted` / `cause_inherited`)
//! — a mid-effect pause delivers no events, so the frontend cannot recover it any other way.
//! (2) Poll-site `run_at` ops get chain-spine attribution (`push_poll_activated`) — a
//! `When::WouldLeave` observer's free play used to log as a causeless "X was played".
//! (3) An accepted ＜Decode＞/＜Partition＞ names itself via `KeywordActivated`. (4) A decision
//! raised after a §11-2-7-2/3 target switch names the DECLARED target (`original_target`).
//! (5) The §16-30 ＜Collision＞ forced block says what forces it (prompt label).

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

static GATE: PromptRef = PromptRef::new("go?", "go?", "go?", "go?");

// ═══════════ (1) cause enrichment: a foreign-frame pause quotes the causing box ═══════════

// P0's on-play deleter — the CAUSING effect (its box timing is OnPlay).
static DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(20),
                }]))
            },
        },
    )],
    ..dgm("DEL4", 4, 5000)
};

// P1's would-be-deleted self gate — the pause that unwinds through P0's apply frame.
static GUARDED: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.pick_yesno_prompt(&GATE)? {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![],
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..dgm("GRD4", 4, 5000)
};

#[test]
fn foreign_frame_cause_carries_the_causing_box_timing() {
    let reg = Registry::new(vec![&DELETER, &GUARDED]);
    let mut g = main_game();
    g.players[0].hand = vec!["DEL4".into()];
    g.players[1].battle.push(on_field(20, "GRD4"));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the prevent gate pauses");
    let d = e.decision().expect("gate decision");
    assert_eq!(d.chooser, 1, "the defender answers the gate");
    assert_eq!(d.prompt.cause.as_deref(), Some("DEL4"));
    // The load-bearing bit: the prompt itself says WHICH box of DEL4 is acting —
    // no event correlation can recover this (the pause delivers no events).
    assert_eq!(
        d.prompt.cause_timing,
        Some(EffectTiming::OnPlay),
        "the causing box's timing rides the prompt"
    );
    assert!(!d.prompt.cause_granted && !d.prompt.cause_inherited);
}

// ═══════════ (1b) a granted box's pause flags `cause_granted` on the prompt ═══════════

#[test]
fn granted_cause_is_flagged_on_the_prompt() {
    // EX12-016's granted [Start of Your Main Phase] force-attack:
    // the target pick must flag `cause_granted` so the UI quotes the DONOR's printed
    // effect even though the pause delivered no events.
    let reg = crate::card_registry();
    let mut g = main_game();
    g.memory = 2;
    g.next_iid = 100;
    g.players[0].hand = vec!["EX12-016".into()];
    let mut mine = on_field(1, "ST1-11");
    mine.suspended = true;
    g.players[0].battle.push(mine);
    g.players[1].battle.push(on_field(10, "ST1-11"));
    g.players[1].deck = vec!["ST1-03".into(); 4];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the curse pick pauses");
    r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::AwaitDecision, "forced-attack target pick");
    let d = e.decision().expect("forced-attack mode pick");
    assert_eq!(d.prompt.cause.as_deref(), Some("EX12-016"));
    assert!(
        d.prompt.cause_granted,
        "a granted box's pause flags cause_granted on the prompt (no event to correlate)"
    );
}

// ═══════════ (2) a would-leave OBSERVER's ops get chain-spine attribution ═══════════

// P1's observer: when any Digimon would leave, draw 1 (the Erlangmon box3 shape, minus
// the play — a draw is the cheapest attributable board fact).
static OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("OBS4", 4, 5000)
};

#[test]
fn would_leave_observer_ops_are_attributed_in_the_log() {
    let reg = Registry::new(vec![&DELETER, &OBSERVER, &GUARDED]);
    let mut g = main_game();
    g.players[0].hand = vec!["DEL4".into()];
    g.players[1].battle.push(on_field(20, "GRD4")); // the victim (never gated: no answer given → see below)
    g.players[1].battle.push(on_field(21, "OBS4"));
    g.players[1].deck = vec!["GRD4".into(); 3];
    let mut e = Engine::new(g, &reg);
    // The victim's own gate pauses first — decline the prevention so the leave proceeds
    // and the OBSERVER window runs.
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "victim's prevent gate");
    r = e.answer_choice(Answer::Number(1));
    assert_eq!(r, StepResult::AwaitDecision);
    r = e.answer_choice(Answer::Bool(false));
    assert_eq!(r, StepResult::Idle, "deletion + observer resolve");
    let events = e.events();
    let spine = events.iter().position(|ev| {
        matches!(ev, ClientEvent::EffectActivated { source, timing, .. }
            if source.card.as_deref() == Some("OBS4") && timing.is_none())
    });
    let drew = events
        .iter()
        .position(|ev| matches!(ev, ClientEvent::Drew { player: 1, .. }));
    assert!(
        spine.is_some(),
        "the observer's ops are attributed (timing None — NOT the Prevent tag); got {events:?}"
    );
    assert!(
        drew.is_some() && spine < drew,
        "attribution precedes the observer's board fact; got {events:?}"
    );
}

// ═══════════ (2c) the LEAVER's own subject-keyed WouldLeave Ops arm is attributed too ═══════════

// The EX10-052 shape: the leaving card's OWN `When::WouldLeave` runs board ops and lets the
// leave PROCEED — this goes through `try_prevent_general_leave`'s Ops arm (subject-keyed via
// `collect_responders`), NOT the cross-instance observers poll the (2) test exercises.
static SELF_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("SLF4", 4, 5000)
};

#[test]
fn subject_keyed_would_leave_ops_are_attributed_in_the_log() {
    let reg = Registry::new(vec![&DELETER, &SELF_REACTOR]);
    let mut g = main_game();
    g.players[0].hand = vec!["DEL4".into()];
    g.players[1].battle.push(on_field(20, "SLF4")); // the victim IS the reactor
    g.players[1].deck = vec!["SLF4".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::Idle, "deletion + self-reaction resolve");
    let events = e.events();
    let spine = events.iter().position(|ev| {
        matches!(ev, ClientEvent::EffectActivated { source, timing, .. }
            if source.card.as_deref() == Some("SLF4") && timing.is_none())
    });
    let drew = events
        .iter()
        .position(|ev| matches!(ev, ClientEvent::Drew { player: 1, .. }));
    assert!(
        spine.is_some() && drew.is_some() && spine < drew,
        "the prevent poll's Ops arm attributes before its board fact; got {events:?}"
    );
}

// ═══════════ (3) an accepted ＜Decode＞ names itself before its free play ═══════════

static DEC_ANY: DecodeSpec = DecodeSpec {
    colors: &[],
    traits: &[],
    trait_fragments: &[],
    level: None,
    level_or_lower: false,
    name: None,
    is: None,
};

static DECODER: CardDef = CardDef {
    properties: &[Property::Decode { spec: &DEC_ANY }],
    ..dgm("DCD5", 5, 7000)
};

static UNDER: CardDef = dgm("UND3", 3, 3000);

#[test]
fn accepted_decode_logs_a_keyword_activation() {
    let reg = Registry::new(vec![&DELETER, &DECODER, &UNDER]);
    let mut g = main_game();
    g.players[0].hand = vec!["DEL4".into()];
    let mut leaver = on_field(20, "UND3");
    leaver.stack_mut().push("DCD5".into()); // top = DCD5, under = UND3 (the Decode payload)
    g.players[1].battle.push(leaver);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the ＜Decode＞ gate pauses");
    r = e.answer_choice(Answer::Bool(true));
    // A single qualifying under-card may still raise the pick; answer it if asked.
    if r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Indices(vec![0]));
    }
    assert_eq!(r, StepResult::Idle);
    let events = e.events();
    let kw = events.iter().position(|ev| {
        matches!(
            ev,
            ClientEvent::KeywordActivated {
                keyword: Kw::Decode,
                ..
            }
        )
    });
    let played = events.iter().position(
        |ev| matches!(ev, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("UND3")),
    );
    assert!(
        kw.is_some() && played.is_some() && kw < played,
        "＜Decode＞ names itself before the free play; got {events:?}"
    );
}

// ═══════════ (4) a post-switch pause names the DECLARED target ═══════════

static PLAIN_ATK: CardDef = dgm("ATK5", 5, 7000);

// P1's redirect: when the opponent attacks, pull the attack onto itself (iid 10).
static REDIRECTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(ctx.game.test_reference(10)),
                    },
                ]))
            },
        },
    )],
    ..dgm("RDR5", 5, 9000)
};

// P1's second reactor: pauses on a gate AFTER the switch — its prompt must name both the
// current AND the original target.
static AFTER_SWITCH_GATE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_prompt(&GATE)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("ASG4", 4, 5000)
};

#[test]
fn post_switch_pause_names_the_original_target() {
    let reg = Registry::new(vec![&PLAIN_ATK, &REDIRECTOR, &AFTER_SWITCH_GATE]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "ATK5"));
    g.players[1].battle.push(on_field(10, "RDR5")); // board order = queue order: switch first
    g.players[1].battle.push(on_field(11, "ASG4"));
    g.players[1].security = vec!["ATK5".into(), "ATK5".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    // The two distinct reactors raise the pending picker first — answer "ask
    // each" so the switch resolves in queue order, then the gate pauses.
    if let Some(DecisionKind::ChoosePendingEffect { options }) =
        e.decision().map(|d| d.kind.selection_kind().clone())
    {
        r = e.answer_choice(Answer::Number(options.len() as i32));
    }
    assert_eq!(r, StepResult::AwaitDecision, "the post-switch gate pauses");
    let d = e.decision().expect("gate decision");
    let atk = d.prompt.attack.as_ref().expect("attack context");
    assert_eq!(
        atk.target,
        crate::AttackTargetData::Digimon(10),
        "current = switched"
    );
    assert_eq!(
        atk.original_target,
        Some(crate::AttackTargetData::Player),
        "the DECLARED target rides the context once a switch moved the attack"
    );
    assert_eq!(
        atk.original_target_card, None,
        "a player target has no face"
    );
    assert_eq!(atk.target_card.as_deref(), Some("RDR5"));
}

// ═══════════ (5) the ＜Collision＞ forced block says what forces it ═══════════

static COLLIDER: CardDef = CardDef {
    properties: &[Property::Collision],
    ..dgm("CLD5", 5, 7000)
};

static BLOCKER: CardDef = CardDef {
    properties: &[Property::Blocker],
    ..dgm("BLK4", 4, 4000)
};

#[test]
fn collision_forced_block_carries_an_explaining_label() {
    let reg = Registry::new(vec![&COLLIDER, &BLOCKER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "CLD5"));
    g.players[1].battle.push(on_field(10, "BLK4"));
    g.players[1].security = vec!["BLK4".into(), "BLK4".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::AwaitDecision, "the forced block pauses");
    let d = e.decision().expect("block decision");
    assert!(
        matches!(d.kind, DecisionKind::ChooseDigimon { min: 1, .. }),
        "＜Collision＞ makes the block mandatory"
    );
    let label = d
        .prompt
        .label
        .as_ref()
        .expect("a forced pick must say what forces it (§16-30 label on the block prompt)");
    assert!(
        label.zh_hant.contains("衝突"),
        "the label names ＜Collision＞; got {label:?}"
    );
}

// ═══════════ (2b) an observer that answered ops activated, even with nothing to do ═══════════

static NOOP_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Sequence(vec![])),
        },
    )],
    ..dgm("NOP4", 4, 5000)
};

/// An observer that answers `Ops(vec![])` ACTIVATED — it found nothing to do, but the
/// activation took place (§15-14-1-4, Q6055: the use is spent once activation is chosen), so
/// the one rule that spends the use also writes its line. `Nothing` is the card not activating.
#[test]
fn an_empty_ops_observer_is_logged_as_activated() {
    let reg = Registry::new(vec![&DELETER, &NOOP_OBSERVER]);
    let mut g = main_game();
    g.players[0].hand = vec!["DEL4".into()];
    // iid 20 = the victim, iid 21 = the (empty-ops) observer — same card, two roles.
    g.players[1].battle.push(on_field(20, "NOP4"));
    g.players[1].battle.push(on_field(21, "NOP4"));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::Idle);
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated { source, .. }
                if source.iid == Some(21) && source.card.as_deref() == Some("NOP4")
        )),
        "an observer that answered ops activated and is logged: {:?}",
        e.events()
    );
}
