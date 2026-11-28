use crate::*;

static TAMER: CardDef = CardDef {
    number: "T-493-TAM",
    name: "Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static PURPLE: CardDef = CardDef {
    number: "T-493-PUR",
    name: "Purple",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static OTHER: CardDef = CardDef {
    number: "T-493-OTHER",
    name: "Other",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static OBSERVER: CardDef = CardDef {
    number: "T-493-OBS",
    name: "Observer",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    effects: &[
        Effect::new(
            When::CardAddedToHand,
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
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 10,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
static OPTION: CardDef = CardDef {
    number: "T-493-OPT",
    name: "Option",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::THREE_MUSKETEERS],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};
static BASE: CardDef = CardDef {
    number: "T-493-BASE",
    name: "Base",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    ..CardDef::EMPTY
};

fn game() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn = 0;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 3;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![OBSERVER.number.into()]));
    g
}

fn restored<'a>(engine: &Engine, reg: &'a Registry) -> Engine<'a> {
    let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
    let copy = Engine::restore(serde_json::from_slice(&bytes).unwrap(), reg);
    assert_eq!(
        serde_json::to_value(engine.decision()).unwrap(),
        serde_json::to_value(copy.decision()).unwrap()
    );
    copy
}

#[test]
fn two_identical_tamers_keep_exclusive_roles_and_restore_the_exact_copy() {
    let reg = Registry::new(vec![
        card_registry().get("BT8-072").unwrap(),
        &TAMER,
        &PURPLE,
        &OTHER,
        &OBSERVER,
    ]);
    let mut g = game();
    g.players[0].hand = vec!["BT8-072".into()];
    g.players[0].deck = vec![
        OTHER.number.into(),
        TAMER.number.into(),
        TAMER.number.into(),
        PURPLE.number.into(),
    ];
    g.ensure_card_ids();
    let chosen = g.players[0].deck[2].clone();
    let remainder = g.players[0].deck[1].clone();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().unwrap();
    assert_eq!(d.prompt.reveal_rest, Some(RevealRemainder::DeckBottom));
    assert!(matches!(&d.kind, DecisionKind::ChooseRevealedRoles { roles, .. } if roles.len() == 2));
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.ordinal)
            .collect::<Vec<_>>(),
        [Some(1), Some(2), Some(3)]
    );
    let bad = Answer::RoleIndices(vec![vec![1], vec![1]]);
    assert_eq!(e.answer_choice(bad), StepResult::AwaitDecision);
    let mut restored = restored(&e, &reg);
    let answer = Answer::RoleIndices(vec![vec![1], vec![0]]);
    assert_eq!(e.answer_choice(answer.clone()), StepResult::Idle);
    assert_eq!(restored.answer_choice(answer), StepResult::Idle);
    assert_eq!(
        serde_json::to_value(e.committed()).unwrap(),
        serde_json::to_value(restored.committed()).unwrap()
    );
    assert_eq!(
        e.committed().players[0].hand[0].identity.cid,
        chosen.identity.cid
    );
    assert_eq!(
        e.committed().players[0].deck[0].identity.cid,
        remainder.identity.cid
    );
    assert_eq!(e.committed().players[0].trash, [PURPLE.number]);
    assert_eq!(
        e.committed().memory,
        8,
        "only the actual Tamer hand addition triggers the observer"
    );
}

#[test]
fn unique_revealed_option_requires_consent_and_never_uses_the_hand_copy() {
    let reg = Registry::new(vec![
        card_registry().get("BT6-065").unwrap(),
        &BASE,
        &OPTION,
        &OTHER,
        &OBSERVER,
    ]);
    for (use_option, locked) in [(false, false), (true, false), (true, true)] {
        let mut g = game();
        if locked {
            g.timed_option_locks.push(crate::state::TimedOptionLock(
                0,
                crate::DurationData::ThisTurn,
                None,
            ));
        }
        g.players[0]
            .battle
            .push(Instance::new(2, vec![BASE.number.into()]));
        g.players[0].hand = vec!["BT6-065".into(), OPTION.number.into()];
        g.players[0].deck = vec![OTHER.number.into(); 6];
        g.players[0].deck[4] = OPTION.number.into();
        g.ensure_card_ids();
        let bystander = g.players[0].hand[1].identity.cid;
        let revealed = g.players[0].deck[4].identity.cid;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, min: 0, max: 1, .. } if options == &[OPTION.number])
        );
        assert_eq!(
            e.decision().unwrap().prompt.reveal_rest,
            Some(RevealRemainder::Trash)
        );
        let mut e = restored(&e, &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(if use_option { vec![0] } else { vec![] })),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c.identity.cid == bystander)
        );
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|c| c.identity.cid == revealed)
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c.identity.cid == revealed)
        );
        assert_eq!(
            e.committed().memory,
            if use_option && !locked { 8 } else { 6 },
            "revealed Option processing creates no hand addition"
        );
    }
}

#[test]
fn malformed_reveal_owner_is_refused_without_mutation() {
    let mut g = game();
    g.ensure_card_ids();
    let before = serde_json::to_value(&g).unwrap();
    let reg = Registry::new(vec![]);
    let mut sim = super::Sim::new(&mut g, &reg, &[]);
    assert_eq!(
        sim.begin_owned_deck_reveal(usize::MAX, 3).unwrap(),
        usize::MAX
    );
    assert!(sim.game.owned_reveals.is_empty());
    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
}

static ROUTE_UNDER: CardDef = CardDef {
    number: "T-493-UNDER",
    name: "Route under",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::reveal(
                    ctx.controller,
                    4,
                    RevealRemainder::DeckBottom,
                    |ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![crate::RevealRouteData::Under {
                                    host: ctx.game.test_reference(1),
                                    offsets: vec![DeckOffset(0), DeckOffset(1)],
                                    face_down: false,
                                    tamer_only: true,
                                }],
                                rest: RevealRemainder::DeckBottom,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static ROUTE_SECURITY: CardDef = CardDef {
    number: "T-493-SEC",
    name: "Route security",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::reveal(
                    ctx.controller,
                    4,
                    RevealRemainder::DeckBottom,
                    |_, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![crate::RevealRouteData::Security(vec![
                                    DeckOffset(0),
                                    DeckOffset(1),
                                ])],
                                rest: RevealRemainder::DeckBottom,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn every_ordered_destination_preserves_copy_identity_through_both_restores() {
    for source in [&ROUTE_UNDER, &ROUTE_SECURITY] {
        let reg = Registry::new(vec![source, &TAMER, &PURPLE, &OTHER, &OBSERVER]);
        let mut g = game();
        g.players[0].hand = vec![source.number.into()];
        g.players[0].deck = vec![
            OTHER.number.into(),
            PURPLE.number.into(),
            TAMER.number.into(),
            TAMER.number.into(),
        ];
        g.ensure_card_ids();
        let original: Vec<_> = g.players[0].deck.iter().map(|c| c.identity.cid).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.source.as_deref(),
            Some(source.number)
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::OrderCards { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 0])),
            StepResult::AwaitDecision
        );
        let mut e = restored(&e, &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.reveal_rest,
            Some(RevealRemainder::DeckBottom)
        );
        assert_eq!(
            e.decision()
                .unwrap()
                .prompt
                .revealed
                .iter()
                .map(|r| r.ordinal)
                .collect::<Vec<_>>(),
            [Some(3), Some(4)]
        );
        let mut e = restored(&e, &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        let g = e.committed();
        assert!(g.owned_reveals.iter().all(Option::is_none));
        assert_eq!(
            g.players[0]
                .deck
                .iter()
                .map(|c| c.identity.cid)
                .collect::<Vec<_>>(),
            [original[1], original[0]]
        );
        let placed: Vec<_> = if source.number == ROUTE_UNDER.number {
            g.players[0].battle[0]
                .stack
                .iter()
                .take(2)
                .map(|c| c.card.identity.cid)
                .collect()
        } else {
            g.players[0]
                .security
                .iter()
                .map(|c| c.card.identity.cid)
                .collect()
        };
        assert_eq!(placed, [original[3], original[2]]);
        assert_eq!(
            g.memory, 10,
            "ordering and placement create no hand addition"
        );
    }
}

#[test]
fn remaining_cards_can_return_to_either_end_after_the_mandatory_add() {
    for (number, count) in [("BT12-080", 3), ("BT14-056", 5)] {
        let registry = card_registry();
        let def = registry.get(number).unwrap();
        let reg = Registry::new(vec![def, &OTHER, &TAMER]);
        for top in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 10;
            g.players[0].hand = vec![number.into()];
            g.players[0].deck = vec![OTHER.number.into(); count + 1];
            g.players[0].deck[0] = TAMER.number.into();
            g.players[0].deck[count] = number.into();
            g.ensure_card_ids();
            let original = g.clone();
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut destinations = 0;
            let mut orders = 0;
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let answer = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                    DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                        let label = e.decision().unwrap().prompt.label.as_ref().unwrap();
                        assert!(label.zh_hans.contains("张翻开的卡牌"));
                        assert!(label.zh_hans.contains("上方"));
                        assert!(label.zh_hans.contains("下方"));
                        assert_eq!(roles.len(), 2);
                        assert_eq!(e.game().players[0].hand, [number]);
                        destinations += 1;
                        let order = (0..options.len()).rev().collect();
                        if top {
                            Answer::RoleIndices(vec![order, vec![]])
                        } else {
                            Answer::RoleIndices(vec![vec![], order])
                        }
                    }
                    DecisionKind::OrderCards { selected, .. } => {
                        orders += 1;
                        Answer::Indices(selected.iter().copied().rev().collect())
                    }
                    kind => panic!("unexpected {kind:?}"),
                };
                let mut copy = restored(&e, &reg);
                result = e.answer_choice(answer.clone());
                assert_eq!(copy.answer_choice(answer), result);
                assert_eq!(
                    serde_json::to_value(e.game()).unwrap(),
                    serde_json::to_value(copy.game()).unwrap()
                );
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(destinations, 1);
            assert_eq!(
                orders, 0,
                "destination and order are recorded in the same answer"
            );
            let p = &e.committed().players[0];
            assert_eq!(
                p.hand[0].identity.cid,
                original.players[0].deck[count].identity.cid
            );
            assert_eq!(
                p.deck.last().unwrap().number().as_str(),
                if top { OTHER.number } else { TAMER.number }
            );
            assert_eq!(p.deck.len(), count);
            let mut expected: Vec<_> = original.players[0].deck[1..count]
                .iter()
                .rev()
                .map(|card| card.identity.cid)
                .collect();
            if top {
                expected.insert(0, original.players[0].deck[0].identity.cid);
            } else {
                expected.push(original.players[0].deck[0].identity.cid);
            }
            assert_eq!(
                p.deck
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect::<Vec<_>>(),
                expected
            );
            assert!(e.committed().owned_reveals.is_empty());
        }
    }
}
