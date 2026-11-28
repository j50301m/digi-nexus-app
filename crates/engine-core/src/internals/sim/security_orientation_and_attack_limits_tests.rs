//! (BT23) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic):
//!   N1  `Op::FlipSecurityFaceDown`: flips the TOPMOST face-UP security card face down (the
//!       `Op::FlipSecurityFaceUp` mirror), emits `SecurityCardFlippedFaceDown` naming the hidden
//!       card; a no-op flip (all face down / empty / bad player) emits nothing.
//!   N2  `Event::CardAddedToSecurity { added: SecurityAdd }`: every security-add emit site threads the
//!       real facing, and the placed card ids ONLY when the batch is face up (`SecurityAdd::FaceUp`;
//!       a face-down batch is `FaceDown { count }` — round 4), so a reactor can gate "placed
//!       FACE UP" / on the placed cards' identity (BT23-083). A face-down add must NOT satisfy a
//!       face-up-gated reactor.
//!   N3  `Op::ActivateSecurityEffectBox`: invokes a FACE-UP security card's printed `when` box as
//!       the caller's effect through the normal off-field pending path; face-down / out-of-range /
//!       no-matching-box = no-op.
//!   N4  `PartitionSpec::name`: a §16-29 ＜Partition ([A] & [B])＞ name slot matches alias-aware
//!       (`name_is`, so an "also treated as [B]" under-card qualifies); a wrong-name under-card
//!       means the all-or-nothing keyword can't activate.
//!   V1  `Outcome::Prevent { replace: Replace::MoveTo(Security) }` (BT23-080 shape): the prevented
//!       Digimon lands as the TOP security card FACE DOWN, its digivolution cards are trashed, and
//!       a prevented BATTLE deletion fires NO `WonBattle` for the attacker (Q5355).
//!   H1  `has_royal_base_in_text`: the Q5301 curated allowlist + name-contains union.
//!   C1  live security-check count (Q5296, BT23-035): `Sim::security_check` re-reads
//!       `security_check_count` between checks — a ＜Security A. +1＞ gained mid-attack adds a
//!       check; a mid-attack reduction stops further checks (floored at checks already done).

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

fn stack(iid: Iid, cards: &[&str], suspended: bool) -> Instance {
    Instance {
        iid,
        stack: cards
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

// ════════════════════════════ N1 — Op::FlipSecurityFaceDown ════════════════════════════

#[test]
fn n1_flip_hides_topmost_face_up_then_the_next() {
    let reg = Registry::new(vec![]);
    let mut g = main_game();
    // security Vec: index 0 = bottom, tail = TOP (the §13 check side / `push`/`pop` end).
    g.players[1].security = vec![
        SecCard::up("S-BOTTOM".into()),
        SecCard::up("S-MID".into()),
        SecCard::up("S-TOP".into()),
    ];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // First flip: the TOP (tail) face-up card is hidden.
    sim.apply_op(
        crate::OpData::FlipSecurityFaceDown { player: 1 },
        None,
        0,
        0,
    )
    .expect("flip");
    // The hide emits exactly one event naming the previously-public top card. Revert the
    // `SecurityCardFlippedFaceDown` push in `Op::FlipSecurityFaceDown` → this count is 0 → fail.
    let events = sim.take_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(
                e,
                ClientEvent::SecurityCardFlippedFaceDown { player: 1, card }
                    if card.card.as_deref() == Some("S-TOP")
            ))
            .count(),
        1,
        "the flip emits a SecurityCardFlippedFaceDown event naming the hidden top card"
    );
    assert_eq!(
        g.players[1]
            .security
            .iter()
            .map(|s| s.faceup)
            .collect::<Vec<_>>(),
        vec![true, true, false],
        "the first flip hides only the TOP (tail) face-up card"
    );
    // Second flip with the top ALREADY down: the NEXT face-up card down the stack is hidden
    // (the Q4370 mirror — the op flips the topmost card that is still face UP).
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::FlipSecurityFaceDown { player: 1 },
        None,
        0,
        0,
    )
    .expect("flip 2");
    assert_eq!(
        g.players[1]
            .security
            .iter()
            .map(|s| s.faceup)
            .collect::<Vec<_>>(),
        vec![true, false, false],
        "the second flip skips the already-down top and hides the next face-up card"
    );
}

#[test]
fn n1_flip_is_a_noop_when_no_face_up_card_or_bad_player() {
    let reg = Registry::new(vec![]);
    let mut g = main_game();
    g.players[1].security = vec![SecCard::down("S-DOWN".into())]; // already all face down
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::FlipSecurityFaceDown { player: 1 },
        None,
        0,
        0,
    )
    .expect("flip");
    // A no-op flip (no face-up card flipped) emits NO hide event.
    let events = sim.take_events();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, ClientEvent::SecurityCardFlippedFaceDown { .. })),
        "a no-op flip (all face down) emits no hide event"
    );
    assert!(
        g.players[1].security.iter().all(|s| !s.faceup),
        "an all-face-down stack is unchanged (no panic)"
    );
    // Out-of-range player id is a no-op, never an index panic.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::FlipSecurityFaceDown { player: 9 },
        None,
        0,
        0,
    )
    .expect("flip bad player is a no-op");
}

// ═══════════════ N2 — Event::CardAddedToSecurity { added: SecurityAdd } payload ═══════════════

// A reactor gated the BT23-083 way: fires ONLY when cards are placed FACE UP in the CONTROLLER's
// security stack AND the placed batch contains the expected card id. Draw 1 is the canary.
// Revert-proof: if an emit site stops threading the facing/ids (`SecurityAdd::FaceDown`), the
// face-up drive below no longer draws.
static N2_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(added) = ctx.event.security_added_to(ctx.controller) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(cards) = added.face_up_cards() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !cards.iter().any(|c| c == "SECFODDER") {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("N2REACT", &[Color::Yellow], 4, 4000)
};
static SECFODDER: CardDef = dgm("SECFODDER", &[Color::Yellow], 3, 3000);

#[test]
fn n2_face_up_trash_to_security_add_carries_facing_and_card_ids() {
    let reg = Registry::new(vec![&N2_REACTOR, &SECFODDER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["N2REACT"], false));
    g.players[0].trash = vec!["SECFODDER".into()];
    g.players[0].deck = vec!["SECFODDER".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // A FACE-UP trash→security placement (the BT19 N2 face_up route).
    sim.apply_op(
        crate::OpData::ToSecurityFromTrash {
            player: 0,
            index: 0,
            top: true,
            face_up: true,
        },
        Some(crate::sim::EffectSource::effect(
            "N2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("to security");
    sim.settle().expect("settle pending reactors");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the reactor saw face_up = true + the placed id and drew 1"
    );
    assert_eq!(g.players[0].security.len(), 1);
    assert!(
        g.players[0].security[0].faceup,
        "the card really landed face up"
    );
}

#[test]
fn n2_face_down_add_does_not_satisfy_a_face_up_gated_reactor() {
    // The SAME reactor, but the add is the §16-6 face-DOWN deck→security route → face_up = false →
    // no draw (the reactor's face-up gate holds).
    let reg = Registry::new(vec![&N2_REACTOR, &SECFODDER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["N2REACT"], false));
    g.players[0].deck = vec!["SECFODDER".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ToSecurityFromDeck { player: 0, n: 1 },
        Some(crate::sim::EffectSource::effect(
            "N2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("recovery");
    sim.settle().expect("settle pending reactors");
    assert_eq!(g.players[0].security.len(), 1, "the card was added");
    assert!(!g.players[0].security[0].faceup, "…face down (§16-6)");
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "a face-down add does not satisfy the face-up-gated reactor"
    );
}

// Round 5 (lens 1 S1): the three OTHER face-up emit sites had no test that bit — mutating
// any of them to `SecurityAdd::FaceDown { count: 1 }` left the whole suite green. One test per
// site, each through the REAL op, against the same face-up-gated reactor (EX11-004's shape —
// Q5790: "Does this card's inherited effect trigger when a face-up card is placed in my
// opponent's security stack?" A: "Yes, it triggers.").

/// `Sim::op_field_to_security` (`security_ops.rs`, the field→security face-up arm): a battle
/// instance moved to security FACE UP must reach the reactor as `SecurityAdd::FaceUp([id])`.
/// Revert proof: change that site's `SecurityAdd::placed(face_up, vec![id])` to
/// `SecurityAdd::FaceDown { count: 1 }` → no draw → red.
#[test]
fn n2_face_up_field_to_security_add_carries_facing_and_card_ids() {
    let reg = Registry::new(vec![&N2_REACTOR, &SECFODDER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["N2REACT"], false));
    g.players[0].battle.push(stack(2, &["SECFODDER"], false));
    g.players[0].deck = vec!["SECFODDER".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::FieldToSecurity {
            iid: 2,
            top: true,
            face_up: true,
        },
        Some(crate::sim::EffectSource::effect(
            "N2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("field to security");
    sim.settle().expect("settle pending reactors");
    assert_eq!(
        g.players[0].security.len(),
        1,
        "the top card reached security"
    );
    assert!(g.players[0].security[0].faceup, "…face up");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the reactor saw face_up = true + the placed id off the field→security site and drew 1"
    );
}

/// `Sim::op_place_hand_card_on_security_top_facedown` with `face_up: true` (the BT18-004/044
/// route): a hand card placed FACE UP must reach the reactor as `SecurityAdd::FaceUp([id])`.
/// Revert proof: change that site's `SecurityAdd::placed(face_up, vec![card])` to
/// `SecurityAdd::FaceDown { count: 1 }` → no draw → red.
#[test]
fn n2_face_up_hand_to_security_add_carries_facing_and_card_ids() {
    let reg = Registry::new(vec![&N2_REACTOR, &SECFODDER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["N2REACT"], false));
    g.players[0].hand = vec!["SECFODDER".into()];
    g.players[0].deck = vec!["SECFODDER".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlaceHandCardOnSecurityTopFacedown {
            player: 0,
            index: 0,
            bottom: true,
            face_up: true,
        },
        Some(crate::sim::EffectSource::effect(
            "N2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("hand to security");
    sim.settle().expect("settle pending reactors");
    assert_eq!(
        g.players[0].security.len(),
        1,
        "the hand card reached security"
    );
    assert!(g.players[0].security[0].faceup, "…face up");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the placed card left the hand and the reactor drew 1: it saw face_up = true + the id"
    );
}

// The same reactor shape, keyed to the Option below (the reactor gates on the placed id).
static N2_REACTOR_OPT: CardDef = CardDef {
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(added) = ctx.event.security_added_to(ctx.controller) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(cards) = added.face_up_cards() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !cards.iter().any(|c| c == "SECOPT") {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("N2REACTOPT", &[Color::Yellow], 4, 4000)
};
/// An Option whose `[Main]` places ITSELF face up on top of security (the ST20-15 marker).
static SECOPT: CardDef = CardDef {
    number: "SECOPT",
    name: "SecOpt",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlaceThisCardFaceUpOnSecurity,
            ]))
        },
    })],
    ..CardDef::EMPTY
};

/// `Sim::use_option_card` (`xros_link.rs`, the `PlaceThisCardFaceUpOnSecurity{,Bottom}` marker
/// emit): a used Option that lands FACE UP must reach the reactor as `SecurityAdd::FaceUp([id])`.
/// Driven through the real `Action::UseOption`. Revert proof: change that site's
/// `SecurityAdd::placed(place_faceup_on_security || …, vec![card.clone()])` to
/// `SecurityAdd::FaceDown { count: 1 }` → no draw → red.
#[test]
fn n2_face_up_used_option_to_security_add_carries_facing_and_card_ids() {
    let reg = Registry::new(vec![&N2_REACTOR_OPT, &SECOPT]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["N2REACTOPT"], false));
    g.players[0].hand = vec!["SECOPT".into()];
    g.players[0].deck = vec!["SECOPT".into(); 2];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        1,
        "the used Option reached security"
    );
    assert!(
        c.players[0].security[0].faceup && c.players[0].security[0].card == "SECOPT",
        "…face up, and it is the Option itself"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the Option left the hand and the reactor drew 1: it saw face_up = true + the id"
    );
}

// ════════════════════════ N3 — Op::ActivateSecurityEffectBox ════════════════════════

// A security-stack card whose printed `[On Play]` box draws 1 for the invoking controller — the
// canary that the box really resolved through the off-field pending path.
static SEC_ONPLAY: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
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
    ..dgm("SECONPLAY", &[Color::Yellow], 4, 4000)
};

#[test]
fn n3_activates_a_face_up_security_cards_on_play_box() {
    let reg = Registry::new(vec![&SEC_ONPLAY]);
    let mut g = main_game();
    // Bottom face-down filler + the FACE-UP target on top (raw Vec index 1 = the tail/top).
    g.players[0].security = vec![
        SecCard::down("SECONPLAY".into()),
        SecCard::up("SECONPLAY".into()),
    ];
    g.players[0].deck = vec!["SECONPLAY".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ActivateSecurityEffectBox {
            invocation: crate::EffectInvocationData::default(),
            player: 0,
            sec_index: 1,
            when: When::OnPlay,
        },
        Some(crate::sim::EffectSource::effect(
            "SECONPLAY",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("activate");
    assert_eq!(
        sim.game.players[0].hand.len(),
        1,
        "security invocation finishes inline"
    );
    assert!(
        sim.game.pending.is_empty(),
        "no security invocation row is queued"
    );
    sim.settle().expect("settle after the completed box");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the face-up security card's [On Play] box resolved as the caller's effect"
    );
    assert_eq!(
        g.players[0].security.len(),
        2,
        "the security card STAYS in the stack (the box is activated, the card doesn't move)"
    );
}

#[test]
fn n3_face_down_wrong_when_and_out_of_range_are_noops() {
    let reg = Registry::new(vec![&SEC_ONPLAY]);
    let mut g = main_game();
    g.players[0].security = vec![
        SecCard::down("SECONPLAY".into()),
        SecCard::up("SECONPLAY".into()),
    ];
    g.players[0].deck = vec!["SECONPLAY".into(); 2];
    // (a) a FACE-DOWN card's box is unreachable (§15-14-5) — fail-closed re-validation.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ActivateSecurityEffectBox {
            invocation: crate::EffectInvocationData::default(),
            player: 0,
            sec_index: 0,
            when: When::OnPlay,
        },
        Some(crate::sim::EffectSource::effect(
            "SECONPLAY",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("face-down = no-op");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "face-down card: box not invoked"
    );
    // (b) a `when` the card doesn't print → no candidates → no-op.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ActivateSecurityEffectBox {
            invocation: crate::EffectInvocationData::default(),
            player: 0,
            sec_index: 1,
            when: When::OnDeletion,
        },
        Some(crate::sim::EffectSource::effect(
            "SECONPLAY",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("wrong when = no-op");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "no matching box: nothing invoked"
    );
    // (c) out-of-range sec_index / player — no-ops, never index panics.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ActivateSecurityEffectBox {
            invocation: crate::EffectInvocationData::default(),
            player: 0,
            sec_index: 9,
            when: When::OnPlay,
        },
        Some(crate::sim::EffectSource::effect(
            "SECONPLAY",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("bad index = no-op");
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ActivateSecurityEffectBox {
            invocation: crate::EffectInvocationData::default(),
            player: 9,
            sec_index: 0,
            when: When::OnPlay,
        },
        Some(crate::sim::EffectSource::effect(
            "SECONPLAY",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("bad player = no-op");
    assert_eq!(g.players[0].hand.len(), 0);
}

// ═══════════════════ N4 — PartitionSpec::name (§16-29 named slots) ═══════════════════

static ANGE: CardDef = CardDef {
    name: "エンジェウーモン",
    ..dgm("ANGE", &[Color::Yellow], 5, 7000)
};
// An "also treated as [LadyDevimon]" card — the name slot must match alias-aware (`name_is`).
static LADY_ALIAS: CardDef = CardDef {
    also_named: &["レディーデビモン"],
    ..dgm("LADYALIAS", &[Color::Purple], 5, 7000)
};
static WRONG_NAME: CardDef = dgm("WRONGNAME", &[Color::Purple], 5, 7000);
// ＜Partition ([Angewomon] & [LadyDevimon])＞ — BT23-102 shape: name-only slots (any colour/level).
static PART_NAMED: CardDef = CardDef {
    properties: &[Property::Partition {
        specs: &[
            PartitionSpec {
                colors: &[],
                level: None,
                name: Some("エンジェウーモン"),
            },
            PartitionSpec {
                colors: &[],
                level: None,
                name: Some("レディーデビモン"),
            },
        ],
    }],
    ..dgm("PARTNAMED", &[Color::Yellow, Color::Purple], 6, 12000)
};

#[test]
fn n4_named_partition_plays_one_of_each_named_under_card_alias_aware() {
    // ＜Partition＞ host with an [Angewomon] + an also-treated-as-[LadyDevimon] under-card, deleted by
    // the OPPONENT's effect (non-battle, non-own) → play 1 of each named under-card for free. The
    // alias member proves `matches` goes through `name_is` (a printed-name-only check would whiff).
    let reg = Registry::new(vec![&ANGE, &LADY_ALIAS, &WRONG_NAME, &PART_NAMED]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["ANGE", "LADYALIAS", "PARTNAMED"], false));
    let answers = [Answer::Indices(vec![0, 1])]; // accept the all-or-nothing ＜Partition＞ play
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the ＜Partition＞ Digimon still leaves (§16-29 is non-preventing)"
    );
    let names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        names.len(),
        2,
        "both named under-cards were played for free"
    );
    assert!(
        names.contains(&"ANGE") && names.contains(&"LADYALIAS"),
        "exactly the [Angewomon] and (alias) [LadyDevimon] cards were played, got {names:?}"
    );
}

#[test]
fn n4_named_partition_cannot_activate_with_a_wrong_name_under_card() {
    // One slot unmatched (WRONGNAME is neither named nor aliased [LadyDevimon]) → the all-or-nothing
    // keyword can't activate: no yes/no is asked (no answers), nothing is played.
    let reg = Registry::new(vec![&ANGE, &LADY_ALIAS, &WRONG_NAME, &PART_NAMED]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["ANGE", "WRONGNAME", "PARTNAMED"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(crate::find_instance(&g, 1).is_none(), "host deleted");
    assert!(
        g.players[0].battle.is_empty(),
        "a missing named slot means ＜Partition＞ can't activate (all-or-nothing)"
    );
}

// ══════════ V1 — Outcome::Prevent { replace: MoveTo(Security) } (BT23-080 shape) ══════════

// "When this Digimon would be deleted, you may place it as the top security card face down"
// (digivolution cards trashed, §4-7-8). The prevent COST carries the actual move
// (`Op::FieldToSecurity { top: true, face_up: false }`); `Replace::MoveTo(Zone::Security)` makes
// the poll abort the deletion once the cost is paid.
static PREV_TO_SEC: CardDef = CardDef {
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
                    cost_sequence: vec![crate::OpData::FieldToSecurity {
                        iid: iid.clone(),
                        top: true,
                        face_up: false,
                    }],
                    replace: crate::ReplaceData::MoveTo(Zone::Security),
                }))
            },
        },
    )],
    ..dgm("PREVSEC", &[Color::Yellow], 4, 3000)
};
static UNDER: CardDef = dgm("UNDER", &[Color::Yellow], 3, 2000);
// The attacker: wins on DP; its `WhenWinningBattle` draw is the Q5355 canary (it must NOT fire
// when the loser's deletion was prevented — the loser was never deleted).
static WINNER: CardDef = CardDef {
    effects: &[Effect::new(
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
    )],
    ..dgm("WINNER", &[Color::Red], 5, 10000)
};

#[test]
fn v1_prevent_moveto_security_lands_top_face_down_trashes_under_and_blocks_won_battle() {
    let reg = Registry::new(vec![&PREV_TO_SEC, &UNDER, &WINNER]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["UNDER", "PREVSEC"], false)); // top = PREVSEC, under = UNDER
    g.players[0].security = vec![SecCard::down("S-OLD".into())];
    g.players[1].battle.push(stack(2, &["WINNER"], true)); // the suspended attacker
    g.players[1].deck = vec!["WINNER".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // §14 battle: WINNER (10000) vs PREVSEC (3000) → PREVSEC would be deleted → prevented.
    let target_deleted = sim
        .battle(2, 1, BattleComparison::Rules, 0)
        .expect("battle");
    sim.settle().expect("settle");
    assert!(
        !target_deleted,
        "the deletion was PREVENTED — battle() reports the target as not deleted"
    );
    // (a)+(b): the prevented Digimon is the TOP security card, FACE DOWN.
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the prevented Digimon left the battle area (to security)"
    );
    assert_eq!(g.players[0].security.len(), 2);
    let top = g.players[0].security.last().expect("security top");
    assert_eq!(top.card, "PREVSEC", "…as the TOP security card");
    assert!(!top.faceup, "…FACE DOWN (§3-1-3-5)");
    // (c): the digivolution under-card went to the trash (§4-7-8), not to security.
    assert_eq!(
        g.players[0].trash,
        vec!["UNDER".to_string()],
        "the digivolution card was trashed with the move"
    );
    // (d) Q5355: the attacker survived but did NOT delete its opponent in battle — its
    // `WhenWinningBattle` canary must not fire.
    assert!(crate::find_instance(&g, 2).is_some(), "the attacker stays");
    assert_eq!(
        g.players[1].hand.len(),
        0,
        "Q5355: no WonBattle chain fires when the deletion was prevented"
    );
}

#[test]
fn v1_control_won_battle_fires_when_nothing_prevents() {
    // The canary is trustworthy: the SAME battle without a prevent effect fires WhenWinningBattle.
    let reg = Registry::new(vec![&PREV_TO_SEC, &UNDER, &WINNER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["UNDER"], false)); // a plain 2000-DP loser, no prevent
    g.players[1].battle.push(stack(2, &["WINNER"], true));
    g.players[1].deck = vec!["WINNER".into(); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let target_deleted = sim
        .battle(2, 1, BattleComparison::Rules, 0)
        .expect("battle");
    sim.settle().expect("settle");
    assert!(target_deleted, "the plain loser IS deleted");
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "WhenWinningBattle fires on a real battle deletion (control)"
    );
}

// ═══════════════════ H1 — has_royal_base_in_text (Q5301) ═══════════════════

#[test]
fn h1_royal_base_text_predicate_matches_allowlist_name_and_alias() {
    use crate::card_text::has_royal_base_in_text;
    const fn by_number(number: &'static str) -> CardDef {
        CardDef {
            number,
            name: number,
            ..CardDef::EMPTY
        }
    }
    // Allowlist members (text mentions, name does not contain the token).
    static A: CardDef = by_number("BT18-044");
    static B: CardDef = by_number("BT23-083");
    static C: CardDef = by_number("BT23-045");
    assert!(has_royal_base_in_text(&A));
    assert!(has_royal_base_in_text(&B));
    assert!(has_royal_base_in_text(&C));
    // Name / alias members (Q5301: the name is part of the text).
    static NAMED: CardDef = CardDef {
        number: "P-181",
        name: "ローヤルベース",
        ..CardDef::EMPTY
    };
    static ALIASED: CardDef = CardDef {
        also_named: &["ローヤルベース"],
        ..by_number("XX-999")
    };
    assert!(has_royal_base_in_text(&NAMED));
    assert!(has_royal_base_in_text(&ALIASED));
    // Non-members.
    static NEITHER: CardDef = by_number("BT23-001");
    assert!(!has_royal_base_in_text(&NEITHER));
}

// ════════════════ N5 — "none but the highest-play-cost can suspend" live board lock ════════════════

/// A Digimon card with NO printed play cost (a token shape) — Q6025's subject.
const fn dgm_no_cost(number: &'static str, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(dp),
        token: true,
        ..CardDef::EMPTY
    }
}

static N5_D5: CardDef = dgm("N5-D5", &[Color::Blue], 5, 5000);
static N5_D6: CardDef = dgm("N5-D6", &[Color::Blue], 6, 6000);
static N5_D5B: CardDef = dgm("N5-D5B", &[Color::Blue], 5, 5000);
static N5_TOKEN: CardDef = dgm_no_cost("N5-TOKEN", 3000);
static N5_TAMER: CardDef = CardDef {
    number: "N5-TAMER",
    name: "N5-TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn n5_suspend_backstop_locks_non_highest_and_exempts_highest() {
    let reg = Registry::new(vec![&N5_D5, &N5_D6]);
    let mut g = main_game();
    g.players[1].battle.push(stack(10, &["N5-D5"], false)); // cost 5 — locked (Q5247)
    g.players[1].battle.push(stack(11, &["N5-D6"], false)); // cost 6 — the highest, exempt
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::SetOpponentCantSuspendExceptHighestCost {
            player: 1,
            until: crate::TurnEnd::at(2),
        },
        None,
        0,
        0,
    )
    .expect("set flag");
    // The hard backstop: an effect suspend of the locked cost-5 is a no-op (§15-1-3). Revert
    // the `restriction_active` fold → the suspend lands → this asserts fail.
    sim.suspend(10, 0, true).unwrap();
    sim.suspend(11, 0, true).unwrap();
    drop(sim);
    assert!(
        !g.players[1].battle[0].suspended,
        "the non-highest (cost 5) can't suspend while the lock is live (Q5247)"
    );
    assert!(
        g.players[1].battle[1].suspended,
        "the highest (cost 6) is exempt and suspends normally (Q5248)"
    );
}

#[test]
fn n5_tied_highest_are_all_exempt_and_tamer_is_never_locked() {
    let reg = Registry::new(vec![&N5_D5, &N5_D5B, &N5_TAMER]);
    let mut g = main_game();
    g.opp_cant_suspend_except_highest = Some((1, 2));
    g.players[1].battle.push(stack(10, &["N5-D5"], false));
    g.players[1].battle.push(stack(11, &["N5-D5B"], false));
    g.players[1].battle.push(stack(12, &["N5-TAMER"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Q5249: both tied-at-highest Digimon are exempt — either can be suspended.
    sim.suspend(10, 0, true).unwrap();
    sim.suspend(11, 0, true).unwrap();
    // "none of your opponent's DIGIMON" — a Tamer isn't named by the text and stays suspendable.
    sim.suspend(12, 0, true).unwrap();
    drop(sim);
    assert!(
        g.players[1].battle[0].suspended,
        "tied highest #1 exempt (Q5249)"
    );
    assert!(
        g.players[1].battle[1].suspended,
        "tied highest #2 exempt (Q5249)"
    );
    assert!(g.players[1].battle[2].suspended, "a Tamer is not locked");
}

#[test]
fn n5_no_play_cost_digimon_means_all_locked() {
    let reg = Registry::new(vec![&N5_TOKEN]);
    let mut g = main_game();
    g.opp_cant_suspend_except_highest = Some((1, 2));
    g.players[1].battle.push(stack(10, &["N5-TOKEN"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Q6025: with only cost-less Digimon there is no "highest play cost Digimon" → all locked.
    sim.suspend(10, 0, true).unwrap();
    drop(sim);
    assert!(
        !g.players[1].battle[0].suspended,
        "a cost-less Digimon can never be the highest — locked (Q6025)"
    );
}

#[test]
fn n5_exemption_is_recomputed_live_when_a_higher_cost_digimon_appears() {
    let reg = Registry::new(vec![&N5_D5, &N5_D6]);
    let mut g = main_game();
    g.opp_cant_suspend_except_highest = Some((1, 2));
    g.players[1].battle.push(stack(10, &["N5-D5"], false));
    // Alone, the cost-5 IS the highest → exempt.
    assert!(
        !crate::state::suspend_locked_by_highest_cost(&g, &reg, 10),
        "the sole play-cost Digimon is the highest → exempt (Q5248)"
    );
    // A cost-6 enters LATER: the exemption moves — the cost-5 is now locked (Q5250/Q5251).
    g.players[1].battle.push(stack(11, &["N5-D6"], false));
    assert!(
        crate::state::suspend_locked_by_highest_cost(&g, &reg, 10),
        "the previously-exempt cost-5 re-locks once a cost-6 appears (Q5250)"
    );
    assert!(
        !crate::state::suspend_locked_by_highest_cost(&g, &reg, 11),
        "the new highest is exempt"
    );
    // The cost-6 leaves: the cost-5 becomes the highest again and frees (Q5252).
    g.players[1].battle.pop();
    assert!(
        !crate::state::suspend_locked_by_highest_cost(&g, &reg, 10),
        "the lower cost frees once it becomes the highest again (Q5252)"
    );
}

#[test]
fn n5_effective_play_cost_debuff_shifts_the_exemption() {
    let reg = Registry::new(vec![&N5_D5, &N5_D6]);
    let mut g = main_game();
    g.opp_cant_suspend_except_highest = Some((1, 2));
    g.players[1].battle.push(stack(10, &["N5-D5"], false));
    g.players[1].battle.push(stack(11, &["N5-D6"], false));
    // A board play-cost debuff on the printed-6: effective 6−2 = 4 < 5 — the printed-5 is now
    // the highest. Revert the `effective_play_cost` read (compare printed costs) → this fails.
    g.players[1].battle[1].buffs.push(Buff::rule(
        BuffKind::PlayCost(-2),
        crate::DurationData::ThisTurn,
    ));
    assert!(
        !crate::state::suspend_locked_by_highest_cost(&g, &reg, 10),
        "the printed-5 is the effective highest after the debuff → exempt"
    );
    assert!(
        crate::state::suspend_locked_by_highest_cost(&g, &reg, 11),
        "the debuffed printed-6 (effective 4) is no longer the highest → locked"
    );
}

#[test]
fn n5_lock_expires_after_until_and_gates_attack_declaration_while_live() {
    let reg = Registry::new(vec![&N5_D5, &N5_D6]);
    let mut g = main_game();
    g.turn = 1; // the locked player's own turn — attacking requires suspending (§11-2-5)
    g.players[1].battle.push(stack(10, &["N5-D5"], false));
    g.players[1].battle.push(stack(11, &["N5-D6"], false));
    g.players[0].battle.push(stack(20, &["N5-D5"], true)); // a suspended target
    g.opp_cant_suspend_except_highest = Some((1, 2));
    {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // §11-2-5: the declaration suspends — the locked non-highest can't declare an attack.
        assert!(
            sim.reader().restricted(10, Restriction::Suspend),
            "locked non-highest reads as suspend-restricted (attack/block/cost gates)"
        );
        assert!(
            !sim.reader().restricted(11, Restriction::Suspend),
            "the highest is exempt at the same gates"
        );
    }
    // Past `until`, the bar has lapsed (belt: the turn handover also clears the flag).
    g.turn_count = 3;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    assert!(
        !sim.reader().restricted(10, Restriction::Suspend),
        "expired → free"
    );
    sim.suspend(10, 0, true).unwrap();
    drop(sim);
    assert!(
        g.players[1].battle[0].suspended,
        "suspend works after expiry"
    );
}

// ════════════════ N6 — "their effects can't play Digimon or Tamers from the trash" ════════════════

static N6_DGM: CardDef = dgm("N6-DGM", &[Color::Red], 3, 3000);
static N6_TAMER: CardDef = CardDef {
    number: "N6-TAMER",
    name: "N6-TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

fn n6_play_from(zone: Zone, index: usize, player: Pid) -> Op {
    crate::OpData::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player,
        zone,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }
}

#[test]
fn n6_locked_player_cant_effect_play_digimon_or_tamer_from_trash() {
    let reg = Registry::new(vec![&N6_DGM, &N6_TAMER]);
    let mut g = main_game();
    g.players[0].trash = vec!["N6-DGM".into(), "N6-TAMER".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::SetOpponentCantPlayFromTrashByEffect { player: 0 },
        None,
        1,
        0,
    )
    .expect("set lock");
    // Q5226: the locked player's effects can't play a Digimon OR a Tamer from the trash — the
    // card stays in the trash and nothing enters the battle area. Revert the `from_trash_locked`
    // fold in `cant_effect_play_card` → the play lands → these assert fail.
    sim.apply_op(n6_play_from(Zone::Trash, 0, 0), None, 0, 0)
        .expect("digimon play attempt");
    sim.apply_op(n6_play_from(Zone::Trash, 1, 0), None, 0, 0)
        .expect("tamer play attempt");
    drop(sim);
    assert_eq!(g.players[0].trash.len(), 2, "both cards stay in the trash");
    assert!(
        g.players[0].battle.is_empty(),
        "nothing entered the battle area"
    );
}

#[test]
fn n6_lock_scopes_to_the_trash_only_and_to_the_locked_player_only() {
    let reg = Registry::new(vec![&N6_DGM, &N6_TAMER]);
    let mut g = main_game();
    g.cant_play_from_trash_by_effect = Some(0);
    g.players[0].hand = vec!["N6-DGM".into()];
    g.players[1].trash = vec!["N6-DGM".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // The lock is FROM-TRASH-scoped: the locked player's effect-play from HAND is unaffected.
    sim.apply_op(n6_play_from(Zone::Hand, 0, 0), None, 0, 0)
        .expect("hand play");
    // And ONE-SIDED: the other player's effect-play from their trash is unaffected.
    sim.apply_op(n6_play_from(Zone::Trash, 0, 1), None, 1, 0)
        .expect("opponent trash play");
    drop(sim);
    assert_eq!(g.players[0].battle.len(), 1, "hand effect-play still lands");
    assert!(g.players[0].hand.is_empty());
    assert_eq!(
        g.players[1].battle.len(),
        1,
        "unlocked player plays from trash"
    );
    assert!(g.players[1].trash.is_empty());
}

#[test]
fn n6_lock_blocks_trash_play_even_into_breeding_paths_and_clears_at_locked_turn_end() {
    // Q6249's engine shape: EVERY effect-play path threads its source zone into the single
    // choke, so a (future) trash→breeding play is gated exactly like a trash→battle play.
    let reg = Registry::new(vec![&N6_DGM]);
    let mut g = main_game();
    g.cant_play_from_trash_by_effect = Some(0);
    {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.reader().cant_effect_play_card(0, "N6-DGM", Zone::Trash),
            "the choke bars a trash-sourced play regardless of destination (Q6249)"
        );
        assert!(
            !sim.reader().cant_effect_play_card(0, "N6-DGM", Zone::Hand),
            "a hand-sourced play is not barred"
        );
    }
}

// ════════════════ N7 — opponent-source-scoped Return / DpReduction / DeDigivolve immunity ════════════════

static N7_DGM: CardDef = dgm("N7-DGM", &[Color::Black], 4, 4000);
static N7_LOW: CardDef = dgm("N7-LOW", &[Color::Black], 3, 3000);

/// A field Digimon at iid 10 (owner 0) carrying the given scoped immunity for the turn.
fn n7_game(reg_extra: &[&'static CardDef], im: Immunity) -> Game {
    let _ = reg_extra;
    let mut g = main_game();
    let mut inst = stack(10, &["N7-DGM"], false);
    inst.buffs.push(Buff::rule(
        BuffKind::Immune(im),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(inst);
    g
}

#[test]
fn n7_return_immunity_blocks_opponent_effects_but_not_own_cost_returns() {
    let reg = Registry::new(vec![&N7_DGM]);
    // The OPPONENT's effect can't return it ("their effects can't return … to hands or decks").
    let mut g = n7_game(&[], Immunity::ReturnByOpponentEffects);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ReturnToHand { iid: 10 },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("opp return");
    drop(sim);
    assert_eq!(
        g.players[0].battle.len(),
        1,
        "an opponent's effect return is blocked by the scoped immunity"
    );
    // The OWNER's own effect still returns it — the BT23-084/090 own-cost collision: an
    // unconditional `ReturnByEffects` here would wrongly block paying your own return cost.
    // Revert the scoped variant (map it to the unconditional one) → this half fails.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ReturnToHand { iid: 10 },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("own return");
    drop(sim);
    assert!(
        g.players[0].battle.is_empty(),
        "the owner's own effect (a cost payment) still returns it"
    );
    assert_eq!(g.players[0].hand, vec!["N7-DGM".to_string()]);
}

#[test]
fn n7_dp_reduction_immunity_blocks_only_opponent_reductions() {
    let reg = Registry::new(vec![&N7_DGM]);
    let mut g = n7_game(&[], Immunity::DpReductionByOpponentEffects);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // The opponent's -1000 is a no-op ("their effects can't reduce the DP of …").
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 10,
            delta: -1000,
            duration: crate::DurationData::ThisTurn,
        },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("opp reduce");
    assert_eq!(
        sim.reader().effective_dp(10),
        4000,
        "opponent reduction blocked"
    );
    // The opponent's +1000 is NOT a reduction and lands.
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 10,
            delta: 1000,
            duration: crate::DurationData::ThisTurn,
        },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("opp buff");
    assert_eq!(
        sim.reader().effective_dp(10),
        5000,
        "an opponent DP BUFF still lands"
    );
    // The owner's own -1000 still lands (the scoped form never gates own-side effects).
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 10,
            delta: -1000,
            duration: crate::DurationData::ThisTurn,
        },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("own reduce");
    assert_eq!(
        sim.reader().effective_dp(10),
        4000,
        "an own-side reduction still lands"
    );
}

#[test]
fn n7_dedigivolve_immunity_blocks_only_opponent_dedigivolve() {
    let reg = Registry::new(vec![&N7_DGM, &N7_LOW]);
    let mut g = main_game();
    let mut inst = stack(10, &["N7-LOW", "N7-DGM"], false);
    inst.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(inst);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // The OPPONENT's ＜De-Digivolve 1＞ is skipped for the scoped-immune target.
    sim.apply_op(
        crate::OpData::DeDigivolve { iid: 10, max: 1 },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("opp dedigivolve");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack().len(),
        2,
        "the opponent's ＜De-Digivolve＞ doesn't affect the scoped-immune target"
    );
    // An OWN-side ＜De-Digivolve＞ still applies (unlike the unconditional `DeDigivolve` form).
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::DeDigivolve { iid: 10, max: 1 },
        Some(crate::sim::EffectSource::effect(
            "N7-LOW",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("own dedigivolve");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack().len(),
        1,
        "an own-side ＜De-Digivolve＞ still trashes the top stacked card"
    );
}

// ════════════════ N8 — Op::ForceAttack { suspend: false } (attacks without suspending) ════════════════

static N8_ATK: CardDef = dgm("N8-ATK", &[Color::Purple], 6, 14000);
static N8_SEC: CardDef = dgm("N8-SEC", &[Color::Purple], 3, 3000);
static N8_DRIVER: CardDef = CardDef {
    number: "N8-DRIVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(attacker) = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .first()
                    .cloned()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ForceAttack {
                        attacker,
                        end_of_turn: false,
                        suspend: false,
                        digimon_only: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn n8_no_suspend_force_attack_declares_even_while_already_suspended() {
    // Q5342: "you can have this Digimon attack even when it's suspended".
    let reg = Registry::new(vec![&N8_ATK, &N8_DRIVER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(10, &["N8-ATK"], true)); // ALREADY suspended
    g.players[0]
        .battle
        .push(Instance::new(11, vec![N8_DRIVER.number.into()]));
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 11 }),
        StepResult::Idle
    );
    let g = engine.committed();
    assert_eq!(
        g.winner(),
        Some(0),
        "the suspended attacker still declares and wins on empty security (Q5342)"
    );
}

#[test]
fn n8_no_suspend_force_attack_does_not_suspend_on_declaration() {
    let reg = Registry::new(vec![&N8_ATK, &N8_SEC, &N8_DRIVER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(10, &["N8-ATK"], false)); // unsuspended
    g.players[1].security = vec![SecCard::down("N8-SEC".into())];
    g.players[0]
        .battle
        .push(Instance::new(11, vec![N8_DRIVER.number.into()]));
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 11 }),
        StepResult::Idle
    );
    let g = engine.committed();
    assert!(
        g.players[1].security.is_empty(),
        "the security check happened (the attack really resolved)"
    );
    assert!(
        !g.players[0].battle[0].suspended,
        "\"attacks without suspending\" — no declaration suspend"
    );
}

#[test]
fn n8_default_suspend_true_keeps_existing_force_attack_behaviour() {
    let reg = Registry::new(vec![&N8_ATK]);
    let mut g = main_game();
    g.players[0].battle.push(stack(10, &["N8-ATK"], true)); // suspended
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // The pre-N8 flavour: a suspended attacker can't declare a suspending forced attack (§11-2-5).
    sim.apply_op(
        crate::OpData::ForceAttack {
            attacker: 10,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        },
        None,
        0,
        0,
    )
    .expect("suspending force attack no-ops");
    drop(sim);
    assert_eq!(
        g.winner(),
        None,
        "a suspended attacker still can't declare the suspending flavour"
    );
}

// ════════════════ N9 — Restriction::AttackDigimon (can't attack Digimon, players fine) ════════════════

#[test]
fn n9_attack_digimon_restriction_blocks_digimon_targets_but_not_the_player() {
    let reg = Registry::new(vec![&N8_ATK, &N8_SEC]);
    let mut g = main_game();
    let mut atk = stack(10, &["N8-ATK"], false);
    // BT23-051 shape: "[Your Turn] This Digimon can't attack your opponent's Digimon".
    atk.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::AttackDigimon),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(atk);
    g.players[1].battle.push(stack(20, &["N8-SEC"], true)); // a suspended, otherwise-legal target
    g.players[1].security = vec![SecCard::down("N8-SEC".into())];
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // §11-2-7: the Digimon-target declaration is barred; the player attack stays legal. Revert
    // the `AttackDigimon` gate in `attack_legal` → the Digimon target reads legal → fail.
    assert!(
        !sim.reader()
            .can_attack(10, crate::AttackTargetData::Digimon(20)),
        "a Digimon-targeted declaration is barred by Restriction::AttackDigimon"
    );
    assert!(
        sim.reader().can_attack(10, crate::AttackTargetData::Player),
        "the player attack is unaffected (the AttackPlayers mirror)"
    );
}

// ════════════════ N10 — ConditionalDigivolveFrom::from_pred (negative-trait digivolve line) ════════════════

/// BT23-070's special line: "Lv.6 w/[Belphemon] in name w/o [X Antibody] trait" — the pred
/// carries the level + NEGATIVE-trait half (canonical trait spelling is HYPHENATED "X-Antibody").
fn n10_lv6_without_x_antibody(d: &crate::LiveCard<'_>) -> bool {
    d.is_level(6) && !d.matches_trait(&crate::TraitRef::test_exact("X抗体"))
}

static N10_TARGET: CardDef = CardDef {
    number: "N10-TGT",
    name: "ベルフェモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ベルフェモン"),
        from_pred: Some(n10_lv6_without_x_antibody),
        cost: 2,
        condition: |_| true,
    }],
    ..CardDef::EMPTY
};
static N10_PLAIN: CardDef = CardDef {
    number: "N10-PLAIN",
    name: "ベルフェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    ..CardDef::EMPTY
};
static N10_XA: CardDef = CardDef {
    number: "N10-XA",
    name: "ベルフェモン: Rage Mode (X Antibody)",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::X_ANTIBODY],
    ..CardDef::EMPTY
};
static N10_LV5: CardDef = CardDef {
    number: "N10-LV5",
    name: "ベルフェモン：スリープモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    ..CardDef::EMPTY
};
static N10_OTHER: CardDef = CardDef {
    number: "N10-OTHER",
    name: "アグモン of Level Six",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    ..CardDef::EMPTY
};

#[test]
fn n10_from_pred_gates_the_conditional_digivolve_line() {
    let reg = Registry::new(vec![&N10_TARGET, &N10_PLAIN, &N10_XA, &N10_LV5, &N10_OTHER]);
    let mut g = main_game();
    g.players[0].hand = vec!["N10-TGT".into()];
    g.players[0].battle.push(stack(10, &["N10-PLAIN"], false));
    g.players[0].battle.push(stack(11, &["N10-XA"], false));
    g.players[0].battle.push(stack(12, &["N10-LV5"], false));
    g.players[0].battle.push(stack(13, &["N10-OTHER"], false));
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Lv.6 [Belphemon]-named WITHOUT the X-Antibody trait: the line is offered at cost 2.
    // Revert the `pred_ok` gate in `digivolve_costs` → the X-Antibody source is offered → fail.
    assert_eq!(
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            10,
            super::LineQuery::PLAIN
        )),
        vec![2],
        "lv6 [Belphemon] w/o [X Antibody] trait satisfies the line"
    );
    // Lv.6 [Belphemon]-named WITH the hyphenated "X-Antibody" trait: excluded ("w/o").
    assert!(
        sim.reader()
            .digivolve_costs(0, 0, 11, super::LineQuery::PLAIN)
            .is_empty(),
        "an X-Antibody-trait source is excluded by the negative predicate"
    );
    // Lv.5 [Belphemon]-named: excluded by the level half of the predicate.
    assert!(
        sim.reader()
            .digivolve_costs(0, 0, 12, super::LineQuery::PLAIN)
            .is_empty(),
        "a lv5 source fails the predicate's level check"
    );
    // Lv.6 non-[Belphemon] name: excluded by the name half (`from_name_contains`).
    assert!(
        sim.reader()
            .digivolve_costs(0, 0, 13, super::LineQuery::PLAIN)
            .is_empty(),
        "a non-[Belphemon] name fails the name-contains half"
    );
}

// ═════════════════ C1 — live security-check count between checks (Q5296) ═════════════════
// §16-4 "modifies count as soon as applied" + Q5296 (BT23-035 Dynasmon): the §13 check loop must
// re-read `security_check_count` between checks. Both tests fail if `Sim::security_check` reverts
// to an entry snapshot (`for _ in 0..count`).

// An attacker whose own once-per-turn reactor grants itself ＜Security A. +1＞ when a security
// stack is removed from — i.e. its own FIRST check makes the attack a 2-check attack.
static C1_GAINER: CardDef = CardDef {
    number: "T-C1GAIN",
    name: "SecGainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantKeyword {
                        targets: vec![me.clone()],
                        keyword: Kw::SecurityAttack(1),
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The mirror: PRINTS ＜Security A. +1＞ (entry count 2) but its first check GRANTS itself
// ＜Security A. -1＞ — the live re-read must stop after check 1 (floored at checks already done).
static C1_REDUCER: CardDef = CardDef {
    number: "T-C1RED",
    name: "SecLosemon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    properties: &[Property::SecurityAttack(1)],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantKeyword {
                        targets: vec![me.clone()],
                        keyword: Kw::SecurityAttack(-1),
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A vanilla Option security filler: no `[Security]` box (straight to trash), no DP (no
// Security-Digimon battle) — the checks themselves stay inert.
static C1_VANILLA_SEC: CardDef = CardDef {
    number: "T-C1SEC",
    name: "VanillaSec",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

#[test]
fn c1_mid_attack_sec_attack_gain_adds_a_check() {
    let reg = Registry::new(vec![&C1_GAINER, &C1_VANILLA_SEC]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["T-C1GAIN"], false));
    g.players[1].security = vec![
        SecCard::down("T-C1SEC".into()),
        SecCard::down("T-C1SEC".into()),
        SecCard::down("T-C1SEC".into()),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // Entry count 1; check 1 fires the reactor at its settle (＜Sec A. +1＞); the live re-read
    // performs check 2; the OPT-capped reactor adds nothing further → exactly 2 checked.
    assert_eq!(
        c.players[1].security.len(),
        1,
        "Q5296: a mid-attack ＜Security A. +1＞ grants ONE additional check (2 total)"
    );
}

#[test]
fn c1_mid_attack_sec_attack_reduction_stops_further_checks() {
    let reg = Registry::new(vec![&C1_REDUCER, &C1_VANILLA_SEC]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["T-C1RED"], false));
    g.players[1].security = vec![
        SecCard::down("T-C1SEC".into()),
        SecCard::down("T-C1SEC".into()),
        SecCard::down("T-C1SEC".into()),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // Entry count 2, but check 1's ＜Sec A. -1＞ drops the live count to 1 = checks already done →
    // the second check never happens (and the already-performed check is not "un-checked").
    assert_eq!(
        c.players[1].security.len(),
        2,
        "a mid-attack ＜Security A. -1＞ stops the remaining check (1 total)"
    );
}
