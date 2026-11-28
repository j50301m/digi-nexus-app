//! A legal choice the player was not allowed to make.
//!
//! Hid an option whose every outcome was provably nothing. The user reversed that on
//! 2026-08-20: 「他是合法選項只是不會發生效果，還是要讓玩家知道，不應該由我們來決定玩家的選權」.
//! §15-15-5 says it outright — "Such cards **can still be chosen**, but aren't affected."
//!
//! So these tests assert the OPPOSITE of `inert_options_and_prompt_gates_tests`' M1/M3 half: every legal target is
//! listed, each inert one carries a [`WarningKind::NoEffect`] saying WHY, and the window still
//! opens when nothing on the board can be touched.
//!
//! What each test pins:
//! * `de_digivolve_pick_lists_every_legal_target` — §16-12's floor no longer removes candidates.
//! * `..._marks_each_inert_target_with_its_reason` — and each one says why, from the refusal
//!   channel (ADR-0007) rather than from a second reading of §16-12.
//! * `all_inert_de_digivolve_targets_still_ask` — the all-dead board asks anyway.
//! * `a_multi_target_de_digivolve_marks_every_option` — the probe is per-option, so "choose 3"
//!   marks like "choose 1" (the 7 cards `max == 1` used to skip).
//! * `counter_window_lists_a_noop_counter_marked` / `..._still_hides_a_counter_at_its_cap` —
//!   "activating does nothing" is listed and marked; "cannot activate" stays out.
//! * `pending_picker_lists_a_dead_option_marked` — the §15-4-3 picker, same rule.

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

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

fn stack(iid: Iid, cards: &[&str]) -> Instance {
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

static L3: CardDef = dgm("S440-L3", 3, 2000);
static L4: CardDef = dgm("S440-L4", 4, 4000);
static L6: CardDef = dgm("S440-L6", 6, 9000);

static PICK_ONE: PromptRef = PromptRef::new(
    "Choose 1 of your opponent's Digimon to ＜De-Digivolve 1＞",
    "≪退化1≫する相手のデジモンを1体選ぶ",
    "選擇 1 隻對方數碼寶貝進行《退化1》",
    "选择 1 只对方数码宝贝进行《退化1》",
);

static PICK_THREE: PromptRef = PromptRef::new(
    "Choose 3 of your opponent's Digimon to ＜De-Digivolve 1＞",
    "≪退化1≫する相手のデジモンを3体選ぶ",
    "選擇 3 隻對方數碼寶貝進行《退化1》",
    "选择 3 只对方数码宝贝进行《退化1》",
);

/// `[Main]`: ＜De-Digivolve 1＞ 1 of the opponent's Digimon — the EX12-064 shape, authored the
/// way all 141 de-digivolve cards are.
static DEDIG1: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon(),
                        false,
                        &PICK_ONE,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::DeDigivolve {
                                iid,
                                max: 1,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("S440-DD1", 4, 4000)
};

/// BT11-071's shape: ＜De-Digivolve 1＞ **3** of the opponent's Digimon at once. One of the 7
/// cards whose window `probe_choice_warnings`'s `max == 1` bound used to skip entirely.
static DEDIG3: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let picked = ctx.pick_digimons_prompt(
                    crate::FilterData::opponent_digimon(),
                    3,
                    3,
                    &PICK_THREE,
                )?;
                Ok(crate::OutcomeData::Sequence(
                    picked
                        .into_iter()
                        .map(|iid| crate::OpData::DeDigivolve { iid, max: 1 })
                        .collect(),
                ))
            },
        },
    )],
    ..dgm("S440-DD3", 5, 6000)
};

fn dedigivolve_registry() -> Registry {
    Registry::new(vec![&L3, &L4, &L6, &DEDIG1, &DEDIG3])
}

/// p0 holds the de-digivolve source at iid 1; p1's board is built by the caller.
fn board(source: &'static str, opponents: Vec<Instance>) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &[source]));
    g.players[1].battle = opponents;
    g
}

/// An opponent Digimon carrying "isn't affected by ＜De-Digivolve＞" (BT11-069's printed
/// protection, as a rule buff so the fixture needs no second card def).
fn immune(iid: Iid, cards: &[&str]) -> Instance {
    let mut inst = stack(iid, cards);
    inst.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DeDigivolve),
        crate::DurationData::UntilNextTurn,
    ));
    inst
}

fn options_of(e: &Engine) -> Vec<Iid> {
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChooseDigimon { options, .. }) => options.clone(),
        other => panic!("expected a de-digivolve target pick, got {other:?}"),
    }
}

/// The reason marked against the candidate sitting at `options[i]`, if any.
fn reason_at(warnings: &[ChoiceWarning], i: usize) -> Option<NoEffectReason> {
    warnings.iter().find_map(|w| match w.kind {
        WarningKind::NoEffect(r) if w.option == Some(i) => Some(r),
        _ => None,
    })
}

// §15-15-5 + §16-12: every one of the opponent's Digimon is a legal ＜De-Digivolve＞ target,
// whatever the effect would manage to do to it. `Filter::dedigivolvable` kept
// two of these four out of the list entirely.
#[test]
fn de_digivolve_pick_lists_every_legal_target() {
    let r = dedigivolve_registry();
    let g = board(
        "S440-DD1",
        vec![
            immune(10, &["S440-L4", "S440-L6"]), // peelable, but protected
            stack(11, &["S440-L4", "S440-L3"]),  // §16-12 floor: Lv.3 on top
            stack(12, &["S440-L4", "S440-L6"]),  // the one that really loses a card
            stack(13, &["S440-L6"]),             // no digivolution cards at all
        ],
    );
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(options_of(&e), vec![10, 11, 12, 13]);
}

// …and each inert one says WHY, in the player's three different situations. The reasons come
// from the refusal each blocked op recorded (ADR-0007), never from re-reading §16-12 here.
#[test]
fn de_digivolve_pick_marks_each_inert_target_with_its_reason() {
    let r = dedigivolve_registry();
    let g = board(
        "S440-DD1",
        vec![
            immune(10, &["S440-L4", "S440-L6"]),
            stack(11, &["S440-L4", "S440-L3"]),
            stack(12, &["S440-L4", "S440-L6"]),
            stack(13, &["S440-L6"]),
        ],
    );
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let w = e.probe_choice_warnings();
    assert_eq!(reason_at(&w, 0), Some(NoEffectReason::Immune));
    assert_eq!(reason_at(&w, 1), Some(NoEffectReason::BelowFloor));
    assert_eq!(reason_at(&w, 2), None, "this one really peels a card");
    assert_eq!(reason_at(&w, 3), Some(NoEffectReason::NothingToPeel));
}

// The all-inert board — the case that started. The rules still make the controller
// choose one and waste the effect, so the window opens and every option is marked.
// (Two candidates, not one: a single forced option resolves without a question either way.)
#[test]
fn all_inert_de_digivolve_targets_still_ask() {
    let r = dedigivolve_registry();
    let g = board(
        "S440-DD1",
        vec![stack(11, &["S440-L4", "S440-L3"]), stack(13, &["S440-L6"])],
    );
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "§16-12 still makes the player choose a target they cannot affect"
    );
    assert_eq!(options_of(&e), vec![11, 13]);
    let w = e.probe_choice_warnings();
    assert_eq!(reason_at(&w, 0), Some(NoEffectReason::BelowFloor));
    assert_eq!(reason_at(&w, 1), Some(NoEffectReason::NothingToPeel));
}

// "Does picking THIS one do anything" has nothing to do with how many the window takes, so a
// "choose 3" window marks exactly like a "choose 1" one. Without this the 7 multi-target cards
// would list their dead options with no marker at all — worse than hiding them was.
#[test]
fn a_multi_target_de_digivolve_marks_every_option() {
    let r = dedigivolve_registry();
    let g = board(
        "S440-DD3",
        vec![
            stack(10, &["S440-L4", "S440-L6"]),
            stack(11, &["S440-L4", "S440-L3"]),
            stack(12, &["S440-L4", "S440-L6"]),
            stack(13, &["S440-L6"]),
        ],
    );
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    match e.decision().map(|d| &d.kind) {
        Some(DecisionKind::ChooseDigimon { options, max, .. }) => {
            assert_eq!(options, &vec![10, 11, 12, 13]);
            assert_eq!(*max, 3);
        }
        other => panic!("expected the 3-target pick, got {other:?}"),
    }
    let w = e.probe_choice_warnings();
    assert_eq!(reason_at(&w, 0), None);
    assert_eq!(reason_at(&w, 1), Some(NoEffectReason::BelowFloor));
    assert_eq!(reason_at(&w, 2), None);
    assert_eq!(reason_at(&w, 3), Some(NoEffectReason::NothingToPeel));
}

// ───────────────────────── §11-3 counter window / §15-4-3 picker ─────────────────────────

static GATE: PromptRef = PromptRef::new("activate?", "activate?", "activate?", "activate?");

static PAY: CardDef = dgm("S440-PAY", 3, 1000);
static VAN: CardDef = dgm("S440-VAN", 4, 4000);

/// A `[Counter]` guarded on a hand payload: with no "S440-PAY" in hand its run returns no ops
/// without asking anything. Activating it is legal, resolves, and does nothing — and costs the
/// defender their one §11-3 activation for this attack (§11-3-2, Q6850).
static GUARDED_COUNTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Counter,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let has_payload = ctx.game.own_hand().iter().any(|c| c == "S440-PAY");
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
    ..dgm("S440-CTR", 5, 7000)
};

fn counter_game() -> Game {
    let mut g = main_game();
    g.memory = 3;
    g.players[0].battle.push(stack(1, &["S440-VAN"]));
    g.players[1].battle.push(stack(2, &["S440-CTR"]));
    g.players[1].security = vec![SecCard::down("S440-VAN".into())];
    g
}

// A [Counter] whose activation resolves to nothing is the defender's call, not the engine's —
// listed, and marked with what it would cost them.
#[test]
fn counter_window_lists_a_noop_counter_marked() {
    let r = Registry::new(vec![&VAN, &PAY, &GUARDED_COUNTER]);
    let mut e = Engine::new(counter_game(), &r);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision,
        "the counter window opens even when the only [Counter] would do nothing"
    );
    let d = e.decision().expect("the counter window");
    match d.kind.selection_kind() {
        DecisionKind::ChooseCards { options, .. } => {
            assert_eq!(options, &vec!["S440-CTR".to_string()]);
        }
        other => panic!("expected the counter window, got {other:?}"),
    }
    assert_eq!(
        reason_at(&d.prompt.warnings, 0),
        Some(NoEffectReason::ResolvesToNothing)
    );
}

// The control that gives the test above its meaning: a [Counter] already at its §15-14-1 use
// cap CANNOT be activated at all, so it stays out of the list. "Does nothing when you activate
// it" and "you may not activate it" are not the same thing, and the second is not a choice.
#[test]
fn counter_window_still_hides_a_counter_at_its_cap() {
    let r = Registry::new(vec![&VAN, &PAY, &GUARDED_COUNTER]);
    let mut g = counter_game();
    g.players[1].hand = vec!["S440-PAY".into()]; // live but for the cap
    g.set_top_use_count(2, 0, 1);
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle,
        "a [Counter] at its use cap is not offered"
    );
}

static A_TAMER: CardDef = CardDef {
    number: "S440-TMR",
    name: "S440-TMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

/// A live gated reactor — its gate is always worth asking.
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
    ..dgm("S440-LIV", 4, 4000)
};

/// The same reactor guarded on a hand payload that is absent — it resolves to nothing.
static GATED_DEAD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let has_payload = ctx.game.own_hand().iter().any(|c| c == "S440-PAY");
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
    ..dgm("S440-DED", 4, 4000)
};

// §15-4-3: the player chooses which of their simultaneous triggers resolves next. One of them
// resolving to nothing is a fact about that option, not a reason to take the choice away.
#[test]
fn pending_picker_lists_a_dead_option_marked() {
    let r = Registry::new(vec![&VAN, &PAY, &A_TAMER, &GATED_LIVE, &GATED_DEAD]);
    let mut g = main_game();
    g.memory = 3;
    g.players[0].battle.push(stack(1, &["S440-LIV"]));
    g.players[0].battle.push(stack(2, &["S440-DED"]));
    g.players[0].hand = vec!["S440-TMR".into()];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the pending picker");
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert_eq!(options.len(), 2);
            assert_eq!(options[1].card, "S440-DED");
        }
        other => panic!("expected the §15-4-3 picker, got {other:?}"),
    }
    assert_eq!(reason_at(&d.prompt.warnings, 0), None);
    assert_eq!(
        reason_at(&d.prompt.warnings, 1),
        Some(NoEffectReason::ResolvesToNothing)
    );
}

/// Regression: the marks have to survive the answer ENDING THE TURN.
///
/// The probe compares a mark taken before the dry run against the probe's own
/// [`Engine::events`] / [`Engine::refusals`], and those describe the LATEST run only. An answer
/// that finishes the action and hands the turn over chains [`Action::OpenTurn`], which stops on
/// the manual breeding choice every production match asks for — at which point the
/// answered action's facts have moved to `completed_steps()` and both accessors have been reset
/// to the new, empty run. The tail then reads as "the answer caused nothing" and every warning
/// is dropped. That is why `BT18_072`'s own unit test passed while a real match showed no marks
/// at all: its fixture leaves memory positive, so nothing chains.
///
/// Same board as that fixture. The only new thing is that playing the card ends the turn.
#[test]
fn a_window_whose_answer_ends_the_turn_still_marks_its_dead_options() {
    let reg = crate::card_registry();
    let mut g = main_game();
    g.turn_count = 3;
    g.memory = 10; // under BT18-072's cost 11 → the play hands the turn over
    g.manual_breeding_skip = true; // hotseat, online and playground records all set this
    g.next_iid = 5;
    g.players[0].hand = vec!["BT18-072".into()];
    g.players[0].deck = vec!["ST1-03".into(); 3];
    g.players[1].deck = vec!["ST1-03".into(); 3];
    g.players[1].battle.push(stack(2, &["ST1-03"])); // one card → nothing to peel
    g.players[1].battle.push(stack(3, &["ST1-03", "ST1-02"])); // Lv.3 on top → §16-12 floor
    g.players[1].battle.push(stack(4, &["ST1-03", "ST1-07"])); // really loses a card
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().map(|d| d.kind.selection_kind().clone()),
        Some(DecisionKind::ChooseDigimon {
            options: vec![2, 3, 4],
            min: 2,
            max: 2,
            allow_none: false,
        }),
    );
    // Pin the chaining that makes this test different from BT18-072's own: answering the window
    // commits the play AND opens the opponent's turn, which pauses on the breeding choice.
    let mut probe = Engine::restore_without_frames(e.snapshot(), &reg);
    probe.answer_choice(Answer::Iids(vec![2, 3]));
    assert!(
        probe.decision().is_some() && !probe.completed_steps().is_empty(),
        "the dry run must commit and then pause again — otherwise this board isn't the shape \
         the regression is about"
    );
    assert_eq!(
        e.probe_choice_warnings()
            .into_iter()
            .map(|w| (w.option, w.kind))
            .collect::<Vec<_>>(),
        vec![
            (
                Some(0),
                WarningKind::NoEffect(NoEffectReason::NothingToPeel)
            ),
            (Some(1), WarningKind::NoEffect(NoEffectReason::BelowFloor)),
        ],
    );
}
