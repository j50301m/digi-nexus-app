//! What the engine does with an option that would accomplish nothing.
//!
//! ** reversed half of this file.** answer was "never offer it"; the user's
//! 2026-08-20 ruling is that a legal option is the player's to waste — 「他是合法選項只是不會發生
//! 效果，還是要讓玩家知道，不應該由我們來決定玩家的選權」 — so those options are now listed with a
//! marker saying why (`legal_but_inert_decision_choices_tests` pins that half). What survived here is the part that was
//! never about taking a choice away: an effect the engine resolves WITHOUT asking, because there
//! was no question to ask.
//!
//! * the §11-3 counter window and the §15-4-3 pending picker now LIST an option whose
//!   activation would resolve to nothing, marked (moved to `legal_but_inert_decision_choices_tests`);
//! * a run that reaches its activation gate with nothing a YES could do still pre-answers NO
//!   and resolves in silence — that is one popup fewer, not one option fewer, and stands;
//! * a ＜De-Digivolve＞ target pick is no longer narrowed to §16-12's affectable targets
//!   (`Filter::dedigivolvable` is gone, and with it the second copy of the level floor).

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

static GATE: PromptRef = PromptRef::new("activate?", "activate?", "activate?", "activate?");
static PICK: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");

static VAN: CardDef = dgm("T-VAN", 4, 4000);
static PAY: CardDef = dgm("T-PAY", 3, 1000);

/// The guarded-optional shape under test: candidates first, gate second ("you may
/// digivolve into a hand card…" — EX12-055's [Counter]). With no "T-PAY" in hand the run
/// resolves to nothing WITHOUT asking; the probe must classify it dead.
static GUARDED_COUNTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Counter,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let has_payload = ctx.game.own_hand().iter().any(|c| c == "T-PAY");
                if !has_payload || !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-CTR", 5, 7000)
};

static A_TAMER: CardDef = CardDef {
    number: "T-TMR",
    name: "T-TMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

/// A live gated reactor (no candidate requirement — its gate is always worth asking).
static GATED_LIVE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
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
    ..dgm("T-LIV", 4, 4000)
};

/// The same reactor shape but guarded on a hand payload that is absent in these tests —
/// pending-queue dead weight the picker must not offer.
static GATED_DEAD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let has_payload = ctx.game.own_hand().iter().any(|c| c == "T-PAY");
                if !has_payload || !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-DED", 4, 4000)
};

/// The gate-BEFORE-guard authoring shape (the audit's Pattern A): the gate is asked
/// FIRST, candidates only collected after a yes. The engine-level dead-run suppression
/// must keep this silent when the payload is absent — no per-card reorder needed.
static GATE_FIRST: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let has_payload = ctx.game.own_hand().iter().any(|c| c == "T-PAY");
                if !has_payload {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-GF", 4, 4000)
};

/// A mandatory de-digivolve pick — the EX12-064 shape (removed the `dedigivolvable`
/// bound these cards used to carry).
static DEDIGI: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if let Some(t) =
                    ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &PICK)?
                {
                    return Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::DeDigivolve { iid: t, max: 1 },
                    ]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("T-DDG", 3, 2000)
};

fn reg() -> Registry {
    Registry::new(vec![
        &VAN,
        &PAY,
        &GUARDED_COUNTER,
        &A_TAMER,
        &GATED_LIVE,
        &GATED_DEAD,
        &GATE_FIRST,
        &DEDIGI,
    ])
}

/// p0 mid-Main with an attacker; p1 defends with the guarded [Counter] on the field.
fn attack_game(defender_hand: Vec<CardId>) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "T-VAN"));
    g.players[1].battle.push(on_field(2, "T-CTR"));
    g.players[1].hand = (defender_hand).into_iter().map(Into::into).collect();
    g.players[1].security = vec![SecCard::down("T-VAN".into())];
    g
}

// Reversed this one. It used to assert the window stays SHUT for a [Counter] whose
// activation would provably do nothing; §11-3-1 makes activating it the defender's call, so the
// window opens, the option is listed, and the marker says what it would cost. What this asserts
// now is the reversal itself: declining still resolves the attack exactly as before.
// (`legal_but_inert_decision_choices_tests::counter_window_lists_a_noop_counter_marked` pins the marker.)
#[test]
fn counter_window_lists_a_noop_counter() {
    let r = reg();
    let mut e = Engine::new(attack_game(vec![]), &r);
    let res = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        res,
        StepResult::AwaitDecision,
        "the defender is offered their [Counter] even when it would do nothing"
    );
    // Declining resolves the attack: the security check consumes p1's one card.
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    assert!(e.committed().players[1].security.is_empty());
}

// With the payload in hand the SAME board must still offer the counter window.
#[test]
fn counter_window_lists_a_live_counter() {
    let r = reg();
    let mut e = Engine::new(attack_game(vec!["T-PAY".into()]), &r);
    let res = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(res, StepResult::AwaitDecision);
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChooseCards { options, .. }) => {
            assert_eq!(options, &vec!["T-CTR".to_string()]);
        }
        other => panic!("expected the counter window, got {other:?}"),
    }
}

// Reversed this one too. It used to assert that two simultaneous reactors, one of them
// inert, raise NO picker (one live option ⇒ the live one's gate asks directly). §15-4-3 gives the
// controller the resolution ORDER, and one option being inert is a fact about it rather than a
// reason to decide for them — so both are listed and the inert one is marked
// (`legal_but_inert_decision_choices_tests::pending_picker_lists_a_dead_option_marked`).
//
// What this asserts now is that the inert option still costs nothing to leave alone: resolve the
// batch in default order and the whole thing settles, with the inert reactor never asking.
#[test]
fn an_inert_pending_still_asks_nothing_when_resolved() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "T-LIV"));
    g.players[0].battle.push(on_field(2, "T-DED"));
    g.players[0].hand = vec!["T-TMR".into()];
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::AwaitDecision);
    let n = match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChoosePendingEffect { options }) => options.len(),
        other => panic!("expected the §15-4-3 picker, got {other:?}"),
    };
    assert_eq!(n, 2, "both reactors are offered");
    // "Resolve in default order, asking each gate as usual" (the `options.len()` sentinel).
    assert_eq!(
        e.answer_choice(Answer::Number(n as i32)),
        StepResult::AwaitDecision
    );
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::YesNo) => {}
        other => panic!("expected the live reactor's own gate, got {other:?}"),
    }
    // Answering it finishes the whole batch — the inert reactor never asks anything.
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
}

// Both reactors live ⇒ the picker still works exactly as before (regression guard).
#[test]
fn picker_still_offers_two_live_options() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "T-LIV"));
    g.players[0].battle.push(on_field(2, "T-DED"));
    g.players[0].hand = vec!["T-TMR".into(), "T-PAY".into()];
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::AwaitDecision);
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChoosePendingEffect { options }) => {
            assert_eq!(options.len(), 2);
        }
        other => panic!("expected the pending picker, got {other:?}"),
    }
}

// Deleted `Filter::dedigivolvable`, so this test asserts the inverse of what it used
// to: a ＜De-Digivolve＞ target pick sees EVERY one of the opponent's Digimon (§16-12 names no
// eligibility, and §15-15-5 keeps an unaffectable card choosable). The filter also held the only
// second copy of the §16-12 level floor — restated because a `Filter` has no `Sim` — which is
// why removing the narrowing closed a divergence instead of trading one for another.
#[test]
fn a_de_digivolve_target_filter_narrows_nothing() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.players[1].battle.push(on_field(10, "T-VAN")); // Lv.4, no digivolution cards
    g.players[1].battle.push(Instance {
        stack: vec!["T-PAY".into(), "T-VAN".into()], // Lv.4 top over one source
        ..on_field(11, "T-VAN")
    });
    g.players[1].battle.push(Instance {
        stack: vec!["T-VAN".into(), "T-PAY".into()], // Lv.3 top — the §16-12 floor
        ..on_field(12, "T-PAY")
    });
    let legal = crate::FilterData::opponent_digimon().legal(&g, &r, 0);
    assert_eq!(legal, vec![10, 11, 12]);
}

// The board that started — every opponent Digimon is sourceless — with the answer
// reversed. §16-12 makes the controller name a target and waste the effect, and saying so is the
// engine's job; skipping the question was ours to stop doing.
//
// The log half flipped WITH it, and the flip is the honest reading. version asserted
// no `EffectActivated`, which was true only because the effect never got a target and returned
// `Nothing`. Now the player names one, the effect produces its op, and §15-1-4/5/6 is explicit
// that an effect counts as ACTIVATED once its processing is chosen — even when the processing
// does nothing. So the line is written and the §15-14-1 use is spent, while the board shows
// nothing happened. That is what wasting an effect looks like, and the player asked for it.
#[test]
fn an_all_inert_dedigivolve_asks_activates_and_changes_nothing() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["T-DDG".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        res,
        StepResult::AwaitDecision,
        "the player is asked to name the target §16-12 cannot affect"
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::EffectActivated { .. })),
        "§15-1-4/5/6: choosing the processing IS the activation, however little it achieves"
    );
    assert_eq!(
        e.committed().players[1].battle[0].stack(),
        vec!["T-VAN".to_string()],
        "and nothing came off the stack"
    );
}

// Mixed board, reversed: the pick offers BOTH targets — the one §16-12 can peel and the one it
// cannot. Which is which is the marker's job (`legal_but_inert_decision_choices_tests`), not the option list's.
#[test]
fn mixed_board_offers_every_target() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["T-DDG".into()];
    g.players[1].battle.push(on_field(10, "T-VAN"));
    g.players[1].battle.push(Instance {
        stack: vec!["T-PAY".into(), "T-VAN".into()],
        ..on_field(11, "T-VAN")
    });
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::AwaitDecision);
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChooseDigimon { options, .. }) => {
            assert_eq!(options, &vec![10, 11]);
        }
        other => panic!("expected the target pick, got {other:?}"),
    }
}

// A gate asked BEFORE its candidate guard (the widespread authoring shape) must stay
// silent when a yes could do nothing: the dead-run suppression pre-answers it NO at the
// resolution choke. Revert the substitution in `run_effect_gated` → the gate pops →
// this fails.
#[test]
fn dead_gate_first_effect_resolves_without_asking() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "T-GF"));
    g.players[0].hand = vec!["T-TMR".into()];
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::Idle, "a dead gate-first effect never asks");
}

// With the payload present the SAME shape still asks its gate normally.
#[test]
fn live_gate_first_effect_still_asks() {
    let r = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "T-GF"));
    g.players[0].hand = vec!["T-TMR".into(), "T-PAY".into()];
    g.players[0].deck = vec!["T-VAN".into()];
    let mut e = Engine::new(g, &r);
    let res = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(res, StepResult::AwaitDecision);
    assert!(matches!(
        e.decision().map(|d| &d.kind),
        Some(DecisionKind::YesNo)
    ));
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].hand.len(),
        2,
        "declined nothing: played the tamer (-1) and drew 1"
    );
}
