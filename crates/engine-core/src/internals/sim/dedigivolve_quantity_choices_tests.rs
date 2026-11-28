//! §16-12's declaration: `<De-Digivolve x>` peels a number the PLAYER declares
//! (1 up to x), not the printed x. Covers the four things the split has to get right:
//! * the controller is asked, and the number they give is the number that comes off;
//! * a range with one member is never shown (`<De-Digivolve 1>`, or a stack that can only
//!   give up one card) — §16-12-3 forbids declaring 0, so those are settled without a window;
//! * the ceiling offered is what the board can deliver, so the §16-12 level-3 floor and the
//!   "no digivolution cards left" stop still hold once the count is chosen;
//! * the "`<De-Digivolve 1>` for every 2 …" printing (Q5628) issues N separate `max: 1` ops, so
//!   it declares nothing and cannot be answered with less than N.

use crate::sim::{BoxIdx, EffectSource, Sim};
use crate::*;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(1000 * level as i32),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

static EGG: CardDef = dgm("T-EGG", 2);
static LV3: CardDef = dgm("T-LV3", 3);
static LV4: CardDef = dgm("T-LV4", 4);
static LV5: CardDef = dgm("T-LV5", 5);
static LV6: CardDef = dgm("T-LV6", 6);

fn reg() -> Registry {
    Registry::new(vec![&EGG, &LV3, &LV4, &LV5, &LV6])
}

/// p1 owns the target; p0 (the effect's controller) is the one §16-12 hands the declaration to.
fn board(stack: &[&str]) -> Game {
    let mut g = Game::new();
    g.next_iid = 100;
    g.players[1].battle.push(Instance {
        iid: 10,
        stack: stack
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
    });
    g
}

/// Apply `op` as p0's effect with `answers` pre-recorded. `Err` = the op paused for a decision.
fn apply(g: &mut Game, reg: &Registry, op: Op, answers: &[Answer]) -> Result<(), NeedDecision> {
    let source = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
    let mut sim = Sim::new(g, reg, answers);
    let _report = sim.apply_op(op, Some(source), 0, 0)?;
    Ok(())
}

fn stack_of(g: &Game) -> Vec<String> {
    g.players[1]
        .battle
        .first()
        .map(|i| i.stack().clone())
        .unwrap_or_default()
}

#[test]
fn de_digivolve_2_asks_the_controller_to_declare_between_1_and_2() {
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    let err = apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[],
    )
    .expect_err("§16-12 declares a number — the op must pause for it");
    assert_eq!(
        err.0.chooser, 0,
        "the EFFECT's controller declares, not the target's owner"
    );
    assert!(
        matches!(
            err.0.kind,
            DecisionKind::ChooseNumber { min: 1, max: 2, .. }
        ),
        "1 up to x, and never 0 (§16-12-3): {:?}",
        err.0.kind
    );
    assert_eq!(
        err.0.prompt.intent,
        PickIntent::DeDigivolve,
        "the window is a declaration, not a generic pick"
    );
    // §4: the number is spent on the OPPONENT, so an automated answerer must be told that
    // MORE is better. Without this the `match-ai` fallback answers every declaration with `min` and
    // silently downgrades all 157 ＜De-Digivolve＞ printings to ＜De-Digivolve 1＞.
    assert!(
        matches!(
            err.0.kind,
            DecisionKind::ChooseNumber {
                sense: NumberSense::AgainstOpponent,
                ..
            }
        ),
        "the declaration is aimed at the opponent: {:?}",
        err.0.kind
    );
    assert!(
        err.0.prompt.label.is_some(),
        "every pause carries a PromptText"
    );
}

#[test]
fn declaring_one_peels_exactly_one_card() {
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[Answer::Number(1)],
    )
    .expect("answered");
    assert_eq!(
        stack_of(&g),
        vec!["T-LV3".to_string(), "T-LV4".to_string()],
        "declaring 1 takes the top card only — the printed 2 is a ceiling, not an order"
    );
    assert_eq!(
        g.players[1].trash,
        vec!["T-LV5".to_string()],
        "the one peeled card went to the trash"
    );
}

#[test]
fn declaring_the_full_number_peels_them_all() {
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[Answer::Number(2)],
    )
    .expect("answered");
    assert_eq!(stack_of(&g), vec!["T-LV3".to_string()]);
}

#[test]
fn de_digivolve_1_is_never_a_question() {
    // The 114 shipped `<De-Digivolve 1>` printings: 1..1 has one member, so no window opens
    // even on a deep stack.
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5", "T-LV6"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 1 },
        &[],
    )
    .expect("no pause for a 1..1 range");
    assert_eq!(
        stack_of(&g),
        vec![
            "T-LV3".to_string(),
            "T-LV4".to_string(),
            "T-LV5".to_string()
        ]
    );
}

#[test]
fn a_stack_that_can_only_give_one_card_is_not_a_question_either() {
    // `<De-Digivolve 3>` but the stack is [Lv.3, Lv.4]: peeling the Lv.4 leaves a Lv.3 top,
    // which §16-12 refuses to reduce further. Every declaration would resolve identically.
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 3 },
        &[],
    )
    .expect("the ceiling collapsed to 1 — nothing to ask");
    assert_eq!(stack_of(&g), vec!["T-LV3".to_string()]);
}

#[test]
fn the_ceiling_offered_is_what_the_board_can_deliver_not_the_printed_number() {
    // `<De-Digivolve 3>` on [Digi-Egg, Lv.3, Lv.4, Lv.5]: only the Lv.5 and the Lv.4 can go
    // (§16-12 stops at the Lv.3 top), so the window offers 1..2, not 1..3.
    let reg = reg();
    let mut g = board(&["T-EGG", "T-LV3", "T-LV4", "T-LV5"]);
    let err = apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 3 },
        &[],
    )
    .expect_err("2 is a real choice against 1");
    assert!(
        matches!(
            err.0.kind,
            DecisionKind::ChooseNumber { min: 1, max: 2, .. }
        ),
        "the level-3 floor bounds the declaration: {:?}",
        err.0.kind
    );
}

#[test]
fn the_level_3_floor_still_holds_when_the_maximum_is_declared() {
    let reg = reg();
    let mut g = board(&["T-EGG", "T-LV3", "T-LV4", "T-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 3 },
        &[Answer::Number(2)],
    )
    .expect("answered");
    assert_eq!(
        stack_of(&g),
        vec!["T-EGG".to_string(), "T-LV3".to_string()],
        "§16-12: can't reduce past a level-3-or-lower top"
    );
}

#[test]
fn the_last_digivolution_card_stop_still_holds() {
    // [Lv.4, Lv.5, Lv.6] — the Lv.4 base is the Digimon itself, not a digivolution card.
    let reg = reg();
    let mut g = board(&["T-LV4", "T-LV5", "T-LV6"]);
    let err = apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 3 },
        &[],
    )
    .expect_err("2 cards can go, so 1-or-2 is a real question");
    assert!(matches!(
        err.0.kind,
        DecisionKind::ChooseNumber { min: 1, max: 2, .. }
    ));
    let mut g = board(&["T-LV4", "T-LV5", "T-LV6"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 3 },
        &[Answer::Number(2)],
    )
    .expect("answered");
    assert_eq!(stack_of(&g), vec!["T-LV4".to_string()]);
}

#[test]
fn the_repeated_printing_asks_nothing_and_peels_every_instance() {
    // BT21-061's printing: "`<De-Digivolve 1>` for every 2 of your Tamers' colors" = N SEPARATE
    // instances (Q5628), each pinned to 1. Batching them into one `max: N` would hand the player
    // a declaration and let them decline peels §16-12-3 makes mandatory.
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    let source = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let _applied = sim
        .apply_sequence(
            vec![
                crate::OpData::DeDigivolve { iid: 10, max: 1 },
                crate::OpData::DeDigivolve { iid: 10, max: 1 },
            ],
            Some(source),
            0,
            0,
        )
        .expect("two 1..1 instances ask nothing");
    drop(sim);
    assert_eq!(stack_of(&g), vec!["T-LV3".to_string()]);
}

#[test]
fn the_repeated_printing_still_stops_at_the_level_3_floor() {
    let reg = reg();
    let mut g = board(&["T-EGG", "T-LV3", "T-LV4", "T-LV5"]);
    let source = EffectSource::effect("T-SRC", BoxIdx::Effect(0));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let _applied = sim
        .apply_sequence(
            vec![
                crate::OpData::DeDigivolve { iid: 10, max: 1 },
                crate::OpData::DeDigivolve { iid: 10, max: 1 },
                crate::OpData::DeDigivolve { iid: 10, max: 1 },
            ],
            Some(source),
            0,
            0,
        )
        .expect("no pause");
    drop(sim);
    assert_eq!(
        stack_of(&g),
        vec!["T-EGG".to_string(), "T-LV3".to_string()],
        "the third instance had nothing left it could legally take"
    );
}

#[test]
fn the_declaration_prompt_names_the_keyword_in_all_four_languages() {
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    let err = apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[],
    )
    .expect_err("pauses");
    let label = err.0.prompt.label.expect("decision label");
    assert!(
        label.en.starts_with("Choose") && label.en.contains("De-Digivolve"),
        "en names the action and the keyword: {}",
        label.en
    );
    assert!(
        label.ja.contains("≪退化≫") && label.ja.contains("枚数"),
        "ja: {}",
        label.ja
    );
    assert!(
        label.zh_hant.contains("退化") && label.zh_hant.contains("張數"),
        "zh-Hant: {}",
        label.zh_hant
    );
    assert!(
        label.zh_hans.contains("退化") && label.zh_hans.contains("张数"),
        "zh-Hans: {}",
        label.zh_hans
    );
    assert_eq!(
        err.0.prompt.source.as_deref(),
        Some("T-LV5"),
        "the decision points at the Digimon being de-digivolved (its current top)"
    );
}

#[test]
fn an_out_of_range_recorded_number_re_raises_instead_of_being_obeyed() {
    // A paused game resumed against a changed board must not smuggle in a stale declaration.
    let reg = reg();
    let mut g = board(&["T-LV3", "T-LV4", "T-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[Answer::Number(7)],
    )
    .expect_err("7 is outside 1..=2 — the decision is re-raised");
    assert_eq!(
        stack_of(&g),
        vec![
            "T-LV3".to_string(),
            "T-LV4".to_string(),
            "T-LV5".to_string()
        ],
        "nothing was peeled on the rejected answer"
    );
}

#[test]
fn a_target_with_nothing_to_peel_asks_nothing_and_still_says_so() {
    let reg = reg();
    let mut g = board(&["T-LV6"]);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let _report = sim
        .apply_op(
            crate::OpData::DeDigivolve { iid: 10, max: 3 },
            Some(EffectSource::effect("T-SRC", BoxIdx::Effect(0))),
            0,
            0,
        )
        .expect("a ceiling of 0 asks nothing");
    let evs = sim.take_events();
    assert!(
        evs.iter().any(
            |e| matches!(e, ClientEvent::DeDigivolveNoEffect { card } if card.iid == Some(10))
        ),
        "the legal no-op is still a logged fact: {evs:?}"
    );
}

// ═══════════ The declaration is the ISSUING side's, through the public `Engine` surface ═══════════
//
// §16-12 hands the number to the player resolving the effect. Every shipped ＜De-Digivolve＞ points
// at an OPPONENT's Digimon, so the declaration must never land on the target's owner. (
// removed the §15-8-5 redirect window from this path entirely — Q4563 puts a top peel outside
// "would trash digivolution cards" — so there is no longer a second player who could be asked.)

static S423_DEDIG_PICK: PromptRef = PromptRef::new("dedig", "dedig", "dedig", "dedig");

/// A `[Main]` that ＜De-Digivolve 3＞s 1 of the opponent's Digimon.
static DEDIGIVOLVER: CardDef = CardDef {
    number: "T-DEDIG",
    name: "T-DEDIG",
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
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon(),
                        false,
                        &S423_DEDIG_PICK,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::DeDigivolve {
                                iid,
                                max: 3,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

fn engine_reg() -> Registry {
    Registry::new(vec![&EGG, &LV3, &LV4, &LV5, &LV6, &DEDIGIVOLVER])
}

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack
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

/// p0 activates the ＜De-Digivolve 3＞ against p1's victim (iid 10), whose 4-card stack can give
/// up 3 (the level-3 base stays).
fn declaration_board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].battle.push(inst(1, &["T-DEDIG"]));
    g.players[1]
        .battle
        .push(inst(10, &["T-LV3", "T-LV4", "T-LV5", "T-LV6"]));
    g
}

/// One pause the driver walked past: which decision it was, and whose it was.
#[derive(Debug)]
struct Seen {
    number: bool,
    chooser: Pid,
    max: i32,
}

/// Drive to Idle, answering the declaration with `declare` and every yes/no with YES, recording
/// the pauses in order.
fn drive_recording(e: &mut Engine, first: Action, declare: i32) -> Vec<Seen> {
    let mut seen = Vec::new();
    let mut r = e.act(first);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let d = e.decision().expect("decision");
        let (chooser, kind) = (d.chooser, d.kind.selection_kind().clone());
        seen.push(Seen {
            number: matches!(kind, DecisionKind::ChooseNumber { .. }),
            chooser,
            max: match kind {
                DecisionKind::ChooseNumber { max, .. } => max,
                _ => 0,
            },
        });
        r = match kind {
            DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                e.answer_choice(Answer::Iids(vec![10]))
            }
            DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(declare)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    assert_eq!(r, StepResult::Idle, "the drive never settled: {seen:?}");
    seen
}

#[test]
fn the_declaration_belongs_to_the_effects_controller() {
    let reg = engine_reg();
    let mut e = Engine::new(declaration_board(), &reg);
    let seen = drive_recording(&mut e, Action::ActivateMain { iid: 1 }, 2);

    assert_eq!(
        seen.iter().filter(|s| s.number).count(),
        1,
        "one instance, one declaration: {seen:?}"
    );
    for s in seen.iter().filter(|s| s.number) {
        assert_eq!(
            s.chooser, 0,
            "the ＜De-Digivolve＞ is p0's effect, so p0 declares — never the target's owner: {seen:?}"
        );
        assert_eq!(
            s.max, 3,
            "the ceiling offered is the victim's peelable count: {seen:?}"
        );
    }
    let c = e.committed();
    assert_eq!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .map(|i| i.stack().clone()),
        Some(vec!["T-LV3".to_string(), "T-LV4".to_string()]),
        "the declared 2 came off the victim's own top"
    );
}

#[test]
fn the_declaration_survives_a_serialized_pause_resume_boundary() {
    // The op pauses MID-APPLICATION, so the pause has to survive the real `Continuation` model —
    // pause at the declaration, round-trip the continuation through serde, restore into a fresh
    // `Engine`, and answer there. (Serializing the `Game` alone would prove nothing: the board is
    // unwound to its committed state on every pause anyway.)
    let reg = engine_reg();
    let mut e = Engine::new(declaration_board(), &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut guard = 0;
    loop {
        assert_eq!(r, StepResult::AwaitDecision, "expected a pause on the way");
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        match kind {
            DecisionKind::ChooseNumber { min, max, .. } => {
                assert_eq!((min, max), (1, 3), "1 up to the peelable ceiling");
                break;
            }
            DecisionKind::ChooseDigimon { .. } => r = e.answer_choice(Answer::Iids(vec![10])),
            DecisionKind::ChoosePendingEffect { options } => {
                r = e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected decision before the declaration: {other:?}"),
        }
        guard += 1;
        assert!(guard < 10, "never reached the declaration");
    }
    let json = serde_json::to_string(&e.snapshot()).expect("continuation serializes");
    let cont: Continuation = serde_json::from_str(&json).expect("continuation deserializes");
    let mut e2 = Engine::restore(cont, &reg);
    let mut r2 = e2.answer_choice(Answer::Number(1));
    let mut guard = 0;
    while r2 == StepResult::AwaitDecision && guard < 10 {
        guard += 1;
        r2 = e2.answer_choice(Answer::Bool(true));
    }
    assert_eq!(r2, StepResult::Idle);
    let c = e2.committed();
    assert_eq!(
        c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .map(|i| i.stack().clone()),
        Some(vec![
            "T-LV3".to_string(),
            "T-LV4".to_string(),
            "T-LV5".to_string()
        ]),
        "the number declared across the restore boundary is the number that came off"
    );
}
