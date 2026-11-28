//! Synthetic fixtures isolate mixed selection, count constraints and source lifetime.
use crate::cards::prelude::{Op, SelectedBudgetCard};
use crate::decision::prompt::catalog::bt26_081::PLAY_PICK;
use crate::*;

const fn body(number: &'static str, cost: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        play_cost: CardNumber::new(cost),
        dp: CardNumber::new(3000),
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
static THREE: CardDef = body("T555-3", 3);
static FIVE: CardDef = body("T555-5", 5);
static ZERO: CardDef = body("T555-0", 0);
static ABSENT: CardDef = CardDef {
    play_cost: CardNumber::ABSENT,
    ..body("T555-ABSENT", 3)
};

fn selection(ctx: &Ctx, budget: CardBudget) -> Result<Vec<SelectedBudgetCard>, NeedDecision> {
    ctx.pick_budget_cards_prompt(
        &[
            (crate::BudgetSourceData::Hand, CardFilter::any()),
            (crate::BudgetSourceData::Hand, CardFilter::any()),
            (crate::BudgetSourceData::Trash(0), CardFilter::any()),
            (crate::BudgetSourceData::Trash(1), CardFilter::any()),
            (
                crate::BudgetSourceData::Under(ctx.game.test_reference(2)),
                CardFilter::any(),
            ),
        ],
        budget,
        &PLAY_PICK,
    )
}
fn play(cards: Vec<SelectedBudgetCard>) -> Vec<Op> {
    crate::SimultaneousData::PlayWithoutPaying {
        sources: cards
            .into_iter()
            .map(|card| crate::PlaySourceData::Selected { card })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops()
}
static USER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(play(selection(
                    ctx,
                    CardBudget::printed_play_cost(8),
                )?)))
            },
        },
    )],
    ..body("T555-USER", 3)
};
static EXACT: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(play(selection(
                    ctx,
                    CardBudget::exact_printed_play_cost(8).count(3, 3),
                )?)))
            },
        },
    )],
    ..body("T555-EXACT", 3)
};
static INVALIDATE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let cards = selection(ctx, CardBudget::printed_play_cost(8))?;
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: 0,
                        indices: vec![0],
                    }],
                    move |_, _| Ok(crate::OutcomeData::Sequence(play(cards.clone()))),
                ))
            },
        },
    )],
    ..body("T555-INVALIDATE", 3)
};

static RECYCLE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let cards = selection(ctx, CardBudget::printed_play_cost(8))?;
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: 0,
                        indices: vec![0],
                    }],
                    move |_, _| {
                        let cards = cards.clone();
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::MoveToHand {
                                player: 0,
                                zone: CardZone::Trash,
                                indices: vec![0],
                            }],
                            move |_, _| Ok(crate::OutcomeData::Sequence(play(cards.clone()))),
                        ))
                    },
                ))
            },
        },
    )],
    ..body("T555-RECYCLE", 3)
};

fn setup(user: &CardDef) -> (Game, Registry) {
    let mut defs = cards::all_cards();
    defs.extend([
        &THREE,
        &FIVE,
        &ZERO,
        &ABSENT,
        &USER,
        &EXACT,
        &INVALIDATE,
        &RECYCLE,
    ]);
    let mut players = [Player::default(), Player::default()];
    for p in &mut players {
        p.deck = vec![THREE.number.into(); 6];
        p.security = vec![SecCard::down(THREE.number.into()); 3];
    }
    players[0]
        .battle
        .push(Instance::new(1, vec![user.number.into()]));
    let mut g = Game::from_players(players);
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 10;
    g.ensure_next_iid(100);
    (g, Registry::new(defs))
}
fn saved<'r>(e: &Engine<'r>, r: &'r Registry) -> Engine<'r> {
    Engine::restore(
        serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
        r,
    )
}

#[test]
fn shared_budget_rejects_overflow_duplicate_indices_and_preserves_same_number_copies() {
    let (mut g, r) = setup(&USER);
    g.players[0].hand = vec![THREE.number.into(), ABSENT.number.into()];
    g.players[0].trash = vec![FIVE.number.into(), THREE.number.into()];
    let mut e = Engine::new(g.clone(), &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseCardsSumCapped {
        options,
        zones,
        values,
        owners,
        cap,
        ..
    } = &e.decision().unwrap().kind
    else {
        panic!("sum selection")
    };
    assert_eq!(options, &[THREE.number, FIVE.number, THREE.number]);
    assert_eq!(zones, &[CardZone::Hand, CardZone::Trash, CardZone::Trash]);
    assert_eq!(values, &[3, 5, 3]);
    assert_eq!(owners, &[0, 0, 0]);
    assert_eq!(*cap, 8);
    for answer in [vec![0, 1, 2], vec![0, 0], vec![3]] {
        assert_eq!(e.resume(Answer::Indices(answer)), StepResult::AwaitDecision);
        assert_eq!(e.game().players[0].hand.len(), 2);
    }
    e = saved(&e, &r);
    assert_eq!(e.resume(Answer::Indices(vec![0, 1])), StepResult::Idle);
    assert_eq!(e.game().memory, 10);
    assert_eq!(e.game().players[0].trash.len(), 1);
    assert_eq!(e.game().players[0].battle.len(), 3);
    let mut duplicate = Engine::new(g, &r);
    duplicate.act(Action::ActivateMain { iid: 1 });
    assert_eq!(
        duplicate.resume(Answer::Indices(vec![0, 2])),
        StepResult::Idle
    );
    assert_eq!(duplicate.game().players[0].battle.len(), 3);
    assert_eq!(duplicate.game().players[0].trash.len(), 1);
}

#[test]
fn exact_sum_and_count_handle_zero_values_and_impossible_complete_sets() {
    let (mut g, r) = setup(&EXACT);
    g.players[0].hand = vec![THREE.number.into(), ZERO.number.into()];
    g.players[0].trash = vec![FIVE.number.into()];
    let mut e = Engine::new(g.clone(), &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    for answer in [vec![], vec![0, 2], vec![0, 1]] {
        assert_eq!(e.resume(Answer::Indices(answer)), StepResult::AwaitDecision);
    }
    assert_eq!(e.resume(Answer::Indices(vec![0, 1, 2])), StepResult::Idle);
    assert_eq!(e.game().players[0].battle.len(), 4);
    g.players[0].hand.pop();
    let mut e = Engine::new(g, &r);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(e.game().players[0].battle.len(), 1);
}

#[test]
fn partial_source_loss_never_substitutes_a_same_number_card() {
    let (mut g, r) = setup(&INVALIDATE);
    g.players[0].hand = vec![THREE.number.into(), THREE.number.into()];
    g.players[0].trash = vec![FIVE.number.into()];
    let mut e = Engine::new(g, &r);
    e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(e.resume(Answer::Indices(vec![0, 2])), StepResult::Idle);
    assert_eq!(e.game().players[0].hand.len(), 1);
    assert_eq!(e.game().players[0].battle.len(), 2);
    assert_eq!(
        e.game().players[0]
            .trash
            .iter()
            .map(|c| c.number().as_str())
            .collect::<Vec<_>>(),
        vec![THREE.number]
    );
}

#[test]
fn public_other_owner_and_filtered_under_positions_keep_their_sources() {
    let (mut g, r) = setup(&USER);
    g.players[1].trash = vec![FIVE.number.into()];
    g.players[0].battle.push(Instance::new(
        2,
        vec![
            ABSENT.number.into(),
            THREE.number.into(),
            THREE.number.into(),
        ],
    ));
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseCardsSumCapped {
        zones,
        owners,
        locations,
        ..
    } = &e.decision().unwrap().kind
    else {
        panic!("sum")
    };
    assert_eq!(zones, &[CardZone::Trash, CardZone::Under]);
    assert_eq!(owners, &[1, 0]);
    assert_eq!(
        locations,
        &[
            None,
            Some(crate::PickLocationData {
                iid: 2,
                position: Some(1)
            })
        ]
    );
    assert_eq!(e.resume(Answer::Indices(vec![0, 1])), StepResult::Idle);
    assert_eq!(e.game().players[1].battle.len(), 1);
    assert_eq!(e.game().players[0].battle.len(), 3);
    assert_eq!(
        e.game().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .stack()
            .len()
            .saturating_sub(1),
        1
    );
}

#[test]
fn private_delivery_decline_and_replay_do_not_reveal_other_hands() {
    let (mut g, r) = setup(&USER);
    g.players[0].hand = vec![FIVE.number.into()];
    g.players[1].hand = vec![THREE.number.into()];
    let mut e = Engine::new(g.clone(), &r);
    e.act(Action::ActivateMain { iid: 1 });
    let opp =
        serde_json::to_string(&player_view(e.game(), 1, &r).expect("board query settles")).unwrap();
    assert!(!opp.contains(FIVE.number));
    let log = serde_json::to_string(&e.event_log().project(EventViewer::Seat(1))).unwrap();
    assert!(!log.contains(FIVE.number));
    e = saved(&e, &r);
    assert_eq!(e.resume(Answer::Indices(vec![])), StepResult::Idle);
    assert_eq!(e.game().players[0].hand.len(), 1);
    let mut replay = Engine::new(g, &r);
    replay.act(Action::ActivateMain { iid: 1 });
    replay.resume(Answer::Indices(vec![]));
    assert_eq!(
        serde_json::to_value(e.game()).unwrap(),
        serde_json::to_value(replay.game()).unwrap()
    );
}

#[test]
fn shifted_positions_follow_the_copy_but_leave_and_return_expires_it() {
    let (mut g, r) = setup(&INVALIDATE);
    g.players[0].hand = vec![ABSENT.number.into(), THREE.number.into()];
    let mut e = Engine::new(g, &r);
    e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(e.resume(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(e.game().players[0].battle.len(), 2);
    assert!(e.game().players[0].hand.is_empty());
    let (mut g, r) = setup(&RECYCLE);
    g.players[0].hand = vec![THREE.number.into()];
    let mut e = Engine::new(g, &r);
    e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(e.resume(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(e.game().players[0].battle.len(), 1);
    assert_eq!(e.game().players[0].hand.len(), 1);
}
