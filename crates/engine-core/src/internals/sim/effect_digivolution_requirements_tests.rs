//! Requirements, payment and line scope are three separate axes of one effect digivolution.
//!
//! Every case drives a real entry point: a `[Main]` effect on a board instance issues
//! `Op::EffectDigivolveFrom{Hand,Trash}`, and the board is read back off the committed `Game`.

use crate::*;

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
}

/// The op the `[Main]` effect of each source below issues, against the card named `into` in the
/// controller's hand.
fn from_hand(
    ctx: &Ctx,
    into: &str,
    payment: crate::DigivolvePaymentData<crate::CardIdentities>,
    requirements: RequirementMode,
    lines: LineScope,
) -> RunResult {
    from_hand_capped(ctx, into, payment, requirements, lines, None)
}

fn from_hand_capped(
    ctx: &Ctx,
    into: &str,
    payment: crate::DigivolvePaymentData<crate::CardIdentities>,
    requirements: RequirementMode,
    lines: LineScope,
    line_cost_cap: Option<u8>,
) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(crate::OutcomeData::Nothing);
    };
    let Some(hand_index) = ctx.game.own_hand().iter().position(|c| c.as_str() == into) else {
        return Ok(crate::OutcomeData::Nothing);
    };
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment,
            requirements,
            lines,
            line_cost_cap,
        },
    ]))
}

macro_rules! digimon_source {
    ($ident:ident, $number:literal, $run:expr) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: $run,
                },
            )],
            ..CardDef::EMPTY
        };
    };
}

// ───────────────────────── into-cards ─────────────────────────

/// Its only line wants a BLUE Lv.3 — the red Lv.3 source below never meets it.
static BLUE_LINE: CardDef = CardDef {
    number: "T480-BLUE",
    name: "T480-BLUE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// Red Lv.4 for 3 — only the LEVEL keeps a red Lv.3 out.
static FROM_LV4: CardDef = CardDef {
    number: "T480-L4",
    name: "T480-L4",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// Red Lv.4 for 3 AND the source must be named [T480-OTHER].
static FROM_LV4_NAMED: CardDef = CardDef {
    number: "T480-L4N",
    name: "T480-L4N",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        name_exact: Some("T480-OTHER"),
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// Red Lv.4 for 3 AND the source must have the [Machine] trait.
static FROM_LV4_TRAIT: CardDef = CardDef {
    number: "T480-L4T",
    name: "T480-L4T",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &["マシーン型"],
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// No printed digivolution line at all — §8-1-2-2's "digivolves regardless of requirements".
static NO_LINE: CardDef = CardDef {
    number: "T480-NL",
    name: "T480-NL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};
/// Two distinct lines a red Lv.3 [Beast] source satisfies at once (§8-1-2-1: the player picks).
static TWO_LINES: CardDef = CardDef {
    number: "T480-2L",
    name: "T480-2L",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 5,
            traits: &["獣型"],
            ..DigivolveReq::EMPTY
        },
    ],
    ..CardDef::EMPTY
};
/// Red Lv.5 for 4 — what a Tamer treated as a red Lv.5 Digimon meets.
static FROM_RED_LV5: CardDef = CardDef {
    number: "T480-R5",
    name: "T480-R5",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// The same shape, but the line wants BLUE — a red treat-as does not reach it.
static FROM_BLUE_LV5: CardDef = CardDef {
    number: "T480-B5",
    name: "T480-B5",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
/// Its own `[When Digivolving would occur]` box peels the source's top, so the line the player
/// chose stops holding before the digivolution is executed (§8-1-2-6).
static PEELED_BY_WINDOW: CardDef = CardDef {
    number: "T480-PEEL",
    name: "T480-PEEL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::DeDigivolve {
                    iid: ctx.game.test_reference(1),
                    max: 1,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};

/// A plain red Lv.3 with no effect — the card a peeled stack falls back to.
static PLAIN_LV3: CardDef = CardDef {
    number: "T480-P3",
    name: "T480-P3",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// ───────────────────────── sources ─────────────────────────

digimon_source!(RESPECT_FREE, "T480-S-RESPECT", |ctx| from_hand(
    ctx,
    "T480-BLUE",
    Payment::WithoutPaying,
    RequirementMode::RESPECT,
    LineScope::PrintedRequirements
));
digimon_source!(IGNORE_LEVEL, "T480-S-LEVEL", |ctx| from_hand(
    ctx,
    "T480-L4",
    Payment::FULL,
    RequirementMode::IGNORE_LEVEL,
    LineScope::PrintedRequirements
));
digimon_source!(IGNORE_LEVEL_NAMED, "T480-S-LEVELN", |ctx| from_hand(
    ctx,
    "T480-L4N",
    Payment::FULL,
    RequirementMode::IGNORE_LEVEL,
    LineScope::PrintedRequirements
));
digimon_source!(IGNORE_LEVEL_TRAIT, "T480-S-LEVELT", |ctx| from_hand(
    ctx,
    "T480-L4T",
    Payment::FULL,
    RequirementMode::IGNORE_LEVEL,
    LineScope::PrintedRequirements
));
digimon_source!(IGNORE_ALL_NO_LINE, "T480-S-ALL", |ctx| from_hand(
    ctx,
    "T480-NL",
    Payment::Specified(3),
    RequirementMode::IGNORE_ALL,
    LineScope::PrintedRequirements
));
/// A red Lv.3 [Beast] — it satisfies BOTH of [`TWO_LINES`]' lines at once.
static BEAST_SOURCE: CardDef = CardDef {
    number: "T480-S-TWO",
    name: "T480-S-TWO",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-2L",
                    Payment::FULL,
                    RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The free mirror of [`BEAST_SOURCE`] — the same two satisfied lines, nothing paid.
static BEAST_SOURCE_FREE: CardDef = CardDef {
    number: "T480-S-TWOF",
    name: "T480-S-TWOF",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-2L",
                    Payment::WithoutPaying,
                    RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The face-named-price mirror of [`BEAST_SOURCE`] — the same two satisfied lines, 「進化コスト3で」.
static BEAST_SOURCE_SPECIFIED: CardDef = CardDef {
    number: "T480-S-TWOS",
    name: "T480-S-TWOS",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-2L",
                    Payment::Specified(3),
                    RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The reduction mirror of [`BEAST_SOURCE`] — 「支払う進化コスト-4」 on the same two lines (2 and 5).
static BEAST_SOURCE_DISCOUNTED: CardDef = CardDef {
    number: "T480-S-TWOD",
    name: "T480-S-TWOD",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-2L",
                    Payment::PrintedCost { discount: 4 },
                    RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The Lv.4 that sits on top of a Lv.3 and issues the digivolution the Would window then spoils.
static WINDOW_SOURCE: CardDef = CardDef {
    number: "T480-S-WINDOW",
    name: "T480-S-WINDOW",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-PEEL",
                    Payment::FULL,
                    RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The treat-as pair: the same Tamer text, one reading the red line and one the blue.
macro_rules! tamer_source {
    ($ident:ident, $number:literal, $into:literal) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        from_hand(
                            ctx,
                            $into,
                            Payment::FULL,
                            RequirementMode::source_treated_as(SourceAs {
                                card_type: CardType::Digimon,
                                colors: &[Color::Red],
                                level: 5,
                            }),
                            LineScope::PrintedRequirements,
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
tamer_source!(TREAT_AS_RED, "T480-T-RED", "T480-R5");
tamer_source!(TREAT_AS_BLUE, "T480-T-BLUE", "T480-B5");

/// The two halves of the open `lines` question: the SAME board (the printed line is unmet, and
/// only a line this source's own effect grants is satisfied) read with the two scopes.
macro_rules! granted_line_source {
    ($ident:ident, $number:literal, $scope:expr) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            digivolve_grants: &[DigivolveGrant {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                into_name: "T480-BLUE",
                into_pred: None,
                cost: 1,
                condition: |_| true,
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        from_hand(
                            ctx,
                            "T480-BLUE",
                            Payment::FULL,
                            RequirementMode::RESPECT,
                            $scope,
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
granted_line_source!(GRANTED_PRINTED, "T480-S-GP", LineScope::PrintedRequirements);
granted_line_source!(
    GRANTED_STANDARD,
    "T480-S-GS",
    LineScope::StandardActionRoutes
);

// ───────────────────────── boards ─────────────────────────

/// p0's Main phase with 5 memory on p0's side; `source` is iid 1 and `hand` is p0's whole hand.
fn board(source: &[&str], hand: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 5;
    g.next_iid = 40;
    g.players[0].battle.push(inst(1, source));
    g.players[0].deck = vec!["T480-P3".into(); 6];
    g.players[1].deck = vec!["T480-P3".into(); 6];
    g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
    g
}

fn registry(cards: Vec<&'static CardDef>) -> Registry {
    Registry::new(cards)
}

/// Run the `[Main]` effect of iid 1 to completion, answering each pause from `answers`.
fn activate(e: &mut Engine<'_>, answers: &[Answer]) {
    let mut result = e.act(Action::ActivateMain { iid: 1 });
    for answer in answers {
        assert_eq!(result, StepResult::AwaitDecision, "expected another pause");
        result = e.answer_choice(answer.clone());
    }
    assert_eq!(result, StepResult::Idle, "left a pause unanswered");
}

// ───────────────────────── the cases ─────────────────────────

/// Q1740: "without paying the cost" is not "ignoring the digivolution requirements". A free
/// digivolution into a card whose printed line the source does not meet simply does not happen.
#[test]
fn a_free_digivolution_still_needs_a_line_that_accepts_the_source() {
    let reg = registry(vec![&RESPECT_FREE, &BLUE_LINE, &PLAIN_LV3]);
    let mut e = Engine::new(board(&["T480-S-RESPECT"], &["T480-BLUE"]), &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].hand, ["T480-BLUE"]);
    assert_eq!(g.players[0].battle[0].stack(), ["T480-S-RESPECT"]);
    assert_eq!(g.memory, 5);
}

/// 「Lv.を無視して」 waives the LEVEL clause and nothing else: the control digivolves, the
/// name-scoped and trait-scoped lines still refuse the same source.
#[test]
fn waiving_the_level_leaves_the_name_and_trait_halves_standing() {
    for (source, into, digivolves) in [
        (&IGNORE_LEVEL, "T480-L4", true),
        (&IGNORE_LEVEL_NAMED, "T480-L4N", false),
        (&IGNORE_LEVEL_TRAIT, "T480-L4T", false),
        (&IGNORE_LEVEL_BLUE, "T480-L4B", false),
    ] {
        let reg = registry(vec![
            source,
            &FROM_LV4,
            &FROM_LV4_NAMED,
            &FROM_LV4_TRAIT,
            &FROM_LV4_BLUE,
            &PLAIN_LV3,
        ]);
        let mut e = Engine::new(board(&[source.number], &[into]), &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        if digivolves {
            assert_eq!(g.players[0].battle[0].stack(), [source.number, into]);
            assert_eq!(g.memory, 2, "{into}: the printed line's cost 3 is paid");
            // §8-1-3 put a fresh card in the hand; what matters is that the incoming one left.
            assert!(!g.players[0].hand.iter().any(|c| c.as_str() == into));
        } else {
            assert_eq!(g.players[0].battle[0].stack(), [source.number]);
            assert_eq!(g.players[0].hand, [into]);
            assert_eq!(g.memory, 5, "{into}: nothing was paid");
        }
    }
}

/// 「このテイマーを赤のLv.5のデジモンとして扱い…進化」 — the line matcher reads card type, colour
/// and level from the sentence and the Tamer on the field is not modified; a line asking for a
/// different colour is still unmet.
#[test]
fn a_tamer_treated_as_a_red_lv5_meets_the_red_line_and_not_the_blue_one() {
    for (source, into, digivolves) in [
        (&TREAT_AS_RED, "T480-R5", true),
        (&TREAT_AS_BLUE, "T480-B5", false),
    ] {
        let reg = registry(vec![source, &FROM_RED_LV5, &FROM_BLUE_LV5, &PLAIN_LV3]);
        let mut game = board(&[source.number], &[into]);
        game.memory = 8;
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        if digivolves {
            assert_eq!(g.players[0].battle[0].stack(), [source.number, into]);
            assert_eq!(g.memory, 4, "the printed line's cost 4 is paid");
        } else {
            assert_eq!(g.players[0].battle[0].stack(), [source.number]);
            assert_eq!(g.players[0].hand, [into]);
            assert_eq!(g.memory, 8);
        }
    }
}

/// §8-1-2-6: the chosen line is validated again on the board the §15-8-5 window left behind. A
/// responder that peels the source's top takes the level the line asked for away, so nothing
/// digivolves, the incoming card goes back to the hand and no memory is spent.
#[test]
fn a_window_that_changes_the_source_stops_the_digivolution_and_returns_the_card() {
    let reg = registry(vec![&WINDOW_SOURCE, &PEELED_BY_WINDOW, &PLAIN_LV3]);
    let mut e = Engine::new(board(&["T480-P3", "T480-S-WINDOW"], &["T480-PEEL"]), &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].hand, ["T480-PEEL"]);
    assert_eq!(g.players[0].battle[0].stack(), ["T480-P3"]);
    assert_eq!(g.players[0].trash, ["T480-S-WINDOW"]);
    assert_eq!(g.memory, 5);
    // The player answered a line choice and then the window took that line away, so the four
    // language channel the FE renders has to say so — naming the EFFECT that tried, and the card
    // that went back. Not the §15-7-2 「藉由…」 line: no cost went unpaid here.
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::DigivolutionRequirementLost { source, from, card, owner: 0 }
                if source.iid == Some(1)
                    && source.card.as_deref() == Some("T480-S-WINDOW")
                    && from.iid == Some(1)
                    && card.card.as_deref() == Some("T480-PEEL")
        )),
        "the player is told which effect lost its digivolution requirement, and for which card"
    );
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
        "a lost requirement is not an unexecuted cost"
    );
}

/// §8-1-2-1: two satisfied lines are a question, and the answer decides the price — the engine
/// never takes the cheaper one on the player's behalf.
#[test]
fn two_satisfied_lines_are_asked_and_the_chosen_one_is_paid() {
    for (choice, paid) in [(0, 2), (1, 5)] {
        let reg = registry(vec![&BEAST_SOURCE, &TWO_LINES, &PLAIN_LV3]);
        let mut game = board(&[BEAST_SOURCE.number], &["T480-2L"]);
        game.memory = 8;
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the line choice must be asked"
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseMode { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Number(choice)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(
            g.players[0].battle[0].stack(),
            [BEAST_SOURCE.number, "T480-2L"]
        );
        assert_eq!(g.memory, 8 - paid);
    }
}

/// Q1740 in the decision window: a waived payment still asks §8-1-2-1's question, so the two
/// labels must not end on a number nobody hands over. The tail then names the waiver the four
/// official faces print (`docs/official-terms.md`); the paying source keeps its line costs.
#[test]
fn the_line_labels_show_a_cost_only_when_one_is_paid() {
    let waivers = [
        "without paying the cost",
        "コストを支払わずに",
        "不需耗費消耗值",
        "不支付费用",
    ];
    for (source, paid) in [(&BEAST_SOURCE, true), (&BEAST_SOURCE_FREE, false)] {
        let reg = registry(vec![source, &TWO_LINES, &PLAIN_LV3]);
        let mut game = board(&[source.number], &["T480-2L"]);
        game.memory = 8;
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().expect("the line choice").clone();
        let DecisionKind::ChooseMode { labels, .. } = decision.kind else {
            panic!("the line choice is a mode question");
        };
        assert_eq!(labels.len(), 2, "{}: two satisfied lines", source.number);
        for label in &labels {
            let four = [
                label.en.as_ref(),
                label.ja.as_ref(),
                label.zh_hant.as_ref(),
                label.zh_hans.as_ref(),
            ];
            for (text, waiver) in four.into_iter().zip(waivers) {
                let costed = text.ends_with("2") || text.ends_with("5");
                assert_eq!(costed, paid, "{text}");
                assert_eq!(text.ends_with(waiver), !paid, "{text}");
            }
        }
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, if paid { 6 } else { 8 });
    }
}

/// 「進化コスト3で進化」 names the price, so both satisfied lines cost 3 — the label may not show
/// the line's own printed price, which is a number nobody is about to hand over.
#[test]
fn a_face_named_price_is_what_every_line_label_shows() {
    let reg = registry(vec![&BEAST_SOURCE_SPECIFIED, &TWO_LINES, &PLAIN_LV3]);
    let mut game = board(&["T480-S-TWOS"], &["T480-2L"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let decision = e.decision().expect("the line choice").clone();
    let DecisionKind::ChooseMode { labels, .. } = decision.kind else {
        panic!("the line choice is a mode question");
    };
    assert_eq!(labels.len(), 2, "two satisfied lines");
    for label in &labels {
        for text in [
            label.en.as_ref(),
            label.ja.as_ref(),
            label.zh_hant.as_ref(),
            label.zh_hans.as_ref(),
        ] {
            assert!(text.ends_with("3"), "the price the face names: {text}");
        }
    }
    // Either line really costs 3.
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert_eq!(e.committed().memory, 5);
}

/// §1-3-9: a cost reduced below 0 is 0, so a face that reduces by more than the line prints shows
/// 0 rather than a negative; and while the opponent has barred reductions (M5) the label shows the
/// line as printed, because that is what will be paid.
#[test]
fn a_reduced_price_floors_at_zero_and_a_barred_reduction_shows_the_printed_line() {
    static LOCK: CardDef = CardDef {
        number: "T480-RLOCK",
        name: "T480-RLOCK",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentDigivolveCostReduction,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    // The tail is that language's cost phrase; the digit is what the lock changes.
    for (locked, tails) in [(false, ["0", "1"]), (true, ["2", "5"])] {
        let mut all = vec![&BEAST_SOURCE_DISCOUNTED, &TWO_LINES, &PLAIN_LV3];
        if locked {
            all.push(&LOCK);
        }
        let reg = registry(all);
        let mut game = board(&["T480-S-TWOD"], &["T480-2L"]);
        game.memory = 8;
        if locked {
            game.players[1].battle.push(inst(20, &["T480-RLOCK"]));
        }
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMode { labels, .. } =
            e.decision().expect("d").kind.selection_kind().clone()
        else {
            panic!("the line choice is a mode question");
        };
        assert_eq!(labels.len(), 2);
        for (label, tail) in labels.iter().zip(tails) {
            for text in [
                label.en.as_ref(),
                label.ja.as_ref(),
                label.zh_hant.as_ref(),
                label.zh_hans.as_ref(),
            ] {
                assert!(
                    text.contains(" → ") && text.ends_with(tail),
                    "locked {locked}: {text} should end {tail}"
                );
            }
        }
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, if locked { 8 - 2 } else { 8 });
    }
}

/// §8-1-2-2: an all-ignoring digivolution never asks a line whether it holds, so a card with no
/// printed line at all is still a legal destination and the face's own price is what is paid.
#[test]
fn ignoring_every_requirement_reaches_a_card_that_prints_no_line() {
    let reg = registry(vec![&IGNORE_ALL_NO_LINE, &NO_LINE, &PLAIN_LV3]);
    let mut e = Engine::new(board(&["T480-S-ALL"], &["T480-NL"]), &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-S-ALL", "T480-NL"]);
    assert_eq!(
        g.memory, 2,
        "the face's own Specified(3) is the whole price"
    );
    assert!(!g.players[0].hand.iter().any(|c| c.as_str() == "T480-NL"));
}

/// The board the two line scopes disagree on: the printed line is unmet and only a line the
/// SOURCE's own effect grants is satisfied. This records today's split and endorses NEITHER
/// reading — whether an effect digivolution may use a line another effect granted has no official
/// ruling yet (`docs/rules-questions.md`). Flip it when one appears.
#[test]
fn only_the_standard_routes_reach_a_line_another_effect_granted() {
    for (source, digivolves) in [(&GRANTED_PRINTED, false), (&GRANTED_STANDARD, true)] {
        let reg = registry(vec![source, &BLUE_LINE, &PLAIN_LV3]);
        let mut e = Engine::new(board(&[source.number], &["T480-BLUE"]), &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        if digivolves {
            assert_eq!(g.players[0].battle[0].stack(), [source.number, "T480-BLUE"]);
            assert_eq!(g.memory, 4, "the granted line's cost 1 is paid");
        } else {
            assert_eq!(g.players[0].battle[0].stack(), [source.number]);
            assert_eq!(g.players[0].hand, ["T480-BLUE"]);
            assert_eq!(g.memory, 5);
        }
    }
}

// ─────────────── Q3360: 「進化コストN以下で進化できるデジモンカード」 ───────────────

/// Two satisfied lines, one at 3 and one at 5.
static CHEAP_AND_DEAR: CardDef = CardDef {
    number: "T480-CAP",
    name: "T480-CAP",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 5,
            traits: &["獣型"],
            ..DigivolveReq::EMPTY
        },
    ],
    ..CardDef::EMPTY
};
/// Its only satisfied line costs 4 — over the cap, so no line is admissible at all.
static ONLY_FOUR: CardDef = CardDef {
    number: "T480-FOUR",
    name: "T480-FOUR",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

macro_rules! capped_source {
    ($ident:ident, $number:literal, $into:literal) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::BEAST],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        from_hand_capped(
                            ctx,
                            $into,
                            Payment::FULL,
                            RequirementMode::RESPECT,
                            LineScope::PrintedRequirements,
                            Some(3),
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
capped_source!(CAPPED_TWO_LINES, "T480-S-CAP", "T480-CAP");
capped_source!(CAPPED_ONLY_FOUR, "T480-S-CAP4", "T480-FOUR");

/// The same capped source carrying a "[Your Turn] reduce the digivolution cost by 1" box
/// (ST10-04's shape), so the cost the cap reads and the cost finally paid are different numbers.
macro_rules! reducing_capped_source {
    ($ident:ident, $number:literal, $into:literal, $cap:expr) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::BEAST],
            digivolve_cost_mods: &[DigivolveCostMod {
                subject: DigivolveCostSubject::Digimon,
                origin: None,
                active_at: ActiveAt::Top,
                turn: TurnScope::YourTurn,
                delta: 1,
                applies: |_| true,
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        from_hand_capped(
                            ctx,
                            $into,
                            Payment::FULL,
                            RequirementMode::RESPECT,
                            LineScope::PrintedRequirements,
                            $cap,
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
reducing_capped_source!(REDUCED_CAP_3, "T480-S-RCAP3", "T480-FOUR", Some(3));
reducing_capped_source!(REDUCED_CAP_4, "T480-S-RCAP4", "T480-FOUR", Some(4));

/// **Q3360** again, on the half a reduction makes visible: 「進化コスト3以下で進化できる」 asks the
/// REQUIREMENT's own cost, not what would finally be handed over. A cost-4 line with a live −1 is
/// still a cost-4 line, so a 「3以下」 face cannot use it — while a 「4以下」 face can, and then
/// pays 3. The second row is what keeps the first from passing because the reduction was asleep.
#[test]
fn a_cost_cap_reads_the_requirement_not_the_reduced_price() {
    for (source, digivolves) in [(&REDUCED_CAP_3, false), (&REDUCED_CAP_4, true)] {
        let reg = registry(vec![source, &ONLY_FOUR, &PLAIN_LV3]);
        let mut game = board(&[source.number], &["T480-FOUR"]);
        game.memory = 8;
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        if digivolves {
            assert_eq!(
                g.players[0].battle[0].stack(),
                [source.number, "T480-FOUR"],
                "a cap of 4 admits the cost-4 line"
            );
            assert_eq!(g.memory, 5, "the -1 reduction applies AFTER the cap: 4 - 1");
        } else {
            assert_eq!(
                g.players[0].battle[0].stack(),
                [source.number],
                "the reduction does not bring the line under the cap"
            );
            assert_eq!(g.players[0].hand, ["T480-FOUR"]);
            assert_eq!(g.memory, 8);
        }
    }
}

/// **Q3360**: 「進化コスト3以下で進化できるデジモンカード」 names a card ONE OF WHOSE requirements
/// the source meets for 3 or less, and the digivolution then uses THAT requirement. So with a
/// cost-3 line and a cost-5 line both satisfied, the cap leaves one admissible line — no question
/// is asked, and 3 is paid.
#[test]
fn a_cost_cap_leaves_only_the_lines_at_or_under_it() {
    let reg = registry(vec![&CAPPED_TWO_LINES, &CHEAP_AND_DEAR, &PLAIN_LV3]);
    let mut game = board(&["T480-S-CAP"], &["T480-CAP"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-S-CAP", "T480-CAP"]);
    assert_eq!(g.memory, 5, "the cost-3 line was used, not the cost-5 one");
}

/// The other half of Q3360: a card whose ONLY satisfied line costs 4 is not a legal destination
/// for a 「3以下」 face at all, even though the source meets that line.
#[test]
fn a_cost_cap_refuses_a_card_whose_only_line_is_over_it() {
    let reg = registry(vec![&CAPPED_ONLY_FOUR, &ONLY_FOUR, &PLAIN_LV3]);
    let mut game = board(&["T480-S-CAP4"], &["T480-FOUR"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-S-CAP4"]);
    assert_eq!(g.players[0].hand, ["T480-FOUR"]);
    assert_eq!(g.memory, 8);
}

/// The ＜Blast Digivolve＞ half of the query family: the same printed-line matcher, named for the
/// op it belongs to.
macro_rules! blast_source {
    ($ident:ident, $number:literal, $into:literal) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        let Some(index) = ctx
                            .blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
                                d.matches_name(&crate::NameRef::test_exact($into))
                            })
                            .first()
                            .copied()
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        let Some(_) = ctx.game.own_hand().get(index) else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::BlastDigivolve {
                                target: me.clone(),
                                hand_index: index,
                                payment: Payment::WithoutPaying,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
blast_source!(BLAST_OK, "T480-S-BLAST", "T480-L4R");
blast_source!(BLAST_UNMET, "T480-S-BLASTX", "T480-BLUE");

/// A red Lv.4 whose printed line accepts a red Lv.3.
static FROM_LV3_RED: CardDef = CardDef {
    number: "T480-L4R",
    name: "T480-L4R",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

/// A Tamer whose `[Main]` declares a ＜Blast Digivolve＞ into the ＜Hybrid＞'s printed Tamer row.
static BLAST_TAMER: CardDef = CardDef {
    number: "T480-T-BLAST",
    name: "T480-T-BLAST",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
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
                    crate::OpData::BlastDigivolve {
                        target: me.clone(),
                        hand_index: 0,
                        payment: Payment::WithoutPaying,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// §16-26 reads "One of your **Digimon** may digivolve", and BT18-102 **Q3056** is explicit that a
/// ＜Blast Digivolve＞ cannot use the ten-＜Hybrid＞ Tamer requirement. So the printed Tamer-source
/// row belongs to the two effect-digivolution ops and to nothing else: a Tamer under
/// `Op::BlastDigivolve` is refused, and the same Tamer under the effect op digivolves.
#[test]
fn a_blast_digivolution_cannot_use_the_printed_tamer_row() {
    let reg = registry(vec![&BLAST_TAMER, &HYBRID_BLUE, &PLAIN_LV3]);
    let mut game = board(&["T480-T-BLAST"], &["T480-HYB"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(
        g.players[0].battle[0].stack(),
        ["T480-T-BLAST"],
        "a Blast digivolution does not reach the printed Tamer row"
    );
    assert_eq!(g.players[0].hand, ["T480-HYB"]);
    assert_eq!(g.memory, 8);
    // The card-facing list says the same thing the op does: `Ctx::blast_digivolve_candidates`
    // offers nothing here, so a card file cannot show a slot the op will turn down.
    static BLAST_LIST_PROBE: CardDef = CardDef {
        number: "T480-T-BPROBE",
        name: "T480-T-BPROBE",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(
                        match ctx
                            .blast_digivolve_candidates(&me, CardZone::Hand, &|_| true)
                            .is_empty()
                        {
                            true => crate::OutcomeData::Nothing,
                            false => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                }])
                            }
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = registry(vec![&BLAST_LIST_PROBE, &HYBRID_BLUE, &PLAIN_LV3]);
    let mut game = board(&["T480-T-BPROBE"], &["T480-HYB"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    assert_eq!(
        e.committed().memory,
        8,
        "the Blast candidate list must not offer the printed Tamer row either"
    );

    // The control: the SAME Tamer and the SAME destination under the effect op do digivolve.
    let reg = registry(vec![&TAMER_BLUE_HAND, &HYBRID_BLUE, &PLAIN_LV3]);
    let mut game = board(&["T480-TB"], &["T480-HYB"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        ["T480-TB", "T480-HYB"]
    );
}

/// Red Lv.4 for 3 on a BLUE line — the colour half a level waiver must not reach.
static FROM_LV4_BLUE: CardDef = CardDef {
    number: "T480-L4B",
    name: "T480-L4B",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
digimon_source!(IGNORE_LEVEL_BLUE, "T480-S-LEVELB", |ctx| from_hand(
    ctx,
    "T480-L4B",
    Payment::FULL,
    RequirementMode::IGNORE_LEVEL,
    LineScope::PrintedRequirements
));
// A level waiver whose source meets the line WITHOUT it — the half the BT8-059 lock leaves alone.
digimon_source!(IGNORE_LEVEL_MET, "T480-S-LEVELOK", |ctx| from_hand(
    ctx,
    "T480-L4R",
    Payment::FULL,
    RequirementMode::IGNORE_LEVEL,
    LineScope::PrintedRequirements
));

/// 「〜を〈色〉のLv.Nのデジモンとして扱い」 replaces card type, colours and level and NOTHING else:
/// a line that also names a card or a trait still asks the real source, which is a Tamer.
#[test]
fn a_treated_as_source_still_answers_the_name_and_trait_halves() {
    static NAMED_LINE: CardDef = CardDef {
        number: "T480-R5N",
        name: "T480-R5N",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            name_exact: Some("T480-SOMEONE"),
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TRAIT_LINE: CardDef = CardDef {
        number: "T480-R5T",
        name: "T480-R5T",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &["マシーン型"],
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    tamer_source!(TREAT_AS_NAMED, "T480-T-RN", "T480-R5N");
    tamer_source!(TREAT_AS_TRAIT, "T480-T-RT", "T480-R5T");
    for (source, into, card) in [
        (&TREAT_AS_NAMED, "T480-R5N", &NAMED_LINE),
        (&TREAT_AS_TRAIT, "T480-R5T", &TRAIT_LINE),
    ] {
        let reg = registry(vec![source, card, &PLAIN_LV3]);
        let mut game = board(&[source.number], &[into]);
        game.memory = 8;
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        assert_eq!(
            g.players[0].battle[0].stack(),
            [source.number],
            "{into}: the sentence replaces card type, colours and level, not the name or traits"
        );
        assert_eq!(g.players[0].hand, [into]);
        assert_eq!(g.memory, 8);
    }
}

/// The op doc says an all-ignoring digivolution asks no line, so a cost cap on one is a
/// contradiction, and a trash source has no standard routes to mirror. Both are refused outright.
#[test]
fn a_contradictory_axis_pair_is_refused() {
    digimon_source!(ALL_WITH_CAP, "T480-S-ALLCAP", |ctx| from_hand_capped(
        ctx,
        "T480-NL",
        Payment::Specified(3),
        RequirementMode::IGNORE_ALL,
        LineScope::PrintedRequirements,
        Some(3)
    ));
    static TRASH_STANDARD: CardDef = CardDef {
        number: "T480-S-TRSTD",
        name: "T480-S-TRSTD",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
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
                        crate::OpData::EffectDigivolveFromTrash {
                            controller: ctx.controller,
                            target: me.clone(),
                            trash_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements: RequirementMode::IGNORE_ALL,
                            lines: LineScope::StandardActionRoutes,
                            line_cost_cap: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = registry(vec![&ALL_WITH_CAP, &TRASH_STANDARD, &NO_LINE, &PLAIN_LV3]);
    let mut game = board(&["T480-S-ALLCAP"], &["T480-NL"]);
    game.memory = 8;
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        ["T480-S-ALLCAP"],
        "a cap on an all-ignoring digivolution is refused"
    );
    let mut game = board(&["T480-S-TRSTD"], &[]);
    game.memory = 8;
    game.players[0].trash = vec!["T480-NL".into()];
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(
        g.players[0].battle[0].stack(),
        ["T480-S-TRSTD"],
        "a trash source has no standard routes to mirror"
    );
    assert_eq!(g.players[0].trash, ["T480-NL"]);
}

// ───────── the place-cards row is paid by OTHER cards, never by the one declared ─────────

/// BT7-112's material predicate, reduced to what these boards need.
fn spirit_material(d: &CardDef) -> bool {
    d.card_type == CardType::Digimon
}

/// A ＜Hybrid＞ whose Tamer row is the place-cards kind (BT7-112's shape): the materials come out
/// of hand and trash, and Q1684 keeps the card being declared out of them.
static SPIRIT_PLACE: CardDef = CardDef {
    number: "T480-SP",
    name: "T480-SP",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 4,
        },
        color: None,

        cost: SpiritCost::PlaceCards {
            count: 1,
            pred: |card| spirit_material(card.definition()),
        },
        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

/// The blue Tamer that issues the place-cards digivolution at the scope that can see that row.
static SPIRIT_TAMER: CardDef = CardDef {
    number: "T480-T-SP",
    name: "T480-T-SP",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-SP",
                    Payment::FULL,
                    RequirementMode::RESPECT,
                    LineScope::StandardActionRoutes,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The candidate query a card file asks and the op it then builds must agree: every board above
/// is replayed, the query is asked for the same axes the source declares, and the op's verdict is
/// compared with the query's. A candidate the op would refuse — or a refusal of a card the query
/// listed — is the defect this equivalence exists to catch.
#[test]
fn the_candidate_query_and_the_op_agree() {
    struct Case {
        cards: Vec<&'static CardDef>,
        source: &'static str,
        into: &'static str,
        requirements: RequirementMode,
        lines: LineScope,
        cap: Option<u8>,
        memory: i32,
    }
    let treat_as = |color: Color, level: u8| {
        RequirementMode::source_treated_as(SourceAs {
            card_type: CardType::Digimon,
            colors: Box::leak(vec![color].into_boxed_slice()),
            level,
        })
    };
    let cases = vec![
        Case {
            cards: vec![&RESPECT_FREE, &BLUE_LINE],
            source: "T480-S-RESPECT",
            into: "T480-BLUE",
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 5,
        },
        Case {
            cards: vec![&IGNORE_LEVEL, &FROM_LV4],
            source: "T480-S-LEVEL",
            into: "T480-L4",
            requirements: RequirementMode::IGNORE_LEVEL,
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 5,
        },
        Case {
            cards: vec![&IGNORE_LEVEL_NAMED, &FROM_LV4_NAMED],
            source: "T480-S-LEVELN",
            into: "T480-L4N",
            requirements: RequirementMode::IGNORE_LEVEL,
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 5,
        },
        Case {
            cards: vec![&IGNORE_LEVEL_TRAIT, &FROM_LV4_TRAIT],
            source: "T480-S-LEVELT",
            into: "T480-L4T",
            requirements: RequirementMode::IGNORE_LEVEL,
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 5,
        },
        Case {
            cards: vec![&TREAT_AS_RED, &FROM_RED_LV5],
            source: "T480-T-RED",
            into: "T480-R5",
            requirements: treat_as(Color::Red, 5),
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 8,
        },
        Case {
            cards: vec![&TREAT_AS_BLUE, &FROM_BLUE_LV5],
            source: "T480-T-BLUE",
            into: "T480-B5",
            requirements: treat_as(Color::Red, 5),
            lines: LineScope::PrintedRequirements,
            cap: None,
            memory: 8,
        },
        Case {
            cards: vec![&CAPPED_TWO_LINES, &CHEAP_AND_DEAR],
            source: "T480-S-CAP",
            into: "T480-CAP",
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            cap: Some(3),
            memory: 8,
        },
        Case {
            cards: vec![&CAPPED_ONLY_FOUR, &ONLY_FOUR],
            source: "T480-S-CAP4",
            into: "T480-FOUR",
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            cap: Some(3),
            memory: 8,
        },
        // The standard-routes scope, on the one row whose availability depends on WHICH hand slot
        // is being declared: the place-cards row is the only line this Tamer could use, its only
        // material is the declared card itself, and Q1684 will not let that card pay for its own
        // arrival. The op enumerates with the slot excluded, so the query must too.
        Case {
            cards: vec![&SPIRIT_TAMER, &SPIRIT_PLACE],
            source: "T480-T-SP",
            into: "T480-SP",
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            cap: None,
            memory: 8,
        },
    ];
    // The ＜Blast Digivolve＞ half of the family: the query is the one named for that op, and the
    // board is driven by the op itself.
    for (source, into, cards, digivolves) in [
        (
            "T480-S-BLAST",
            "T480-L4R",
            vec![&BLAST_OK, &FROM_LV3_RED],
            true,
        ),
        (
            "T480-S-BLASTX",
            "T480-BLUE",
            vec![&BLAST_UNMET, &BLUE_LINE],
            false,
        ),
        // A Tamer source: the op refuses it (§16-26 / Q3056), so the list must not offer it.
        (
            "T480-T-BLAST",
            "T480-HYB",
            vec![&BLAST_TAMER, &HYBRID_BLUE],
            false,
        ),
    ] {
        let mut all = cards.clone();
        all.push(&PLAIN_LV3);
        let reg = registry(all);
        let mut game = board(&[source], &[into]);
        game.memory = 8;
        let listed = {
            let mut probe = game.clone();
            let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
            !sim.reader()
                .effect_digivolve_candidates(
                    0,
                    1,
                    CardZone::Hand,
                    &RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                    None,
                    // What `Ctx::blast_digivolve_candidates` asks: §16-26 / Q3056 keep the
                    // destination's printed Tamer row out of a ＜Blast Digivolve＞.
                    false,
                    &|_| true,
                )
                .is_empty()
        };
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let did = e.committed().players[0].battle[0].stack().len() > 1;
        assert_eq!(listed, did, "{source}: query {listed}, Blast op {did}");
        assert_eq!(did, digivolves, "{source}");
    }
    // BT8-059 「お互いは進化条件を無視できない」 forbids IGNORING and nothing else. **Q1741**: a
    // level waiver IS ignoring part of the requirements, so `IgnoreLevel` — and `IgnoreAll` — drop
    // back to the plain reading while the lock is live, and the query has to stop listing what
    // they only reached by waiving, or the gate and the pick are asked and the op refuses after
    // the cost was paid. **Q1743** is the exemption: "Effects that add to card information for
    // digivolution aren't the same as effects that ignore digivolution requirements", so a
    // 「〜として扱い」 source still MEETS the requirement and digivolves.
    {
        static LOCK: CardDef = CardDef {
            number: "T480-LOCK",
            name: "T480-LOCK",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::IgnoreDigivolveRequirements,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        let treat_as_red5 = RequirementMode::source_treated_as(SourceAs {
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: 5,
        });
        for (source, into, cards, requirements, digivolves) in [
            (
                "T480-S-LEVEL",
                "T480-L4",
                vec![&IGNORE_LEVEL, &FROM_LV4],
                RequirementMode::IGNORE_LEVEL,
                false,
            ),
            (
                "T480-T-RED",
                "T480-R5",
                vec![&TREAT_AS_RED, &FROM_RED_LV5],
                treat_as_red5,
                true,
            ),
            (
                "T480-S-ALL",
                "T480-NL",
                vec![&IGNORE_ALL_NO_LINE, &NO_LINE],
                RequirementMode::IGNORE_ALL,
                false,
            ),
            // The other half of Q1741: the lock only takes the WAIVER away. A source that meets
            // the printed line as it stands ignores nothing, so the effect still digivolves —
            // 「進化条件を無視できない」 forbids ignoring, not the effect.
            (
                "T480-S-LEVELOK",
                "T480-L4R",
                vec![&IGNORE_LEVEL_MET, &FROM_LV3_RED],
                RequirementMode::IGNORE_LEVEL,
                true,
            ),
        ] {
            let mut all = cards.clone();
            all.push(&PLAIN_LV3);
            all.push(&LOCK);
            let reg = registry(all);
            let mut game = board(&[source], &[into]);
            game.memory = 8;
            // The lock sits on the opponent's board — §8-1-2-2's 「お互いは」.
            game.players[1].battle.push(inst(20, &["T480-LOCK"]));
            let listed = {
                let mut probe = game.clone();
                let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
                !sim.reader()
                    .effect_digivolve_candidates(
                        0,
                        1,
                        CardZone::Hand,
                        &requirements,
                        LineScope::PrintedRequirements,
                        None,
                        true,
                        &|_| true,
                    )
                    .is_empty()
            };
            let mut e = Engine::new(game, &reg);
            activate(&mut e, &[]);
            let did = e.committed().players[0].battle[0].stack().len() > 1;
            assert_eq!(
                did, digivolves,
                "{source}: the lock stops what IGNORES a requirement (Q1741) and leaves what ADDS \
                 information to meet one (Q1743)"
            );
            assert_eq!(
                listed, did,
                "{source}: query {listed}, op {did} under the lock"
            );
        }
    }
    // A locked SOURCE is a source-legality question, not a line question, so even the
    // all-ignoring mode must not list a card the executor will refuse (§8-1-2-2 leaves the lock
    // standing; Q2259/Q2260 for the breeding half).
    {
        let reg = registry(vec![&IGNORE_ALL_NO_LINE, &NO_LINE, &PLAIN_LV3]);
        let mut game = board(&["T480-S-ALL"], &["T480-NL"]);
        game.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        let listed = {
            let mut probe = game.clone();
            let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
            !sim.reader()
                .effect_digivolve_candidates(
                    0,
                    1,
                    CardZone::Hand,
                    &RequirementMode::IGNORE_ALL,
                    LineScope::PrintedRequirements,
                    None,
                    true,
                    &|_| true,
                )
                .is_empty()
        };
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let did = e.committed().players[0].battle[0].stack().len() > 1;
        assert!(!did, "a locked source does not digivolve");
        assert_eq!(listed, did, "a locked source must not be listed either");
    }
    for case in cases {
        let mut cards = case.cards.clone();
        cards.push(&PLAIN_LV3);
        let reg = registry(cards);
        let mut game = board(&[case.source], &[case.into]);
        game.memory = case.memory;
        // What the query says a card file may offer.
        let listed = {
            let mut probe = game.clone();
            let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
            sim.reader()
                .effect_digivolve_candidates(
                    0,
                    1,
                    CardZone::Hand,
                    &case.requirements,
                    case.lines,
                    case.cap,
                    true,
                    &|_| true,
                )
                .contains(&0)
        };
        // What the op actually does on the same board.
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let digivolved = e.committed().players[0].battle[0].stack().len() > 1;
        assert_eq!(
            listed, digivolved,
            "{}: the query says {listed} and the op did {digivolved}",
            case.source
        );
    }
}

// ─────────── the printed Tamer-source row is a printed requirement ───────────

/// A ＜Hybrid＞ whose requirement box prints a Lv.3 row AND the Tamer row the dump records as a
/// second entry with no level (BT18-022's shape): blue/red for 3.
static HYBRID_BLUE: CardDef = CardDef {
    number: "T480-HYB",
    name: "T480-HYB",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[],
    form: Form::Hybrid,
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: None,

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

macro_rules! tamer_of_colour {
    ($ident:ident, $number:literal, $colour:expr, $zone:expr, $build:expr) => {
        static $ident: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Tamer,
            colors: &[$colour],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        let Some(index) = ctx
                            .effect_digivolve_candidates(
                                &me,
                                $zone,
                                &RequirementMode::RESPECT,
                                LineScope::PrintedRequirements,
                                None,
                                &|d| d.matches_name(&crate::NameRef::test_exact("T480-HYB")),
                            )
                            .first()
                            .copied()
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![$build(
                            ctx.controller,
                            me,
                            index,
                        )]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
    };
}

fn hybrid_from_hand<I: crate::IdentityFamily>(
    controller: Pid,
    target: I::Instance,
    hand_index: usize,
) -> crate::OpData<I> {
    crate::OpData::EffectDigivolveFromHand {
        controller,
        target,
        hand_index,
        payment: Payment::FULL,
        requirements: RequirementMode::RESPECT,
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }
}

fn hybrid_from_trash<I: crate::IdentityFamily>(
    controller: Pid,
    target: I::Instance,
    trash_index: usize,
) -> crate::OpData<I> {
    crate::OpData::EffectDigivolveFromTrash {
        controller,
        target,
        trash_index,
        payment: Payment::FULL,
        requirements: RequirementMode::RESPECT,
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }
}

tamer_of_colour!(
    TAMER_BLUE_HAND,
    "T480-TB",
    Color::Blue,
    CardZone::Hand,
    hybrid_from_hand
);
tamer_of_colour!(
    TAMER_YELLOW_HAND,
    "T480-TY",
    Color::Yellow,
    CardZone::Hand,
    hybrid_from_hand
);
tamer_of_colour!(
    TAMER_BLUE_TRASH,
    "T480-TBT",
    Color::Blue,
    CardZone::Trash,
    hybrid_from_trash
);

/// The Tamer-source row is printed on the ＜Hybrid＞'s own requirement box, so a Tamer of a colour
/// that row names digivolves under `PrintedRequirements` — from the hand and from the trash alike
/// (the row carries no zone of its own). A Tamer of a colour the row does not name does not.
#[test]
fn a_printed_tamer_row_is_part_of_the_printed_requirements() {
    for (tamer, zone, digivolves) in [
        (&TAMER_BLUE_HAND, "hand", true),
        (&TAMER_YELLOW_HAND, "hand", false),
        (&TAMER_BLUE_TRASH, "trash", true),
    ] {
        let reg = registry(vec![tamer, &HYBRID_BLUE, &PLAIN_LV3]);
        let mut game = board(&[tamer.number], &[]);
        game.memory = 8;
        if zone == "hand" {
            game.players[0].hand = vec!["T480-HYB".into()];
        } else {
            game.players[0].trash = vec!["T480-HYB".into()];
        }
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        let g = e.committed();
        if digivolves {
            assert_eq!(
                g.players[0].battle[0].stack(),
                [tamer.number, "T480-HYB"],
                "{}: the printed Tamer row accepts this source",
                tamer.number
            );
            assert_eq!(g.memory, 5, "the printed row's cost 3 is paid");
        } else {
            assert_eq!(g.players[0].battle[0].stack(), [tamer.number]);
            assert_eq!(g.memory, 8);
        }
    }
}

/// The BT18-026 shape: a Tamer whose own effect digivolves IT into a hand card ignoring the
/// digivolution requirements. Nothing in that sentence treats it as a Digimon.
static IGNORE_ALL_TAMER: CardDef = CardDef {
    number: "T480-T-ALL",
    name: "T480-T-ALL",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-NL",
                    Payment::Specified(3),
                    RequirementMode::IGNORE_ALL,
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// BT13-007 King Drasil_7D6, 「自分のデジモン全ては進化できない」, asks what THIS digivolution
/// treats the source as — not the card type the source prints. **Q2260** blocks the
/// treat-the-Tamer-as-a-Digimon line; **Q2261** leaves a digivolution taken directly from a Tamer
/// source alone; **Q2259** says only that DNA/burst are covered, so it does not widen to every
/// Tamer. Evidence B (inferred from the card text and the neighbouring rulings, not a ruling on
/// this combination). One predicate answers for the candidate list and for the op, so the two
/// cannot disagree.
#[test]
fn the_breeding_lock_reads_what_this_digivolution_treats_the_source_as() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    let treat_as_red5 = RequirementMode::source_treated_as(SourceAs {
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: 5,
    });
    for (source, into, cards, requirements, digivolves) in [
        // A Digimon source: blocked whatever it ignores.
        (
            "T480-S-ALL",
            "T480-NL",
            vec![&IGNORE_ALL_NO_LINE, &NO_LINE],
            RequirementMode::IGNORE_ALL,
            false,
        ),
        // A Tamer this digivolution treats as a Digimon: blocked exactly like the spirit line.
        (
            "T480-T-RED",
            "T480-R5",
            vec![&TREAT_AS_RED, &FROM_RED_LV5],
            treat_as_red5,
            false,
        ),
        // A Tamer nothing treats as a Digimon: it digivolves.
        (
            "T480-T-ALL",
            "T480-NL",
            vec![&IGNORE_ALL_TAMER, &NO_LINE],
            RequirementMode::IGNORE_ALL,
            true,
        ),
    ] {
        for king_in_breeding in [false, true] {
            let mut all = cards.clone();
            all.push(&PLAIN_LV3);
            all.push(king);
            let reg = registry(all);
            let mut game = board(&[source], &[into]);
            game.memory = 8;
            if king_in_breeding {
                game.players[0].breeding.push(inst(2, &["BT13-007"]));
            }
            let listed = {
                let mut probe = game.clone();
                let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
                !sim.reader()
                    .effect_digivolve_candidates(
                        0,
                        1,
                        CardZone::Hand,
                        &requirements,
                        LineScope::PrintedRequirements,
                        None,
                        true,
                        &|_| true,
                    )
                    .is_empty()
            };
            let mut e = Engine::new(game, &reg);
            activate(&mut e, &[]);
            let did = e.committed().players[0].battle[0].stack().len() > 1;
            assert_eq!(
                listed, did,
                "{source} (king in breeding: {king_in_breeding}): query {listed}, op {did}"
            );
            assert_eq!(
                did,
                !king_in_breeding || digivolves,
                "{source} (king in breeding: {king_in_breeding})"
            );
        }
    }
}

/// The SAME ＜Hybrid＞ requirement box, printed the other way: an EFFECT box that reads the Tamer
/// as a Lv.3 Digimon (BT7-011's shape).
static HYBRID_TREAT_AS: CardDef = CardDef {
    number: "T480-HYBT",
    name: "T480-HYBT",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[],
    form: Form::Hybrid,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: None,

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

/// BT13-007 King Drasil_7D6 bars "all of your Digimon" from digivolving, and the two Tamer-source
/// printings answer it differently. **Q2913** (BT18-011, evidence A): "No, it digivolves from the
/// Tamer as-is. It isn't treated as a Digimon that digivolves… In addition, this digivolution
/// requirement can be used to digivolve a Tamer even if a 'Digimon can't digivolve' effect
/// activates." — so the REQUIREMENT box's own from-a-Tamer row goes through (Q2261 from the lock's
/// side). **Q2260** is the other printing: the EFFECT box's 「として扱い」 row reads the Tamer as a
/// Digimon and the lock voids it. Both the effect op and the player's own Digivolve action.
#[test]
fn the_breeding_lock_takes_the_treat_as_row_and_leaves_the_printed_tamer_row() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    for king_in_breeding in [false, true] {
        // (a) the effect op, on the printed requirement row.
        let reg = registry(vec![&TAMER_BLUE_HAND, &HYBRID_BLUE, &PLAIN_LV3, king]);
        let mut game = board(&["T480-TB"], &["T480-HYB"]);
        game.memory = 8;
        if king_in_breeding {
            game.players[0].breeding.push(inst(2, &["BT13-007"]));
        }
        let listed = {
            let mut probe = game.clone();
            let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
            !sim.reader()
                .effect_digivolve_candidates(
                    0,
                    1,
                    CardZone::Hand,
                    &RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                    None,
                    true,
                    &|_| true,
                )
                .is_empty()
        };
        let mut e = Engine::new(game, &reg);
        activate(&mut e, &[]);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            ["T480-TB", "T480-HYB"],
            "the printed from-a-Tamer row digivolves under the lock (king: {king_in_breeding})"
        );
        assert!(
            listed,
            "the candidate query says the same (king: {king_in_breeding})"
        );

        // (b) the player's own Digivolve action, on the same row and on the treat-as twin.
        for (into, digivolves) in [("T480-HYB", true), ("T480-HYBT", !king_in_breeding)] {
            let reg = registry(vec![
                &TAMER_BLUE_HAND,
                &HYBRID_BLUE,
                &HYBRID_TREAT_AS,
                &PLAIN_LV3,
                king,
            ]);
            let mut game = board(&["T480-TB"], &[into]);
            game.memory = 8;
            if king_in_breeding {
                game.players[0].breeding.push(inst(2, &["BT13-007"]));
            }
            assert_eq!(
                crate::sim::Reader::new(&game, &reg).can_digivolve(0, 0, 1),
                digivolves,
                "{into} via Action::Digivolve (king: {king_in_breeding})"
            );
            let mut e = Engine::new(game, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Number(0));
            }
            assert_eq!(
                e.committed().players[0].battle[0].stack().len() > 1,
                digivolves,
                "{into} really digivolved? (king: {king_in_breeding})"
            );
        }
    }
}

/// A board observer worded about a DIGIMON digivolving — the subject Q2913 silences.
static OBS_DIGIMON: CardDef = CardDef {
    number: "T480-OBSD",
    name: "T480-OBSD",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WhenYouDigivolve,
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
    ..CardDef::EMPTY
};

/// The ＜Hybrid＞ again, with a `[When Digivolving]` of its own.
static HYBRID_OWN_BOX: CardDef = CardDef {
    number: "T480-HYBO",
    name: "T480-HYBO",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[],
    form: Form::Hybrid,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: None,

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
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
    ..CardDef::EMPTY
};
/// The ＜Hybrid＞'s own Tamer, picking it out of the hand by name.
static TAMER_OWN_BOX: CardDef = CardDef {
    number: "T480-TBO",
    name: "T480-TBO",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(index) = ctx
                    .effect_digivolve_candidates(
                        &me,
                        CardZone::Hand,
                        &RequirementMode::RESPECT,
                        LineScope::PrintedRequirements,
                        None,
                        &|d| d.matches_name(&crate::NameRef::test_exact("T480-HYBO")),
                    )
                    .first()
                    .copied()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![hybrid_from_hand(
                    ctx.controller,
                    me,
                    index,
                )]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// **Q2913**: the printed from-a-Tamer row removes only the observers worded about a DIGIMON
/// digivolving — 「テイマーのまま進化します」, so the Tamer DID digivolve and §15-4-2 still reaches a
/// box whose printed subject names a Tamer. The EFFECT-box 「として扱い」 row reads the source as a
/// Digimon, so there every observer fires (Q1159).
#[test]
fn a_printed_tamer_row_silences_only_the_digimon_subject_observers() {
    let bokomon = crate::cards::card("BT7-081").expect("BT7-081 is registered"); // Tamer subject
    let koichi = crate::cards::card("BT18-010").expect("BT18-010 is registered"); // union subject
    for (into, dest, treats_as_digimon) in [
        ("T480-HYB", &HYBRID_BLUE, false),
        ("T480-HYBT", &HYBRID_TREAT_AS, true),
    ] {
        for (observer, delta, fires_on_a_printed_row) in [
            (&OBS_DIGIMON, 1, false),
            (bokomon, 2, true),
            (koichi, 1, true),
        ] {
            let reg = registry(vec![&TAMER_BLUE_HAND, dest, &PLAIN_LV3, observer]);
            let mut game = board(&["T480-TB"], &[into]);
            game.memory = 8;
            game.players[0].battle.push(inst(5, &[observer.number]));
            let mut e = Engine::new(game, &reg);
            // The player's own Digivolve action reaches both rows from the same board.
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 12 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let g = e.committed();
            assert_eq!(
                g.players[0].battle[0].stack(),
                ["T480-TB", into],
                "{}: the digivolution itself happens either way",
                observer.number
            );
            let gained = if treats_as_digimon || fires_on_a_printed_row {
                delta
            } else {
                0
            };
            assert_eq!(
                g.memory,
                8 - 3 + gained,
                "{} on {into} (source read as a Digimon: {treats_as_digimon})",
                observer.number
            );
        }
    }
}

/// The rest of the digivolution is untouched by that suppression: the §8-1-3 draw is taken and the
/// arriving card's OWN `[When Digivolving]` resolves — Q2913 removes observers, not the digivolve.
#[test]
fn the_printed_tamer_row_still_draws_and_runs_the_arriving_cards_own_box() {
    let reg = registry(vec![&TAMER_OWN_BOX, &HYBRID_OWN_BOX, &PLAIN_LV3]);
    let mut game = board(&["T480-TBO"], &["T480-HYBO"]);
    game.memory = 8;
    let deck_before = game.players[0].deck.len();
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-TBO", "T480-HYBO"]);
    assert_eq!(
        g.players[0].deck.len(),
        deck_before - 1,
        "§8-1-3: the digivolution bonus draw is taken (Q2914)"
    );
    assert_eq!(g.memory, 8 - 3 + 1, "its own [When Digivolving] resolved");
}

/// BT17-011's shape: the requirement box prints its own from-a-Tamer row AND the effect box prints
/// 「…のテイマーを赤のLv.3のデジモンとして扱い進化できる」. Both lines are offered (§8-1-2-1), and the
/// answer to "was a Digimon digivolving" is the LINE's, not the card's.
static HYBRID_BOTH_ROWS: CardDef = CardDef {
    number: "T480-HYBB",
    name: "T480-HYBB",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[],
    form: Form::Hybrid,
    digivolve: &[DigivolveReq {
        name_exact: Some("T480-TB"),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: None,

        cost: SpiritCost::Memory(4),

        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

/// One card, two Tamer-source lines, opposite answers. **Q2913** for the printed row (the Tamer
/// digivolves as-is, so a 「自分のデジモンが進化したとき」 observer stays quiet and BT13-007's lock
/// does not reach it); **Q2260** for the 「として扱い」 row (a Digimon digivolved, observers fire,
/// the lock voids the line). Reading the DESTINATION CARD cannot tell these apart.
#[test]
fn the_chosen_line_decides_whether_a_digimon_digivolved() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    // Without the lock: both lines are on offer and the pick decides.
    for (pick, observer_fires, paid) in [(0, false, 2), (1, true, 4)] {
        let reg = registry(vec![
            &TAMER_BLUE_HAND,
            &HYBRID_BOTH_ROWS,
            &PLAIN_LV3,
            &OBS_DIGIMON,
        ]);
        let mut game = board(&["T480-TB"], &["T480-HYBB"]);
        game.memory = 8;
        game.players[0].battle.push(inst(5, &["T480-OBSD"]));
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision,
            "both lines are offered"
        );
        assert!(matches!(
            e.decision().expect("d").kind,
            DecisionKind::ChooseMode { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Number(pick)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(g.players[0].battle[0].stack(), ["T480-TB", "T480-HYBB"]);
        assert_eq!(
            g.memory,
            8 - paid + i32::from(observer_fires),
            "line {pick}: the Digimon-subject observer fires only on the treat-as row"
        );
    }
    // With King Drasil in breeding the treat-as row is gone (Q2260) and the printed row stays
    // (Q2913), so there is nothing left to choose and the digivolution still happens.
    let reg = registry(vec![
        &TAMER_BLUE_HAND,
        &HYBRID_BOTH_ROWS,
        &PLAIN_LV3,
        &OBS_DIGIMON,
        king,
    ]);
    let mut game = board(&["T480-TB"], &["T480-HYBB"]);
    game.memory = 8;
    game.players[0].battle.push(inst(5, &["T480-OBSD"]));
    game.players[0].breeding.push(inst(2, &["BT13-007"]));
    let mut e = Engine::new(game, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::Idle,
        "only the printed row is left, so no line question is asked"
    );
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-TB", "T480-HYBB"]);
    assert_eq!(g.memory, 8 - 2, "the printed row's cost, and no observer");
}

/// The other 「として扱い」 shape: the sentence hands the line matcher a card type
/// (`SourceTreatedAs`), and the Tamer then meets an ORDINARY printed row. **Q2260** reads that as a
/// Digimon digivolving just like the ＜Hybrid＞ spirit row — the same reading BT13-007's lock uses —
/// so a 「自分のデジモンが進化したとき」 observer fires.
#[test]
fn a_treated_as_source_is_a_digimon_digivolving_for_the_board_observers() {
    let reg = registry(vec![&TREAT_AS_RED, &FROM_RED_LV5, &PLAIN_LV3, &OBS_DIGIMON]);
    let mut game = board(&["T480-T-RED"], &["T480-R5"]);
    game.memory = 8;
    game.players[0].battle.push(inst(5, &["T480-OBSD"]));
    let mut e = Engine::new(game, &reg);
    activate(&mut e, &[]);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-T-RED", "T480-R5"]);
    assert_eq!(
        g.memory,
        8 - 4 + 1,
        "paid the red Lv.5 line and the Digimon-subject observer fired"
    );
}

/// BT18-018's shape: the requirement box prints an ordinary red Lv.5 row AND its own
/// 「神原拓也」 row, so a 「として扱い」 effect can reach it by either line.
static DUAL_LINE_DEST: CardDef = CardDef {
    number: "T480-DUAL",
    name: "T480-DUAL",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("T480-TAKUYA"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    ..CardDef::EMPTY
};

/// BT7-085's shape: 「このテイマーを赤のLv.5のデジモンとして扱い…進化できる」.
static TAKUYA_TREAT_AS: CardDef = CardDef {
    number: "T480-TAKUYA",
    name: "T480-TAKUYA",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-DUAL",
                    Payment::FULL,
                    RequirementMode::source_treated_as(SourceAs {
                        card_type: CardType::Digimon,
                        colors: &[Color::Red],
                        level: 5,
                    }),
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// 「として扱い」 governs the whole digivolution, not just the line that needed it: with both rows
/// on offer the observers fire either way. **An inference, evidence grade B** (user adjudication
/// 2026-09-21) — picking a line picks which requirement and cost apply, and nothing cancels the
/// "treat it as a Digimon" the effect spells out. Q6583 answers the row met WITHOUT such an effect.
#[test]
fn a_treat_as_effect_governs_whichever_line_the_player_picks() {
    for (pick, paid) in [(0, 4), (1, 5)] {
        let reg = registry(vec![
            &TAKUYA_TREAT_AS,
            &DUAL_LINE_DEST,
            &PLAIN_LV3,
            &OBS_DIGIMON,
        ]);
        let mut game = board(&["T480-TAKUYA"], &["T480-DUAL"]);
        game.memory = 12;
        game.players[0].battle.push(inst(5, &["T480-OBSD"]));
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "both printed rows accept this treated-as source"
        );
        assert!(matches!(
            e.decision().expect("d").kind,
            DecisionKind::ChooseMode { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Number(pick)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(g.players[0].battle[0].stack(), ["T480-TAKUYA", "T480-DUAL"]);
        assert_eq!(
            g.memory,
            12 - paid + 1,
            "line {pick}: the Digimon-subject observer fires on either row"
        );
    }
}

/// The lock half of the same inference: BT13-007 bars a 「として扱い」 digivolution (**Q2260**), and
/// it bars the whole effect — the destination's own 「神原拓也」 row is not a way around it, because
/// the effect still says the source is a Digimon.
#[test]
fn the_breeding_lock_bars_a_treat_as_effect_on_either_line() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    let reg = registry(vec![
        &TAKUYA_TREAT_AS,
        &DUAL_LINE_DEST,
        &PLAIN_LV3,
        &OBS_DIGIMON,
        king,
    ]);
    let mut game = board(&["T480-TAKUYA"], &["T480-DUAL"]);
    game.memory = 12;
    game.players[0].battle.push(inst(5, &["T480-OBSD"]));
    game.players[0].breeding.push(inst(2, &["BT13-007"]));
    let mut e = Engine::new(game, &reg);
    // No line question at all: the source cannot digivolve, so neither row is offered.
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let g = e.committed();
    assert_eq!(g.players[0].battle[0].stack(), ["T480-TAKUYA"]);
    assert_eq!(g.players[0].hand, ["T480-DUAL"], "the card stayed in hand");
    assert_eq!(g.memory, 12, "nothing was paid and no observer fired");
}

/// The control: the SAME destination row, reached by the player's own Digivolve action with no
/// 「として扱い」 effect in play. **Q2913** / **Q6583** — the Tamer digivolves as such, so the lock
/// does not reach it and a 「自分のデジモンが進化したとき」 observer stays quiet.
#[test]
fn the_destinations_own_tamer_row_is_not_a_digimon_digivolving() {
    for king_in_breeding in [false, true] {
        let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
        let reg = registry(vec![
            &TAKUYA_TREAT_AS,
            &DUAL_LINE_DEST,
            &PLAIN_LV3,
            &OBS_DIGIMON,
            king,
        ]);
        let mut game = board(&["T480-TAKUYA"], &["T480-DUAL"]);
        game.memory = 12;
        game.players[0].battle.push(inst(5, &["T480-OBSD"]));
        if king_in_breeding {
            game.players[0].breeding.push(inst(2, &["BT13-007"]));
        }
        let mut e = Engine::new(game, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let g = e.committed();
        assert_eq!(
            g.players[0].battle[0].stack(),
            ["T480-TAKUYA", "T480-DUAL"],
            "the printed 「神原拓也」 row works under the lock too (king: {king_in_breeding})"
        );
        assert_eq!(
            g.memory, 7,
            "paid the row's 5 and no observer fired (king: {king_in_breeding})"
        );
    }
}

/// BT18-018's real shape: the destination's from-a-Tamer row is a `digivolve_onto_tamer` row that
/// does NOT treat the Tamer as a Digimon (`SpiritCost::Memory(5)` behind five under-cards), beside
/// an ordinary red Lv.5 printed row.
static SPIRIT_ROW_DEST: CardDef = CardDef {
    number: "T480-SPD",
    name: "T480-SPD",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 5,
        },
        names: &["T480-TAKUYA2"],

        cost: SpiritCost::Memory(5),
        min_under_cards: 5,
        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

/// BT7-085's shape again, aimed at [`SPIRIT_ROW_DEST`].
static TAKUYA_TREAT_AS_SPIRIT: CardDef = CardDef {
    number: "T480-TAKUYA2",
    name: "T480-TAKUYA2",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                from_hand(
                    ctx,
                    "T480-SPD",
                    Payment::FULL,
                    RequirementMode::source_treated_as(SourceAs {
                        card_type: CardType::Digimon,
                        colors: &[Color::Red],
                        level: 5,
                    }),
                    LineScope::PrintedRequirements,
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// The same ruling on the board it was adjudicated for: BT7-085 → BT18-018, whose from-a-Tamer row
/// is a `digivolve_onto_tamer` row with `treats_tamer_as_digimon: false`. That row has no guard of
/// its own against BT13-007's lock — the SOURCE-legality answer is what stops it, and both scans
/// read the same one.
#[test]
fn a_treat_as_effect_meeting_a_spirit_row_answers_the_same_way() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    let board_with = |king_in_breeding: bool| {
        // Five under-cards, so the row's `min_under_cards` is met.
        let mut game = board(&["T480-P3"], &["T480-SPD"]);
        game.players[0].battle[0] = Instance::new(
            1,
            [
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-TAKUYA2",
            ]
            .iter()
            .map(|c| c.to_string())
            .collect(),
        );
        game.memory = 12;
        game.players[0].battle.push(inst(5, &["T480-OBSD"]));
        if king_in_breeding {
            game.players[0].breeding.push(inst(2, &["BT13-007"]));
        }
        game
    };
    let reg = registry(vec![
        &TAKUYA_TREAT_AS_SPIRIT,
        &SPIRIT_ROW_DEST,
        &PLAIN_LV3,
        &OBS_DIGIMON,
        king,
    ]);
    // No lock: both lines are offered and the mode governs either pick.
    for (pick, paid) in [(0, 4), (1, 5)] {
        let mut e = Engine::new(board_with(false), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the printed row and the Tamer row are both on offer"
        );
        assert_eq!(e.answer_choice(Answer::Number(pick)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(
            g.players[0].battle[0].stack_top().map(String::as_str),
            Some("T480-SPD")
        );
        assert_eq!(
            g.memory,
            12 - paid + 1,
            "line {pick}: the Digimon-subject observer fires on either row"
        );
    }
    // Lock live: the whole effect is refused, so neither row is offered.
    let mut e = Engine::new(board_with(true), &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let g = e.committed();
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("T480-TAKUYA2"),
        "nothing digivolved"
    );
    assert_eq!(g.players[0].hand, ["T480-SPD"], "the card stayed in hand");
    assert_eq!(g.memory, 12, "nothing was paid and no observer fired");
}

/// The enumeration itself, not the op that calls it: `printed_effect_digivolve_lines` must offer
/// NOTHING for a source the lock refuses — including its spirit branch, which has no guard of its
/// own against a `treats_tamer_as_digimon: false` row. The two ops reach this through their own
/// source check, so only a direct read can hold the enumeration to the same answer.
#[test]
fn the_line_enumeration_offers_nothing_for_a_refused_source() {
    let king = crate::cards::card("BT13-007").expect("BT13-007 is registered");
    let reg = registry(vec![
        &TAKUYA_TREAT_AS_SPIRIT,
        &SPIRIT_ROW_DEST,
        &PLAIN_LV3,
        king,
    ]);
    let treat_as = RequirementMode::source_treated_as(SourceAs {
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: 5,
    });
    for (king_in_breeding, lines) in [(false, 2usize), (true, 0)] {
        let mut game = board(&["T480-P3"], &["T480-SPD"]);
        game.players[0].battle[0] = Instance::new(
            1,
            [
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-P3",
                "T480-TAKUYA2",
            ]
            .iter()
            .map(|c| c.to_string())
            .collect(),
        );
        game.memory = 12;
        if king_in_breeding {
            game.players[0].breeding.push(inst(2, &["BT13-007"]));
        }
        let mut probe = game.clone();
        let sim = crate::sim::Sim::new(&mut probe, &reg, &[]);
        let reader = sim.reader();
        let into = reg.get("T480-SPD").expect("the destination is registered");
        let query = reader.line_query_for(&treat_as, None, true);
        assert_eq!(
            reader
                .printed_effect_digivolve_lines(
                    0,
                    into,
                    1,
                    crate::sim::digivolve::DigivolveOrigin::Hand,
                    query
                )
                .len(),
            lines,
            "king in breeding: {king_in_breeding}"
        );
    }
}
