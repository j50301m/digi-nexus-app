//! (BT13 "Versus Royal Knights") — engine-mechanism tests: A1–A4. Each builds throwaway
//! `CardDef` statics and drives them through the public `Engine` surface (or the shared `Sim`/`Reader`
//! reads). Mirrors `tamer_treatment_and_security_tests.rs`.
//!
//! A1  `Op::PlayUnderCardAsDigimon` BREEDING-host widening + `trigger_on_play`/`then_grant`; the
//!     `PlaceUnderAsDigivolution`/`PlaceHandCardUnderAsDigivolution` breeding-host widening.
//! A2  `Game::pending_future_play` (BT13-089 Ravemon): scheduled at turn N, fired at the controller's
//!     next opponent turn-end (turn_count N+1), NOT before.
//! A3  `RuleLock::OwnDigivolveWhileBreeding` (BT13-007 King Drasil): blocks standard/DNA/burst/spirit
//!     digivolves but NOT a printed digivolve-from-Tamer line (Q2259/2260/2261).
//! A4  `When::OptionPlacedInBattle` + `Event::OptionPlacedInBattle` broadcast at the single
//!     `enter_option_in_battle` choke, consumed by a breeding-area reactor.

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

fn in_breeding(iid: Iid, cards: &[&str]) -> Instance {
    on_field(iid, cards)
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

/// Drive the engine to `Idle`, answering any incidental engine decision pessimistically.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

// ════════════════════════════════════ A1 ════════════════════════════════════
// `Op::PlayUnderCardAsDigimon` host widening (battle FIRST, then breeding) + the two new fields.

// A Tamer whose `[Main]` plays the under-card at (host iid 1, stack_index 0) for free — the
// existing BATTLE-host idiom (regression case).
static A1_BATTLE_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayUnderCardAsDigimon {
                        card: crate::SelectedUnderCardData::test_selected(
                            _ctx.game.test_reference(1),
                            0,
                        ),
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                    },
                ]))
            },
        },
    )],
    ..tamer("A1BACT", &[Color::Red])
};

// A Tamer whose `[Main]` plays the under-card of a BREEDING host (iid 1) — the A1 widening.
static A1_BREEDING_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayUnderCardAsDigimon {
                        card: crate::SelectedUnderCardData::test_selected(
                            _ctx.game.test_reference(1),
                            0,
                        ),
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                    },
                ]))
            },
        },
    )],
    ..tamer("A1BRACT", &[Color::Red])
};

// A Tamer whose `[Main]` plays a breeding under-card with `[On Play]` SUPPRESSED + grant ＜Rush＞.
static A1_DELAY_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayUnderCardAsDigimon {
                        card: crate::SelectedUnderCardData::test_selected(
                            _ctx.game.test_reference(1),
                            0,
                        ),
                        payment: Payment::WithoutPaying,
                        trigger_on_play: false,
                        then_grant: Some((Kw::Rush, crate::DurationData::ThisTurn)),
                    },
                ]))
            },
        },
    )],
    ..tamer("A1DACT", &[Color::Red])
};

// The under-card played: a Digimon whose `[On Play]` DRAWS 1 (a clean signal it fired).
static A1_UNDER: CardDef = CardDef {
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
    ..dgm("A1UND", &[Color::Red], 3, 3000)
};

// A plain host top (Digimon) the under-card sits beneath.
static A1_HOST_TOP: CardDef = dgm("A1HOST", &[Color::Red], 4, 4000);

#[test]
fn a1_battle_host_caller_still_works_regression() {
    // The existing BATTLE-host caller must be unaffected by the `find_field_instance` widening.
    let reg = Registry::new(vec![&A1_BATTLE_ACTOR, &A1_UNDER, &A1_HOST_TOP]);
    let mut g = main_game();
    // host iid 1 in BATTLE with the under-card below its top.
    g.players[0].battle.push(on_field(1, &["A1UND", "A1HOST"]));
    g.players[0].battle.push(on_field(2, &["A1BACT"])); // the actor Tamer
    g.players[0].deck = vec!["A1HOST".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // The under-card surfaced as a fresh BATTLE Digimon; the host kept only its top.
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1HOST".to_string()],
        "under-card removed"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A1UND".to_string()]),
        "the under-card entered the battle area as a new Digimon"
    );
}

#[test]
fn a1_breeding_host_play_surfaces_under_card_to_battle() {
    // A BREEDING host's under-card is played to the BATTLE area (the King Drasil engine).
    let reg = Registry::new(vec![&A1_BREEDING_ACTOR, &A1_UNDER, &A1_HOST_TOP]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A1UND", "A1HOST"])); // host in BREEDING
    g.players[0].battle.push(on_field(2, &["A1BRACT"]));
    g.players[0].deck = vec!["A1HOST".into(); 5];
    let before_hand = e_hand_len(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // The breeding host lost its under-card; the played card is now a BATTLE Digimon.
    let host = c.players[0].breeding.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack(),
        vec!["A1HOST".to_string()],
        "the breeding host's under-card was removed"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A1UND".to_string()]),
        "the played card entered the BATTLE area (not breeding)"
    );
    // `trigger_on_play: true` → its `[On Play]` drew 1.
    assert_eq!(
        c.players[0].hand.len(),
        before_hand + 1,
        "the played card's [On Play] fired (drew 1)"
    );
}

#[test]
fn a1_trigger_on_play_false_suppresses_on_play() {
    // `trigger_on_play: false` (BT13-110 ＜Delay＞) must NOT fire the played card's [On Play].
    let reg = Registry::new(vec![&A1_DELAY_ACTOR, &A1_UNDER, &A1_HOST_TOP]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A1UND", "A1HOST"]));
    g.players[0].battle.push(on_field(2, &["A1DACT"]));
    g.players[0].deck = vec!["A1HOST".into(); 5];
    let before_hand = e_hand_len(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // The Digimon STILL entered the battle area …
    let played = c.players[0]
        .battle
        .iter()
        .find(|i| i.stack() == vec!["A1UND".to_string()]);
    assert!(played.is_some(), "the Digimon entered the battle area");
    // … but its [On Play] DID NOT fire (no draw).
    assert_eq!(
        c.players[0].hand.len(),
        before_hand,
        "[On Play] was suppressed (no draw)"
    );
}

#[test]
fn a1_then_grant_grants_rush_to_the_played_instance() {
    // `then_grant: Some((Rush, ThisTurn))` grants the freshly-played Digimon ＜Rush＞.
    let reg = Registry::new(vec![&A1_DELAY_ACTOR, &A1_UNDER, &A1_HOST_TOP]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A1UND", "A1HOST"]));
    g.players[0].battle.push(on_field(2, &["A1DACT"]));
    g.players[0].deck = vec!["A1HOST".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    let played = c.players[0]
        .battle
        .iter()
        .find(|i| i.stack() == vec!["A1UND".to_string()])
        .expect("played Digimon present");
    assert!(
        crate::has_keyword(c, &reg, played.iid, Property::Rush),
        "the played Digimon gained ＜Rush＞ from then_grant"
    );
}

// — A1 place-under breeding-host widening (`Op::PlaceUnderAsDigivolution`) —

// A Tamer whose `[Main]` places battle source (iid 1) UNDER a breeding host (iid 2).
static A1_PLACEUNDER_ACTOR: CardDef = CardDef {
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
                        source: _ctx.game.test_reference(1),
                        host: _ctx.game.test_reference(2),
                    },
                ]))
            },
        },
    )],
    ..tamer("A1PUACT", &[Color::Red])
};
static A1_PU_SRC: CardDef = dgm("A1PUSRC", &[Color::Red], 4, 4000);
static A1_PU_BREEDING_HOST: CardDef = dgm("A1PUHOST", &[Color::Red], 3, 3000);

#[test]
fn a1_place_under_as_digivolution_accepts_breeding_host() {
    // `Op::PlaceUnderAsDigivolution` widens its HOST lookup to the breeding area: a battle Digimon's
    // top is placed UNDER a breeding-area host (King Drasil [Start of Main]).
    let reg = Registry::new(vec![&A1_PLACEUNDER_ACTOR, &A1_PU_SRC, &A1_PU_BREEDING_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["A1PUSRC"])); // battle source (moved under)
    g.players[0].breeding.push(in_breeding(2, &["A1PUHOST"])); // BREEDING host
    g.players[0].battle.push(on_field(3, &["A1PUACT"]));
    g.players[0].deck = vec!["A1PUSRC".into(); 3];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    let c = e.committed();
    // The battle source LEFT the field.
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the placed source left the battle area"
    );
    // The breeding host gained the source's top at index 0 (the BOTTOM of its stack).
    let host = c.players[0].breeding.iter().find(|i| i.iid == 2).unwrap();
    assert_eq!(
        host.stack_bottom().map(String::as_str),
        Some("A1PUSRC"),
        "placed at the BOTTOM of the breeding host's stack"
    );
    assert_eq!(
        host.stack_top().map(String::as_str),
        Some("A1PUHOST"),
        "the breeding host's own top is unchanged"
    );
}

fn e_hand_len(g: &Game, p: Pid) -> usize {
    g.players[p].hand.len()
}

// ════════════════════════════════════ A2 ════════════════════════════════════
// `Game::pending_future_play` — schedule at turn N, fire at the controller's next opponent turn-end.

// A Tamer whose `[Main]` schedules a future play of "A2RAVE" from the trash (the BT13-089 Ravemon
// shape: the card's `run` owns the cost; here we just emit the schedule op).
static A2_SCHEDULER: CardDef = CardDef {
    effect_texts: &[EffectText {
        passive: &[],
        id: "scheduled-play",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,

        text: PromptText::new("Play later", "後で登場", "稍後登場", "稍后登场"),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                // Schedule by NAME ("Ravemon"), like BT13-089's "play 1 [Ravemon]". The trash copy is
                // registered under its NUMBER ("A2RAVE") ≠ name, so the drain MUST match by name_is
                // (proves the name-vs-number fix: storing the number would whiff).
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ScheduleFuturePlay {
                        card: "レイヴモン".to_string(),
                        from_zones: vec![Zone::Trash],
                        mandatory: false,
                    },
                ]))
            },
        },
    )],
    ..tamer("A2SCHED", &[Color::Purple])
};
// number "A2RAVE" but name "Ravemon" (name ≠ number) — so the future-play drain's name match is
// what finds it.
static A2_RAVE: CardDef = CardDef {
    name: "レイヴモン",
    ..dgm("A2RAVE", &[Color::Purple], 6, 11000)
};

#[test]
fn a2_future_play_fires_at_next_opponent_turn_end_not_before() {
    let reg = Registry::new(vec![&A2_SCHEDULER, &A2_RAVE]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["A2SCHED"]));
    g.players[0].trash = vec!["A2RAVE".into()]; // the card to be played from trash
    g.players[0].deck = vec!["A2RAVE".into(); 5];
    g.players[1].deck = vec!["A2RAVE".into(); 5];
    let mut e = Engine::new(g, &reg);
    // Activate the scheduler on player 0's turn (turn_count 2): it schedules for turn_count 3.
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(
            c.pending_future_play.len(),
            1,
            "a future play was scheduled"
        );
        assert_eq!(c.pending_future_play[0].when_turn_count, 3);
        assert_eq!(c.pending_future_play[0].controller, 0);
        // NOT yet played (the card is still in the trash).
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"A2RAVE".to_string()),
            "the scheduled card is NOT played at scheduling time"
        );
    }
    // Player 0 passes → it is now player 1's turn (turn_count 3). Player 0's schedule must NOT fire at
    // the end of player 0's OWN turn (this handover is turn_count 2→3, the END of player 0's turn).
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    {
        let c = e.committed();
        assert_eq!(c.turn, 1, "now player 1's turn");
        assert_eq!(
            c.pending_future_play.len(),
            1,
            "the schedule survives player 0's own turn-end (it fires at the OPPONENT's turn-end)"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"A2RAVE".to_string())
        );
    }
    // Player 1 passes → end of player 1's turn (turn_count 3). NOW player 0's schedule fires
    // (`EndOfOpponentTurn` for player 0, turn_count matches). Answer yes + pick the single copy.
    let mut r = e.act(Action::Pass);
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)), // opt INTO the future play
            Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(r, StepResult::Idle);
    let processing = e
        .events()
        .iter()
        .filter_map(|event| match event {
            ClientEvent::EffectActivated {
                processing_label: Some(_),
                effect_ref,
                source,
                timing,
                ..
            } => Some((effect_ref, source, timing)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        processing.len(),
        1,
        "one activation after the optional gate is accepted"
    );
    assert_eq!(
        processing[0]
            .0
            .as_ref()
            .map(|r| (r.card.as_str(), r.id.as_str())),
        Some(("A2SCHED", "scheduled-play"))
    );
    assert_eq!(processing[0].1.card.as_deref(), Some("A2SCHED"));
    assert_eq!(*processing[0].2, Some(EffectTiming::EndOfOpponentTurn));
    let c = e.committed();
    assert!(
        c.pending_future_play.is_empty(),
        "the schedule was drained at the opponent turn-end"
    );
    assert!(
        !c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"A2RAVE".to_string()),
        "the scheduled card left the trash (it was played)"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A2RAVE".to_string()]),
        "the scheduled card was played to the battle area"
    );
}

#[test]
fn a2_future_play_declined_leaves_card_in_trash() {
    // "you may" → declining the gate leaves the card untouched and drains the schedule.
    let reg = Registry::new(vec![&A2_SCHEDULER, &A2_RAVE]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["A2SCHED"]));
    g.players[0].trash = vec!["A2RAVE".into()];
    g.players[0].deck = vec!["A2RAVE".into(); 5];
    g.players[1].deck = vec!["A2RAVE".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let r = e.act(Action::Pass); // player 0 → player 1 (turn 3)
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let r = e.act(Action::Pass); // end of player 1's turn → player 0's schedule offered
    let r = drive(&mut e, r); // `drive` answers YesNo with false (DECLINE)
    assert_eq!(r, StepResult::Idle);
    assert!(
        !e.events().iter().any(|event| matches!(
            event,
            ClientEvent::EffectActivated {
                processing_label: Some(_),
                ..
            }
        )),
        "declining the scheduled play must not announce an activation"
    );
    let c = e.committed();
    assert!(
        c.pending_future_play.is_empty(),
        "the schedule was drained even when declined"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"A2RAVE".to_string()),
        "declining the 'you may' left the card in the trash"
    );
}

/// The BT9-033 / BT9-047 idiom: an `[All Turns]` SYMMETRIC "players can't play Digimon by effects"
/// rule lock. Unlike the BT8-097 turn flag it is board state, so it is still live at the opponent's
/// turn-end, which is when a scheduled future play resolves.
static A2_LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::NoEffectDigimonPlays,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("A2LOCK", &[Color::Yellow], 3, 3000)
};

/// §15-1-3: a prohibition beats a permission, and the deferred play is still an effect-driven
/// play. The schedule fires and the "you may" is still offered, but the copy stays in the trash.
///
/// Revert proof: put the raw `remove_card` + `enter_played_card` pair back in
/// `play_scheduled_future` (in place of `play_card_from_zone`) → red, the locked Digimon is played.
#[test]
fn a2_future_play_is_barred_by_the_effect_play_lock() {
    let reg = Registry::new(vec![&A2_SCHEDULER, &A2_RAVE, &A2_LOCK]);
    let mut g = main_game();
    g.turn = 0;
    g.turn_count = 2;
    g.players[0].battle.push(on_field(1, &["A2SCHED"]));
    g.players[1].battle.push(on_field(20, &["A2LOCK"]));
    g.players[0].trash = vec!["A2RAVE".into()];
    g.players[0].deck = vec!["A2RAVE".into(); 5];
    g.players[1].deck = vec!["A2RAVE".into(); 5];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let r = e.act(Action::Pass); // player 0 → player 1 (turn 3)
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    // End of player 1's turn: player 0's schedule fires. Accept the gate and pick the copy.
    let mut r = e.act(Action::Pass);
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
            Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.pending_future_play.is_empty(),
        "the schedule entry is consumed whether or not the play lands"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"A2RAVE".to_string()),
        "the lock kept the scheduled copy in the trash"
    );
    assert!(
        !c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A2RAVE".to_string()]),
        "nothing was played to the battle area"
    );
}

// ════════════════════════════════════ A3 ════════════════════════════════════
// `RuleLock::OwnDigivolveWhileBreeding` (BT13-007 King Drasil) — breeding-area digivolve lock.

// A Digi-Egg carrying the breeding digivolve-lock rule ("[Breeding][Your Turn] all your Digimon
// can't digivolve").
static A3_KING_DRASIL: CardDef = CardDef {
    number: "A3KING",
    name: "A3King",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    rules: &[RuleEffect {
        active_at: ActiveAt::Breeding,
        turn: TurnScope::YourTurn,
        lock: RuleLock::OwnDigivolveWhileBreeding,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

/// The Lv.3 hatched over the king. §4-3-3: the king's `[Inherited]` `{Breeding}` rule is live
/// only as a DIGIVOLUTION card, so the egg has to be buried for the lock to exist at all.
static A3_HOST: CardDef = dgm("A3HOST", &[Color::White], 3, 1000);

// A Lv.3 source (battle) and a Lv.4 standard digivolve target.
static A3_LV3: CardDef = dgm("A3LV3", &[Color::Red], 3, 3000);
static A3_LV4: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("A3LV4", &[Color::Red], 4, 5000)
};

// DNA: a Lv.6 wanting two Lv.5 sources.
static A3_LV5A: CardDef = dgm("A3LV5A", &[Color::Red], 5, 6000);
static A3_LV5B: CardDef = dgm("A3LV5B", &[Color::Blue], 5, 6000);
static A3_DNA6: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(5),
        },
        cost: 0,
    }],
    ..dgm("A3DNA6", &[Color::Red], 6, 10000)
};

// Burst: a Lv.7 bursting from "A3LV6" returning Tamer "A3TAM".
static A3_LV6: CardDef = dgm("A3LV6", &[Color::Red], 6, 10000);
static A3_TAM: CardDef = tamer("A3TAM", &[Color::Red]);
static A3_BURST7: CardDef = CardDef {
    burst: Some(BurstReq {
        return_tamer: "A3TAM",
        from_name: "A3LV6",
        cost: 0,
    }),
    ..dgm("A3BURST7", &[Color::Red], 7, 13000)
};

// Spirit: a ＜Hybrid＞ hand card that digivolves ONTO a red Tamer (treat as Lv.3).
static A3_SPIRIT: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

        ..SpiritEvolution::EMPTY
    }],
    ..dgm("A3SPIRIT", &[Color::Red], 4, 4000)
};

// A Lv.4 whose ONLY printed digivolve line is FROM a TAMER source (Q2261 — must stay legal).
static A3_FROM_TAMER: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        name_exact: Some("A3TAM"),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("A3FROMTAM", &[Color::Red], 4, 4000)
};

fn a3_game_with_king_in_breeding() -> Game {
    let mut g = main_game();
    // King Drasil is a DIGIVOLUTION card of player 0's breeding Digimon (§4-3-3: an inherited
    // box is live only there — an un-hatched egg supplies none of its own).
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A3KING", "A3HOST"]));
    g
}

#[test]
fn a3_blocks_standard_digivolve_while_king_in_breeding() {
    let reg = Registry::new(vec![&A3_KING_DRASIL, &A3_HOST, &A3_LV3, &A3_LV4]);
    let mut g = a3_game_with_king_in_breeding();
    g.players[0].battle.push(on_field(10, &["A3LV3"])); // the source to digivolve
    g.players[0].hand = vec!["A3LV4".into()]; // the Lv.4 in hand
    // With the king in breeding, the standard digivolve is illegal.
    assert!(
        !Reader::new(&g, &reg).can_digivolve(0, 0, 10),
        "イグドラシル in breeding blocks the standard digivolve"
    );
    // Remove the king from breeding → the digivolve is legal again (proof the lock is the cause).
    g.players[0].breeding.clear();
    assert!(
        Reader::new(&g, &reg).can_digivolve(0, 0, 10),
        "without the king the standard digivolve is legal"
    );
}

#[test]
fn a3_blocks_dna_digivolve() {
    let reg = Registry::new(vec![
        &A3_KING_DRASIL,
        &A3_HOST,
        &A3_LV5A,
        &A3_LV5B,
        &A3_DNA6,
    ]);
    let mut g = a3_game_with_king_in_breeding();
    g.players[0].battle.push(on_field(10, &["A3LV5A"]));
    g.players[0].battle.push(on_field(11, &["A3LV5B"]));
    g.players[0].hand = vec!["A3DNA6".into()];
    assert!(
        !Reader::new(&g, &reg).can_dna_digivolve(0, 0, [10, 11]),
        "イグドラシル in breeding blocks DNA digivolve (Q2259)"
    );
    g.players[0].breeding.clear();
    assert!(
        Reader::new(&g, &reg).can_dna_digivolve(0, 0, [10, 11]),
        "without the king DNA digivolve is legal"
    );
}

#[test]
fn a3_blocks_burst_digivolve() {
    let reg = Registry::new(vec![
        &A3_KING_DRASIL,
        &A3_HOST,
        &A3_LV6,
        &A3_TAM,
        &A3_BURST7,
    ]);
    let mut g = a3_game_with_king_in_breeding();
    g.players[0].battle.push(on_field(10, &["A3LV6"])); // burst source
    g.players[0].battle.push(on_field(11, &["A3TAM"])); // the Tamer to return
    g.players[0].hand = vec!["A3BURST7".into()];
    assert!(
        !Reader::new(&g, &reg).can_burst_digivolve(0, 0, 10, 11),
        "イグドラシル in breeding blocks burst digivolve (Q2259)"
    );
    g.players[0].breeding.clear();
    assert!(
        Reader::new(&g, &reg).can_burst_digivolve(0, 0, 10, 11),
        "without the king burst digivolve is legal"
    );
}

#[test]
fn a3_blocks_spirit_digivolve_onto_tamer() {
    let reg = Registry::new(vec![&A3_KING_DRASIL, &A3_HOST, &A3_TAM, &A3_SPIRIT]);
    let mut g = a3_game_with_king_in_breeding();
    g.players[0].battle.push(on_field(10, &["A3TAM"])); // the Tamer treated as Lv.3
    g.players[0].hand = vec!["A3SPIRIT".into()];
    assert!(
        !Reader::new(&g, &reg).can_digivolve(0, 0, 10),
        "イグドラシル in breeding blocks the treat-Tamer-as-Lv3 spirit digivolve (Q2260)"
    );
    g.players[0].breeding.clear();
    assert!(
        Reader::new(&g, &reg).can_digivolve(0, 0, 10),
        "without the king the spirit digivolve is legal"
    );
}

#[test]
fn a3_does_not_block_printed_digivolve_from_tamer_line() {
    // Q2261: a PRINTED digivolve-from-Tamer requirement LINE stays legal even with the king in
    // breeding (the source is a Tamer, not a Digimon "in the breeding area" digivolving).
    let reg = Registry::new(vec![&A3_KING_DRASIL, &A3_HOST, &A3_TAM, &A3_FROM_TAMER]);
    let mut g = a3_game_with_king_in_breeding();
    g.players[0].battle.push(on_field(10, &["A3TAM"])); // a Tamer source
    g.players[0].hand = vec!["A3FROMTAM".into()]; // its printed line digivolves FROM the Tamer
    assert!(
        Reader::new(&g, &reg).can_digivolve(0, 0, 10),
        "a printed digivolve-from-Tamer line stays legal (Q2261)"
    );
    // Sanity: the lock IS live (it blocks a Digimon-source digivolve at the same time).
    assert!(
        Reader::new(&g, &reg).digivolve_locked_by_breeding(0),
        "the breeding lock is live for player 0"
    );
}

#[test]
fn a3_lock_inactive_on_opponent_turn() {
    // The lock is `[Your Turn]` — on the OPPONENT's turn it does not bind (player 0's Digimon could
    // not normally digivolve on the opponent's turn anyway, but the lock predicate itself is off).
    let reg = Registry::new(vec![&A3_KING_DRASIL, &A3_HOST]);
    let mut g = a3_game_with_king_in_breeding();
    g.turn = 1; // the opponent's turn
    assert!(
        !Reader::new(&g, &reg).digivolve_locked_by_breeding(0),
        "the [Your Turn] breeding lock is inactive on the opponent's turn"
    );
}

// ════════════════════════════════════ A4 ════════════════════════════════════
// `When::OptionPlacedInBattle` broadcast — fired at the single `enter_option_in_battle` choke.

// A breeding-area reactor (a Digi-Egg) that GAINS 1 MEMORY when a [RoyalKnight]-trait Option is
// placed in the battle area (the King Drasil inherited box, modelled as an `ActiveAt::Breeding`
// reactor reacting to the broadcast).
static A4_REACTOR: CardDef = CardDef {
    number: "A4REACT",
    name: "A4React",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    effects: &[Effect::new(
        When::OptionPlacedInBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Breeding,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Scope: the placed Option must have the [RoyalKnight] trait AND be the controller's.
                let crate::LiveEvent::OptionPlacedInBattle { ref iid, owner } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if owner != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Read the placed Option's top card to check the [RoyalKnight] trait (cards read an
                // iid's def via the registry, like every other per-card scan).
                let is_rk = ctx
                    .game
                    .live_top(ctx.registry.raw(), iid)
                    .is_some_and(|d| d.matches_trait(&crate::TraitRef::test_exact("RoyalKnight")));
                if !is_rk {
                    return Ok(crate::OutcomeData::Nothing);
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
    ..CardDef::EMPTY
};

/// The Lv.3 hatched over the A4 reactor — same §4-3-3 reason as `A3_HOST`.
static A4_HOST: CardDef = dgm("A4HOST", &[Color::White], 3, 1000);

// A ＜Delay＞-style Option whose `[Main]` places ITSELF in the battle area (RoyalKnight trait).
static A4_RK_OPTION: CardDef = CardDef {
    number: "A4RKOPT",
    name: "A4RkOpt",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    traits: &[crate::TypeTrait::TEST_ROYALKNIGHT],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlaceThisOptionInBattle,
            ]))
        },
    })],
    ..CardDef::EMPTY
};

// A non-RoyalKnight Option (the trait gate must reject it).
static A4_PLAIN_OPTION: CardDef = CardDef {
    number: "A4PLAIN",
    name: "A4Plain",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlaceThisOptionInBattle,
            ]))
        },
    })],
    ..CardDef::EMPTY
};

#[test]
fn a4_rk_option_placed_in_battle_fires_broadcast_to_breeding_reactor() {
    let reg = Registry::new(vec![&A4_REACTOR, &A4_HOST, &A4_RK_OPTION]);
    let mut g = main_game();
    g.memory = 0; // start at 0 so the +1 gain is unambiguous
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A4REACT", "A4HOST"])); // the breeding reactor
    g.players[0].hand = vec!["A4RKOPT".into()];
    let mut e = Engine::new(g, &reg);
    // Use the Option from hand → it places itself in the battle area → fires the broadcast.
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The Option is now a battle instance …
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A4RKOPT".to_string()]),
        "the RoyalKnight Option entered the battle area"
    );
    // … and the breeding reactor gained 1 memory (memory moves toward player 0 = positive).
    assert_eq!(
        c.memory, 1,
        "the breeding reactor gained 1 memory when the RK Option was placed"
    );
}

#[test]
fn a4_non_rk_option_does_not_fire_the_memory_gain() {
    let reg = Registry::new(vec![&A4_REACTOR, &A4_HOST, &A4_PLAIN_OPTION]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0]
        .breeding
        .push(in_breeding(1, &["A4REACT", "A4HOST"]));
    g.players[0].hand = vec!["A4PLAIN".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["A4PLAIN".to_string()]),
        "the plain Option still entered the battle area"
    );
    assert_eq!(
        c.memory, 0,
        "a non-RoyalKnight Option does NOT trigger the memory gain"
    );
}

// ════════════════════════════════════ GG1 ════════════════════════════════════
// `Op::RevealEggDeckTopUnderHost` — reveal the top Digi-Egg-deck card + place it as a host's BOTTOM
// digivolution card (＜Overflow＞-safe: a placed-under card is not processed, Q2265).

// A Tamer whose `[Main]` reveals the controller's egg-deck top under a BREEDING host (iid 1).
static GG1_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::RevealEggDeckTopUnderHost {
                        host: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("GG1ACT", &[Color::White])
};
static GG1_HOST: CardDef = dgm("GG1HOST", &[Color::White], 3, 3000);
static GG1_EGG: CardDef = CardDef {
    card_type: CardType::DigiEgg,
    level: CardNumber::new(2),
    ..dgm("GG1EGG", &[Color::White], 2, 0)
};

#[test]
fn gg1_reveal_egg_deck_top_places_under_breeding_host() {
    let reg = Registry::new(vec![&GG1_ACTOR, &GG1_HOST, &GG1_EGG]);
    let mut g = main_game();
    g.players[0].breeding.push(in_breeding(1, &["GG1HOST"])); // a breeding host
    g.players[0].battle.push(on_field(2, &["GG1ACT"]));
    g.players[0].egg_deck = vec!["GG1EGG".into()]; // top = tail
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0].breeding.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack_bottom().map(String::as_str),
        Some("GG1EGG"),
        "egg placed at the BOTTOM"
    );
    assert_eq!(
        host.stack_top().map(String::as_str),
        Some("GG1HOST"),
        "host top unchanged"
    );
    assert!(
        c.players[0].egg_deck.is_empty(),
        "the egg-deck top was consumed"
    );
}

#[test]
fn gg1_empty_egg_deck_is_a_noop() {
    let reg = Registry::new(vec![&GG1_ACTOR, &GG1_HOST]);
    let mut g = main_game();
    g.players[0].breeding.push(in_breeding(1, &["GG1HOST"]));
    g.players[0].battle.push(on_field(2, &["GG1ACT"]));
    g.players[0].egg_deck = vec![]; // empty
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let host = e.committed().players[0]
        .breeding
        .iter()
        .find(|i| i.iid == 1)
        .unwrap();
    assert_eq!(
        host.stack(),
        vec!["GG1HOST".to_string()],
        "empty egg deck → no placement"
    );
}

// ════════════════════════════════════ GG2 ════════════════════════════════════
// `Op::BlindReturnOpponentHandToDeckBottom` — return opponent hand cards to their deck bottom, blind,
// until `keep` remain.

static GG2_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::BlindReturnOpponentHandToDeckBottom {
                        chooser: ctx.controller,
                        keep: 8,
                    },
                ]))
            },
        },
    )],
    ..tamer("GG2ACT", &[Color::Blue])
};
static GG2_FILLER: CardDef = dgm("GG2FILL", &[Color::Red], 3, 2000);

#[test]
fn gg2_blind_returns_opponent_hand_down_to_keep() {
    let reg = Registry::new(vec![&GG2_ACTOR, &GG2_FILLER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG2ACT"]));
    g.players[1].hand = vec!["GG2FILL".into(); 11]; // 11 → keep 8 ⇒ 3 returned
    let opp_deck_before = g.players[1].deck.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.players[1].hand.len(),
        8,
        "opponent hand reduced to keep=8"
    );
    assert_eq!(
        c.players[1].deck.len(),
        opp_deck_before + 3,
        "3 cards went to the opp deck bottom"
    );
}

#[test]
fn gg2_noop_when_already_at_or_below_keep() {
    let reg = Registry::new(vec![&GG2_ACTOR, &GG2_FILLER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG2ACT"]));
    g.players[1].hand = vec!["GG2FILL".into(); 8]; // already 8 = keep
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().players[1].hand.len(),
        8,
        "no return when already at keep"
    );
}

// ════════════════════════════════════ GG3 ════════════════════════════════════
// `When::WouldLeaveSelf` — the leaving card's OWN box runs Ops (NOT prevent) on ANY leave.

// A Digimon whose `When::WouldLeaveSelf` ＜Draw 1＞s when it leaves (a clean signal it fired). It does
// NOT prevent the leave.
static GG3_LEAVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveSelf,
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
    ..dgm("GG3LV", &[Color::Yellow], 4, 4000)
};
// A Tamer whose `[Main]` bounces the GG3 leaver (iid 1) to hand — an effect leave.
static GG3_BOUNCER: CardDef = CardDef {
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
                        iid: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("GG3BNC", &[Color::Yellow])
};

#[test]
fn gg3_would_leave_self_runs_ops_and_does_not_prevent() {
    let reg = Registry::new(vec![&GG3_LEAVER, &GG3_BOUNCER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG3LV"])); // the leaver
    g.players[0].battle.push(on_field(2, &["GG3BNC"])); // the bouncer
    g.players[0].deck = vec!["GG3LV".into(); 3];
    let before_deck = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // It LEFT (bounced to hand — not prevented) AND its `WouldLeaveSelf` drew 1.
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the leaver still left (not prevented)"
    );
    assert_eq!(
        c.players[0].deck.len(),
        before_deck - 1,
        "WouldLeaveSelf ran its Ops (drew 1)"
    );
}

// ════════════════════════════════════ GG4 ════════════════════════════════════
// `Op::PlaceHandCardOnSecurityTopFacedown` — a hand card → TOP of own security, face down.

static GG4_ACTOR: CardDef = CardDef {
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
                        bottom: false,
                        face_up: false,
                    },
                ]))
            },
        },
    )],
    ..tamer("GG4ACT", &[Color::Yellow])
};
static GG4_CARD: CardDef = dgm("GG4CARD", &[Color::Yellow], 3, 2000);

#[test]
fn gg4_places_hand_card_on_security_top_facedown() {
    let reg = Registry::new(vec![&GG4_ACTOR, &GG4_CARD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG4ACT"]));
    g.players[0].hand = vec!["GG4CARD".into()];
    let sec_before = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        sec_before + 1,
        "the hand card entered security"
    );
    assert!(
        !c.players[0].hand.iter().any(|x| x == "GG4CARD"),
        "the card left the hand"
    );
    // Top of security = Vec tail; placed FACE DOWN.
    let top = c.players[0].security.last().expect("a security card");
    assert_eq!(
        top.card,
        "GG4CARD".to_string(),
        "placed on TOP of the security stack"
    );
    assert!(!top.faceup, "placed FACE DOWN");
}

// ════════════════════════════════════ GG5 ════════════════════════════════════
// `Op::TrashBreedingDigimon` — trash a breeding-area Digimon's whole stack (＜Overflow＞-honoured).

static GG5_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashBreedingDigimon {
                        iid: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("GG5ACT", &[Color::Purple])
};
static GG5_BREED: CardDef = dgm("GG5BR", &[Color::Purple], 3, 3000);
static GG5_UNDER: CardDef = dgm("GG5UND", &[Color::Purple], 2, 0);

#[test]
fn gg5_trashes_breeding_digimon_whole_stack() {
    let reg = Registry::new(vec![&GG5_ACTOR, &GG5_BREED, &GG5_UNDER]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(in_breeding(1, &["GG5UND", "GG5BR"])); // a 2-card breeding stack
    g.players[0].battle.push(on_field(2, &["GG5ACT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].breeding.iter().any(|i| i.iid == 1),
        "the breeding Digimon was trashed"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"GG5BR".to_string()),
        "the top reached the trash"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"GG5UND".to_string()),
        "the under-card reached the trash too"
    );
}

#[test]
fn gg5_battle_iid_is_a_noop() {
    // A battle-area iid passed to `TrashBreedingDigimon` is a no-op (use `Op::Delete` for battle).
    let reg = Registry::new(vec![&GG5_ACTOR, &GG5_BREED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG5BR"])); // a BATTLE Digimon at iid 1
    g.players[0].battle.push(on_field(2, &["GG5ACT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert!(
        e.committed().players[0].battle.iter().any(|i| i.iid == 1),
        "a battle iid is NOT trashed by the breeding-only op"
    );
}

// ════════════════════════════════════ GG6 ════════════════════════════════════
// `Op::ReturnTopOfStackToHand` — peel the active top to hand, the Digimon de-forms and SURVIVES.

static GG6_ACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnTopOfStackToHand {
                        iid: _ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("GG6ACT", &[Color::Green])
};
static GG6_TOP: CardDef = dgm("GG6TOP", &[Color::Green], 6, 12000);
static GG6_UNDER: CardDef = dgm("GG6UND", &[Color::Green], 5, 8000);

#[test]
fn gg6_returns_top_to_hand_and_deforms() {
    let reg = Registry::new(vec![&GG6_ACTOR, &GG6_TOP, &GG6_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG6UND", "GG6TOP"])); // 2-card stack
    g.players[0].battle.push(on_field(2, &["GG6ACT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host de-formed, survives");
    assert_eq!(
        host.stack(),
        vec!["GG6UND".to_string()],
        "the top left, under-card became the new top"
    );
    assert!(
        c.players[0].hand.iter().any(|x| x == "GG6TOP"),
        "the top card went to the hand"
    );
}

#[test]
fn gg6_single_card_stack_is_a_noop() {
    // < 2 cards → the de-form has no card to keep → no-op (the card stays put).
    let reg = Registry::new(vec![&GG6_ACTOR, &GG6_TOP]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["GG6TOP"])); // 1-card stack
    g.players[0].battle.push(on_field(2, &["GG6ACT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1),
        "1-card stack: no de-form (still on field)"
    );
    assert!(
        !c.players[0].hand.iter().any(|x| x == "GG6TOP"),
        "nothing went to the hand"
    );
}

// ════════════════════════════════════ GG7 ════════════════════════════════════
// The attack target can't be switched. retired the per-attack `Op::SetAttackNoSwitch`
// this block was written against; the BT13-029 shape it stands for — a `[When Attacking]` trigger
// that locks the target FOR THE TURN — now grants `Restriction::AttackTargetChange` instead. The
// §12-1-1 assertion below is unchanged, because the behaviour it pins never was per-attack.

// An attacker whose `[When Attacking]` locks its own attack target for the turn.
static GG7_ATTACKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::cards::common::attack_target_lock_for(
                        me.clone(),
                        crate::DurationData::ThisTurn,
                    ),
                ]))
            },
        },
    )],
    ..dgm("GG7ATK", &[Color::Blue], 5, 7000)
};
// A defender carrying ＜Blocker＞ (would normally switch the attack to itself).
static GG7_BLOCKER: CardDef = CardDef {
    properties: &[Property::Blocker],
    ..dgm("GG7BLK", &[Color::Red], 4, 6000)
};

#[test]
fn gg7_attack_target_lock_suppresses_block_target_switch() {
    let reg = Registry::new(vec![&GG7_ATTACKER, &GG7_BLOCKER]);
    let mut g = main_game();
    g.turn = 0;
    g.players[0].battle.push(on_field(1, &["GG7ATK"])); // p0 attacker
    g.players[1].battle.push(on_field(2, &["GG7BLK"])); // p1 has a ＜Blocker＞ unsuspended
    let mut e = Engine::new(g, &reg);
    // Attack the PLAYER; the [When Attacking] locks the target, so the ＜Blocker＞ can't redirect it.
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)), // try to block (won't be offered)
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The blocker was never redirected onto (the attack hit the player → a security check / win).
    assert!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .is_some_and(|i| !i.suspended),
        "the ＜Blocker＞ never suspended (the block was barred by the attack-target lock)"
    );
}

// ════════════════════════════════════ GG8 ════════════════════════════════════
// `Op::SetOpponentCost10PlusCantAttackPlayers` — a RETROACTIVE bar re-evaluated at attack-legality.

// A high-cost (≥10) attacker and a low-cost (<10) one for the bar to discriminate.
static GG8_HIGH: CardDef = CardDef {
    play_cost: CardNumber::new(12), // ≥ 10
    ..dgm("GG8HIGH", &[Color::Black], 6, 12000)
};
static GG8_LOW: CardDef = dgm("GG8LOW", &[Color::Black], 5, 9000); // play_cost = level = 5 (< 10)

// The single legality probe shared by the assertions: can `attacker` (on p1's turn) hit the PLAYER?
// Driven through `legal_actions` (the api-faithful path), which folds `attack_legal`.
fn p1_can_attack_player(reg: &Registry, g: &Game, attacker: Iid) -> bool {
    crate::legal_actions(g, reg)
        .expect("board query settles")
        .iter()
        .any(|a| {
            matches!(
                a,
                Action::Attack {
                    attacker: at,
                    target: crate::AttackTargetData::Player,
                } if *at == attacker
            )
        })
}

#[test]
fn gg8_retroactive_bar_blocks_cost10plus_and_re_evaluates() {
    let reg = Registry::new(vec![&GG8_HIGH, &GG8_LOW]);
    let mut g = main_game();
    g.turn = 1; // p1's turn — p1's Digimon attack
    g.memory = -3; // §16-16: memory on p1's side so the turn isn't ending (attacks are legal)
    g.players[1].battle.push(on_field(10, &["GG8HIGH"])); // cost 12 ≥ 10
    g.players[1].battle.push(on_field(11, &["GG8LOW"])); // cost 5 < 10
    g.players[0].security = vec!["GG8LOW".into()]; // a target to make a player attack legal/meaningful
    // No bar yet: both can attack the player.
    assert!(
        p1_can_attack_player(&reg, &g, 10),
        "no bar → cost-12 can attack the player"
    );
    assert!(
        p1_can_attack_player(&reg, &g, 11),
        "no bar → cost-5 can attack the player"
    );
    // Set the bar on p1, live through this turn.
    g.opp_cost10plus_cant_attack_players = Some((1, g.turn_count));
    assert!(
        !p1_can_attack_player(&reg, &g, 10),
        "GG8: cost-12 barred from attacking the player"
    );
    assert!(
        p1_can_attack_player(&reg, &g, 11),
        "GG8: cost-5 (<10) is unaffected"
    );
    // RETROACTIVE re-evaluation (Q2312): the LOW Digimon's top is swapped to a cost-12 card → now barred.
    *g.players[1].battle[1].stack_mut() = vec!["GG8HIGH".into()];
    assert!(
        !p1_can_attack_player(&reg, &g, 11),
        "GG8 (Q2312): a Digimon that became cost-12 is barred retroactively"
    );
    // Expired bar (past `until`): the cost-12 attacker is free again.
    g.opp_cost10plus_cant_attack_players = Some((1, g.turn_count.saturating_sub(1)));
    assert!(
        p1_can_attack_player(&reg, &g, 10),
        "GG8: a bar past its turn-count no longer binds"
    );
}

/// "play cost 10 or more" reads the play cost the Digimon HAS, not the one its top card
/// prints. `BuffKind::PlayCost` is what `Op::ModifyPlayCost` writes — the op behind EX10-033
/// Pyramidimon ("reduce the play cost by 2 … for each card trashed") and the same
/// `Modifier::PlayCost` BT16-060 Tankdramon's persistent grant produces. A printed-12 Digimon
/// reduced by 6 is a 6-cost Digimon (Q2647's subject is "that Digimon's play cost"), so the bar
/// stops binding it.
///
/// The OTHER axis stays out (rules-research ㊴, Q1785/Q752): a reduction paid at play time
/// ("支払う登場コスト -X") rides `play_cost_mods` / `Replace::ReducePlayCost` and never becomes a
/// `Modifier::PlayCost`, so nothing here can see it — which is why the first assertion below (a
/// plain printed-12 Digimon, however it was paid for, is barred) still holds.
///
/// Revert proof: put the printed read back in `Reader::attack_legal` (`sim/attack.rs`) —
///   `&& self.top_def(attacker).and_then(|d| d.play_cost).is_some_and(|c| c >= 10)`
/// in place of
///   `&& crate::state::effective_play_cost(self.game, self.registry, attacker) >= 10`
/// — and the second assertion goes red.
#[test]
fn gg8_bar_reads_the_play_cost_the_digimon_has_now() {
    let reg = Registry::new(vec![&GG8_HIGH, &GG8_LOW]);
    let mut g = main_game();
    g.turn = 1;
    g.memory = -3; // §16-16: memory on p1's side, so the turn isn't ending
    g.players[1].battle.push(on_field(10, &["GG8HIGH"])); // printed play cost 12
    g.players[0].security = vec!["GG8LOW".into()];
    g.opp_cost10plus_cant_attack_players = Some((1, g.turn_count));
    assert!(
        !p1_can_attack_player(&reg, &g, 10),
        "printed 12, nothing changed it → barred"
    );
    g.players[1].battle[0].buffs_mut().push(Buff::rule(
        BuffKind::PlayCost(-6),
        crate::DurationData::ThisTurn,
    ));
    assert_eq!(
        crate::effective_play_cost(&g, &reg, 10),
        6,
        "the board says its play cost is 6"
    );
    assert!(
        p1_can_attack_player(&reg, &g, 10),
        "reduced to 6, the 10-or-more bar no longer binds it"
    );
}
