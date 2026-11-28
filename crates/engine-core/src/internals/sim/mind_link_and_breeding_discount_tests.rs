//! (BT14 "Blast Ace") — engine-mechanism tests: A1 / A3b / A3c / A3d. Each builds throwaway
//! `CardDef` statics with the new ops / `RuleLock` variants and drives them through the public
//! `Engine` surface (or the shared `Sim` / `Reader` reads where it tests a pure board read). Mirrors
//! `breeding_reactions_and_play_cost_tests.rs`.
//!
//! A1  ＜Mind Link＞ — `Op::MindLink` places a battle Tamer under a Digimon (delegating the move to
//!     `place_under_as_digivolution`, adding the §16-28 "no Tamer under host" precondition); the
//!     linked Tamer's inherited box grants the host its keyword (scanned as `ActiveAt::Inherited`,
//!     NO card-type gate); `Op::PlayUnderCardAsTamer` un-links it back as a Tamer instance; a second
//!     link onto the same host is refused.
//! A3b `Op::DigivolveFromSecurity` — a field Digimon digivolves INTO a card in its own security stack
//!     (shared `do_digivolve_stack`: §8-1-3 draw + `[When Digivolving]`); payment bypassed, line
//!     re-validated.
//! A3c `RuleLock::TurnEndConditionOppMemory3` — with the source on the turn player's field the turn
//!     does NOT end at opp-memory 1-2 but ends at ≥3 (Q2452: the Blitz attack window is untouched).
//! A3d `RuleLock::OpponentCantPlayDigimonUnderDp` — with the source on the opponent's field and the
//!     opponent at ≥1 memory, a ≤6000-DP Digimon can't be played (hard + effect + token); a 7000-DP one can.
//!
//! Second batch (G1–G6, the card-authoring-surfaced mechanisms):
//! G1  `Op::PlaceHandCardOnSecurityTopFacedown { bottom: true }` — a hand card to the BOTTOM of own
//!     security, face down (§3-1-3-5).
//! G2  `Immunity::DeletionInBattle` — battle-only deletion immunity (gated only for `Cause::Battle`).
//! G3  the owned reveal batch — reveal the opponent's deck top N, return each
//!     revealed card to the top or bottom of THEIR deck (per the activating player's choice).
//! G4  `When::OpponentDeckTrashed` — a `[Your Turn]` reactor on the controller's field fires when the
//!     OPPONENT's deck is milled (the opponent-board sweep mirror of M8 `OpponentCardAddedToHand`).
//! G5  self would-digivolve ops — `poll_would_digivolve` applies an `Outcome::Sequence` from the SUBJECT
//!     instance's own `When::WouldDigivolve` (the digivolve mirror of the `WouldLeaveSelf` ops half).
//! G6  `BuffKind::SkipUnsuspendIfDpAtMost` — a DP-conditioned skip-unsuspend marker; the ≤DP gate is
//!     re-evaluated at the unsuspend phase (not snapshotted at activation).

use super::Reader;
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

const fn tamer(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors,
        ..CardDef::EMPTY
    }
}

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g
}

/// Drive the engine to `Idle`, answering any incidental decision pessimistically.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 50 {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
        guard += 1;
    }
    r
}

// ════════════════════════════════════ A1 ＜Mind Link＞ ════════════════════════════════════

// The Tamer's INHERITED box (live while it sits under a Digimon host): grant the host ＜Blocker＞
// (a clean keyword signal) + a `[Your Turn]` `[Main]`-shaped un-link is exercised separately. Here the
// keyword grant is unconditional so the A1 test isolates "a Tamer at stack index 0 is scanned as
// inherited with NO card-type gate".
fn mind_link_grant(_ctx: &PersistentCtx) -> Vec<Modifier> {
    vec![Modifier::Keyword(Property::Blocker)]
}

// The ＜Mind Link＞ Tamer: `[Main]` ＜Mind Link＞ with host iid 1 (the op carries the §16-28
// precondition). Inherited `[All Turns]` grant ＜Blocker＞ to the host.
static A1_TAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MindLink {
                        tamer: _ctx.game.test_reference(2),
                        host: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(mind_link_grant),
    }],
    ..tamer("A1TAMER", &[Color::Purple])
};

// The host Digimon (no keyword of its own).
static A1_HOST: CardDef = dgm("A1HOST", &[Color::Purple], 4, 4000);

// A SECOND ＜Mind Link＞ Tamer (to test the no-Tamer precondition blocks a 2nd link onto the host).
static A1_TAMER2: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MindLink {
                        tamer: _ctx.game.test_reference(3),
                        host: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("A1TAMR2", &[Color::Purple])
};

// A Tamer whose `[Main]` un-links the Tamer under host iid 1 (at stack_index 0) back as a Tamer.
static A1_UNLINKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayUnderCardAsTamer {
                        card: crate::SelectedUnderCardData::test_selected(
                            _ctx.game.test_reference(1),
                            0,
                        ),
                        payment: Payment::WithoutPaying,
                    },
                ]))
            },
        },
    )],
    ..tamer("A1UNLNK", &[Color::Purple])
};

#[test]
fn a1_mind_link_places_tamer_under_digimon_and_grants_inherited_keyword() {
    let reg = Registry::new(vec![&A1_TAMER, &A1_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["A1HOST"])); // the host Digimon
    g.players[0].battle.push(on_field(2, &["A1TAMER"])); // the ＜Mind Link＞ Tamer (battle area)
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The Tamer instance left the battle area; the host now has the Tamer at stack index 0 (bottom).
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 2),
        "the ＜Mind Link＞ Tamer left the battle area"
    );
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1TAMER".to_string(), "A1HOST".to_string()],
        "the Tamer is the host's BOTTOM digivolution card (index 0)"
    );
    // The host gained ＜Blocker＞ from the Tamer's INHERITED box (scanned with no card-type gate).
    assert!(
        crate::has_keyword(c, &reg, 1, Property::Blocker),
        "the host gained the linked Tamer's inherited keyword grant"
    );
}

#[test]
fn a1_unlink_returns_tamer_as_a_tamer_instance() {
    let reg = Registry::new(vec![&A1_TAMER, &A1_HOST, &A1_UNLINKER]);
    let mut g = main_game();
    // Pre-link the Tamer under the host (stack index 0).
    g.players[0]
        .battle
        .push(on_field(1, &["A1TAMER", "A1HOST"]));
    g.players[0].battle.push(on_field(5, &["A1UNLNK"]));
    let before_battle = g.players[0].battle.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 5 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The host shed its under-Tamer …
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1HOST".to_string()],
        "the host's under-Tamer was removed"
    );
    // … and a NEW battle instance whose top is the Tamer card entered (a Tamer instance).
    let played = c.players[0]
        .battle
        .iter()
        .find(|i| i.stack() == vec!["A1TAMER".to_string()])
        .expect("the un-linked Tamer entered the battle area");
    assert!(
        reg.get(played.stack_top().unwrap())
            .is_some_and(|d| d.card_type == CardType::Tamer),
        "it re-entered as a TAMER instance (not a Digimon)"
    );
    assert_eq!(
        c.players[0].battle.len(),
        before_battle + 1,
        "the host + un-linker stayed and the Tamer re-entered as a NEW instance: battle count +1"
    );
    // The host no longer has the grant (the Tamer left its stack).
    assert!(
        !crate::has_keyword(c, &reg, 1, Property::Blocker),
        "the host lost the inherited grant once the Tamer un-linked"
    );
}

#[test]
fn a1_no_tamer_precondition_blocks_second_link_onto_same_host() {
    let reg = Registry::new(vec![&A1_TAMER, &A1_HOST, &A1_TAMER2]);
    let mut g = main_game();
    // The host ALREADY has a Tamer under it (one ＜Mind Link＞ done).
    g.players[0]
        .battle
        .push(on_field(1, &["A1TAMER", "A1HOST"]));
    g.players[0].battle.push(on_field(3, &["A1TAMR2"])); // a SECOND ＜Mind Link＞ Tamer
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 3 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The second link is refused (§16-28: the host already has a Tamer under it) → the 2nd Tamer
    // stays on the battle field, the host's stack is unchanged.
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 3),
        "the 2nd ＜Mind Link＞ Tamer stayed on the field (the link was refused)"
    );
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1TAMER".to_string(), "A1HOST".to_string()],
        "the host's stack was not modified by the refused second link"
    );
}

#[test]
fn a1_mind_link_refuses_opponent_host() {
    // §16-28 / "1 of YOUR Digimon": the host must be owned by the controller.
    let reg = Registry::new(vec![&A1_TAMER, &A1_HOST]);
    let mut g = main_game();
    g.players[1].battle.push(on_field(1, &["A1HOST"])); // host on the OPPONENT's field
    g.players[0].battle.push(on_field(2, &["A1TAMER"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 2),
        "the Tamer stayed (no link onto an opponent's Digimon)"
    );
    let host = c.players[1].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1HOST".to_string()],
        "opponent host untouched"
    );
}

// ════════════════════════════════════ A3b DigivolveFromSecurity ════════════════════════════════════

// The security card to digivolve INTO: a Lv.4 Digimon whose digivolve line accepts the Lv.3 source
// (by name). Its `[When Digivolving]` DRAWS 1 — the clean signal that the `do_digivolve_stack` chain ran.
static A3B_INTO: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        name: Some("A3BSRC"),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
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
    ..dgm("A3BINTO", &[Color::Yellow], 4, 5000)
};

// The field source (Lv.3) that digivolves into the security card.
static A3B_SRC: CardDef = dgm("A3BSRC", &[Color::Yellow], 3, 3000);

// A Digimon whose `[Main]` digivolves iid 1 into the security card at sec_index 0 (payment bypassed),
// then shuffles.
static A3B_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DigivolveFromSecurity {
                        target: _ctx.game.test_reference(1),
                        sec_index: 0,
                        payment: Payment::WithoutPaying,
                    },
                    crate::OpData::ShuffleSecurity { player: 0 },
                ]))
            },
        },
    )],
    ..dgm("A3BACT", &[Color::Yellow], 3, 2000)
};

#[test]
fn a3b_digivolve_field_digimon_into_security_card() {
    let reg = Registry::new(vec![&A3B_INTO, &A3B_SRC, &A3B_ACTOR]);
    let mut g = main_game();
    // iid 1 = the Lv.3 source to be digivolved; iid 2 = the actor that fires the op.
    g.players[0].battle.push(on_field(1, &["A3BSRC"]));
    g.players[0].battle.push(on_field(2, &["A3BACT"]));
    // The security stack: a single card (the digivolve-into target). Plus a deck for the §8-1-3 draw.
    g.players[0].security = vec![SecCard::down("A3BINTO".into())];
    g.players[0].deck = vec!["A3BSRC".into(); 5];
    let before_hand = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // iid 1 digivolved: its stack is now [source, into-card], top = the security card.
    let target = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        target.stack(),
        vec!["A3BSRC".to_string(), "A3BINTO".to_string()],
        "the security card became the new top of the digivolving Digimon"
    );
    // The security card left the security stack.
    assert!(
        !c.players[0].security.iter().any(|s| s.card == "A3BINTO"),
        "the digivolved-into card left the security stack"
    );
    // §8-1-3 draw (1) + the into-card's `[When Digivolving]` draw (1) = +2.
    assert_eq!(
        c.players[0].hand.len(),
        before_hand + 2,
        "the §8-1-3 draw AND the into-card's [When Digivolving] both fired (the shared settle ran)"
    );
}

#[test]
fn a3b_unmet_line_is_a_noop_card_stays_in_security() {
    // A source whose top does NOT satisfy the security card's line → fail-closed no-op.
    static A3B_OTHER: CardDef = dgm("A3BOTHR", &[Color::Yellow], 3, 3000); // not named "A3BSRC"
    let reg = Registry::new(vec![&A3B_INTO, &A3B_OTHER, &A3B_ACTOR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["A3BOTHR"])); // wrong source name → no line
    g.players[0].battle.push(on_field(2, &["A3BACT"]));
    g.players[0].security = vec![SecCard::down("A3BINTO".into())];
    g.players[0].deck = vec!["A3BSRC".into(); 5];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let target = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        target.stack(),
        vec!["A3BOTHR".to_string()],
        "the Digimon did NOT digivolve (line not met)"
    );
    assert!(
        c.players[0].security.iter().any(|s| s.card == "A3BINTO"),
        "the security card stayed in security (fail-closed)"
    );
}

// ════════════════════════════════════ A3c turn-end threshold ════════════════════════════════════

// Fenriloogamon-shaped source: `[Your Turn]` `RuleLock::TurnEndConditionOppMemory3`.
static A3C_SOURCE: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        lock: RuleLock::TurnEndConditionOppMemory3,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("A3CSRC", &[Color::Purple], 6, 12000)
};

fn turn_should_end_at(memory: i32, with_source: bool) -> bool {
    let reg = Registry::new(vec![&A3C_SOURCE]);
    let mut g = main_game();
    g.turn = 0; // p0 is the turn player
    g.memory = memory;
    if with_source {
        g.players[0].battle.push(on_field(1, &["A3CSRC"])); // on the TURN PLAYER's field
    }
    Reader::new(&g, &reg).turn_should_end()
}

#[test]
fn a3c_default_threshold_ends_at_opp_memory_1() {
    // p0's turn, memory on p1's side. `memory_from(g, 1) = -memory`. Opp has 1 memory ⇒ memory == -1.
    assert!(
        !turn_should_end_at(0, false),
        "memory 0 (no opp-side memory) does not end the turn"
    );
    assert!(
        turn_should_end_at(-1, false),
        "default: opp has 1 memory ⇒ the turn ends"
    );
}

#[test]
fn a3c_source_raises_threshold_to_three() {
    // With the source on the turn player's field: opp 1 / 2 do NOT end the turn; opp ≥3 does.
    assert!(
        !turn_should_end_at(-1, true),
        "opp 1 memory does NOT end the turn while the source is live"
    );
    assert!(
        !turn_should_end_at(-2, true),
        "opp 2 memory does NOT end the turn while the source is live"
    );
    assert!(
        turn_should_end_at(-3, true),
        "opp 3 memory ends the turn (the raised threshold)"
    );
    // Sanity: the SAME boards WITHOUT the source DO end at opp 1/2 (proves the raise is the cause).
    assert!(turn_should_end_at(-1, false));
    assert!(turn_should_end_at(-2, false));
}

// ════════════════════════════════════ A3d DP-threshold play-lock ════════════════════════════════════

// Dinorexmon-shaped source: `[All Turns]` `RuleLock::OpponentCantPlayDigimonUnderDp { dp: 6000 }`,
// gated on "the opponent has ≥1 memory" (read via `memory_from` on the holder's opponent side).
fn opp_has_memory(ctx: &PersistentCtx) -> bool {
    let opp = if ctx.controller == 0 { 1 } else { 0 };
    crate::state::memory_from(ctx.game, opp) >= 1
}

static A3D_SOURCE: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentCantPlayDigimonUnderDp { dp: 6000 },
        condition: Some(opp_has_memory),
    }],
    ..dgm("A3DSRC", &[Color::Red], 6, 13000)
};

static A3D_LOW: CardDef = dgm("A3DLOW", &[Color::Red], 4, 6000); // exactly 6000 ⇒ blocked
static A3D_HIGH: CardDef = dgm("A3DHIGH", &[Color::Red], 5, 7000); // 7000 ⇒ allowed

// A Digimon whose `[Main]` plays a ≤6000 Digimon from the trash for free (the effect-play path).
static A3D_EFFECT_PLAYER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Trash,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("A3DEPL", &[Color::Red], 3, 3000)
};

// Set up p0 as the turn player; p1 (opponent of the lock holder) holds Dinorexmon. The "opponent"
// in the card text is p0 (the lock holder is p1), so the condition reads p0's memory.
fn a3d_game_p1_holds_source(p0_memory: i32) -> Game {
    let mut g = main_game();
    g.turn = 0;
    // memory from p0's POV = p0_memory ⇒ game.memory (p0-signed) = p0_memory.
    g.memory = p0_memory;
    g.players[1].battle.push(on_field(50, &["A3DSRC"])); // the lock holder (p0's opponent)
    g
}

#[test]
fn a3d_hard_play_low_dp_blocked_when_opp_has_memory() {
    let reg = Registry::new(vec![&A3D_SOURCE, &A3D_LOW, &A3D_HIGH]);
    let mut g = a3d_game_p1_holds_source(1); // p0 (the affected "opponent") has 1 memory
    g.players[0].hand = vec!["A3DLOW".into(), "A3DHIGH".into()];
    let r = Reader::new(&g, &reg);
    assert!(
        !r.can_play_from_hand(0, 0),
        "p0 can't hard-play the 6000-DP Digimon (opp has ≥1 memory)"
    );
    assert!(
        r.can_play_from_hand(0, 1),
        "p0 CAN hard-play the 7000-DP Digimon (above the threshold)"
    );
}

#[test]
fn a3d_hard_play_low_dp_allowed_when_opp_has_no_memory() {
    let reg = Registry::new(vec![&A3D_SOURCE, &A3D_LOW]);
    let mut g = a3d_game_p1_holds_source(0); // p0 has 0 memory ⇒ the condition is off
    g.players[0].hand = vec!["A3DLOW".into()];
    assert!(
        Reader::new(&g, &reg).can_play_from_hand(0, 0),
        "with no opp memory the lock's condition is off → the 6000-DP play is legal"
    );
}

#[test]
fn a3d_effect_play_low_dp_blocked() {
    let reg = Registry::new(vec![&A3D_SOURCE, &A3D_LOW, &A3D_EFFECT_PLAYER]);
    let mut g = a3d_game_p1_holds_source(1);
    g.players[0].battle.push(on_field(1, &["A3DEPL"])); // the effect-player
    g.players[0].trash = vec!["A3DLOW".into()]; // the ≤6000 Digimon to be effect-played
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].trash,
        vec!["A3DLOW".to_string()],
        "the effect-play of the 6000-DP Digimon is blocked (the card stays in the trash)"
    );
}

#[test]
fn a3d_effect_play_high_dp_allowed() {
    let reg = Registry::new(vec![&A3D_SOURCE, &A3D_HIGH, &A3D_EFFECT_PLAYER]);
    let mut g = a3d_game_p1_holds_source(1);
    g.players[0].battle.push(on_field(1, &["A3DEPL"]));
    g.players[0].trash = vec!["A3DHIGH".into()]; // 7000 DP ⇒ above the threshold
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].trash.is_empty(),
        "the 7000-DP effect-play is NOT blocked (it left the trash)"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A3DHIGH".to_string()]),
        "the 7000-DP Digimon entered the battle area"
    );
}

// ════════════════════════════════ G1 hand→bottom-of-security ════════════════════════════════

// A `[Main]` card whose effect places the hand card at index 0 at the BOTTOM of the controller's
// own security stack, face down (G1 `bottom: true`).
static G1_PLACER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                        player: ctx.controller,
                        index: 0,
                        bottom: true,
                        face_up: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("G1PLAC", &[Color::Yellow], 4, 4000)
};
static G1_HANDCARD: CardDef = dgm("G1HAND", &[Color::Yellow], 3, 2000);

#[test]
fn g1_places_hand_card_at_security_bottom_face_down() {
    let reg = Registry::new(vec![&G1_PLACER, &G1_HANDCARD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["G1PLAC"]));
    g.players[0].hand = vec!["G1HAND".into()];
    // Existing security: bottom = index 0, top = tail.
    g.players[0].security = vec![
        SecCard::down("G1PLAC".into()),
        SecCard::down("G1PLAC".into()),
    ];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let bottom = c.players[0].security.first().expect("bottom security card");
    assert_eq!(
        bottom.card, "G1HAND",
        "the hand card landed at the BOTTOM (index 0)"
    );
    assert!(!bottom.faceup, "§3-1-3-5: placed face down");
    assert!(
        !c.players[0].hand.iter().any(|x| x == "G1HAND"),
        "it left the hand"
    );
}

// ════════════════════════════════ G2 battle-only deletion immunity ════════════════════════════════

static G2_MON: CardDef = dgm("G2MON", &[Color::Blue], 5, 7000);

#[test]
fn g2_deletion_in_battle_blocks_only_battle_cause() {
    let reg = Registry::new(vec![&G2_MON]);
    let mut g = main_game();
    let mut inst = on_field(1, &["G2MON"]);
    inst.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DeletionInBattle),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(inst);
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // A `Cause::Battle` deletion is blocked.
        assert!(
            !sim.delete(1, Cause::Battle, None, None, 0)
                .expect("battle delete"),
            "battle deletion blocked by Immunity::DeletionInBattle"
        );
    }
    assert!(
        crate::find_instance(&g, 1).is_some(),
        "still on the board after a blocked battle deletion"
    );
    // An EFFECT deletion (Q2397) is NOT blocked.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    assert!(
        sim.delete(1, Cause::Effect, Some(1), None, 0)
            .expect("effect delete"),
        "effect deletion is unaffected (Q2397)"
    );
}

// ════════════════════════════════ G3 reveal opp deck, return top/bottom ════════════════════════════════

// A `[Main]` card that reveals the OPPONENT's top 3 and returns offset 0 to the TOP, the rest to the
// BOTTOM of the opponent's deck (G3 the owned reveal batch).
static G3_CARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::reveal(
                    1 - ctx.controller,
                    3,
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnRevealed {
                                batch,
                                to_top_offsets: vec![DeckOffset(0)],
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("G3CARD", &[Color::Black], 4, 4000)
};

#[test]
fn g3_reveals_opp_top_and_returns_per_card_top_or_bottom() {
    let reg = Registry::new(vec![&G3_CARD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["G3CARD"]));
    // Opponent deck bottom→top = [d, c, b, a]; top 3 (top→bottom) = a, b, c. offset 0 = a → stays top.
    g.players[1].deck = vec!["d".into(), "c".into(), "b".into(), "a".into()];
    let before = g.players[1].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].deck.len(),
        before,
        "all revealed cards returned (none trashed)"
    );
    // "a" (offset 0) returned to the TOP = the Vec tail.
    assert_eq!(
        c.players[1].deck.last().map(|card| card.as_str()),
        Some("a"),
        "offset-0 card on top"
    );
    // "b", "c" went to the BOTTOM (deck head), below the untouched "d".
    assert_eq!(
        c.players[1].deck.first().map(|card| card.as_str()),
        Some("c"),
        "c at deck bottom (last in the selected top-first order)"
    );
}

// ════════════════════════════════ G4 opponent-deck-trash reactor ════════════════════════════════

// A `[Your Turn]` reactor on the controller's field that gains 1 memory when the OPPONENT's deck is
// milled (G4 `When::OpponentDeckTrashed`).
static G4_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::OpponentDeckTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.game.turn() != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing); // [Your Turn]
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("G4REAC", &[Color::Purple], 4, 4000)
};
// A `[Main]` card that mills the OPPONENT's deck top 1.
static G4_MILLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopDeck {
                        player: 1 - ctx.controller,
                        n: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("G4MILL", &[Color::Purple], 3, 3000)
};

#[test]
fn g4_opponent_deck_mill_fires_your_turn_reactor() {
    let reg = Registry::new(vec![&G4_REACTOR, &G4_MILLER]);
    let mut g = main_game(); // turn = 0 = controller
    g.players[0].battle.push(on_field(1, &["G4REAC"])); // the reactor on p0's field
    g.players[0].battle.push(on_field(2, &["G4MILL"])); // mills p1's deck
    g.players[1].deck = vec!["x".into(), "y".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.players[1].deck.len(), 1, "opponent's deck milled by 1");
    assert_eq!(
        c.memory, 6,
        "G4: the [Your Turn] opponent-deck-trash reactor gained 1 memory"
    );
}

// ════════════════════════════════ G5 self would-digivolve ops ════════════════════════════════

// A Lv.4 base whose own `When::WouldDigivolve` self-trigger runs ops (gains 1 memory) when it would
// digivolve (G5: `poll_would_digivolve` applies the subject instance's `Outcome::Sequence`).
static G5_BASE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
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
    ..dgm("G5BASE", &[Color::Red], 4, 4000)
};
// A Lv.5 that digivolves from a Lv.4 Red at cost 0.
static G5_INTO: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("G5INTO", &[Color::Red], 5, 6000)
};

#[test]
fn g5_self_would_digivolve_runs_ops_and_proceeds() {
    let reg = Registry::new(vec![&G5_BASE, &G5_INTO]);
    let mut g = main_game();
    g.memory = 6;
    g.players[0].battle.push(on_field(1, &["G5BASE"]));
    g.players[0].hand = vec!["G5INTO".into()];
    g.players[0].deck = vec!["G5BASE".into()]; // §8-1-3 draw
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top())
            .map(String::as_str),
        Some("G5INTO"),
        "the digivolve proceeded (the would-digivolve ops did NOT prevent it)"
    );
    assert_eq!(
        c.memory, 7,
        "G5: the self would-digivolve ops gained 1 memory"
    );
}

// ════════════════════════════════ G6 DP-conditioned skip-unsuspend ════════════════════════════════

static G6_LOW: CardDef = dgm("G6LOW", &[Color::Green], 4, 5000);
static G6_HI: CardDef = dgm("G6HI", &[Color::Green], 5, 7000);

#[test]
fn g6_skip_unsuspend_re_evaluates_dp_at_phase() {
    let reg = Registry::new(vec![&G6_LOW, &G6_HI]);
    let mut g = Game::new();
    g.turn = 0; // p0's turn → p0's unsuspend phase runs
    g.phase = Phase::Unsuspend;
    g.turn_count = 4;
    g.next_iid = 100;
    let mut low = on_field(1, &["G6LOW"]); // 5000 ≤ cap → skip
    low.suspended = true;
    low.buffs.push(Buff::rule(
        BuffKind::SkipUnsuspendIfDpAtMost(5000),
        crate::DurationData::Permanent,
    ));
    let mut high = on_field(2, &["G6HI"]); // 7000 > cap → unsuspends
    high.suspended = true;
    high.buffs.push(Buff::rule(
        BuffKind::SkipUnsuspendIfDpAtMost(5000),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(low);
    g.players[0].battle.push(high);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::AdvancePhase);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap()
            .suspended,
        "≤5000 stayed suspended"
    );
    assert!(
        !c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .suspended,
        ">5000 unsuspended (re-evaluated)"
    );
    // Both one-shot markers consumed.
    let marker = |iid: Iid| {
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .unwrap()
            .buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::SkipUnsuspendIfDpAtMost(_)))
    };
    assert!(
        !marker(1) && !marker(2),
        "both DP-conditioned markers consumed this phase"
    );
}
