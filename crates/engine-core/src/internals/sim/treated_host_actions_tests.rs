//! "a Digimon" is not "a Digimon card" (ADR-0010, ruling ㊵).
//!
//! Five engine gates used to ask a FIELD card for its printed card type where the official
//! wording says only "Digimon". Ver.4.2 splits the two questions explicitly — §8-3-2-1 "or that
//! card is not a **Digimon**" against §8-3-3-1 "1 **Digimon card**", and §16-28 puts both in one
//! sentence ("a **Digimon** that has no **Tamer cards** in its digivolution cards") — so each of
//! these now asks the §4-3 current-state question instead, and a Tamer an effect treats as a
//! Digimon (BT12-092, `BuffKind::TreatTamerAsDigimon`) qualifies.
//!
//! Each test pins one gate; the printed-type control beside it proves the fixture can see both
//! answers, so a green run is the marker being read, not a blind board.
//!
//! * `burst_pending_trashes_a_top_that_is_treated_as_a_digimon` (§8-3-2-1) — the marker is set on
//!   the board and the pending processed DIRECTLY, so this pins only "is it a Digimon at check
//!   time". How long the treat-as effect itself lasts is a separate state-duration question and
//!   is deliberately kept out of this test.
//! * `burst_pending_leaves_a_plain_tamer_top_alone` — §8-3-2-1's own ＜De-Digivolve＞ example.
//! * `mind_link_accepts_a_host_treated_as_a_digimon` / `mind_link_still_refuses_a_tamer_card_in_the
//!   _digivolution_cards` (§16-28) — the two halves of one sentence, adjudicated apart.
//! * `a_used_option_is_buried_under_a_host_treated_as_a_digimon` (BT9-109 "1 of your Digimon").
//! * `a_security_card_lands_under_a_host_treated_as_a_digimon` (BT25-039 "the played Digimon").
//! * `granted_ascension_fires_for_a_tamer_treated_as_a_digimon` (§16-43 "when this Digimon is
//!   deleted") — the subject is captured LIVE, because the marker leaves with the instance.
//!   Its counterpart for a plain Tamer is `ascension_and_link_provenance_tests::a1_granted_ascension_on_a_tamer_does
//!   _not_fire`, which this must not disturb.

use crate::sim::Sim;
use crate::*;

/// A stand-in for the card-authored label the two named-under-card ops carry. These cases drive
/// the ops directly, with no card behind them.
static NAMED_PICK: PromptRef = PromptRef::new(
    "Choose the specified digivolution card",
    "指定の進化元カードを選ぶ",
    "選擇指定的進化元卡片",
    "选择指定的进化源卡片",
);

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

const fn tamer(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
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

/// The N4 marker (§4-3, BT12-092): this instance is ALSO a Digimon, right now.
fn treat_as_digimon(g: &mut Game, player: Pid, iid: Iid) {
    if let Some(inst) = g.players[player].battle.iter_mut().find(|i| i.iid == iid) {
        inst.buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
    }
}

// ───────────────────────── §8-3-2-1 burst pending (`Sim::process_burst_pending`) ─────────────────────────

static S451_DV: CardDef = dgm("S451-DV", 3, 3000);
static S451_TAMER: CardDef = tamer("S451-TAM");

/// A burst-digivolved stack whose top is a Tamer sitting on a digivolution card, plus the
/// §8-3-2-1 pending entry. `treated` decides whether the N4 marker is live at check time.
fn burst_board(treated: bool) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(Instance::new(
        1,
        vec!["S451-DV".to_string(), "S451-TAM".to_string()],
    ));
    if treated {
        treat_as_digimon(&mut g, 0, 1);
    }
    g.burst_pending = vec![1.into()];
    g
}

/// §8-3-2-1 asks whether that card "is not a **Digimon**" — not "a Digimon card". A Tamer an
/// effect treats as a Digimon IS one, so its top card is trashed.
///
/// Revert-proof: put the printed read back —
/// `.is_some_and(|c| matches!(c.printed_card_type(), CardType::Digimon | CardType::DigiEgg))`
/// in `Sim::process_burst_pending` — and this fails (nothing is trashed).
#[test]
fn burst_pending_trashes_a_top_that_is_treated_as_a_digimon() {
    let reg = Registry::new(vec![&S451_DV, &S451_TAMER]);
    let mut g = burst_board(true);
    let trashed = {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.process_burst_pending(1).expect("burst rule check")
    };
    assert!(trashed, "the treated top counts as a Digimon (§8-3-2-1)");
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["S451-DV".to_string()],
        "the top card left the stack"
    );
    assert_eq!(
        g.players[0].trash,
        vec!["S451-TAM".to_string()],
        "and went to the trash"
    );
}

/// The control and §8-3-2-1's own worked example: a top that is ONLY a Tamer (＜De-Digivolve＞
/// turned it into one) is not trashed.
#[test]
fn burst_pending_leaves_a_plain_tamer_top_alone() {
    let reg = Registry::new(vec![&S451_DV, &S451_TAMER]);
    let mut g = burst_board(false);
    let trashed = {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.process_burst_pending(1).expect("burst rule check")
    };
    assert!(!trashed, "a plain Tamer top is no Digimon");
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["S451-DV".to_string(), "S451-TAM".to_string()],
        "the stack is untouched"
    );
    assert!(g.players[0].trash.is_empty());
}

// ───────────────────────── §16-28 ＜Mind Link＞ host (`Sim::mind_link_host_ok`) ─────────────────────────

/// §16-28's host half is "a **Digimon**" — the current-state question.
///
/// Revert-proof: put `.is_some_and(|c| c.printed_card_type() == CardType::Digimon)` back in
/// `Sim::mind_link_host_ok` and the treated host is refused.
#[test]
fn mind_link_accepts_a_host_treated_as_a_digimon() {
    let reg = Registry::new(vec![&S451_TAMER]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-TAM".to_string()]));
    let plain = {
        let sim = Sim::new(&mut g, &reg, &[]);
        sim.reader().mind_link_host_ok(1, 0)
    };
    assert!(!plain, "a plain Tamer hosts no ＜Mind Link＞");
    treat_as_digimon(&mut g, 0, 1);
    let treated = {
        let sim = Sim::new(&mut g, &reg, &[]);
        sim.reader().mind_link_host_ok(1, 0)
    };
    assert!(treated, "§16-28 says \"a Digimon\", and this one is");
}

/// The OTHER half of the same §16-28 sentence — "no **Tamer cards** in its digivolution cards" —
/// stays the card category: §4-7-7 gives a digivolution card no current state to read.
#[test]
fn mind_link_still_refuses_a_tamer_card_in_the_digivolution_cards() {
    let reg = Registry::new(vec![&S451_TAMER, &S451_DV]);
    let mut g = main_game();
    g.players[0].battle.push(Instance::new(
        1,
        vec!["S451-TAM".to_string(), "S451-DV".to_string()],
    ));
    let ok = {
        let sim = Sim::new(&mut g, &reg, &[]);
        sim.reader().mind_link_host_ok(1, 0)
    };
    assert!(
        !ok,
        "a Digimon top with a Tamer CARD underneath still hosts nothing"
    );
}

// ───────────────────────── BT9-109 "1 of your Digimon" (used Option → under host) ─────────────────────────

static S451_OPTION: CardDef = CardDef {
    card_type: CardType::Option,
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlaceThisOptionUnderDigimon {
                    host: _ctx.game.test_reference(1),
                },
            ]))
        },
    })],
    ..dgm("S451-OPT", 0, 0)
};

fn option_board(treated: bool) -> Game {
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-TAM".to_string()]));
    if treated {
        treat_as_digimon(&mut g, 0, 1);
    }
    g.players[0].hand = vec!["S451-OPT".into()];
    g
}

/// BT9-109 prints "1 of your **Digimon**", so the host is asked as it stands.
///
/// Revert-proof: put `.is_some_and(|c| c.printed_card_type() == CardType::Digimon)` back in
/// `Sim::bury_used_option_under` and the Option falls through to the §9-1-5 trash instead.
#[test]
fn a_used_option_is_buried_under_a_host_treated_as_a_digimon() {
    let reg = Registry::new(vec![&S451_OPTION, &S451_TAMER]);
    let mut e = Engine::new(option_board(true), &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        !c.players[0].trash.iter().any(|x| x == "S451-OPT"),
        "not §9-1-5-trashed — it became a digivolution card"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the host is still standing");
    assert_eq!(
        host.stack(),
        vec!["S451-OPT".to_string(), "S451-TAM".to_string()],
        "the used Option is the host's bottom digivolution card"
    );
}

/// The control: a plain Tamer host is refused and the used Option is trashed instead.
#[test]
fn a_used_option_is_not_buried_under_a_plain_tamer() {
    let reg = Registry::new(vec![&S451_OPTION, &S451_TAMER]);
    let mut e = Engine::new(option_board(false), &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0].trash.iter().any(|x| x == "S451-OPT"),
        "a plain Tamer hosts nothing — §9-1-5 trash"
    );
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(1),
        "nothing was placed under the Tamer"
    );
}

// ───────────────────────── BT25-039 "the played Digimon" (security card → under host) ─────────────────────────

static S451_SEC_PLACER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisSecurityCardUnder {
                        card: ctx
                            .fixture_security_card(0, 0)
                            .expect("prepared Security card"),
                        host: ctx.game.test_reference(5),
                    },
                ]))
            },
        },
    )],
    ..tamer("S451-SPL")
};

static S451_FILL: CardDef = dgm("S451-FILL", 3, 3000);

fn security_board(treated: bool) -> Game {
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-SPL".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(5, vec!["S451-TAM".to_string()]));
    if treated {
        treat_as_digimon(&mut g, 0, 5);
    }
    g.players[0].security = vec![SecCard::down("S451-FILL".into())];
    g
}

/// BT25-039 says "the played **Digimon**'s bottom digivolution card".
///
/// Revert-proof: put `.is_some_and(|c| c.printed_card_type() == CardType::Digimon)` back in
/// `Sim::place_security_card_under` and the security slot stays put.
#[test]
fn a_security_card_lands_under_a_host_treated_as_a_digimon() {
    let reg = Registry::new(vec![&S451_SEC_PLACER, &S451_TAMER, &S451_FILL]);
    let mut e = Engine::new(security_board(true), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].security.is_empty(), "the security slot moved");
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("the host is still standing");
    assert_eq!(
        host.stack(),
        vec!["S451-FILL".to_string(), "S451-TAM".to_string()],
        "the security card is the host's bottom digivolution card"
    );
}

/// The control: a plain Tamer host is refused and the security card stays put.
#[test]
fn a_security_card_stays_put_over_a_plain_tamer() {
    let reg = Registry::new(vec![&S451_SEC_PLACER, &S451_TAMER, &S451_FILL]);
    let mut e = Engine::new(security_board(false), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.players[0].security.len(), 1, "the slot stays");
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .map(|i| i.stack().len()),
        Some(1),
        "nothing placed under the Tamer"
    );
}

// ───────────────────────── §16-43 ＜Ascension＞ subject (deletion choke) ─────────────────────────

/// p0 Tamer whose `[Main]` grants iid 10 ＜Ascension＞ and then deletes it.
static S451_GRANT_DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantKeyword {
                        targets: vec![ctx.game.test_reference(10)],
                        keyword: Kw::Ascension,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..tamer("S451-GDL")
};

/// §16-43 "when this **Digimon** is deleted" — not "this Digimon card". A Tamer treated as a
/// Digimon carrying a granted ＜Ascension＞ IS offered the ascend. The subject is captured while
/// the instance is still standing, because the marker leaves the board with it.
///
/// Revert-proof: replace `let top_is_digimon = was_field_digimon;` in
/// `Sim::enqueue_deletion_triggers` with the printed read of the trashed top card —
/// `self.registry.get(&top).is_some_and(|d| matches!(d.card_type, CardType::Digimon | CardType::DigiEgg))`
/// — and no ascend is offered.
#[test]
fn granted_ascension_fires_for_a_tamer_treated_as_a_digimon() {
    let reg = Registry::new(vec![&S451_GRANT_DELETER, &S451_TAMER]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-GDL".to_string()]));
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["S451-TAM".to_string()]));
    treat_as_digimon(&mut g, 1, 10);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "the treated Tamer is a Digimon, so ＜Ascension＞ offers the placement"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].security.last().map(|s| s.card.as_str()),
        Some("S451-TAM"),
        "it ascended to its owner's security top"
    );
    assert!(c.players[1].trash.is_empty(), "and left the trash");
}

// ───────────────────────── ADR-0011: two identities are additive, not exclusive ─────────────────────────
//
// A host that is a Tamer AND a Digimon at once satisfies BOTH "placed under a Tamer" (§4-4-2 /
// Q2217) and "placed into a Digimon's digivolution cards" (§15-5-3 / §15-8-3) with ONE physical
// placement — Q2229 shows the official model for simultaneous identities is additive, and Q2227
// confirms this host's under-cards behave as digivolution cards (a plain Tamer's do not, Q4996).
// The two watchers below are separate instances so each trigger's arrival is independently
// countable: `T451-WT` draws on `PlacedUnderTamer`, `T451-WD` draws on `AnyUnderPlaced`.

/// A p0 Tamer whose `[Main]` places iid 9 (a field Digimon) under host iid 1.
static S451_PLACER_UNDER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceUnderAsDigivolution {
                        source: ctx.game.test_reference(9),
                        host: ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("S451-PU")
};

/// The host's OWN `When::PlacedUnderTamer` self-trigger — the Tamer-side arrival.
static S451_HOST_TAMER_SIDE: CardDef = CardDef {
    effects: &[Effect::new(
        When::PlacedUnderTamer,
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
    ..tamer("S451-HT")
};

/// The host's OWN `When::WhenUnderPlaced` self-trigger — the digivolution-side arrival.
static S451_HOST_DIGIMON_SIDE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenUnderPlaced,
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
    ..dgm("S451-HD", 4, 4000)
};

/// A host carrying BOTH self-triggers on one card, so one placement can be observed twice.
static S451_HOST_BOTH: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::PlacedUnderTamer,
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
            When::WhenUnderPlaced,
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
    ..tamer("S451-HB")
};

/// The card that gets placed under the host (its own top is what lands there).
static S451_SOURCE: CardDef = dgm("S451-SRC", 3, 3000);

/// p0: the placer (iid 1 is the HOST, iid 2 the placer, iid 9 the source).
fn dual_board(host_card: &'static str, treated: bool) -> Game {
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec![host_card.to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["S451-PU".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(9, vec!["S451-SRC".to_string()]));
    if treated {
        treat_as_digimon(&mut g, 0, 1);
    }
    g.players[0].deck = vec!["S451-SRC".into(); 6];
    g
}

/// Drive the `[Main]` to completion, answering the §15-4-3 picker with "ask each, accept".
fn drive_all(e: &mut Engine, mut r: StepResult) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            Some(_) => e.answer_choice(Answer::Bool(true)),
            None => break,
        };
    }
    r
}

/// ADR-0011: one placement under a host that is a Tamer AND a Digimon fires BOTH triggers.
///
/// Revert-proof: put the exclusive shape back in `Sim::emit_under_placed_for_host` —
/// `if host_is_tamer { … } else if host_is_digimon { … }` in place of the two independent
/// `if`s — and this fails (only one draw arrives).
#[test]
fn one_placement_under_a_host_that_is_both_fires_both_triggers() {
    let reg = Registry::new(vec![&S451_PLACER_UNDER, &S451_HOST_BOTH, &S451_SOURCE]);
    let g = dual_board("S451-HB", true);
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        before - c.players[0].deck.len(),
        2,
        "both the under-Tamer and the digivolution-side triggers fired"
    );
    // One physical move: the source's top is the host's ONLY digivolution card (ADR-0011 red
    // line 2 — plural classification is not plural operation).
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host stands");
    assert_eq!(
        host.stack(),
        vec!["S451-SRC".to_string(), "S451-HB".to_string()],
        "the card was placed exactly once"
    );
}

/// Control: a PLAIN Tamer host fires only the under-Tamer side.
#[test]
fn a_plain_tamer_host_fires_only_the_tamer_side() {
    let reg = Registry::new(vec![&S451_PLACER_UNDER, &S451_HOST_BOTH, &S451_SOURCE]);
    let g = dual_board("S451-HB", false);
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        1,
        "no digivolution-side trigger for a card that is only a Tamer (Q4996)"
    );
}

/// Control: a PLAIN Digimon host fires only the digivolution side.
#[test]
fn a_plain_digimon_host_fires_only_the_digivolution_side() {
    static HOST_BOTH_DGM: CardDef = CardDef {
        effects: S451_HOST_BOTH.effects,
        ..dgm("S451-HBD", 4, 4000)
    };
    let reg = Registry::new(vec![&S451_PLACER_UNDER, &HOST_BOTH_DGM, &S451_SOURCE]);
    let g = dual_board("S451-HBD", false);
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        1,
        "a Digimon host has no under-Tamer side"
    );
}

/// The single-side fixtures prove each trigger is reachable on its own, so the double count
/// above is two DIFFERENT arrivals rather than one box firing twice.
#[test]
fn each_side_is_separately_reachable_on_a_host_that_is_both() {
    for (card, def) in [
        ("S451-HT", &S451_HOST_TAMER_SIDE),
        ("S451-HD", &S451_HOST_DIGIMON_SIDE),
    ] {
        let reg = Registry::new(vec![&S451_PLACER_UNDER, def, &S451_SOURCE]);
        // `S451-HD` is a printed Digimon, so the marker is a no-op on it; `S451-HT` is a Tamer
        // that the marker makes a Digimon too. Either way exactly ONE of the two boxes exists.
        let g = dual_board(card, true);
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive_all(&mut e, r), StepResult::Idle);
        assert_eq!(
            before - e.committed().players[0].deck.len(),
            1,
            "{card}: its one box fired once"
        );
    }
}

/// #38's host gate (BT9-109) reaches the same choke: burying a used Option under a host that is
/// a Tamer AND a Digimon fires the under-Tamer side too, not only the digivolution side.
///
/// Revert-proof: same `else if` reinstatement in `Sim::emit_under_placed_for_host`.
#[test]
fn burying_an_option_under_a_host_that_is_both_fires_the_tamer_side_too() {
    let reg = Registry::new(vec![&S451_OPTION, &S451_HOST_BOTH, &S451_SOURCE]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-HB".to_string()]));
    treat_as_digimon(&mut g, 0, 1);
    g.players[0].hand = vec!["S451-OPT".into()];
    g.players[0].deck = vec!["S451-SRC".into(); 6];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        2,
        "both sides saw the one placement"
    );
}

/// #29's host gate (BT25-039) reaches the same choke.
///
/// Revert-proof: same `else if` reinstatement in `Sim::emit_under_placed_for_host`.
#[test]
fn a_security_card_under_a_host_that_is_both_fires_the_tamer_side_too() {
    let reg = Registry::new(vec![&S451_SEC_PLACER, &S451_HOST_BOTH, &S451_FILL]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-SPL".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(5, vec!["S451-HB".to_string()]));
    treat_as_digimon(&mut g, 0, 5);
    g.players[0].security = vec![SecCard::down("S451-FILL".into())];
    g.players[0].deck = vec!["S451-FILL".into(); 6];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        2,
        "both sides saw the one placement"
    );
}

// ───────────────────────── r1 triage M1: "was a TAMER card placed" is derived, not passed ─────────────────────────
//
// Every Tamer-only placement site used to hand the choke a literal `false` for the N3
// "a Tamer card was placed" flag — dead weight while only the under-Tamer side fired. ADR-0011
// made those sites reach the digivolution side too, where the flag decides whether BT17-090's
// `When::TamerUnderPlaced` (and BT17-003/006's host-keyed read of `Event::UnderPlaced.tamer`)
// sees the placement. The choke now derives it from `placed`, so no caller can get it wrong.

/// A p0 Tamer whose `[Main]` places the OWNER's trash card 0 under host iid 1.
static S451_TRASH_TO_TAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceTrashCardUnderTamer {
                        player: ctx.controller,
                        trash_index: 0,
                        tamer: ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..tamer("S451-T2T")
};

/// A SEPARATE board observer: BT17-090's shape — "when effects place a Tamer card under one of
/// your Digimon". Fires only when the placed card is a Tamer.
static S451_TAMER_UNDER_WATCHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::TamerUnderPlaced,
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
    ..dgm("S451-TUW", 4, 4000)
};

/// A plain Tamer card, used as the card that gets placed.
static S451_PLACED_TAMER: CardDef = tamer("S451-PT");

/// M1: a Tamer card placed under a host that is a Tamer AND a Digimon must reach the
/// "a Tamer card was placed in the digivolution cards" observer.
///
/// Revert-proof: put the dead parameter back — restore
/// `placed_is_tamer: bool,` on `Sim::emit_under_placed_for_host` (dropping the derivation) and
/// pass `false` at `place_trash_card_under_tamer` — and this fails (the watcher never draws).
#[test]
fn a_tamer_card_placed_under_a_host_that_is_both_reaches_the_tamer_under_observer() {
    let reg = Registry::new(vec![
        &S451_TRASH_TO_TAMER,
        &S451_HOST_BOTH,
        &S451_PLACED_TAMER,
        &S451_TAMER_UNDER_WATCHER,
    ]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-HB".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["S451-T2T".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(3, vec!["S451-TUW".to_string()]));
    treat_as_digimon(&mut g, 0, 1);
    g.players[0].trash = vec!["S451-PT".into()];
    g.players[0].deck = vec!["S451-PT".into(); 8];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    let c = e.committed();
    // 3 draws: the host's own two sides (PlacedUnderTamer + WhenUnderPlaced) and the separate
    // TamerUnderPlaced observer — the last one is what the hard-coded `false` used to suppress.
    assert_eq!(
        before - c.players[0].deck.len(),
        3,
        "the Tamer-under observer saw the placement"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host stands");
    assert_eq!(
        host.stack(),
        vec!["S451-PT".to_string(), "S451-HB".to_string()],
        "placed exactly once"
    );
}

/// The same flag on the path that was ALREADY wrong before ADR-0011: a plain DIGIMON host taking
/// a moved digivolution card (`move_named_digivolution_card_to_host_bottom`) also passed `false`.
///
/// Revert-proof: same restoration of the `placed_is_tamer` parameter (passing `false` at
/// `move_named_digivolution_card_to_host_bottom`) — and this fails.
#[test]
fn a_tamer_card_moved_between_hosts_reaches_the_tamer_under_observer() {
    static MOVER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveNamedDigivolutionCardToHostBottom {
                            from_host: ctx.game.test_reference(1),
                            name: "S451-PT".to_string(),
                            to_host: ctx.game.test_reference(4),
                            pick: NAMED_PICK.clone(),
                        },
                    ]))
                },
            },
        )],
        ..tamer("S451-MV")
    };
    let reg = Registry::new(vec![
        &MOVER,
        &S451_SOURCE,
        &S451_PLACED_TAMER,
        &S451_TAMER_UNDER_WATCHER,
    ]);
    let mut g = main_game();
    // iid 1 donates its Tamer digivolution card; iid 4 is a plain Digimon host.
    g.players[0].battle.push(Instance::new(
        1,
        vec!["S451-PT".to_string(), "S451-SRC".to_string()],
    ));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["S451-MV".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(3, vec!["S451-TUW".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(4, vec!["S451-SRC".to_string()]));
    g.players[0].deck = vec!["S451-PT".into(); 8];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        1,
        "a Tamer card reached a Digimon's digivolution cards — the observer fires"
    );
}

/// S1: `Op::PlaceUnderTamerStackCardUnderDigimon` was the one `UnderPile::Stack` placement that
/// bypassed both the choke and the zone entry. Routed now, so a host that is both fires both.
///
/// Revert-proof: swap `self.emit_under_placed_for_host(...)` back to
/// `self.emit_under_placed_typed(dest_host, controller, false, vec![moved], false, generation)`
/// in `ops.rs`'s `Op::PlaceUnderTamerStackCardUnderDigimon` arm — and this fails.
#[test]
fn moving_a_card_from_under_a_tamer_to_a_host_that_is_both_fires_both_sides() {
    static MOVER2: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(1),
                                0,
                            ),
                            dest_host: ctx.game.test_reference(4),
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..tamer("S451-MV2")
    };
    let reg = Registry::new(vec![&MOVER2, &S451_SOURCE, &S451_HOST_BOTH, &S451_TAMER]);
    let mut g = main_game();
    // iid 1: a plain Tamer with one stored card; iid 4: the host that is BOTH.
    g.players[0].battle.push(Instance::new(
        1,
        vec!["S451-SRC".to_string(), "S451-TAM".to_string()],
    ));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["S451-MV2".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(4, vec!["S451-HB".to_string()]));
    treat_as_digimon(&mut g, 0, 4);
    g.players[0].deck = vec!["S451-SRC".into(); 8];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(
        before - e.committed().players[0].deck.len(),
        2,
        "both under-add sides saw the move"
    );
}

// ───────────────────────── r1 triage S3: a host that is NEITHER still announces the placement ─────────────────────────
//
// ADR-0011 replaced an exclusive `else` with two independent questions. A host that answers NO to
// both — not a Tamer, not a §4-3-1 field Digimon — must keep the digivolution-side event it had
// before ADR-0011: the ruling widened who ALSO hears a placement, it never licensed dropping one.
//
// That host is reachable: ＜CS-cycle＞ (`Op::PlaceOwnTopStackAsBottomDigivolution`) moves the active
// top to the bottom, so a stack of [Option, Digimon] surfaces the OPTION as the new top — and the
// placement event is emitted before §17-1-3-2-2 sweeps that Option off the field. This is the board
// `surfaced_option_cleanup_tests::every_top_removal_path_that_surfaces_an_option_ends_the_same_way` walks; here the
// question is not what happens to the Option but whether the placement was announced at all.

/// A plain Option card — no effects, so it contributes nothing but its card type.
static S451_PLAIN_OPTION: CardDef = CardDef {
    number: "S451-POP",
    name: "S451-POP",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

/// p0 Digimon whose `[Main]` ＜CS-cycle＞s iid 10.
static S451_CYCLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceOwnTopStackAsBottomDigivolution {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..dgm("S451-CYC", 4, 4000)
};

/// A SEPARATE board observer (BT21-080/090's shape): "when effects place digivolution cards under
/// any of your Digimon". `enqueue_under_placed_observers` puts no card-type gate on the host, so
/// this fires exactly when the digivolution-side event was emitted at all — the canary for the
/// branch under test, and it survives the §17 sweep that removes the host.
static S451_ANY_UNDER_WATCHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyUnderPlaced,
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
    ..dgm("S451-AUW", 4, 4000)
};

/// S3: the ＜CS-cycle＞ surfaces an Option top, so the host is neither a Tamer nor a field Digimon
/// — and the digivolution-side event still fires.
///
/// Revert-proof: drop the `|| !host_is_tamer` from `Sim::emit_under_placed_for_host`'s tail —
/// `if host_is_digimon {` in place of `if host_is_digimon || !host_is_tamer {` — and this fails
/// (the observer never draws). Nothing else in the suite notices, which is why this test exists.
#[test]
fn a_host_that_is_neither_tamer_nor_digimon_still_announces_the_placement() {
    let reg = Registry::new(vec![
        &S451_CYCLER,
        &S451_ANY_UNDER_WATCHER,
        &S451_PLAIN_OPTION,
        &S451_SOURCE,
    ]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S451-CYC".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(3, vec!["S451-AUW".to_string()]));
    // [Option, Digimon]: the cycle sends the Digimon top to the bottom and surfaces the Option.
    g.players[0].battle.push(Instance::new(
        10,
        vec!["S451-POP".to_string(), "S451-SRC".to_string()],
    ));
    g.players[0].deck = vec!["S451-SRC".into(); 8];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    let c = e.committed();
    // The host really was an Option top when the event was emitted: §17-1-3-2-2 then swept it.
    // (Without this the test could pass for the wrong reason — a host that stayed a Digimon.)
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 10),
        "the surfaced Option could not stand alone (§17-1-3-2-2)"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "S451-POP"),
        "the Option itself reached the trash"
    );
    assert_eq!(
        before - c.players[0].deck.len(),
        1,
        "the digivolution-side event was still announced for a host that is neither"
    );
}

// ───────────────────────── ADR-0013: an inherited effect is ALWAYS a Digimon's effect ─────────────────────────
//
// §15-3-2 verbatim: "An inherited effect gained by a Digimon is considered an effect activated by
// a Digimon REGARDLESS of the digivolution card's card category. Therefore, the effect type for
// these effects is considered to be Digimon effects."
//
// The engine used to classify an inherited box by the DIGIVOLUTION CARD's printed type, so a
// Digi-Egg lying in the stack put out a "Digi-Egg effect" that the 42 printed copies of "isn't
// affected by your opponent's Digimon effects" could not stop.
//
// Q6088 fixes HOW the immunity acts: the target is still selectable, the effect simply does not
// apply (the official example is a −3000 DP). So the assertion below is not "no buff landed" — it
// is "the buff landed AND reads dormant", which is the only shape that distinguishes a §15-15-5
// immunity from a target filter.

/// The protected target: BT13-077 Craniamon's shape — "[All Turns] this Digimon isn't affected by
/// your opponent's Digimon effects", as a static self-grant.
static S451_PROTECTED: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..dgm("S451-PRO", 6, 5000)
};

/// A DIGI-EGG carrying an `[Inherited][Main]`: "−2000 DP to the opponent's Digimon iid 10".
static S451_EGG_INHERITED: CardDef = CardDef {
    number: "S451-EGG",
    name: "S451-EGG",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(10),
                        delta: -2000,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same inherited box printed on an ordinary DIGIMON digivolution card — the control that
/// always worked, so a green result on the Digi-Egg is the rule and not a broken fixture.
static S451_DGM_INHERITED: CardDef = CardDef {
    effects: S451_EGG_INHERITED.effects,
    ..dgm("S451-DGI", 3, 3000)
};

/// The host whose stack the inherited card sits under.
static S451_INH_HOST: CardDef = dgm("S451-IHH", 4, 4000);

fn inherited_board(under: &'static str) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(Instance::new(
        1,
        vec![under.to_string(), "S451-IHH".to_string()],
    ));
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["S451-PRO".to_string()]));
    g
}

/// ADR-0013: a DIGI-EGG's inherited effect is a DIGIMON effect, so "isn't affected by your
/// opponent's Digimon effects" stops it.
///
/// Revert-proof: delete the `if self.inherited { return EffectTypeSet::of(EffectType::Digimon); }`
/// early return from `EffectSource::card_types` — and this fails (the DP drops to 3000, because
/// the source is classified `{DigiEgg}` and no clause of the immunity catches it).
#[test]
fn a_digi_eggs_inherited_effect_is_barred_by_digimon_effect_immunity() {
    let reg = Registry::new(vec![&S451_EGG_INHERITED, &S451_INH_HOST, &S451_PROTECTED]);
    let mut e = Engine::new(inherited_board("S451-EGG"), &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    let c = e.committed();
    // Q6088: the target was SELECTABLE and the modifier really landed …
    assert!(
        !c.players[1].battle[0].buffs.is_empty(),
        "the −2000 landed (Q6088: an immune target is still chosen, not filtered out)"
    );
    // … it simply does not apply while the immunity stands.
    assert_eq!(
        crate::effective_dp(c, &reg, 10),
        5000,
        "a Digi-Egg's INHERITED effect is a Digimon effect (§15-3-2), so the protection holds"
    );
}

/// The control: the identical inherited box on an ordinary Digimon digivolution card is barred
/// too — and always was. If this ever goes red the fixture is broken, not the rule.
#[test]
fn a_digimon_cards_inherited_effect_is_barred_the_same_way() {
    let reg = Registry::new(vec![&S451_DGM_INHERITED, &S451_INH_HOST, &S451_PROTECTED]);
    let mut e = Engine::new(inherited_board("S451-DGI"), &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 5000);
}

/// ADR-0013 red line 2: making the effect TYPE unconditionally Digimon must NOT rewrite WHICH
/// CARD the effect came from — §15-3-4 keeps "this card" pointing at the digivolution card, which
/// is what ＜Fortitude＞/＜Ascension＞ act on (they replay/ascend THAT card, not the host).
///
/// This one PINS an invariant rather than a line: no single revert of the ADR-0014 change turns
/// it red, because `card_types` takes `&self` and cannot rewrite the field. What it catches is
/// the merge red line 2 bans — one field carrying both "which card" and "which effect type" —
/// which would make `inherited_from` name the host instead of the Digi-Egg.
#[test]
fn the_inherited_effects_source_card_is_still_the_digivolution_card() {
    let reg = Registry::new(vec![&S451_EGG_INHERITED, &S451_INH_HOST, &S451_PROTECTED]);
    let mut e = Engine::new(inherited_board("S451-EGG"), &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drive_all(&mut e, r), StepResult::Idle);
    let named: Vec<String> = e
        .events()
        .iter()
        .filter_map(|l| match l {
            ClientEvent::EffectActivated { inherited_from, .. } => {
                inherited_from.as_ref().and_then(|c| c.card.clone())
            }
            _ => None,
        })
        .collect();
    assert!(
        named.iter().any(|n| n == "S451-EGG"),
        "the effect is still attributed to the digivolution card itself, got {named:?}"
    );
}

// ───────────────────────── ADR-0014: a Digi-Egg ON THE FIELD is a Digimon, so its own box is a Digimon effect ─────────────────────────
//
// §15-2 defines THREE effect types and no more — §15-2-1-1 verbatim: "Digimon effect (Digimon
// card / Digimon / Security Digimon), Tamer effect (Tamer card / Tamer), Option card effect
// (Option card)". The middle column of the first row is the rules IDENTITY, not the card
// category, and §4-2-1 puts a Digi-Egg card on the field squarely in it ("Digi-Egg/Digimon cards
// on the field are treated as Digimon").
//
// BT22-007 Mother Eater is the one card in the pool that reaches this: a Digi-Egg with
// `[On Play] Delete 1 of your opponent's Digimon`, whose own `{Breeding}` box plays 3 of them out
// of its digivolution cards into the BATTLE area (Q4862: that is a play, so `[On Play]` fires).
// Classifying by the printed category typed those deletes as a "Digi-Egg effect" — a type the
// rules do not have — and every "isn't affected by your opponent's Digimon effects" printing
// missed them.

/// BT13-077 Craniamon's shape (`[All Turns]` "isn't affected by your opponent's Digimon effects")
/// on an opponent Digimon that the Mother Eater deletes are aimed at.
static S451_ME_PROTECTED: CardDef = CardDef {
    number: "S451-MEP",
    name: "S451-MEP",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
/// The plain control target beside it — same board, no protection.
static S451_ME_PLAIN: CardDef = CardDef {
    number: "S451-MEO",
    name: "S451-MEO",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// ADR-0014: the `[On Play]` of a Digi-Egg standing in the BATTLE area is a DIGIMON effect
/// (§4-2-1 + §15-2-1-1), so "isn't affected by your opponent's Digimon effects" stops its delete.
///
/// Q6088 pins HOW: the protected Digimon is **still selectable** — the immunity is not a target
/// filter — the effect simply does not apply. Both halves are asserted: the pick offers it, we
/// choose it, and it lives.
///
/// Revert-proof: classify `EffectSource::card_types`'s field branch by the printed category again
/// (`EffectTypeSet::classify(d.card_type, SourceStanding::OnField)` → for the Digi-Egg arm return
/// `EMPTY` instead of Digimon, or drop the `is_field_digimon()` clause) and this fails — the
/// protected Digimon is deleted.
#[test]
fn a_field_digi_eggs_own_on_play_is_barred_by_digimon_effect_immunity() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt22_007::CARD,
        &S451_ME_PROTECTED,
        &S451_ME_PLAIN,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Breeding;
    g.turn_count = 5;
    g.memory = 3;
    g.next_iid = 60;
    // 11 [Mother Eater]s = a top + 10 digivolution cards, which is what the boss loop's second
    // half asks for. The Digi-Egg deck is empty, so only the "play 3" gate is offered.
    g.players[0]
        .breeding
        .push(Instance::new(7, vec!["BT22-007".to_string(); 11]));
    g.players[1]
        .battle
        .push(Instance::new(20, vec!["S451-MEP".to_string()]));
    g.players[1]
        .battle
        .push(Instance::new(21, vec!["S451-MEO".to_string()]));
    let mut offered: Vec<Vec<Iid>> = Vec::new();
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted_with(
        &mut e,
        Action::AdvancePhase,
        &[
            Answer::Bool(true), // the "play 3" gate
            // §15-10: the three of the ten named digivolution cards the player takes.
            Answer::Indices(vec![0, 1, 2]),
            Answer::Number(3), // default order for the three required [On Play] effects
            Answer::Iids(vec![20]), // aim the first delete at the PROTECTED one …
            Answer::Iids(vec![20]), // … and the second, proving it stays selectable
            Answer::Iids(vec![21]), // the third takes the plain one
        ],
        |d| {
            if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                offered.push(options.clone());
            }
        },
    );
    assert!(
        offered.iter().all(|o| o.contains(&20)),
        "Q6088: an immune Digimon is still CHOSEN, not filtered out of the options: {offered:?}"
    );
    let alive: Vec<Iid> = e.committed().players[1]
        .battle
        .iter()
        .map(|i| i.iid)
        .collect();
    assert_eq!(
        alive,
        vec![20],
        "the protected Digimon survived a Digi-Egg's on-field [On Play] (§4-2-1 + §15-2-1-1), \
         while the unprotected one did not"
    );
}

// ───────── (Rule) name aliases in the BREEDING area — `Standing::Loose` is the pivot ─────────
//
// The 2026-04-17 official Rule Changes moved the whole "Also treated as [X]" family out of effect
// text and into `(Rule)` text. The difference IS location: as an effect it lay dormant in the
// breeding area (§3-4-7 — a breeding Digimon's effects are not active); as `(Rule)` it applies
// regardless of where the card is. That is why F item — splitting the family into
// "(Rule)-granted" and "effect-granted" aliases — was withdrawn whole: there is no effect-granted
// class left to fall back on, so EVERY one of these aliases now depends on the breeding answer.
//
// The engine already answers that way, and exactly one line is why: `FieldCard::at_depth_memo`
// hands a breeding iid `Standing::Loose`, which sends every name question back to the printed
// `also_named` / `also_having` read. That branch was written for an unrelated reason (/448:
// a breeding instance carries no live persistents, so its print IS its current state) and neither
// its comment nor `Standing`'s says anything about names — so `state.rs` gives the next reader no
// warning that the alias family is balanced on it. Route a breeding iid through the battle-scoped
// arm instead and `find_instance` answers `None`: every alias, and the printed name with it, stops
// matching in the breeding area, silently and everywhere at once.
//
// Each test asks the SAME question of the same card in breeding and in battle, because "regardless
// of location" is a statement about the two answers being equal — a one-zone assertion could not
// express it.

/// §2-3-4-3 `also_named`, read off a breeding instance: BT8-061 Thundermon, whose entire printed
/// box is "(Rule) Name: Also treated as [Mamemon]" (Q1744).
#[test]
fn a_rule_name_alias_answers_the_same_in_breeding_and_in_battle() {
    let reg = Registry::new(vec![&crate::cards::card_bt8_061::CARD]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["BT8-061".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["BT8-061".to_string()]));

    for (iid, zone) in [(1, "breeding"), (2, "battle")] {
        let card = FieldCard::at(&g, &reg, iid).expect("the field top is readable");
        assert!(
            card.matches_name(&crate::NameRef::test_exact("マメモン")),
            "(Rule) alias [Mamemon] applies in the {zone} area (§2-3-4-3)"
        );
        assert!(
            card.matches_name(&crate::NameRef::test_contains("マメモン")),
            "the contains view sees the alias in the {zone} area too"
        );
        // The control: a zone-blind read would take the printed name down with the alias, so this
        // is what tells a red run "the whole name question broke" from "only aliases broke".
        assert!(
            card.matches_name(&crate::NameRef::test_exact("サンダーボールモン")),
            "the printed name still answers in the {zone} area"
        );
    }
}

/// §2-3-4-4 `also_having` (the "also treated as HAVING [X] in its name" form), read off a breeding
/// instance: BT9-068 Gaiomon, "(Rule) Name: also treated as having [Greymon] in its name".
///
/// The board is built directly rather than played out — what is under test is the name question,
/// not the route by which a Lv.6 reaches the breeding area.
#[test]
fn a_rule_having_alias_answers_the_same_in_breeding_and_in_battle() {
    let reg = Registry::new(vec![&crate::cards::card_bt9_068::CARD]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["BT9-068".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["BT9-068".to_string()]));

    for (iid, zone) in [(1, "breeding"), (2, "battle")] {
        let card = FieldCard::at(&g, &reg, iid).expect("the field top is readable");
        assert!(
            card.matches_name(&crate::NameRef::test_contains("グレイモン")),
            "(Rule) having-alias [Greymon] applies in the {zone} area (§2-3-4-4)"
        );
        assert!(
            card.matches_name(&crate::NameRef::test_exact("ガイオウモン")),
            "the printed name still answers in the {zone} area"
        );
        // Q1848: the having-form is a CONTAINS grant only — it never makes the card a card with
        // the bare name [Greymon]. Asserted in both zones so the two forms cannot quietly merge.
        assert!(
            !card.matches_name(&crate::NameRef::test_exact("グレイモン")),
            "the having-form does not confer the bare name in the {zone} area"
        );
    }
}

/// The one that matters: a breeding SOURCE satisfying a digivolution line by its (Rule) alias —
/// the §8-1-2-1 gate itself (`digivolve_line_accepts`), not a `LiveCard` question asked directly.
///
/// The pair is chosen so the alias is the ONLY thing that can make it pass. BT22-038 Monzaemon
/// prints three lines — Yellow Lv.4, `[Numemon]` (a §2-3-1-2 bare-bracket EXACT name), and Lv.4
/// w/[DM] trait — and BT11-063 Geremon is a BLACK Lv.4 [Mollusk] named "Geremon": it fails the
/// colour line, fails the trait line, and reaches the third only through its "(Rule) Name: also
/// treated as [Numemon]" (Q2097). A source that merely shared Geremon's colour and level would
/// have passed on a printed line and proved nothing, which is why the negative control below is a
/// plain black Lv.4 rather than a differently-named copy of the same shape.
///
/// §3-4-6 lets the digivolve source stand in the breeding area, so this is the real gate a
/// breeding-area digivolve runs through, not a synthetic call site.
#[test]
fn a_breeding_source_satisfies_a_named_digivolve_line_by_its_rule_alias() {
    /// Black Lv.4, no [Numemon] alias, no [DM] trait — fails all three BT22-038 lines.
    static S451_PLAIN_BLACK4: CardDef = CardDef {
        number: "S451-B4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    let reg = Registry::new(vec![
        &crate::cards::card_bt11_063::CARD,
        &crate::cards::card_bt22_038::CARD,
        &S451_PLAIN_BLACK4,
    ]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["BT11-063".to_string()]));
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["BT11-063".to_string()]));
    g.players[1]
        .breeding
        .push(Instance::new(3, vec!["S451-B4".to_string()]));
    g.players[0].hand = vec!["BT22-038".into()];

    for (iid, zone) in [(1, "breeding"), (2, "battle")] {
        assert!(
            crate::sim::digivolve_line_accepts(
                crate::Board::full(&g, g.turn),
                &reg,
                iid,
                "BT22-038"
            ),
            "a [ヌメモン]-aliased Lv.4 in the {zone} area meets BT22-038's bare-bracket line"
        );
        assert_eq!(
            crate::sim::digivolve_line_cost(crate::Board::full(&g, g.turn), &reg, iid, "BT22-038"),
            Some(3),
            "and it is the [ヌメモン] line (cost 3) doing it in the {zone} area, not a printed one"
        );
    }
    assert!(
        !crate::sim::digivolve_line_accepts(crate::Board::full(&g, g.turn), &reg, 3, "BT22-038"),
        "a black Lv.4 without the alias meets none of BT22-038's lines — so the alias, and \
         nothing else about the fixture, is what the assertions above read"
    );
}
