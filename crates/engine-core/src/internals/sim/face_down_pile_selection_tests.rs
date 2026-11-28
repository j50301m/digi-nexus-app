//! The pile is one ordered list with a face per slot: face-down digivolution cards are reached by
//! unconditional trashes in stacked order (§4-3-2, §4-8-1), shown to a chooser who may not see
//! them as hidden options (§4-7-9/10), and a pile left with a face-down top waits for the next
//! rule check (§17-1-2-2, §17-1-3-2-4).

use super::*;
use crate::decision::gateway::DecisionScope;
use crate::sim::Sim;
use crate::sim::ops::events_of;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    }
}

static TOP: CardDef = dgm("T482-TOP", 6);
static B5: CardDef = dgm("T482-B5", 5);
static B4: CardDef = dgm("T482-B4", 4);
static UA: CardDef = dgm("T482-UA", 3);
static UB: CardDef = dgm("T482-UB", 3);
static SECRET: CardDef = dgm("T482-SECRET", 3);
static SECRET2: CardDef = dgm("T482-SECRET2", 3);
static OPTION: CardDef = CardDef {
    number: "T482-OPTION",
    name: "T482-OPTION",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};
static TAMER: CardDef = CardDef {
    number: "T482-TAMER",
    name: "T482-TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// `[Main]`: move digivolution cards 0 and 1 of instance 1 under Tamer 2 (＜Material Save＞'s
/// shape).
static SAVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SaveDigivolutionCardsUnderTamer {
                        order: PlacementOrder::Choose,
                        from: ctx.game.test_reference(1),
                        tamer: ctx.game.test_reference(2),
                        cards: crate::UnderCardSetData::Chosen(
                            vec![0, 1]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                        ),
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-SAVER", 6)
};

/// `[Main]`: ＜De-Digivolve 1＞ on instance 10.
static PEEL_ONE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(10),
                        max: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-PEEL1", 6)
};

/// `[Main]`: return instance 10 (the opponent's) to the hand.
static BOUNCER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-BOUNCER", 6)
};

/// `[Main]`: place instance 10 (the opponent's) on its owner's security stack.
static SECURER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::FieldToSecurity {
                        iid: ctx.game.test_reference(10),
                        top: true,
                        face_up: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-SECURER", 6)
};

/// `[Main]`: place instance 10 (the opponent's) under instance 11 (also the opponent's).
static STACKER: CardDef = CardDef {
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
                        source: ctx.game.test_reference(10),
                        host: ctx.game.test_reference(11),
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-STACKER", 6)
};

/// `[Main]`: delete instance 10 (the opponent's).
static DELETER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..dgm("T482-DELETER", 6)
};

/// `[All Turns]` when a digivolution card is trashed, gain 1 memory — the observer that tells
/// a noted digivolution-card trash from a silent one.
static LISTENER: CardDef = CardDef {
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-LISTENER", 6)
};

/// `[Main]`: the CONTROLLER chooses 1 digivolution card of instance 10 (the opponent's).
static CHOOSE_THEIRS: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashChosenDigivolution {
                        iid: ctx.game.test_reference(10),
                        count: Declared::Fixed(1),
                        digiburst: false,
                        selected: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-CHOOSER", 6)
};

/// `[Main]`: by trashing 2 of THIS Digimon's digivolution cards, gain 3 memory.
static PAY_TWO: CardDef = CardDef {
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
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashChosenDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(2),
                        digiburst: false,
                        selected: None,
                    }],
                    |_, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 3,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("T482-PAYER", 6)
};

/// `[Main]`: ＜De-Digivolve 2＞ on instance 10, then — still inside the effect — gain 1 memory
/// only if instance 10 is still on the field.
static PEELER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(10),
                        max: 2,
                    }],
                    |ctx, _| {
                        Ok(match ctx.game.instance(&ctx.game.test_reference(10)) {
                            Some(_) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 1,
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                ))
            },
        },
    )],
    ..dgm("T482-PEELER", 6)
};

/// `[Main]`: ＜De-Digivolve 1＞ on instance 10, then — still inside the effect — return it to
/// the hand.
static PEEL_THEN_BOUNCE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(10),
                        max: 1,
                    }],
                    |ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("T482-PEELBOUNCE", 6)
};

/// `[Main]`: ＜De-Digivolve 3＞ on instance 10.
static PEEL_THREE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(10),
                        max: 3,
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-PEEL3", 6)
};

/// `[Main]`: ＜De-Digivolve 1＞ on instance 10, then — still inside the effect — place it under
/// instance 2.
static PEEL_THEN_STACK: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(10),
                        max: 1,
                    }],
                    |ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceUnderAsDigivolution {
                                source: ctx.game.test_reference(10),
                                host: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("T482-PEELSTACK", 6)
};

/// A Tamer that gains 1 memory whenever a card is placed under it WITHOUT a name (§4-7-9: a
/// face-down placement carries no card information) — a named placement leaves it silent — and
/// 1 more memory whenever, as a Digimon, it gains digivolution cards by an effect (§15-8-3).
static TAMER_LISTENER: CardDef = CardDef {
    number: "T482-TAMERL",
    name: "T482-TAMERL",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[
        Effect::new(
            When::PlacedUnderTamer,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::PlacedUnderTamer { face_down, .. } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if *face_down == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

/// `[Main]`: treat Tamer 3 as a Digimon this turn, then place the controller's hand card 0
/// face down under it.
static TREAT_THEN_STORE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TreatTamerAsDigimon {
                        iid: ctx.game.test_reference(3),
                        dp: 3000,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::PlaceFacedownAsDigivolution {
                        player: 0,
                        host: ctx.game.test_reference(3),
                        source: FacedownSource::Hand { index: 0 },
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-TREATSTORE", 6)
};

/// `[Main]`: treat Tamer 3 as a Digimon this turn, then reveal 1 card with an under-Tamer route
/// that names no offset — nothing is placed.
static TREAT_THEN_REVEAL_NONE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::reveal(
                    0,
                    1,
                    RevealRemainder::DeckTop,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TreatTamerAsDigimon {
                                iid: _ctx.game.test_reference(3),
                                dp: 3000,
                                duration: crate::DurationData::ThisTurn,
                            },
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![crate::RevealRouteData::Under {
                                    host: _ctx.game.test_reference(3),
                                    offsets: vec![],
                                    face_down: true,
                                    tamer_only: true,
                                }],
                                rest: RevealRemainder::DeckTop,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("T482-TREATREVEAL", 6)
};

/// `[Main]`: move digivolution cards 0 and 1 of instance 1 under Tamer 3 (＜Material Save＞'s
/// shape, aimed at the listening Tamer).
static SAVER_TO_LISTENER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SaveDigivolutionCardsUnderTamer {
                        order: PlacementOrder::Choose,
                        from: ctx.game.test_reference(1),
                        tamer: ctx.game.test_reference(3),
                        cards: crate::UnderCardSetData::Chosen(
                            vec![0, 1]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                        ),
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-SAVERL", 6)
};

/// `[Main]`: move slot 0 of Tamer 2's pile to the bottom of this Digimon's own pile; and when a
/// card is placed under this Digimon, gain 1 memory only if it arrived face down and unnamed.
static MOVER: CardDef = CardDef {
    effects: &[
        Effect::new(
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
                                ctx.game.test_reference(2),
                                0,
                            ),
                            dest_host: ctx.game.test_reference(1),
                            bottom: true,
                        },
                    ]))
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
                    let crate::LiveEvent::UnderPlaced {
                        placed, face_down, ..
                    } = &ctx.event
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !placed.is_empty() || *face_down != 1 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        ),
    ],
    ..dgm("T482-MOVER", 6)
};

/// `[Main]`: treat Tamer 3 as a Digimon this turn, then place hand card 99 (which does not
/// exist) under it — nothing is placed.
static TREAT_THEN_PLACE_NONE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TreatTamerAsDigimon {
                        iid: ctx.game.test_reference(3),
                        dp: 3000,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::PlaceUnderTamerFromHand {
                        tamer: ctx.game.test_reference(3),
                        hand_indices: vec![99],
                    },
                ]))
            },
        },
    )],
    ..dgm("T482-TREATNONE", 6)
};

/// ＜Fragment≪2≫＞.
static FRAG: CardDef = CardDef {
    properties: &[Property::Fragment { count: 2 }],
    ..dgm("T482-FRAG", 6)
};

fn registry() -> Registry {
    Registry::new(vec![
        &TOP,
        &PEEL_THEN_BOUNCE,
        &PEEL_THREE,
        &PEEL_THEN_STACK,
        &TAMER_LISTENER,
        &SAVER_TO_LISTENER,
        &MOVER,
        &TREAT_THEN_STORE,
        &TREAT_THEN_REVEAL_NONE,
        &TREAT_THEN_PLACE_NONE,
        &FRAG,
        &B5,
        &B4,
        &UA,
        &UB,
        &SECRET,
        &SECRET2,
        &CHOOSE_THEIRS,
        &PAY_TWO,
        &PEELER,
        &TAMER,
        &OPTION,
        &PEEL_ONE,
        &BOUNCER,
        &SECURER,
        &STACKER,
        &SAVER,
        &DELETER,
        &LISTENER,
    ])
}

fn game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 5;
    g.next_iid = 50;
    g
}

/// A pile written top-LAST, each entry `(card, face_down)`.
fn pile(iid: Iid, slots: &[(&str, bool)]) -> Instance {
    let mut inst = Instance::new(iid, Vec::new());
    for (card, down) in slots {
        inst.stack.push(if *down {
            StackCard::down(((*card).to_string()).into())
        } else {
            StackCard::up(((*card).to_string()).into())
        });
    }
    inst
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

// §4-7-9/10: the chooser is not the owner, so the face-down slot is offered as a hidden option
// in its real position; answering it trashes that very card, face up into the trash (Q6173).
#[test]
fn an_opponent_choosing_from_a_mixed_pile_sees_the_face_down_slot_hidden_and_may_take_it() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-CHOOSER", false)]));
    g.players[1].battle.push(pile(
        10,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-TOP", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision").clone();
    assert_eq!(
        d.chooser, 0,
        "the effect's controller chooses, not the pile's owner"
    );
    let DecisionKind::ChooseCards {
        options,
        min,
        max,
        hidden,
        ..
    } = d.kind
    else {
        panic!("expected the engine-built pick, got {:?}", d.kind);
    };
    assert_eq!(
        options,
        vec![
            crate::decision::HIDDEN_OPTION.to_string(),
            "T482-UA".to_string()
        ],
        "bottom first; the face-down slot is a placeholder"
    );
    assert_eq!(hidden, vec![true, false]);
    assert_eq!((min, max), (1, 1));
    // The answer survives a pause: a restored engine rebuilds the same list from the same pile.
    let mut e = Engine::restore(e.snapshot(), &reg);
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].trash,
        ids(&["T482-SECRET"]),
        "the hidden option was the face-down card, now face up in the trash"
    );
    let host = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("host");
    assert_eq!(host.stack(), ids(&["T482-UA", "T482-TOP"]));
    assert!(host.face_down_ids().is_empty());
}

// §4-7-10: the owner may look at their own face-down cards, so as chooser they see the name.
#[test]
fn the_owner_choosing_from_their_own_mixed_pile_sees_the_real_name() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-UB", false),
            ("T482-PAYER", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("decision").clone();
    let DecisionKind::ChooseCards {
        options, hidden, ..
    } = d.kind
    else {
        panic!("expected the engine-built pick, got {:?}", d.kind);
    };
    assert_eq!(options, ids(&["T482-SECRET", "T482-UA", "T482-UB"]));
    assert!(hidden.is_empty(), "nothing is hidden from the owner");
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 2])),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.memory,
        5 + 3,
        "the cost was paid in full, so the benefit ran"
    );
    assert_eq!(c.players[0].trash, ids(&["T482-SECRET", "T482-UB"]));
}

// §15-7-2: a pile that cannot supply the declared number pays short — the forced pick asks
// nothing, the card goes, and the benefit does not run.
#[test]
fn a_pile_short_of_the_declared_count_pays_short_without_asking() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-SECRET", true), ("T482-PAYER", false)]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 5,
        "2 declared, 1 held: the payment is short, no benefit"
    );
    assert_eq!(c.players[0].trash, ids(&["T482-SECRET"]));
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host");
    assert_eq!(host.stack(), ids(&["T482-PAYER"]));
}

// §17-1-2-2 / §17-1-3-2-4: the peel leaves a face-down top and the effect's own continuation
// still sees the pile on the field; the rule check after the effect trashes the whole pile.
#[test]
fn a_face_down_top_left_by_a_peel_waits_for_the_rule_check() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(1, &[("T482-PEELER", false)]));
    g.players[1].battle.push(pile(
        10,
        &[
            ("T482-SECRET", true),
            ("T482-B4", false),
            ("T482-B5", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    // §16-12: the peeler declares how many to take (1 or 2).
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory,
        5 + 1,
        "inside the effect the pile was still there with its face-down top"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the rule check trashed the pile whose top was face down"
    );
    assert_eq!(
        c.players[1].trash,
        ids(&["T482-B5", "T482-B4", "T482-SECRET"]),
        "the two peeled cards, then the rule-trashed remainder, face up"
    );
}

// §17-1-3-2-4 reaches the breeding area too.
#[test]
fn a_face_down_top_in_the_breeding_area_is_trashed_by_the_rule_check() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .breeding
        .push(pile(7, &[("T482-UA", false), ("T482-SECRET", true)]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    assert!(
        sim.rule_check_step().expect("no pause"),
        "the board changed"
    );
    drop(sim);
    assert!(g.players[0].breeding.is_empty());
    assert_eq!(g.players[0].trash, ids(&["T482-UA", "T482-SECRET"]));
}

// §4-8-1 "top N" / "bottom N" walk the real stacked order, face-down slots included
// (EX9-052's acceptance case: face-down cards on top are the ones "from the top" reaches).
#[test]
fn positional_trashes_take_face_down_slots_in_stacked_order() {
    let reg = registry();
    let mixed = || {
        pile(
            10,
            &[
                ("T482-SECRET", true),
                ("T482-UA", false),
                ("T482-SECRET2", true),
                ("T482-UB", false),
                ("T482-TOP", false),
            ],
        )
    };
    let mut g = game();
    g.players[1].battle.push(mixed());
    events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TrashTopDigivolution { iid: 10, count: 2 }],
    );
    let host = &g.players[1].battle[0];
    assert_eq!(host.stack(), ids(&["T482-SECRET", "T482-UA", "T482-TOP"]));
    assert_eq!(g.players[1].trash, ids(&["T482-UB", "T482-SECRET2"]));

    let mut g = game();
    g.players[1].battle.push(mixed());
    events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TrashBottomDigivolution {
            iid: 10,
            count: Declared::Fixed(2),
        }],
    );
    let host = &g.players[1].battle[0];
    assert_eq!(host.stack(), ids(&["T482-SECRET2", "T482-UB", "T482-TOP"]));
    assert_eq!(host.face_down_ids(), ids(&["T482-SECRET2"]));
    assert_eq!(g.players[1].trash, ids(&["T482-SECRET", "T482-UA"]));
}

// Q4785 (EX9-031): "the bottom face-down card" is filtered by face first, then by position — a
// face-up card lying below it is skipped, not trashed.
#[test]
fn an_explicit_face_down_trash_skips_the_face_up_card_below_it() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-UA", false),
            ("T482-SECRET", true),
            ("T482-UB", false),
            ("T482-TOP", false),
        ],
    ));
    events_of(
        &mut g,
        &reg,
        vec![crate::OpData::TrashBottomFacedownDigivolution { iid: 1 }],
    );
    let host = &g.players[0].battle[0];
    assert_eq!(host.stack(), ids(&["T482-UA", "T482-UB", "T482-TOP"]));
    assert_eq!(g.players[0].trash, ids(&["T482-SECRET"]));
}

// The op names the cards in trash order; they land at the bottom in that same order, even
// though the trash is emptied from the highest index down.
#[test]
fn cards_placed_face_down_from_the_trash_keep_the_order_the_op_named() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(1, &[("T482-TOP", false)]));
    g.players[0].trash = (ids(&["T482-UA", "T482-UB", "T482-SECRET"]))
        .into_iter()
        .map(Into::into)
        .collect();
    super::ops::events_of_with_answers(
        &mut g,
        &reg,
        vec![crate::OpData::PlaceFacedownAsDigivolution {
            player: 0,
            host: 1,
            source: FacedownSource::Trash {
                order: PlacementOrder::Choose,
                indices: vec![0, 1, 2],
            },
        }],
        &[Answer::Indices(vec![2, 1, 0])],
    );
    let host = &g.players[0].battle[0];
    assert_eq!(
        host.stack(),
        ids(&["T482-UA", "T482-UB", "T482-SECRET", "T482-TOP"]),
        "bottom to top, in the order the trash held them"
    );
    assert_eq!(
        host.face_down_ids(),
        ids(&["T482-UA", "T482-UB", "T482-SECRET"])
    );
    assert!(g.players[0].trash.is_empty());
}

// §4-7-9: a content-conditioned read of the digivolution cards sees only the face-up slots,
// and keeps their real positions; the counts see everything.
#[test]
fn the_under_cards_read_skips_face_down_slots_but_keeps_their_positions() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-SECRET2", true),
            ("T482-UB", false),
            ("T482-TOP", false),
        ],
    ));
    let view = crate::BoardRead::instance(&g, 1).expect("view");
    assert_eq!(
        view.under_cards(&reg)
            .map(|(i, d)| (i, d.definition().number))
            .collect::<Vec<_>>(),
        vec![(1, "T482-UA"), (3, "T482-UB")]
    );
    assert_eq!(
        view.digivolution_len(),
        4,
        "§4-3-2 counts every card under the top"
    );
    assert_eq!(view.face_down_under_count(), 2);
    assert!(
        view.under(&reg, 0).is_none(),
        "a face-down slot has no card information"
    );
}

/// Drive an engine to idle, answering every pending-order question with "in order".
fn settle(e: &mut Engine, mut r: StepResult) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            other => panic!("unexpected {other:?}"),
        };
    }
    r
}

// §4-7-9: a face-down digivolution card moved under a Tamer stays face down and unnamed; the
// face-up one next to it is named (§4-4, a card under a Tamer is public).
#[test]
fn a_face_down_card_moved_under_a_tamer_keeps_its_face_and_its_secret() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-SAVER", false),
        ],
    ));
    g.players[0].battle.push(pile(2, &[("T482-TAMER", false)]));
    let mut e = Engine::new(g, &reg);
    let r = crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("tamer");
    assert_eq!(
        tamer.stack(),
        ids(&["T482-UA", "T482-SECRET", "T482-TAMER"])
    );
    assert_eq!(
        tamer.face_down_ids(),
        ids(&["T482-SECRET"]),
        "the face-down card is still face down under the Tamer"
    );
    let named: Vec<Option<String>> = e
        .events()
        .iter()
        .filter_map(|ev| match ev {
            ClientEvent::DigivolutionAdded { host, card, .. } if host.iid == Some(2) => {
                Some(card.card.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        named,
        vec![None, Some("T482-UA".to_string())],
        "the log names the face-up card only"
    );
}

// §4-8: the cards stored under a Tamer are not digivolution cards, so a Tamer leaving with
// them does not count as "a digivolution card was trashed"; a Digimon leaving does.
#[test]
fn a_leaving_tamers_stored_cards_are_not_trashed_digivolution_cards() {
    let reg = registry();
    for (actor, leaver, _expect_noted) in [
        (
            &DELETER,
            pile(10, &[("T482-SECRET", true), ("T482-TAMER", false)]),
            false,
        ),
        (
            &DELETER,
            pile(10, &[("T482-SECRET", true), ("T482-TOP", false)]),
            true,
        ),
        (
            &BOUNCER,
            pile(10, &[("T482-SECRET", true), ("T482-TAMER", false)]),
            false,
        ),
        (
            &BOUNCER,
            pile(10, &[("T482-SECRET", true), ("T482-TOP", false)]),
            true,
        ),
        (
            &SECURER,
            pile(10, &[("T482-SECRET", true), ("T482-TAMER", false)]),
            false,
        ),
        (
            &SECURER,
            pile(10, &[("T482-SECRET", true), ("T482-TOP", false)]),
            true,
        ),
        (
            &STACKER,
            pile(10, &[("T482-SECRET", true), ("T482-TAMER", false)]),
            false,
        ),
        (
            &STACKER,
            pile(10, &[("T482-SECRET", true), ("T482-TOP", false)]),
            true,
        ),
    ] {
        let mut g = game();
        g.players[0].battle.push(pile(1, &[(actor.number, false)]));
        g.players[1].battle.push(pile(11, &[("T482-UB", false)]));
        g.players[0]
            .battle
            .push(pile(2, &[("T482-LISTENER", false)]));
        g.players[1].battle.push(leaver);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(settle(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the target left ({})",
            actor.number
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T482-SECRET"),
            "§4-7-8: the card under the leaver is trashed either way ({})",
            actor.number
        );
        assert_eq!(
            c.memory, 5,
            "rule residue never triggers a digivolution-card trash ({})",
            actor.number,
        );
    }
}

// The two explicit face-down trashes keep their host type: the Tamer op refuses a Digimon and
// the digivolution op refuses a Tamer (§4-8: only a Digimon's under cards are digivolution
// cards), leaving both piles untouched.
#[test]
fn the_explicit_face_down_trashes_refuse_the_other_host_type() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-SECRET", true), ("T482-TOP", false)]));
    g.players[0]
        .battle
        .push(pile(2, &[("T482-SECRET2", true), ("T482-TAMER", false)]));
    events_of(
        &mut g,
        &reg,
        vec![
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 1 },
            crate::OpData::TrashBottomFacedownDigivolution { iid: 2 },
        ],
    );
    assert_eq!(
        g.players[0].battle[0].stack(),
        ids(&["T482-SECRET", "T482-TOP"])
    );
    assert_eq!(
        g.players[0].battle[1].stack(),
        ids(&["T482-SECRET2", "T482-TAMER"])
    );
    assert!(g.players[0].trash.is_empty());
}

// Q1921 / Q2167: a pile the rule check trashes with an Option on top still counts as "a
// digivolution card was trashed" (recorded inference); the same holds for a face-down top,
// a pile stacked under a Digimon a moment ago. Only a Tamer's pile is out.
#[test]
fn a_rule_trashed_pile_with_an_option_or_face_down_top_does_not_trigger_trash() {
    let reg = registry();
    for (peeler, target) in [
        (
            &PEEL_ONE,
            pile(
                10,
                &[
                    ("T482-SECRET", true),
                    ("T482-UA", false),
                    ("T482-OPTION", false),
                    ("T482-B5", false),
                ],
            ),
        ),
        (
            &PEELER,
            pile(
                10,
                &[
                    ("T482-UA", false),
                    ("T482-SECRET", true),
                    ("T482-B4", false),
                    ("T482-B5", false),
                ],
            ),
        ),
    ] {
        let mut g = game();
        g.players[0].battle.push(pile(1, &[(peeler.number, false)]));
        g.players[0]
            .battle
            .push(pile(2, &[("T482-LISTENER", false)]));
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(settle(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the pile left ({})",
            peeler.number
        );
        // PEELER adds 1 itself when the pile is still there inside the effect; the listener's
        // 1 is the broadcast for the rule-trashed digivolution cards.
        let own = i32::from(std::ptr::eq(peeler, &PEELER));
        assert_eq!(
            c.memory,
            5 + own,
            "the listener ignores rule disposal ({})",
            peeler.number
        );
    }
}

// §8-2-2: a DNA source's whole pile becomes digivolution cards of the new Digimon, each card
// keeping its face — so nothing about a face-down card becomes public on the way.
#[test]
fn a_dna_source_pile_keeps_each_face_and_tells_the_opponent_nothing() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-B5", false),
        ],
    ));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.decisions.cover(0, &[11]);
    sim.decisions.cover(1, &[21]);
    let stack = sim.take_instance_stack(1).expect("take");
    assert_eq!(
        stack.iter().map(|c| c.face_down).collect::<Vec<_>>(),
        vec![true, false, false],
        "the face-down slot travels face down"
    );
    assert!(
        sim.decisions.covers(DecisionScope::pending(1, 21), 1),
        "the opponent learned nothing from the move"
    );
}

// §4-7-9: a pile whose top is face down can still be moved as a whole inside the effect that
// left it so; the top reaches the hand without being named to the opponent, the card under it
// is trashed.
#[test]
fn a_face_down_top_bounced_to_the_hand_leaves_unnamed() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-PEELBOUNCE", false)]));
    g.players[1].battle.push(pile(
        10,
        &[
            ("T482-UA", false),
            ("T482-SECRET", true),
            ("T482-TOP", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    let r = crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.players[1].hand, ids(&["T482-SECRET"]));
    assert_eq!(c.players[1].trash, ids(&["T482-TOP", "T482-UA"]));
    let left: Vec<Option<String>> = e
        .events()
        .iter()
        .filter_map(|ev| match ev {
            ClientEvent::LeftField { card, .. } if card.iid == Some(10) => Some(card.card.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(left, vec![None], "the log does not name the face-down top");
}

// §16-37 / §4-7-10: the payer owns the pile, so a face-down digivolution card can pay
// ＜Fragment≫ like any other.
#[test]
fn a_face_down_digivolution_card_can_pay_fragment() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-FRAG", false),
        ],
    ));
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = Sim::new(&mut g, &reg, &answers);
    let left = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(!left, "the deletion was prevented");
    let carrier = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("carrier");
    assert_eq!(carrier.stack(), ids(&["T482-FRAG"]));
    assert_eq!(g.players[0].trash, ids(&["T482-UA", "T482-SECRET"]));
}

// §16-12 / Q4563: the strip takes cards from the top one by one; a face-down card in the middle
// of the pile is taken like any other (it has no level, and absence of a level does not stop
// the strip), face up into the trash, and the face-up card below it becomes the Digimon.
#[test]
fn de_digivolve_peels_through_a_face_down_slot_in_the_middle() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(1, &[("T482-PEEL3", false)]));
    g.players[1].battle.push(pile(
        10,
        &[
            ("T482-UA", false),
            ("T482-SECRET", true),
            ("T482-B5", false),
            ("T482-TOP", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let left = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("still standing");
    assert_eq!(left.stack(), ids(&["T482-UA"]));
    assert!(left.face_down_ids().is_empty());
    assert_eq!(
        c.players[1].trash,
        ids(&["T482-TOP", "T482-B5", "T482-SECRET"]),
        "peeled top first, the face-down card among them"
    );
}

// §4-4-2 / §4-7-9: a face-down top placed under a Tamer is a placement the Tamer hears about,
// without learning which card it was; the card stays face down at the bottom of its pile.
#[test]
fn a_face_down_top_placed_under_a_tamer_still_triggers_the_tamer() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-PEELSTACK", false)]));
    g.players[0].battle.push(pile(2, &[("T482-TAMERL", false)]));
    g.players[1].battle.push(pile(
        10,
        &[
            ("T482-UA", false),
            ("T482-SECRET", true),
            ("T482-TOP", false),
        ],
    ));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("tamer");
    assert_eq!(tamer.stack(), ids(&["T482-SECRET", "T482-TAMERL"]));
    assert_eq!(tamer.face_down_ids(), ids(&["T482-SECRET"]));
    assert_eq!(
        c.memory, 6,
        "the Tamer's placement trigger fired once, unnamed"
    );
    assert_eq!(c.players[1].trash, ids(&["T482-TOP", "T482-UA"]));
}

// §4-7-9: ＜Material Save＞ moving a face-down card and a face-up card under a Tamer names the
// face-up one to the Tamer's trigger and the face-down one not at all — the listener fires
// once, for the unnamed placement.
#[test]
fn a_face_down_card_saved_under_a_tamer_reaches_its_trigger_unnamed() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(
        1,
        &[
            ("T482-SECRET", true),
            ("T482-UA", false),
            ("T482-SAVERL", false),
        ],
    ));
    g.players[0].battle.push(pile(3, &[("T482-TAMERL", false)]));
    let mut e = Engine::new(g, &reg);
    let r = crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 3)
        .expect("tamer");
    assert_eq!(
        tamer.stack(),
        ids(&["T482-UA", "T482-SECRET", "T482-TAMERL"])
    );
    assert_eq!(tamer.face_down_ids(), ids(&["T482-SECRET"]));
    assert_eq!(c.memory, 6, "one unnamed placement, one named");
}

// §4-7-9: a face-down card moved from under a Tamer to a Digimon's digivolution cards keeps
// its face and reaches the host's placement trigger as a counted, unnamed card.
#[test]
fn a_face_down_card_moved_from_a_tamer_to_a_digimon_arrives_unnamed() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle.push(pile(1, &[("T482-MOVER", false)]));
    g.players[0]
        .battle
        .push(pile(2, &[("T482-SECRET", true), ("T482-TAMER", false)]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host");
    assert_eq!(host.stack(), ids(&["T482-SECRET", "T482-MOVER"]));
    assert_eq!(host.face_down_ids(), ids(&["T482-SECRET"]));
    assert_eq!(c.memory, 6, "one unnamed face-down placement");
}

// Q2266/Q2267: a Tamer treated as a Digimon is both, so a face-down card placed under it is heard
// on both sides — the Tamer's own placement trigger (unnamed) and the digivolution-card side.
#[test]
fn a_tamer_treated_as_a_digimon_hears_a_face_down_placement_on_both_sides() {
    let reg = registry();
    let mut g = game();
    g.players[0].hand = (ids(&["T482-UA"])).into_iter().map(Into::into).collect();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-TREATSTORE", false)]));
    g.players[0].battle.push(pile(3, &[("T482-TAMERL", false)]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    let tamer = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 3)
        .expect("tamer");
    assert_eq!(tamer.face_down_ids(), ids(&["T482-UA"]));
    assert_eq!(
        c.memory, 7,
        "one unnamed Tamer-side trigger and one digivolution-side trigger"
    );
}

// §15-8-3: a reveal whose under-Tamer route names no card places nothing, so no placement is
// announced on either side.
#[test]
fn a_reveal_that_places_nothing_under_a_tamer_announces_nothing() {
    let reg = registry();
    let mut g = game();
    g.players[0].deck = (ids(&["T482-UA"])).into_iter().map(Into::into).collect();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-TREATREVEAL", false)]));
    g.players[0].battle.push(pile(3, &[("T482-TAMERL", false)]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].deck,
        ids(&["T482-UA"]),
        "the revealed card went back"
    );
    assert_eq!(c.memory, 5, "no placement, no trigger");
}

// §15-8-3: a hand-to-Tamer placement that finds no card places nothing, so no placement is
// announced on either side.
#[test]
fn a_hand_placement_that_finds_no_card_announces_nothing() {
    let reg = registry();
    let mut g = game();
    g.players[0]
        .battle
        .push(pile(1, &[("T482-TREATNONE", false)]));
    g.players[0].battle.push(pile(3, &[("T482-TAMERL", false)]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(settle(&mut e, r), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 5, "no placement, no trigger");
}
