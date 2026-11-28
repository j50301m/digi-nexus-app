//! Public evolution flows with exact current source play-cost conditions.
use crate::cards::prelude::{Duration, Op, Outcome, Payment};
use crate::state_selection_test_support::{answer, input};
use crate::*;

const fn source(number: &'static str, play_cost: CardNumber<i32>) -> CardDef {
    CardDef {
        number,
        name: "ケレスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost,
        ..CardDef::EMPTY
    }
}
static ELEVEN: CardDef = source("T584-ELEVEN", CardNumber::new(11));
static TWELVE: CardDef = source("T584-TWELVE", CardNumber::new(12));
static THIRTEEN: CardDef = source("T584-THIRTEEN", CardNumber::new(13));
static ABSENT: CardDef = source("T584-ABSENT", CardNumber::ABSENT);
static INTO: CardDef = CardDef {
    number: "T584-INTO",
    name: "Exact target",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[DigivolveReq {
        name_exact: Some("ケレスモン"),
        source_play_cost: Some(PlayCostBound::Exactly(12)),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
static PLUS: CardDef = CardDef {
    number: "T584-PLUS",
    name: "Increase source cost",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::ModifyPlayCost {
                    iid: ctx.game.test_reference(1),
                    delta: 1,
                    duration: Duration::ThisTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static MINUS: CardDef = CardDef {
    number: "T584-MINUS",
    name: "Decrease source cost",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::ModifyPlayCost {
                    iid: ctx.game.test_reference(1),
                    delta: -1,
                    duration: Duration::ThisTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static EFFECT: CardDef = CardDef {
    number: "T584-EFFECT",
    name: "Effect evolution",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                !ctx.effect_digivolve_candidates(
                    &ctx.game.test_reference(1),
                    CardZone::Hand,
                    &RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                    None,
                    &|d| d.is_digimon_card(),
                )
                .is_empty()
            })),
            run: |ctx| {
                let target = ctx.game.test_reference(1);
                let indices = ctx.effect_digivolve_candidates(
                    &target,
                    CardZone::Hand,
                    &RequirementMode::RESPECT,
                    LineScope::PrintedRequirements,
                    None,
                    &|d| d.is_digimon_card(),
                );
                Ok(indices.first().map_or(Outcome::Nothing, |index| {
                    Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target,
                        hand_index: *index,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn setup(seat: Pid, card: &CardDef) -> Game {
    let mut g = Game::new();
    g.turn = seat;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = if seat == 0 { 10 } else { -10 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![ELEVEN.number.into(); 12];
        p.security = vec![SecCard::down(ELEVEN.number.into()); 5];
    }
    g.players[seat].battle = vec![
        Instance::new(1, vec![card.number.into()]),
        Instance::new(2, vec![PLUS.number.into()]),
        Instance::new(3, vec![MINUS.number.into()]),
        Instance::new(4, vec![EFFECT.number.into()]),
    ];
    g.players[seat].hand = vec![INTO.number.into()];
    g
}
fn registry() -> Registry {
    Registry::new(vec![
        &ELEVEN, &TWELVE, &THIRTEEN, &ABSENT, &INTO, &PLUS, &MINUS, &EFFECT,
    ])
}
fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
    for _ in 0..24 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let kind = &e.decision().expect("actual decision").kind;
        let choice = crate::card_test_choices::first_complete_selection(kind);
        step = answer(e, r, choice);
    }
    assert_eq!(step, StepResult::Idle);
    assert!(e.refusals().is_empty(), "{:?}", e.refusals());
}
fn offered(e: &Engine<'_>, r: &Registry, seat: Pid) -> bool {
    legal_actions(e.game(), r)
        .expect("legal actions")
        .contains(&Action::Digivolve {
            player: seat,
            hand_idx: 0,
            target: 1,
        })
}
fn evolve<'r>(e: &mut Engine<'r>, r: &'r Registry, seat: Pid) {
    let step = input(
        e,
        r,
        Ok(Action::Digivolve {
            player: seat,
            hand_idx: 0,
            target: 1,
        }),
    );
    finish(e, r, step);
    assert_eq!(
        e.committed().players[seat].battle[0]
            .stack_top()
            .map(String::as_str),
        Some(INTO.number)
    );
    assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
    assert_eq!(e.committed().players[seat].deck.len(), 11);
}
#[test]
fn exact_cost_accepts_twelve_but_rejects_both_neighbours_and_absence() {
    let r = registry();
    for seat in 0..2 {
        for card in [&ELEVEN, &TWELVE, &THIRTEEN, &ABSENT] {
            let mut e = Engine::new(setup(seat, card), &r);
            assert_eq!(offered(&e, &r, seat), card.number == TWELVE.number);
            if card.number == TWELVE.number {
                evolve(&mut e, &r, seat);
            }
        }
    }
}
#[test]
fn actual_cost_changes_enter_and_leave_the_exact_requirement() {
    let r = registry();
    for seat in 0..2 {
        for (card, driver, accepted) in [
            (&ELEVEN, 2, true),
            (&THIRTEEN, 3, true),
            (&TWELVE, 2, false),
            (&TWELVE, 3, false),
        ] {
            let mut e = Engine::new(setup(seat, card), &r);
            assert_eq!(offered(&e, &r, seat), card.number == TWELVE.number);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: driver }));
            finish(&mut e, &r, step);
            assert_eq!(offered(&e, &r, seat), accepted);
            if accepted {
                evolve(&mut e, &r, seat);
            } else {
                assert_eq!(e.committed().players[seat].hand[0], INTO.number);
            }
        }
    }
}

#[test]
fn effect_evolution_and_ordinary_evolution_read_the_same_current_cost_condition() {
    let r = registry();
    for seat in 0..2 {
        for (card, driver, accepted) in [
            (&ELEVEN, 2, true),
            (&THIRTEEN, 3, true),
            (&TWELVE, 2, false),
            (&TWELVE, 3, false),
        ] {
            let mut e = Engine::new(setup(seat, card), &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: driver }));
            finish(&mut e, &r, step);
            let action = Action::ActivateMain { iid: 4 };
            assert_eq!(
                legal_actions(e.game(), &r)
                    .expect("legal actions")
                    .contains(&action),
                accepted
            );
            assert_eq!(offered(&e, &r, seat), accepted);
            if accepted {
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(INTO.number)
                );
                assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
                assert_eq!(e.committed().players[seat].deck.len(), 11);
            }
        }
    }
}

static DISPLAY: CardDef = CardDef {
    number: "T584-DISPLAY",
    name: "Two printed routes",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            source_play_cost: Some(PlayCostBound::Exactly(12)),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    ..CardDef::EMPTY
};
fn display_engine<'r>(seat: Pid, card: &CardDef, registry: &'r Registry) -> Engine<'r> {
    let mut game = setup(seat, card);
    game.players[seat].hand = vec![DISPLAY.number.into()];
    Engine::new(game, registry)
}
#[test]
fn real_choice_names_exact_twelve_in_four_languages_and_each_line_keeps_its_price() {
    let mut defs = registry().all().to_vec();
    defs.push(&DISPLAY);
    let r = Registry::new(defs);
    for seat in 0..2 {
        for choice in [0, 1] {
            let mut e = display_engine(seat, &TWELVE, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            let DecisionKind::ChooseMode { labels, .. } =
                &e.decision().expect("real line choice").kind
            else {
                panic!("expected the two actual evolution lines")
            };
            assert_eq!(labels.len(), 2);
            for (printed, required) in [
                labels[0].en.as_ref(),
                labels[0].ja.as_ref(),
                labels[0].zh_hant.as_ref(),
                labels[0].zh_hans.as_ref(),
            ]
            .into_iter()
            .zip(["play cost 12", "登場コスト12", "登場消耗值12", "登场费用12"])
            {
                assert!(printed.contains(required), "{printed}");
            }
            let step = answer(&mut e, &r, Answer::Number(choice));
            finish(&mut e, &r, step);
            let cost = if choice == 0 { 2 } else { 5 };
            assert_eq!(
                e.committed().memory,
                if seat == 0 { 10 - cost } else { -10 + cost }
            );
        }
    }
}
