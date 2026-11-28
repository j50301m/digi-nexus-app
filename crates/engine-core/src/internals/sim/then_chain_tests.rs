//! What happens when an effect's `Then` chain runs past the engine's step bound.
//!
//! The bound is not only a runaway-continuation guard. Repeated processing is authored as a
//! chain — one `Then` step per repetition — so the number of steps is DATA: BT18-052 takes one
//! per face-up security card, BT17-075 one per Tamer. Such a board is rare and legal, and the
//! chain used to stop at the bound and end the run in `Nothing`: the repetitions up to the bound
//! happened, the rest did not, and the board showed nothing that distinguished the truncated
//! result from the complete one.
//!
//! Raising the bound only moves the line. Refusing the step says where the line is.

use crate::*;

/// A `Then` chain `depth` steps long, each step drawing a card so no step is empty.
fn chain(player: Pid, depth: usize) -> CardOutcome {
    let ops = vec![crate::OpData::Draw { player, n: 1 }];
    if depth == 0 {
        return crate::OutcomeData::Sequence(ops);
    }
    crate::OutcomeData::then_sequence(ops, move |_ctx, _applied| Ok(chain(player, depth - 1)))
}

/// `[On Play]` runs a chain one step longer than the engine allows.
static OVERLONG: CardDef = CardDef {
    number: "T-CHAINLONG",
    name: "Chainlongmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(chain(ctx.controller, super::triggers::MAX_THEN_STEPS + 1)),
        },
    )],
    ..CardDef::EMPTY
};

/// The same shape at exactly the bound — the control that says the harness itself resolves.
static WITHIN: CardDef = CardDef {
    number: "T-CHAINOK",
    name: "Chainokmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(chain(ctx.controller, super::triggers::MAX_THEN_STEPS)),
        },
    )],
    ..CardDef::EMPTY
};

fn board(card: &str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = 5;
    g.next_iid = 60;
    // One draw per step, terminal included, so the deck has to outlast the bound.
    g.players[0].deck = vec!["T-CHAINOK".into(); super::triggers::MAX_THEN_STEPS * 2];
    g.players[0].hand = vec![(card.to_string()).into()];
    g
}

// Past the bound the whole action is refused and NOTHING commits — not the play, not the draws
// the steps before the bound made.
// REVERT-PROOF: return `Ok(Outcome::Nothing)` from the bound check instead of recording the
// fault and this reads `Idle` with the card played and the chain's prefix resolved.
#[test]
fn a_then_chain_past_the_bound_abandons_the_action() {
    let reg = Registry::new(vec![&OVERLONG, &WITHIN]);
    let mut before = board("T-CHAINLONG");
    before.ensure_card_ids();
    let mut e = Engine::new(before.clone(), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Failed(EngineFault::ThenChainTooLong {
            box_id: Some(EffectBoxId {
                card: "T-CHAINLONG",
                index: 0,
                active_at: ActiveAt::Top,
            }),
            limit: super::triggers::MAX_THEN_STEPS,
        }),
        "the engine says which run it could not finish"
    );
    let after = e.committed();
    assert_eq!(after.players[0].hand, before.players[0].hand);
    assert_eq!(after.players[0].deck.len(), before.players[0].deck.len());
    assert!(after.players[0].battle.is_empty());
    assert_eq!(after.memory, before.memory);
}

// One step inside the bound resolves in full: the card is played and every step drew.
#[test]
fn a_then_chain_within_the_bound_resolves_in_full() {
    let reg = Registry::new(vec![&OVERLONG, &WITHIN]);
    let mut e = Engine::new(board("T-CHAINOK"), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].hand.len(),
        super::triggers::MAX_THEN_STEPS + 1,
        "one draw per step, terminal included"
    );
}

// ── Which box the fault names ────────────────────────────────────────────────

/// An INHERITED `[When Digivolving]` whose chain runs past the bound. Printed on the card that
/// ends up UNDER the stack, which is the whole point: the box that overflowed is not on the top
/// card, and it is not in the top card's `effects` at all.
static UNDER_OVERLONG: CardDef = CardDef {
    number: "T-UNDERLONG",
    name: "Underlongmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(chain(ctx.controller, super::triggers::MAX_THEN_STEPS + 1)),
        },
    )],
    ..CardDef::EMPTY
};

/// A plain Lv.4 to digivolve on top of it — no effects of its own.
static PLAIN_TOP: CardDef = CardDef {
    number: "T-PLAINTOP",
    name: "Plaintopmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

// The fault names the card that PRINTS the overflowing box, and which box it is. Reading the
// acting instance's top face named the wrong card here AND lost the index — an inherited box is
// not in the top card's `effects`, so the search came back empty.
// REVERT-PROOF: search only the top card's `effects` and this reads `None` (the sentinel that
// used to print as "(no effect box)").
#[test]
fn an_inherited_box_is_named_on_the_card_that_prints_it() {
    let reg = Registry::new(vec![&UNDER_OVERLONG, &PLAIN_TOP, &WITHIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = 5;
    g.next_iid = 60;
    g.players[0].deck = vec!["T-CHAINOK".into(); super::triggers::MAX_THEN_STEPS * 2];
    g.players[0].hand = vec!["T-PLAINTOP".into()];
    g.players[0]
        .battle
        .push(Instance::new(7, vec!["T-UNDERLONG".into()]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 7,
        }),
        StepResult::Failed(EngineFault::ThenChainTooLong {
            box_id: Some(EffectBoxId {
                card: "T-UNDERLONG",
                index: 0,
                active_at: ActiveAt::Inherited,
            }),
            limit: super::triggers::MAX_THEN_STEPS,
        }),
    );
}

// Synthetic effects exercise the real dispatcher and continuation runner.
#[test]
fn reveal_reports_exposed_and_added_counts_separately() {
    let reg = Registry::new(vec![]);
    for trash_rest in [false, true] {
        for (available, offsets, expected_hand, complete) in [
            (3, vec![DeckOffset(1)], 1, true),
            (3, vec![], 0, true),
            (
                1,
                vec![DeckOffset(0), DeckOffset(0), DeckOffset(2)],
                1,
                false,
            ),
            (1, vec![DeckOffset(2)], 0, false),
            (0, vec![DeckOffset(0)], 0, false),
        ] {
            let mut g = Game::new();
            g.players[0].deck = vec!["T-CARD".into(); available];
            let op = if trash_rest {
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Hand(offsets)],
                    rest: RevealRemainder::Trash,
                }
            } else {
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Hand(offsets)],
                    rest: RevealRemainder::DeckBottom,
                }
            };
            let answers = [Answer::Indices((0..available - expected_hand).collect())];
            let mut sim = super::Sim::new(&mut g, &reg, &answers);
            sim.begin_owned_deck_reveal(0, 3).unwrap();
            let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            assert_eq!(applied.count(0), available);
            assert_eq!(applied.revealed_to_hand(0), expected_hand);
            assert_eq!(applied.took_effect(0), complete);
            assert_eq!(applied.cost_paid(), complete);
            assert_eq!(sim.game.players[0].hand.len(), expected_hand);
            let rest = available - expected_hand;
            assert_eq!(
                sim.game.players[0].deck.len(),
                if trash_rest { 0 } else { rest }
            );
            assert_eq!(
                sim.game.players[0].trash.len(),
                if trash_rest { rest } else { 0 }
            );
            assert_eq!(applied.revealed_to_hand(1), 0);
        }
    }
}

#[test]
fn real_partial_reports_block_paid_but_never_block_independent_then() {
    let reg = Registry::new(vec![&WITHIN]);
    for paid in [false, true] {
        for available in [0, 1, 2] {
            let mut g = Game::new();
            g.players[0].deck = vec!["T-CHAINOK".into(); available];
            let ops = vec![crate::OpData::Draw { player: 0, n: 2 }];
            let next = move |ctx: &Ctx, applied: &Applied| {
                assert_eq!(ctx.game.hand_len(0), available);
                assert_eq!(applied.count(0), available);
                assert_eq!(applied.took_effect(0), available == 2);
                assert_eq!(applied.cost_paid(), available == 2);
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            };
            let outcome = if paid {
                crate::OutcomeData::paid_sequence(ops, next)
            } else {
                crate::OutcomeData::then_sequence(ops, next)
            };
            let site = super::triggers::RunSite::new(
                &WITHIN.effects[0],
                None,
                Some("T-CHAINOK".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
            );
            let mut sim = super::Sim::new(&mut g, &reg, &[]);
            sim.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_effect_ops(
                    ops,
                    "T-CHAINOK",
                    super::BoxIdx::Effect(0),
                    site.self_iid,
                    0,
                    0,
                )
            })
            .unwrap();
            assert_eq!(sim.game.players[0].hand.len(), available);
            assert_eq!(sim.game.memory, i32::from(!paid || available == 2));
            assert_eq!(
                sim.events
                    .iter()
                    .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. })),
                paid && available < 2
            );
        }
    }
}

static PAY_AFTER_DRAW: PromptRef = PromptRef::new(
    "Trash the drawn card?",
    "引いたカードを破棄する？",
    "廢棄剛抽的卡？",
    "废弃刚抽的卡？",
);
static FINISH_AFTER_DRAW: PromptRef =
    PromptRef::new("Gain 2 memory?", "メモリー+2？", "記憶體+2？", "记忆体+2？");
static NESTED: CardDef = CardDef {
    number: "T-NESTED-464",
    name: "Nestedmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Draw { player: p, n: 1 }],
                    move |ctx, applied| {
                        assert_eq!(applied.count(0), 1);
                        assert_eq!(ctx.game.own_hand(), &["T-FIRST".to_string()]);
                        if !ctx.pick_yesno_prompt(&PAY_AFTER_DRAW)? {
                            // Declining this optional step still reaches the independent draw.
                            return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: p,
                                n: 1,
                            }]));
                        }
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: p,
                                indices: vec![0],
                            }],
                            move |ctx, cost| {
                                assert!(cost.cost_paid());
                                assert_eq!(ctx.game.hand_len(p), 0);
                                assert_eq!(ctx.game.trash(p), &["T-FIRST".to_string()]);
                                Ok(crate::OutcomeData::then_sequence(
                                    vec![crate::OpData::Draw { player: p, n: 1 }],
                                    move |ctx, drawn| {
                                        assert_eq!(drawn.count(0), 1);
                                        assert_eq!(ctx.game.own_hand(), &["T-SECOND".to_string()]);
                                        Ok(if ctx.pick_yesno_prompt(&FINISH_AFTER_DRAW)? {
                                            crate::OutcomeData::Sequence(vec![
                                                crate::OpData::GainMemory {
                                                    player: p,
                                                    delta: 2,
                                                },
                                            ])
                                        } else {
                                            crate::OutcomeData::Nothing
                                        })
                                    },
                                ))
                            },
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn nested_then_paid_questions_observe_each_completed_step_and_replay_once() {
    let reg = Registry::new(vec![&NESTED]);
    for (pay, finish) in [(false, false), (true, false), (true, true)] {
        let mut expected = None;
        for restore in [false, true] {
            let mut g = board("T-NESTED-464");
            g.players[0].deck = vec!["T-SECOND".into(), "T-FIRST".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            let answers = if pay { vec![pay, finish] } else { vec![pay] };
            for (step, answer) in answers.iter().enumerate() {
                assert_eq!(
                    e.decision().unwrap().prompt.label,
                    Some(if step == 0 {
                        PAY_AFTER_DRAW.text().clone()
                    } else {
                        FINISH_AFTER_DRAW.text().clone()
                    })
                );
                let decision = serde_json::to_value(e.decision()).unwrap();
                let state = serde_json::to_value(e.game()).unwrap();
                let events = serde_json::to_value(e.events()).unwrap();
                if restore {
                    let saved = serde_json::to_string(&e.snapshot()).unwrap();
                    e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                    assert_eq!(serde_json::to_value(e.decision()).unwrap(), decision);
                    assert_eq!(serde_json::to_value(e.game()).unwrap(), state);
                    assert_eq!(serde_json::to_value(e.events()).unwrap(), events);
                    let before = serde_json::to_value(e.snapshot()).unwrap();
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![999])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), before);
                    assert_eq!(serde_json::to_value(e.decision()).unwrap(), decision);
                    assert_eq!(serde_json::to_value(e.game()).unwrap(), state);
                    assert_eq!(serde_json::to_value(e.events()).unwrap(), events);
                }
                assert_eq!(
                    e.answer_choice(Answer::Bool(*answer)),
                    if step + 1 == answers.len() {
                        StepResult::Idle
                    } else {
                        StepResult::AwaitDecision
                    }
                );
            }
            let g = e.committed();
            assert!(g.players[0].deck.is_empty());
            assert_eq!(g.players[0].hand.len(), if pay { 1 } else { 2 });
            assert_eq!(g.players[0].trash.len(), usize::from(pay));
            assert_eq!(g.memory, if pay && finish { 4 } else { 2 });
            let final_state = (
                serde_json::to_value(g).unwrap(),
                serde_json::to_value(e.events()).unwrap(),
            );
            if let Some(expected) = &expected {
                assert_eq!(&final_state, expected);
            } else {
                expected = Some(final_state);
            }
        }
    }
}

#[test]
fn empty_paid_cost_is_unmet_even_though_an_empty_report_is_vacuously_complete() {
    let reg = Registry::new(vec![&WITHIN]);
    let mut g = Game::new();
    let site = super::triggers::RunSite::new(
        &WITHIN.effects[0],
        None,
        Some("T-CHAINOK".into()),
        0,
        crate::LiveEvent::InvokedOnPlay { iid: 1 },
    );
    let mut sim = super::Sim::new(&mut g, &reg, &[]);
    sim.resolve_and_apply(
        crate::OutcomeData::paid_sequence(vec![], |_, _| {
            panic!("an absent cost cannot buy the benefit")
        }),
        &site,
        |sim, ops| sim.apply_sequence(ops, None, 0, 0),
    )
    .unwrap();
    assert_eq!(sim.game.memory, 0);
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
    );
}

#[test]
fn checkpoint_target_reduction_keeps_partial_reports_and_dormant_grants_distinct() {
    let reg = Registry::new(vec![&WITHIN]);
    for protected in 0..=2 {
        for kind in 0..3 {
            let mut g = Game::new();
            for index in 0..2 {
                let mut instance = Instance {
                    iid: index + 1,
                    stack: vec![WITHIN.number.into()],
                    links: vec![],
                    suspended: false,
                    installed: vec![],
                    buffs: vec![],
                    played_this_turn: false,
                    entered_turn: 0,
                    entered_by_effect: false,
                    digivolved_by_effect: false,
                };
                if index < protected {
                    instance.buffs.push(Buff::rule(
                        BuffKind::Immune(Immunity::OpponentDigimonEffects),
                        crate::DurationData::ThisTurn,
                    ));
                }
                g.players[1].battle.push(instance);
            }
            let targets = vec![1, 2];
            let op = match kind {
                0 => crate::OpData::GrantImmunity {
                    targets,
                    immunity: Immunity::OpponentDigimonEffects,
                    duration: crate::DurationData::ThisTurn,
                },
                1 => crate::OpData::OverrideCardInfo {
                    targets,
                    name: Some(crate::NameOverride::test_name("Changedmon")),
                    colors: vec![Color::Blue],
                    base_dp: Some(7000),
                    duration: crate::DurationData::ThisTurn,
                },
                // RunUnannounced installs on both targets, even while one is immune.
                _ => crate::OpData::GrantKeyword {
                    targets,
                    keyword: Kw::Blocker,
                    duration: crate::DurationData::ThisTurn,
                },
            };
            let mut sim = super::Sim::new(&mut g, &reg, &[]);
            let applied = sim
                .apply_effect_ops(
                    vec![op],
                    WITHIN.number,
                    super::BoxIdx::Effect(0),
                    None,
                    0,
                    0,
                )
                .unwrap();
            let complete = protected == 0 || kind != 1;
            let actual = if kind != 1 { 2 } else { 2 - protected } as usize;
            assert_eq!(applied.reports().len(), 1);
            assert_eq!(applied.count(0), actual);
            assert_eq!(applied.granted_to(0), actual);
            assert_eq!(
                applied.took_effect(0),
                complete,
                "kind={kind}, protected={protected}"
            );
            assert_eq!(applied.cost_paid(), complete);
            for (index, instance) in sim.game.players[1].battle.iter().enumerate() {
                let was_protected = index < protected as usize;
                let installed = true;
                assert_eq!(
                    instance.buffs.len(),
                    usize::from(was_protected) + usize::from(installed)
                );
            }
        }
    }
}

#[test]
fn then_uses_actual_hand_additions_even_when_reveal_is_incomplete() {
    let reg = Registry::new(vec![&WITHIN]);
    for trash_rest in [false, true] {
        let mut g = Game::new();
        g.players[0].deck = vec![WITHIN.number.into(); 2];
        let op = if trash_rest {
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![crate::RevealRouteData::Hand(vec![DeckOffset(0)])],
                rest: RevealRemainder::Trash,
            }
        } else {
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![crate::RevealRouteData::Hand(vec![DeckOffset(0)])],
                rest: RevealRemainder::DeckBottom,
            }
        };
        let site = super::triggers::RunSite::new(
            &WITHIN.effects[0],
            None,
            Some(WITHIN.number.into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
        );
        let mut sim = super::Sim::new(&mut g, &reg, &[]);
        sim.begin_owned_deck_reveal(0, 5).unwrap();
        sim.resolve_and_apply(
            crate::OutcomeData::then_sequence(vec![op], |ctx, applied| {
                assert_eq!(ctx.game.hand_len(0), 1);
                assert_eq!(applied.count(0), 2);
                assert!(!applied.took_effect(0));
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: applied.revealed_to_hand(0) as i32,
                    },
                ]))
            }),
            &site,
            |sim, ops| {
                sim.apply_effect_ops(
                    ops,
                    WITHIN.number,
                    super::BoxIdx::Effect(0),
                    site.self_iid,
                    0,
                    0,
                )
            },
        )
        .unwrap();
        assert_eq!(sim.game.memory, 1);
    }
}

#[test]
fn remaining_reveal_wrappers_report_real_hand_additions_and_zero_for_returns() {
    let reg = Registry::new(vec![]);
    for available in [0, 1, 3] {
        for return_only in [false, true] {
            let mut game = Game::new();
            game.players[0].hand.push("H".into());
            game.players[0].deck = (0..available)
                .map(|n| format!("R{n}"))
                .map(Into::into)
                .collect();
            let op = if return_only {
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![],
                    rest: RevealRemainder::DeckBottom,
                }
            } else {
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![
                        crate::RevealRouteData::Trash(vec![DeckOffset(0)]),
                        crate::RevealRouteData::Hand(vec![
                            DeckOffset(0),
                            DeckOffset(1),
                            DeckOffset(1),
                            DeckOffset(99),
                        ]),
                    ],
                    rest: RevealRemainder::DeckBottom,
                }
            };
            let answers = [Answer::Indices((0..available).collect())];
            let mut sim = super::Sim::new(&mut game, &reg, &answers);
            sim.begin_owned_deck_reveal(0, 3).unwrap();
            let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            let to_hand = usize::from(!return_only && available == 3);
            let trashed = usize::from(!return_only && available > 0);
            assert_eq!(applied.reports().len(), 1);
            assert_eq!(applied.count(0), available);
            assert_eq!(applied.revealed_to_hand(0), to_hand);
            assert_eq!(applied.took_effect(0), available == 3);
            assert_eq!(sim.game.players[0].hand.len(), 1 + to_hand);
            assert_eq!(sim.game.players[0].trash.len(), trashed);
            assert_eq!(
                sim.game.players[0].deck.len(),
                available - to_hand - trashed
            );
            if to_hand == 1 {
                assert_eq!(sim.game.players[0].hand, ["H", "R1"]);
            }
        }
    }
}

#[test]
fn shared_hand_trash_draw_depends_on_actual_payment() {
    static GATE: PromptRef = PromptRef::new("Pay?", "払う？", "支付？", "支付？");
    static PICK: PromptRef = PromptRef::new("Trash", "破棄", "廢除", "丢弃");
    let reg = Registry::new(vec![&WITHIN]);
    for disappears in [false, true] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.players[0].hand = vec!["T-CHAINOK".into(); 2];
        g.players[0].deck = vec!["T-CHAINOK".into(); 2];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![1]))))];
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            Some("T-CHAINOK".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        static EFFECT: Effect = Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(crate::cards::common::trash_one_in_hand_draw_two(
                    |_, _| true,
                    &GATE,
                    &PICK,
                )),
            },
        );
        let outcome = EFFECT.test_run(&crate::ActivationCtx::new(ctx)).unwrap();
        // A synthetic stale-cost boundary, not a claim that a player may remove cards mid-run.
        if disappears {
            g.players[0].hand.clear();
        }
        let site = super::triggers::RunSite::new(
            &WITHIN.effects[0],
            None,
            Some("T-CHAINOK".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
        );
        let mut sim = super::Sim::new(&mut g, &reg, &[]);
        sim.resolve_and_apply(outcome, &site, |sim, ops| {
            sim.apply_effect_ops(
                ops,
                "T-CHAINOK",
                super::BoxIdx::Effect(0),
                site.self_iid,
                0,
                0,
            )
        })
        .unwrap();
        assert_eq!(
            sim.game.players[0].deck.len(),
            if disappears { 2 } else { 0 }
        );
        assert_eq!(
            sim.game.players[0].hand.len(),
            if disappears { 0 } else { 3 }
        );
        assert_eq!(sim.game.players[0].trash.len(), usize::from(!disappears));
        assert_eq!(
            sim.events
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            disappears
        );
    }
}

// Synthetic By cost changes the top while the original Main effect continues.
#[test]
fn printed_top_continuation_and_paid_note_keep_the_original_source() {
    static GATE: PromptRef = PromptRef::new("Pay?", "支払う？", "支付？", "支付？");
    static STEP: PromptRef = PromptRef::new("Continue?", "続ける？", "繼續？", "继续？");
    static BASE: CardDef = CardDef {
        number: "T-DISPLAY-BASE",
        name: "Base",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-DISPLAY-TOP",
        name: "Printed payer",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::DeDigivolve {
                            iid: ctx.self_iid.clone().unwrap(),
                            max: 1,
                        }],
                        |ctx, _| {
                            let _ = ctx.pick_yesno_prompt(&STEP)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&BASE, &TOP]);
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = 5;
    g.next_iid = 10;
    g.players[0].battle.push(Instance::new(
        1,
        vec![BASE.number.into(), TOP.number.into()],
    ));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().unwrap().prompt.source.as_deref(),
        Some(TOP.number)
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.game().players[0].battle[0].stack(), &[BASE.number]);
    let question = e.decision().unwrap().clone();
    assert_eq!(question.prompt.source.as_deref(), Some(TOP.number));
    assert_eq!(question.prompt.source_iid, Some(1));
    assert!(question.prompt.inherited_from.is_none());
    assert!(question.prompt.invoked_from.is_none());
    let mut e = Engine::restore(e.snapshot(), &reg);
    assert_eq!(e.decision(), Some(&question));
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert!(e.events().iter().any(|event| matches!(event,
        ClientEvent::PaidForNothing { source, owner: 0 }
            if source.iid == Some(1) && source.card.as_deref() == Some(TOP.number))));
    assert_eq!(e.committed().players[0].trash, vec![TOP.number]);
}
