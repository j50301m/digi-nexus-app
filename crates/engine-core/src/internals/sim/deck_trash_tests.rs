//! Synthetic fixed-batch contracts, not official deck-replacement rulings.
use crate::*;

static ASK: PromptRef = PromptRef::new("Replace?", "置換？", "取代？", "替换？");
const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    }
}
const fn effect(when: When, at: EffectLocation, run: fn(&ActivationCtx) -> RunResult) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: at,
            uses_per_turn: 0,
            condition: None,
            run,
        },
    )
}
static A: CardDef = body("DECK-HIDDEN-A");
static B: CardDef = body("DECK-HIDDEN-B");
static C: CardDef = body("DECK-HIDDEN-C");
static D: CardDef = body("DECK-HIDDEN-D");
static MILL: CardDef = CardDef {
    effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::TrashTopDeck {
                player: 0,
                n: ctx.game.security_len(0) as u8,
            }],
            |_, applied| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: applied.count(0) as i32,
                    },
                ]))
            },
        ))
    })],
    ..body("DECK-MILL")
};
fn replace_first(ctx: &ActivationCtx, destination: DeckTrashDestination) -> RunResult {
    if !ctx.activation_gate(&ASK)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    let crate::LiveEvent::WouldTrashDeck { batch, .. } = &ctx.event else {
        return Ok(crate::OutcomeData::Nothing);
    };
    assert_eq!(batch.player(), 0);
    assert!(
        batch
            .cards()
            .windows(2)
            .all(|w| w[0].position() < w[1].position())
    );
    Ok(crate::OutcomeData::replace(crate::ReplaceData::DeckTrash {
        cards: batch.cards().first().cloned().into_iter().collect(),
        destination,
    }))
}
static KEEP: CardDef = CardDef {
    effects: &[effect(When::WouldTrashDeck, EffectLocation::Top, |ctx| {
        replace_first(ctx, DeckTrashDestination::Keep)
    })],
    ..body("DECK-KEEP")
};
static HAND: CardDef = CardDef {
    effects: &[effect(When::WouldTrashDeck, EffectLocation::Top, |ctx| {
        replace_first(ctx, DeckTrashDestination::Hand)
    })],
    ..body("DECK-HAND")
};
fn change_deck(ctx: &ActivationCtx, mode: u8) -> RunResult {
    if !ctx.activation_gate(&ASK)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Sequence(match mode {
        0 => vec![crate::OpData::Draw { player: 0, n: 1 }],
        1 => vec![crate::OpData::ReturnHandToDeckTop {
            player: 0,
            index: 0,
        }],
        2 => vec![crate::OpData::MoveToHand {
            player: 0,
            zone: CardZone::Deck,
            indices: vec![0],
        }],
        3 => vec![
            crate::OpData::Draw { player: 0, n: 1 },
            crate::OpData::ReturnHandToDeckTop {
                player: 0,
                index: 0,
            },
        ],
        _ => vec![crate::OpData::PlayCardFromZone {
            player: 0,
            zone: Zone::Hand,
            index: 0,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
    }))
}
static DRAW: CardDef = CardDef {
    effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
        change_deck(ctx, 0)
    })],
    ..body("DECK-DRAW")
};
static TOP: CardDef = CardDef {
    effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
        change_deck(ctx, 1)
    })],
    ..body("DECK-TOP")
};
static SHUFFLE: CardDef = CardDef {
    effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
        change_deck(ctx, 2)
    })],
    ..body("DECK-SHUFFLE")
};
static RETURN: CardDef = CardDef {
    effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
        change_deck(ctx, 3)
    })],
    ..body("DECK-RETURN")
};
static ENTER: CardDef = CardDef {
    effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
        change_deck(ctx, 4)
    })],
    ..body("DECK-ENTER")
};
static SELF_AFTER: CardDef = CardDef {
    effects: &[effect(
        When::WhenTrashedFromDeck,
        EffectLocation::Deck,
        |_| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: 1,
                n: 1,
            }]))
        },
    )],
    ..body("DECK-SELF-AFTER")
};
static FIELD_AFTER: CardDef = CardDef {
    effects: &[effect(
        When::WhenTrashedFromDeck,
        EffectLocation::Top,
        |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                iid: ctx.self_iid.clone().unwrap(),
            }]))
        },
    )],
    ..body("DECK-FIELD-AFTER")
};
static PAYMENT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashOwnDeckTop { count: 3 }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
            iid: ctx.game.test_reference(1),
        }]))
    }),
});
static COST: CardDef = CardDef {
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &PAYMENT,
        },
    )],
    ..body("DECK-COST")
};
fn registry() -> Registry {
    Registry::new(vec![
        &A,
        &B,
        &C,
        &D,
        &MILL,
        &KEEP,
        &HAND,
        &DRAW,
        &TOP,
        &SHUFFLE,
        &RETURN,
        &ENTER,
        &SELF_AFTER,
        &FIELD_AFTER,
        &COST,
    ])
}
fn board(n: usize, top_first: &[&str]) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 3;
    game.next_iid = 100;
    game.players[0].security = vec![SecCard::down(D.number.into()); n];
    game.players[0].deck = top_first.iter().rev().map(|s| (*s).into()).collect();
    game.players[1].deck = vec![D.number.into(); 10];
    add(&mut game, 0, 1, &MILL);
    game
}
fn add(game: &mut Game, player: Pid, iid: Iid, card: &CardDef) {
    game.players[player]
        .battle
        .push(Instance::new(iid, vec![card.number.into()]));
}
fn restore<'r>(engine: &mut Engine<'r>, reg: &'r Registry) {
    let decision = engine.decision().cloned();
    let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
    *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), reg);
    assert_eq!(engine.decision(), decision.as_ref());
}
fn finish<'r>(
    engine: &mut Engine<'r>,
    reg: &'r Registry,
    mut result: StepResult,
    accept: bool,
) -> Vec<Decision> {
    let mut decisions = Vec::new();
    for _ in 0..24 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let question = engine.decision().unwrap().clone();
        let answer = match question.kind.selection_kind() {
            DecisionKind::YesNo => Answer::Bool(accept),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            other => panic!("unexpected decision: {other:?}"),
        };
        restore(engine, reg);
        decisions.push(question);
        result = engine.answer_choice(answer);
    }
    assert_eq!(result, StepResult::Idle);
    decisions
}
fn run<'r>(game: Game, reg: &'r Registry, accept: bool) -> Engine<'r> {
    let mut engine = Engine::new(game, reg);
    let result = engine.act(Action::ActivateMain { iid: 1 });
    finish(&mut engine, reg, result, accept);
    engine
}
fn trash_moves(engine: &Engine<'_>) -> Vec<CardId> {
    engine
        .events()
        .iter()
        .filter_map(|event| match event {
            ClientEvent::Moved {
                from: Zone::DeckTop,
                to: Zone::Trash,
                cards,
                ..
            } => Some(cards),
            _ => None,
        })
        .flatten()
        .filter_map(Clone::clone)
        .collect()
}

#[test]
fn keeping_a_declared_top_never_retries_it_or_refills_from_d() {
    let reg = registry();
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &KEEP);
    let engine = run(game, &reg, true);
    assert_eq!(engine.committed().players[0].deck, vec![D.number, A.number]);
    assert_eq!(
        engine.committed().players[0].trash,
        vec![B.number, C.number]
    );
    assert_eq!(engine.committed().memory, 5);
    assert_eq!(trash_moves(&engine), vec![B.number, C.number]);
}

#[test]
fn mixed_destinations_keep_same_named_copies_distinct() {
    let reg = registry();
    for same in [false, true] {
        let top = if same {
            [A.number; 4]
        } else {
            [A.number, B.number, C.number, D.number]
        };
        let mut game = board(3, &top);
        add(&mut game, 0, 2, &KEEP);
        add(&mut game, 0, 3, &HAND);
        let engine = run(game, &reg, true);
        assert_eq!(engine.committed().players[0].deck, vec![top[3], top[0]]);
        assert_eq!(engine.committed().players[0].hand, vec![top[1]]);
        assert_eq!(engine.committed().players[0].trash, vec![top[2]]);
        assert_eq!(engine.committed().memory, 4);
    }
}

#[test]
fn empty_short_and_declined_batches_report_only_actual_trash() {
    let reg = registry();
    for (n, deck, accept, actual) in [
        (0, 4, true, 0),
        (3, 0, true, 0),
        (3, 1, false, 1),
        (3, 4, false, 3),
    ] {
        let mut game = board(n, &[A.number, B.number, C.number, D.number][..deck]);
        add(&mut game, 0, 2, &KEEP);
        let mut engine = Engine::new(game, &reg);
        let result = engine.act(Action::ActivateMain { iid: 1 });
        if n == 0 || deck == 0 {
            assert_eq!(result, StepResult::Idle);
        }
        let decisions = finish(&mut engine, &reg, result, accept);
        assert_eq!(decisions.len(), usize::from(n > 0 && deck > 0));
        assert_eq!(trash_moves(&engine).len(), actual);
        assert_eq!(engine.committed().memory, 3 + actual as i32);
    }
}

#[test]
fn turn_player_orders_reactions_before_opponent_and_each_runs_once() {
    let reg = registry();
    for turn in 0..2 {
        let mut game = board(3, &[A.number, B.number, C.number, D.number]);
        game.turn = turn;
        game.memory = if turn == 0 { 3 } else { -3 };
        game.players[0].battle.clear();
        add(&mut game, turn, 1, &MILL);
        add(&mut game, 1 - turn, 2, &HAND);
        add(&mut game, turn, 3, &KEEP);
        add(&mut game, turn, 4, &HAND);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let first = engine.decision().unwrap();
        assert_eq!(first.chooser, turn);
        let DecisionKind::ChooseReaction { options } = first.kind.selection_kind() else {
            panic!("reaction order");
        };
        let hand = options.iter().position(|o| o.card == HAND.number).unwrap();
        restore(&mut engine, &reg);
        let result = engine.answer_choice(Answer::Number(hand as i32));
        let decisions = finish(&mut engine, &reg, result, true);
        assert_eq!(
            decisions.iter().map(|d| d.chooser).collect::<Vec<_>>(),
            vec![turn, 1 - turn]
        );
        assert_eq!(engine.committed().players[0].hand, vec![A.number, C.number]);
        assert_eq!(engine.committed().players[0].deck, vec![D.number, B.number]);
        assert!(trash_moves(&engine).is_empty());
    }
}

#[test]
fn deck_changes_preserve_original_members_and_do_not_revive_departed_cards() {
    let reg = registry();
    for (responder, hand, expected_trash, expected_deck) in [
        (&DRAW, None, vec![B.number, C.number], vec![D.number]),
        (
            &TOP,
            Some(A.number),
            vec![A.number, B.number, C.number],
            vec![D.number, A.number],
        ),
        (&SHUFFLE, None, vec![A.number, B.number, C.number], vec![]),
        (
            &RETURN,
            None,
            vec![B.number, C.number],
            vec![D.number, A.number],
        ),
    ] {
        let mut game = board(3, &[A.number, B.number, C.number, D.number]);
        game.players[0].hand = hand.into_iter().map(Into::into).collect();
        add(&mut game, 0, 2, responder);
        let engine = run(game, &reg, true);
        assert_eq!(
            engine.committed().players[0].trash,
            expected_trash,
            "{}",
            responder.number
        );
        assert_eq!(
            engine.committed().players[0].deck,
            expected_deck,
            "{}",
            responder.number
        );
        assert_eq!(trash_moves(&engine), expected_trash);
        assert_eq!(engine.committed().memory, 3 + expected_trash.len() as i32);
    }
}

#[test]
fn a_new_protector_does_not_join_an_already_declared_batch() {
    let reg = registry();
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &ENTER);
    game.players[0].hand = vec![KEEP.number.into()];
    let engine = run(game, &reg, true);
    assert_eq!(trash_moves(&engine), vec![A.number, B.number, C.number]);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec![KEEP.number.to_string()])
    );
}

#[test]
fn paused_batch_and_redirected_hand_do_not_expose_hidden_faces() {
    let reg = registry();
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &KEEP);
    add(&mut game, 0, 3, &HAND);
    let mut engine = Engine::new(game, &reg);
    let result = engine.act(Action::ActivateMain { iid: 1 });
    assert_eq!(result, StepResult::AwaitDecision);
    for viewer in 0..2 {
        let wire = serde_json::to_string(&(
            player_view(engine.game(), viewer, &reg).expect("board query settles"),
            engine.decision(),
            engine.event_log().project(EventViewer::Seat(viewer)),
        ))
        .unwrap();
        for card in [&A, &B, &C, &D] {
            assert!(!wire.contains(card.number));
        }
    }
    finish(&mut engine, &reg, result, true);
    for viewer in [
        EventViewer::Public,
        EventViewer::Seat(0),
        EventViewer::Seat(1),
    ] {
        let wire = serde_json::to_string(&engine.event_log().project(viewer)).unwrap();
        assert!(!wire.contains(A.number) && !wire.contains(D.number));
        assert!(!wire.contains(B.number));
        assert!(wire.contains(C.number));
    }
    for viewer in 0..2 {
        let wire = serde_json::to_string(
            &player_view(engine.game(), viewer, &reg).expect("board query settles"),
        )
        .unwrap();
        assert_eq!(wire.contains(B.number), viewer == 0);
    }
    assert_eq!(trash_moves(&engine), vec![C.number]);
}

#[test]
fn after_reactors_receive_only_actual_trash_including_duplicate_cards() {
    let reg = registry();
    for (n, protect) in [(1, true), (3, true), (3, false)] {
        let mut game = board(n, &[SELF_AFTER.number; 4]);
        if protect {
            add(&mut game, 0, 2, &KEEP);
            add(&mut game, 0, 3, &HAND);
        }
        add(&mut game, 0, 9, &FIELD_AFTER);
        let engine = run(game, &reg, true);
        let actual = if protect { n.saturating_sub(2) } else { n };
        assert_eq!(engine.committed().players[1].hand.len(), actual);
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            actual > 0
        );
        assert_eq!(trash_moves(&engine).len(), actual);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|event| matches!(event,
                    ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(FIELD_AFTER.number)
                ))
                .count(),
            usize::from(actual > 0),
            "the field observer activates once per simultaneous batch"
        );
    }
}

#[test]
fn fixed_cost_runs_its_benefit_only_when_all_three_are_really_trashed() {
    let reg = registry();
    for protector in [None, Some(&KEEP), Some(&HAND)] {
        let mut game = board(3, &[A.number, B.number, C.number, D.number]);
        game.players[0].battle.clear();
        add(&mut game, 0, 1, &COST);
        if let Some(card) = protector {
            add(&mut game, 0, 2, card);
        }
        let engine = run(game, &reg, true);
        assert_eq!(
            engine.committed().players[0].battle[0].suspended,
            protector.is_none()
        );
        assert_eq!(
            trash_moves(&engine).len(),
            if protector.is_none() { 3 } else { 2 }
        );
        assert_eq!(
            engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. })),
            protector.is_some()
        );
    }
    let mut game = board(3, &[A.number, B.number]);
    game.players[0].battle.clear();
    add(&mut game, 0, 1, &COST);
    assert!(
        !legal_actions(&game, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 1 })
    );
}

// The payload is synthetic; §18-2-4 distinguishes overwrite processing from a By cost.
#[test]
fn overwrite_keeps_ordinary_reactions_but_only_by_costs_allow_deck_replacement() {
    fn pay_deck(ctx: &ActivationCtx) -> RunResult {
        if !ctx.activation_gate(&ASK)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: vec![crate::OpData::TrashTopDeck { player: 0, n: 3 }],
            replace: crate::ReplaceData::PreventLeave,
        }))
    }
    static OVERWRITE: CardDef = CardDef {
        effects: &[effect(
            When::WouldTrashDigivolution,
            EffectLocation::Top,
            pay_deck,
        )],
        ..body("DECK-OVERWRITE")
    };
    static BY_PREVENT: CardDef = CardDef {
        effects: &[effect(When::WouldBeDeleted, EffectLocation::Top, pay_deck)],
        ..body("DECK-BY-PREVENT")
    };
    static STRIP: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(1),
                    count: Declared::Fixed(1),
                },
            ]))
        })],
        ..body("DECK-STRIP")
    };
    static DELETE: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(2),
            }]))
        })],
        ..body("DECK-DELETE")
    };
    let reg = Registry::new(vec![
        &A,
        &B,
        &C,
        &D,
        &DRAW,
        &KEEP,
        &OVERWRITE,
        &BY_PREVENT,
        &STRIP,
        &DELETE,
    ]);
    for overwrite in [true, false] {
        let mut game = board(3, &[A.number, B.number, C.number, D.number]);
        game.players[0].battle.clear();
        let (driver, responder) = if overwrite {
            (&STRIP, &OVERWRITE)
        } else {
            (&DELETE, &BY_PREVENT)
        };
        game.players[0].battle.push(Instance::new(
            1,
            vec![D.number.into(), driver.number.into()],
        ));
        add(&mut game, 0, 2, responder);
        add(&mut game, 0, 3, &DRAW);
        add(&mut game, 0, 4, &KEEP);
        let mut engine = Engine::new(game, &reg);
        let result = engine.act(Action::ActivateMain { iid: 1 });
        let decisions = finish(&mut engine, &reg, result, true);
        assert_eq!(engine.committed().players[0].hand, vec![A.number]);
        assert_eq!(
            trash_moves(&engine),
            if overwrite {
                vec![B.number, C.number]
            } else {
                vec![C.number]
            }
        );
        assert_eq!(
            engine.committed().players[0].deck,
            if overwrite {
                vec![D.number]
            } else {
                vec![D.number, B.number]
            }
        );
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2),
            overwrite
        );
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 2);
        if overwrite {
            assert_eq!(
                decisions.len(),
                2,
                "redirect gate and ordinary draw, no replacement window"
            );
            assert!(
                decisions
                    .iter()
                    .all(|d| matches!(d.kind.selection_kind(), DecisionKind::YesNo))
            );
        } else {
            assert!(decisions.iter().any(
                |d| matches!(d.kind.selection_kind(), DecisionKind::ChooseReaction { options }
                if options.iter().any(|o| o.card == KEEP.number))
            ));
            assert!(
                engine
                    .events()
                    .iter()
                    .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
            );
        }
    }
}

#[test]
fn ordinary_deck_reactions_cannot_replace_the_processing() {
    static MISSCOPED: CardDef = CardDef {
        effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |ctx| {
            replace_first(ctx, DeckTrashDestination::Keep)
        })],
        ..body("DECK-ORDINARY-REPLACE")
    };
    let reg = Registry::new(vec![&A, &B, &C, &D, &MILL, &MISSCOPED]);
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &MISSCOPED);
    let engine = run(game, &reg, true);
    assert_eq!(trash_moves(&engine), vec![A.number, B.number, C.number]);
    assert_eq!(engine.committed().players[0].deck, vec![D.number]);
}

fn bounded_nested_mill(ctx: &ActivationCtx) -> RunResult {
    // Bound the broken implementation's recursion so the regression fails safely.
    if ctx.game.hand_len(0) >= 2 {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::Draw { player: 0, n: 1 },
        crate::OpData::TrashTopDeck { player: 0, n: 1 },
    ]))
}
static NESTED_BEFORE: CardDef = CardDef {
    effects: &[effect(
        When::BeforeDeckTrash,
        EffectLocation::Top,
        bounded_nested_mill,
    )],
    ..body("DECK-NESTED-BEFORE")
};

#[test]
fn a_non_opt_before_responder_runs_once_through_its_nested_mill() {
    let reg = Registry::new(vec![&A, &B, &C, &D, &MILL, &NESTED_BEFORE]);
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &NESTED_BEFORE);
    let engine = run(game, &reg, true);
    assert_eq!(engine.committed().players[0].hand, vec![A.number]);
    assert_eq!(trash_moves(&engine), vec![B.number, C.number]);
    assert_eq!(engine.committed().players[0].deck, vec![D.number]);
    assert_eq!(
        engine.committed().memory,
        4,
        "the root itself only trashed C"
    );
}

#[test]
fn replacement_payment_cannot_reenter_itself_but_another_effect_can_intervene() {
    static PAYING_KEEP: CardDef = CardDef {
        effects: &[effect(When::WouldTrashDeck, EffectLocation::Top, |ctx| {
            // The buggy nested payment stops after two draws instead of overflowing.
            if ctx.game.hand_len(0) >= 2 {
                return Ok(crate::OutcomeData::Nothing);
            }
            let crate::LiveEvent::WouldTrashDeck { batch, .. } = &ctx.event else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                cost_sequence: vec![
                    crate::OpData::Draw { player: 0, n: 1 },
                    crate::OpData::TrashTopDeck { player: 0, n: 1 },
                ],
                replace: crate::ReplaceData::DeckTrash {
                    cards: batch.cards().last().cloned().into_iter().collect(),
                    destination: DeckTrashDestination::Keep,
                },
            }))
        })],
        ..body("DECK-NESTED-PAYING-KEEP")
    };
    static OTHER: CardDef = CardDef {
        effects: &[Effect::new(
            When::BeforeDeckTrash,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(
                    |ctx| matches!(&ctx.event, crate::LiveEvent::WouldTrashDeck { batch, .. } if batch.cards().len() == 1),
                )),
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(9),
                    }]))
                },
            },
        )],
        ..body("DECK-NESTED-OTHER")
    };
    let reg = Registry::new(vec![&A, &B, &C, &D, &MILL, &PAYING_KEEP, &OTHER]);
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    add(&mut game, 0, 2, &PAYING_KEEP);
    add(&mut game, 0, 9, &OTHER);
    let engine = run(game, &reg, true);
    assert_eq!(engine.committed().players[0].hand, vec![A.number]);
    assert_eq!(trash_moves(&engine), vec![B.number]);
    assert_eq!(engine.committed().players[0].deck, vec![D.number, C.number]);
    assert_eq!(engine.committed().memory, 3, "the root's C was kept");
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .unwrap()
            .suspended
    );
}

#[test]
fn separate_deck_trash_processings_restore_the_same_responders_opportunity() {
    static TWICE: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |_| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashTopDeck { player: 0, n: 1 },
                crate::OpData::TrashTopDeck { player: 0, n: 1 },
            ]))
        })],
        ..body("DECK-TWO-INDEPENDENT-MILLS")
    };
    let reg = Registry::new(vec![&A, &B, &C, &D, &TWICE, &NESTED_BEFORE]);
    let mut game = board(1, &[A.number, B.number, C.number, D.number]);
    game.players[0].battle.clear();
    add(&mut game, 0, 1, &TWICE);
    add(&mut game, 0, 2, &NESTED_BEFORE);
    let engine = run(game, &reg, true);
    assert_eq!(engine.committed().players[0].hand, vec![A.number, C.number]);
    assert_eq!(trash_moves(&engine), vec![B.number, D.number]);
    assert!(engine.committed().players[0].deck.is_empty());
}

#[test]
fn delegated_effects_start_a_fresh_reaction_opportunity_for_each_independent_mill() {
    fn twice(_: &ActivationCtx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck { player: 0, n: 1 },
            crate::OpData::TrashTopDeck { player: 0, n: 1 },
        ]))
    }
    static OPTION: CardDef = CardDef {
        number: "DECK-DELEGATED-OPTION",
        name: "Synthetic delegated Option",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: twice,
        })],
        ..CardDef::EMPTY
    };
    static INVOKED: CardDef = CardDef {
        effects: &[effect(When::WhenDigivolving, EffectLocation::Top, twice)],
        ..body("DECK-DELEGATED-BOX")
    };
    static PARENT: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                if ctx.game.hand_len(0) > 0 {
                    crate::OpData::UseOptionFree {
                        player: 0,
                        source: crate::OptionUseSourceData::Hand(0),
                        payment: Payment::WithoutPaying,
                        used_to_security: false,
                        waive_color: false,
                    }
                } else {
                    crate::OpData::ActivateEffectBox {
                        target_iid: ctx.game.test_reference(3),
                        invocation: crate::EffectInvocationData::default(),
                        when: When::WhenDigivolving,
                        include_under: false,
                        only_bottom: false,
                        only_top_under: false,
                    }
                },
            ]))
        })],
        ..body("DECK-DELEGATING-PARENT")
    };
    let reg = Registry::new(vec![
        &A,
        &B,
        &C,
        &D,
        &PARENT,
        &OPTION,
        &INVOKED,
        &NESTED_BEFORE,
    ]);
    for use_option in [true, false] {
        let mut game = board(1, &[A.number, B.number, C.number, D.number]);
        game.players[0].battle.clear();
        add(&mut game, 0, 1, &PARENT);
        add(&mut game, 0, 2, &NESTED_BEFORE);
        if use_option {
            game.players[0].hand = vec![OPTION.number.into()];
        } else {
            add(&mut game, 0, 3, &INVOKED);
        }
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        if result == StepResult::AwaitDecision
            && matches!(
                engine.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseMode { .. }
            )
        {
            restore(&mut engine, &reg);
            result = engine.answer_choice(Answer::Number(0));
        }
        finish(&mut engine, &reg, result, true);
        assert_eq!(
            engine.committed().players[0].hand,
            vec![A.number, C.number],
            "use_option={use_option}"
        );
        assert_eq!(trash_moves(&engine), vec![B.number, D.number]);
        assert!(engine.committed().players[0].deck.is_empty());
        let expected_trash = if use_option {
            vec![B.number, D.number, OPTION.number]
        } else {
            vec![B.number, D.number]
        };
        assert_eq!(engine.committed().players[0].trash, expected_trash);
    }
}

#[test]
fn a_digivolution_overwrite_shares_one_reaction_opportunity_across_both_mills() {
    static STRIP: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(1),
                    count: Declared::Fixed(1),
                },
            ]))
        })],
        ..body("DECK-OVERWRITE-TWO-STRIP")
    };
    static OVERWRITE: CardDef = CardDef {
        effects: &[effect(
            When::WouldTrashDigivolution,
            EffectLocation::Top,
            |ctx| {
                if !ctx.activation_gate(&ASK)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![
                        crate::OpData::TrashTopDeck { player: 0, n: 1 },
                        crate::OpData::TrashTopDeck { player: 0, n: 1 },
                    ],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        )],
        ..body("DECK-OVERWRITE-TWO-MILLS")
    };
    static BEFORE: CardDef = CardDef {
        effects: &[effect(When::BeforeDeckTrash, EffectLocation::Top, |_| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: 0,
                    delta: 1,
                },
            ]))
        })],
        ..body("DECK-OVERWRITE-NON-OPT-BEFORE")
    };
    let reg = Registry::new(vec![&A, &B, &C, &D, &STRIP, &OVERWRITE, &BEFORE]);
    let mut game = board(1, &[A.number, B.number, C.number, D.number]);
    game.players[0].battle.clear();
    game.players[0]
        .battle
        .push(Instance::new(1, vec![D.number.into(), STRIP.number.into()]));
    add(&mut game, 0, 2, &OVERWRITE);
    add(&mut game, 0, 3, &BEFORE);
    let engine = run(game, &reg, true);
    assert_eq!(
        engine.committed().memory,
        4,
        "one activation for the unresolved digivolution cause"
    );
    assert_eq!(trash_moves(&engine), vec![A.number, B.number]);
    assert_eq!(
        engine.committed().players[0].trash,
        vec![A.number, B.number]
    );
    assert_eq!(engine.committed().players[0].deck, vec![D.number, C.number]);
    assert_eq!(engine.committed().players[0].battle[0].stack().len(), 2);
}

#[test]
fn mixed_destinations_leave_only_actual_trash_in_the_return_selection() {
    static RETURN: CardDef = CardDef {
        effects: &[effect(When::Main, EffectLocation::Top, |ctx| {
            crate::cards::common::trash_top_then_return_from_trash(ctx, 3, |_| true)
        })],
        ..body("DECK-TRASH-THEN-RETURN")
    };
    let reg = Registry::new(vec![&A, &B, &C, &D, &RETURN, &KEEP, &HAND]);
    let mut game = board(3, &[A.number, B.number, C.number, D.number]);
    game.players[0].battle.clear();
    add(&mut game, 0, 1, &RETURN);
    add(&mut game, 0, 2, &KEEP);
    add(&mut game, 0, 3, &HAND);
    let mut engine = Engine::new(game, &reg);
    let mut result = engine.act(Action::ActivateMain { iid: 1 });
    let mut offered = false;
    for _ in 0..8 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let decision = engine.decision().unwrap().clone();
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChooseReaction { .. } => Answer::Number(0),
            DecisionKind::YesNo => Answer::Bool(true),
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec![C.number.to_owned()]);
                offered = true;
                Answer::Indices(vec![0])
            }
            other => panic!("unexpected decision: {other:?}"),
        };
        restore(&mut engine, &reg);
        result = engine.resume(decision.kind.selected_answer(answer));
    }
    assert!(offered);
    assert_eq!(result, StepResult::Idle);
    assert_eq!(engine.committed().players[0].hand, vec![B.number, C.number]);
    assert_eq!(engine.committed().players[0].deck, vec![D.number, A.number]);
    assert!(engine.committed().players[0].trash.is_empty());
    assert_eq!(trash_moves(&engine), vec![C.number]);
}
