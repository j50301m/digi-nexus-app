use crate::cards::prelude::{Op, OptionUseSource};
use crate::*;

const fn body(number: &'static str, name: &'static str) -> CardDef {
    CardDef {
        number,
        name,
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red, Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
static FILL: CardDef = body("T551-FILL", "フィル");
static TAMER: CardDef = CardDef {
    card_type: CardType::Tamer,
    ..body("T551-TAMER", "テイマー")
};
static DUAL: CardDef = CardDef {
    dual: Some(DualSide {
        name: "Option",
        colors: &[Color::Yellow],
        use_cost: CardNumber::new(2),
        option_effect: &[],
    }),
    option_cost: Some(OptionCost::Everywhere(|c| {
        2 + c.game.security_len(c.controller) as i32
    })),
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |c| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: c.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    dp: CardNumber::new(20000),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..body("T551-DUAL", "デュアル")
};
static RAGNA: CardDef = body("T551-RAGNA", "ラグナロードモン");

// Synthetic card programs exercise the same selection and dispatch boundary as real cards.
static OPTION_USER: CardDef = CardDef {
    colors: &[Color::Yellow, Color::Red, Color::White, Color::Blue],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let labels = [
                    PromptRef::position(0),
                    PromptRef::position(1),
                    PromptRef::position(2),
                    PromptRef::position(3),
                ];
                let origin = ctx.pick_mode_prompt(
                    &[&labels[0], &labels[1], &labels[2], &labels[3]],
                    &labels[0],
                )?;
                let payment = match ctx
                    .pick_mode_prompt(&[&labels[0], &labels[1], &labels[2]], &labels[1])?
                {
                    0 => Payment::FULL,
                    1 => Payment::PrintedCost { discount: 1 },
                    _ => Payment::WithoutPaying,
                };
                if origin == 3 {
                    return Ok(crate::OutcomeData::reveal(
                        ctx.controller,
                        1,
                        RevealRemainder::DeckTop,
                        move |ctx, batch| {
                            let revealed = ctx.revealed(&batch);
                            let selected = cards::common::pick_cards_from_revealed_where(
                                ctx,
                                &revealed,
                                |card| card.is_option_card(),
                                1,
                                1,
                                &PromptRef::position(0),
                            )?;
                            let Some(&offset) = selected.first() else {
                                return Ok(crate::OutcomeData::Nothing);
                            };
                            Ok(crate::OutcomeData::then_sequence(
                                vec![use_option_op(
                                    ctx.controller,
                                    crate::OptionUseSourceData::Revealed {
                                        batch: batch.clone(),
                                        offset,
                                    },
                                    payment,
                                )],
                                move |_, _| {
                                    Ok(crate::OutcomeData::Sequence(vec![
                                        crate::OpData::RouteRevealed {
                                            batch,
                                            routes: vec![],
                                            rest: RevealRemainder::DeckTop,
                                        },
                                    ]))
                                },
                            ))
                        },
                    ));
                }
                let source = match origin {
                    0 => crate::SelectionSourceData::Hand(0),
                    1 => crate::SelectionSourceData::Trash(0),
                    _ => crate::SelectionSourceData::Under {
                        host: ctx.self_iid.clone().unwrap(),
                        position: 0,
                    },
                };
                let selected = ctx.choose_card_sources_prompt(&[source], (1, 1), &labels[2])?;
                let source = match selected.first() {
                    Some(crate::SelectedSourceData::Hand(index)) => {
                        crate::OptionUseSourceData::Hand(*index)
                    }
                    Some(crate::SelectedSourceData::Trash(index)) => {
                        crate::OptionUseSourceData::Trash(*index)
                    }
                    Some(crate::SelectedSourceData::Under(card)) => {
                        crate::OptionUseSourceData::UnderInstance { card: card.clone() }
                    }
                    _ => return Ok(crate::OutcomeData::Nothing),
                };
                Ok(crate::OutcomeData::Sequence(vec![use_option_op(
                    ctx.controller,
                    source,
                    payment,
                )]))
            },
        },
    )],
    ..body("T551-OPTION-USER", "使用")
};

fn use_option_op(player: Pid, source: OptionUseSource, payment: Payment) -> Op {
    crate::OpData::UseOptionFree {
        player,
        source,
        payment,
        used_to_security: false,
        waive_color: false,
    }
}

fn set_option_origin(g: &mut Game, card: &str, origin: usize) {
    g.players[0].battle[0] = Instance::new(1, vec![OPTION_USER.number.into()]);
    match origin {
        0 => g.players[0].hand = vec![card.into()],
        1 => g.players[0].trash = vec![card.into()],
        2 => g.players[0].battle[0].stack_mut().insert(0, card.into()),
        _ => g.players[0].deck = vec![card.into()],
    }
}

fn assert_option_at_origin(g: &Game, card: &str, origin: usize) {
    match origin {
        0 => assert_eq!(g.players[0].hand[0], card),
        1 => assert_eq!(g.players[0].trash[0], card),
        2 => assert_eq!(g.players[0].battle[0].stack()[0], card),
        _ => assert_eq!(g.players[0].deck[0], card),
    }
}

fn use_from_origin<'r>(e: &mut Engine<'r>, r: &'r Registry, origin: usize, payment: i32) {
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        resume_saved(e, r, Answer::Number(origin as i32)),
        StepResult::AwaitDecision
    );
    let step = resume_saved(e, r, Answer::Number(payment));
    finish(e, r, step, false);
}

fn setup() -> (Game, Registry) {
    let mut defs = crate::cards::all_cards();
    defs.extend([&FILL, &TAMER, &DUAL, &RAGNA, &OPTION_USER]);
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 10;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILL.number.into(); 8];
        p.security = vec![SecCard::down(FILL.number.into()); 3];
    }
    g.players[0].battle = vec![Instance::new(1, vec![FILL.number.into()])];
    (g, Registry::new(defs))
}

fn resume_saved<'r>(e: &mut Engine<'r>, r: &'r Registry, answer: Answer) -> StepResult {
    let restored = serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
    *e = Engine::restore(restored, r);
    e.resume(answer)
}

fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, skip: bool) {
    for _ in 0..40 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let kind = &e.decision().unwrap().kind;
        let answer = if skip && matches!(kind, DecisionKind::Optional { .. }) {
            Answer::Optional(None)
        } else {
            match kind.selection_kind() {
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::YesNo if skip => Answer::Bool(false),
                _ => crate::card_test_choices::first_complete_selection(kind),
            }
        };
        let answer = if matches!(kind, DecisionKind::Optional { .. })
            && !matches!(answer, Answer::Optional(_))
        {
            Answer::Optional(Some(Box::new(answer)))
        } else {
            answer
        };
        // Resume each pending choice from a serialized continuation.
        step = resume_saved(e, r, answer);
    }
    assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
}

#[test]
fn hand_information_is_distinct_from_payment_cost_and_printed_other_zones() {
    let (mut g, r) = setup();
    g.players[0].battle.extend([
        Instance::new(2, vec![TAMER.number.into()]),
        Instance::new(3, vec![TAMER.number.into()]),
    ]);
    let burst = r.get("BT2-099").unwrap();
    assert!(
        crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            0,
            CardZone::Hand,
            burst
        ))
        .expect("board query settles")
        .equal_to(7)
    );
    assert!(
        crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            0,
            CardZone::Trash,
            burst
        ))
        .expect("board query settles")
        .equal_to(9)
    );
    assert!(
        crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            1,
            CardZone::Hand,
            burst
        ))
        .expect("board query settles")
        .equal_to(9)
    );
    let blast = r.get("BT7-100").unwrap();
    assert!(
        crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            0,
            CardZone::Hand,
            blast
        ))
        .expect("board query settles")
        .equal_to(5)
    );
    assert!(
        !crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            0,
            CardZone::Hand,
            &FILL
        ))
        .expect("board query settles")
        .exists()
    );
    assert!(
        !crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            2,
            CardZone::Hand,
            burst
        ))
        .expect("board query settles")
        .exists()
    );
}

#[test]
fn continuous_cost_uses_owner_and_preserves_dual_evolution_cost() {
    let (mut g, r) = setup();
    g.players[1]
        .security
        .push(SecCard::down(FILL.number.into()));
    let option = r.get("BT26-097").unwrap();
    for zone in [
        CardZone::Hand,
        CardZone::Trash,
        CardZone::Deck,
        CardZone::Security,
        CardZone::Under,
    ] {
        assert!(
            crate::query_board(&g, 0, |board| board.option_use_cost(&r, 0, zone, option))
                .expect("board query settles")
                .equal_to(5)
        );
        assert!(
            crate::query_board(&g, 0, |board| board.option_use_cost(&r, 1, zone, option))
                .expect("board query settles")
                .equal_to(6)
        );
        assert!(
            crate::query_board(&g, 0, |board| board.option_use_cost(&r, 1, zone, &DUAL))
                .expect("board query settles")
                .equal_to(6)
        );
    }
    assert!(
        !crate::query_board(&g, 0, |board| board.option_use_cost(
            &r,
            0,
            CardZone::Battle,
            &DUAL
        ))
        .expect("board query settles")
        .exists()
    );
    g.players[0].hand = vec![DUAL.number.into()];
    let mut e = Engine::new(g, &r);
    let step = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    finish(&mut e, &r, step, false);
    assert_eq!(e.committed().memory, 8);
}

#[test]
fn used_cost_is_frozen_before_main_changes_the_board() {
    for opponents in [4, 5, 7] {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec!["EX2-019".into(), FILL.number.into()]);
        g.players[1].battle = (0..opponents)
            .map(|i| Instance::new(i + 10, vec![FILL.number.into()]))
            .collect();
        g.players[0].hand = vec!["BT8-097".into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, &r, step, false);
        assert!(e.committed().players[1].battle.is_empty());
        let expected = match opponents {
            4 => 9,
            5 => 9,
            _ => 10,
        };
        assert_eq!(
            e.committed().memory,
            expected,
            "EX2-019 checks the pre-Main cost, not the now-empty board"
        );
    }
}

#[test]
fn payment_override_does_not_lower_the_use_event_card_cost() {
    let (mut g, r) = setup();
    g.players[0].battle[0] = Instance::new(1, vec!["EX2-019".into(), FILL.number.into()]);
    g.players[0].security.truncate(1);
    g.players[0].hand = vec!["BT7-100".into()];
    let mut e = Engine::new(g, &r);
    let step = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    finish(&mut e, &r, step, false);
    assert_eq!(
        e.committed().memory,
        10,
        "pay 1, then gain 1 for a cost-5 card"
    );
}

#[test]
fn dual_option_security_suppression_keeps_the_security_battle() {
    for suppress in [false, true] {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(
            1,
            if suppress {
                vec!["ST13-05".into(), RAGNA.number.into()]
            } else {
                vec![RAGNA.number.into()]
            },
        );
        g.players[1].security = vec![SecCard::down(DUAL.number.into())];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().memory, if suppress { 10 } else { 9 });
        assert!(
            e.committed().players[0].battle.is_empty(),
            "DUAL still battles and defeats the attacker"
        );
        assert!(
            e.committed().players[1]
                .trash
                .iter()
                .any(|id| id == DUAL.number)
        );
    }
}

#[test]
fn effect_uses_share_card_information_and_payment_reductions() {
    static OPTION: CardDef = CardDef {
        number: "T551-PAYMENT",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
        ..CardDef::EMPTY
    };
    let r = Registry::new(vec![&FILL, &OPTION_USER, &OPTION]);
    for origin in 0..4 {
        for (payment, expected) in [(0, 6), (1, 7), (2, 9)] {
            let (mut g, _) = setup();
            g.memory = 9;
            set_option_origin(&mut g, OPTION.number, origin);
            let mut e = Engine::new(g, &r);
            use_from_origin(&mut e, &r, origin, payment);
            assert_eq!(
                e.committed().memory,
                expected,
                "origin {origin}, payment {payment}"
            );
            assert_eq!(e.committed().players[0].trash.as_slice(), [OPTION.number]);
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].battle[0].stack().len(), 1);
            if origin == 3 {
                assert!(e.committed().players[0].deck.is_empty());
            }
        }
    }
}

#[test]
fn dual_security_box_keeps_its_digimon_effect_source() {
    static OPTION_IMMUNE: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
            }),
        }],
        ..body("T551-OPTION-IMMUNE", "保護")
    };
    static DIGIMON_IMMUNE: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..body("T551-DIGIMON-IMMUNE", "保護")
    };
    static SECURITY: CardDef = CardDef {
        dual: Some(DualSide {
            name: "Option",
            colors: &[Color::Yellow],
            use_cost: CardNumber::new(2),
            option_effect: &[],
        }),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        dp: CardNumber::new(1000),
        ..body("T551-SECURITY", "デュアル")
    };
    let r = Registry::new(vec![&OPTION_IMMUNE, &DIGIMON_IMMUNE, &SECURITY, &FILL]);
    for (attacker, survives) in [(&OPTION_IMMUNE, false), (&DIGIMON_IMMUNE, true)] {
        let (mut g, _) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![attacker.number.into()]);
        g.players[1].security = vec![SecCard::down(SECURITY.number.into())];
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        finish(&mut e, &r, step, true);
        assert_eq!(!e.committed().players[0].battle.is_empty(), survives);
    }
}

#[test]
fn unpayable_option_is_not_declared_or_consumed() {
    let (mut g, r) = setup();
    g.memory = 0;
    g.players[0].security = vec![SecCard::down(FILL.number.into()); 9];
    g.players[0].hand = vec!["BT26-097".into()];
    let action = Action::UseOption {
        player: 0,
        hand_idx: 0,
    };
    assert!(
        !crate::legal_actions(&g, &r)
            .expect("board query settles")
            .contains(&action)
    );
    let mut e = Engine::new(g.clone(), &r);
    let before = e.committed().players[0].hand.clone();
    assert_eq!(e.act(action), StepResult::Idle);
    assert_eq!(e.committed().players[0].hand, before);
    assert_eq!(e.committed().memory, 0);
    assert!(e.committed().players[0].trash.is_empty());
    for origin in 0..4 {
        let mut draft = g.clone();
        draft.players[0].hand.clear();
        set_option_origin(&mut draft, "BT26-097", origin);
        let mut e = Engine::new(draft, &r);
        use_from_origin(&mut e, &r, origin, 0);
        assert_eq!(e.committed().memory, 0, "origin {origin}");
        assert_option_at_origin(e.committed(), "BT26-097", origin);
    }
}

#[test]
fn failed_option_payment_keeps_preparation_and_returns_each_origin() {
    static REDUCER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldBeUsed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: c.controller,
                            delta: -2,
                        },
                    ]))
                },
            },
        )],
        ..body("T551-WOULD", "準備")
    };
    static OPTION: CardDef = CardDef {
        number: "T551-UNPAYABLE",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    let r = Registry::new(vec![&FILL, &OPTION_USER, &REDUCER, &OPTION]);
    for origin in 0..4 {
        let (mut g, _) = setup();
        g.memory = 0;
        set_option_origin(&mut g, OPTION.number, origin);
        g.players[0]
            .battle
            .push(Instance::new(2, vec![REDUCER.number.into()]));
        let mut e = Engine::new(g, &r);
        use_from_origin(&mut e, &r, origin, 0);
        assert_eq!(
            e.committed().memory,
            -2,
            "preparation ran without payment, origin {origin}"
        );
        assert_option_at_origin(e.committed(), OPTION.number, origin);
    }
}

#[test]
fn needed_would_use_reduction_cannot_be_skipped() {
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T551-BLUE", "青")
    };
    let (mut g, _) = setup();
    let mut defs = crate::cards::all_cards();
    defs.extend([&FILL, &BLUE]);
    let r = Registry::new(defs);
    g.memory = -3;
    g.players[0].hand = vec!["BT12-102".into()];
    g.players[0].battle = vec![
        Instance::new(1, vec![BLUE.number.into()]),
        Instance::new(2, vec![BLUE.number.into()]),
    ];
    let action = Action::UseOption {
        player: 0,
        hand_idx: 0,
    };
    assert!(
        crate::legal_actions(&g, &r)
            .expect("board query settles")
            .contains(&action)
    );
    let mut e = Engine::new(g, &r);
    assert_eq!(e.act(action), StepResult::AwaitDecision);
    assert_eq!(
        resume_saved(&mut e, &r, Answer::Optional(None)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().unwrap().prompt.answer_rejection,
        Some(AnswerRejection::CannotCompletePayment)
    );
    finish(&mut e, &r, StepResult::AwaitDecision, false);
    assert_eq!(e.committed().memory, -9);
    assert_eq!(e.committed().players[0].battle.len(), 1);
    assert!(e.committed().players[0].hand.is_empty());
}

// Synthetic paid use from another zone checks the wording boundary: BT21-093 has
// no hand restriction, whereas BT12-102 explicitly requires use from the hand.
#[test]
fn nonhand_option_gets_its_unrestricted_would_use_reduction() {
    for origin in 1..4 {
        let (mut g, r) = setup();
        set_option_origin(&mut g, "BT21-093", origin);
        let mut e = Engine::new(g, &r);
        use_from_origin(&mut e, &r, origin, 0);
        assert_eq!(e.committed().memory, 6, "pay 8 minus 4, origin {origin}");
        assert_eq!(e.committed().players[0].battle.len(), 2);
    }
}

#[test]
fn nonhand_option_does_not_get_a_hand_only_would_use_reduction() {
    for origin in 1..4 {
        let (mut g, r) = setup();
        set_option_origin(&mut g, "BT12-102", origin);
        g.players[0]
            .battle
            .push(Instance::new(2, vec![OPTION_USER.number.into()]));
        let mut e = Engine::new(g, &r);
        use_from_origin(&mut e, &r, origin, 0);
        assert_eq!(e.committed().memory, 1, "pay the full 9, origin {origin}");
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].trash.as_slice(), ["BT12-102"]);
    }
}
