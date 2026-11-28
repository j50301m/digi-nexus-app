//! Synthetic mechanism cases; these are not reproductions of printed cards.
use super::*;

static ASK: PromptRef = PromptRef::new("Use?", "使う？", "使用？", "使用？");
const BODY: CardDef = CardDef {
    number: "T-473",
    name: "Synthetic responder",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    ..CardDef::EMPTY
};
static MATCH: CardDef = CardDef {
    number: "T-473-MATCH",
    traits: &[crate::TypeTrait::ANGEL],
    ..BODY
};
static MISS: CardDef = CardDef {
    number: "T-473-MISS",
    ..BODY
};
thread_local! { static MATCHED_SLOTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
fn hidden(ctx: &Ctx) -> bool {
    ctx.game
        .own_security_matching(
            ctx.registry.raw(),
            CardFilter::any().any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
        )
        .inspect(|_| MATCHED_SLOTS.set(MATCHED_SLOTS.get() + 1))
        .next()
        .is_some()
}
fn hand(ctx: &Ctx) -> bool {
    ctx.game.own_hand().first().map(String::as_str) == Some(MATCH.number)
}
fn gain<I: crate::IdentityFamily>() -> crate::OpData<I> {
    crate::OpData::GainMemory {
        player: 0,
        delta: 1,
    }
}
const BASE: Effect = Effect::new(
    When::OnPlay,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |_| Ok(crate::OutcomeData::Nothing),
    },
);
static CONDITION: Effect = Effect::new(
    (BASE).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        condition: Some(EffectCondition::AtActivation(hidden)),
        run: |_| Ok(crate::OutcomeData::Sequence(vec![gain()])),
        ..(BASE).definition()
    },
);
static RUN: Effect = Effect::new(
    (BASE).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        run: |ctx| {
            if hidden(ctx) {
                Ok(crate::OutcomeData::Sequence(vec![gain()]))
            } else {
                Ok(crate::OutcomeData::Nothing)
            }
        },
        ..(BASE).definition()
    },
);
static ERR: Effect = Effect::new(
    (BASE).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        run: |ctx| {
            hidden(ctx);
            ctx.pick_yesno_prompt(&ASK)?;
            Ok(crate::OutcomeData::Nothing)
        },
        ..(BASE).definition()
    },
);
static HAND: Effect = Effect::new(
    (CONDITION).timing(),
    EffectBox {
        turn: TurnScope::Unmarked,
        condition: Some(EffectCondition::AtActivation(hand)),
        ..(CONDITION).definition()
    },
);
fn gated(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&ASK)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    RUN.test_run(ctx)
        .map(|outcome| ctx.test_expose_outcome(outcome))
}
fn prevent(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&ASK)? || !hidden(ctx) {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
        cost_sequence: vec![],
        replace: match &ctx.event {
            crate::LiveEvent::WouldLeaveBoard { members } => crate::ReplaceData::PreventLeaves {
                targets: members.iter().map(|member| member.iid.clone()).collect(),
            },
            _ => crate::ReplaceData::PreventLeave,
        },
    }))
}
static GATE: CardDef = CardDef {
    effects: &[Effect::new(
        (BASE).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: gated,
            ..(BASE).definition()
        },
    )],
    ..BODY
};
static COUNTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Counter,
        EffectBox {
            turn: TurnScope::Unmarked,
            run: RUN.definition().run,
            ..(BASE).definition()
        },
    )],
    ..BODY
};
static DEAD_COUNTER: CardDef = CardDef {
    number: "T-473-DEAD",
    effects: &[Effect::new(
        When::Counter,
        EffectBox {
            turn: TurnScope::Unmarked,
            ..(BASE).definition()
        },
    )],
    ..BODY
};
fn board(card: &'static CardDef, hidden_card: &str) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.memory = 5;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![card.number.into()]));
    g.players[0]
        .security
        .push(SecCard::down(hidden_card.into()));
    g.players[0].hand.push(hidden_card.into());
    g
}
fn pending(card: &'static CardDef) -> PendingEffect {
    PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 0,
        iid: Some(1),
        source: card.number.into(),
        effect_idx: 0,
        controller: 0,
        event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
        generation: 0,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor: None,
        kind: PendingKind::Effect,
    }
}
fn site(eff: &'static Effect) -> RunSite {
    RunSite::new(
        eff,
        Some(1),
        None,
        0,
        crate::LiveEvent::InvokedOnPlay { iid: 1 },
    )
}

fn assert_unknown_immediate(eff: &'static Effect) {
    let reg = Registry::new(vec![&MATCH, &MISS, &GATE]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&GATE, card);
        g.ensure_card_ids();
        let before = serde_json::to_value(&g).unwrap();
        let answers = [Answer::Bool(false)];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.used = 1;
        MATCHED_SLOTS.set(0);
        assert_eq!(
            EffectProbe::decision(&sim, 0, None).immediate(site(eff)),
            ProbeVerdict::Unknown
        );
        assert_eq!(
            MATCHED_SLOTS.get(),
            0,
            "unknown matching slots must not be yielded"
        );
        assert_eq!(sim.used, 1);
        assert!(sim.events.is_empty() && sim.notes.is_empty());
        assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
    }
}

#[test]
fn immediate_unknown_condition() {
    assert_unknown_immediate(&CONDITION);
}
#[test]
fn immediate_unknown_run() {
    assert_unknown_immediate(&RUN);
}
#[test]
fn immediate_unknown_err() {
    assert_unknown_immediate(&ERR);
}

#[test]
fn immediate_cross_seat_hand_and_known_controls() {
    let reg = Registry::new(vec![&MATCH, &MISS, &GATE]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&GATE, card);
        let sim = Sim::new(&mut g, &reg, &[]);
        assert_eq!(
            EffectProbe::decision(&sim, 1, None).immediate(site(&HAND)),
            ProbeVerdict::Unknown,
            "other chooser cannot rule out controller's hand"
        );
        assert_eq!(
            !EffectProbe::decision(&sim, 0, None)
                .immediate(site(&HAND))
                .is_proven_dead(),
            card == MATCH.number
        );
    }
}

#[test]
fn real_gate_preserves_the_question_on_unknown_miss() {
    let reg = Registry::new(vec![&MATCH, &MISS, &GATE]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&GATE, card);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let question = sim
            .run_effect(&pending(&GATE))
            .expect_err("unknown must not preanswer NO");
        assert_eq!(question.0.chooser, 0);
        assert_eq!(
            question.0.prompt.label.as_ref().map(|p| p.en.as_ref()),
            Some("Use?")
        );
        assert_eq!(sim.used, 0);
        assert_eq!(sim.game.memory, 5);
    }
}

#[test]
fn counter_unknown_and_independent_dead_candidate() {
    let reg = Registry::new(vec![&MATCH, &MISS, &COUNTER, &DEAD_COUNTER]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&COUNTER, card);
        g.players[0]
            .battle
            .push(Instance::new(2, vec![DEAD_COUNTER.number.into()]));
        let sim = Sim::new(&mut g, &reg, &[]);
        assert_eq!(sim.counter_options(0, None), vec![(1, false), (2, true)]);
        assert_eq!(sim.probe_row_no_effect(0, &pending(&COUNTER), 0), None);
    }
}

fn assert_two_reactions(result: Result<bool, NeedDecision>) {
    let pause = result.expect_err("two possible replacements require a menu");
    assert_eq!(pause.0.chooser, 0);
    assert!(
        matches!(pause.0.kind, DecisionKind::ChooseReaction { ref options } if options.len() == 2),
        "{:?}",
        pause.0.kind
    );
}

fn assert_leave_consumer(which: usize) {
    static FIELD: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    static TRASH: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    static SELF: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    static BOARD: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    static SECURITY: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    run: |ctx| prevent(ctx),
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    {
        let card = [&FIELD, &TRASH, &SELF, &BOARD, &SECURITY][which];
        let reg = Registry::new(vec![&MATCH, &MISS, card]);
        for hidden_card in [MATCH.number, MISS.number] {
            let mut g = board(card, hidden_card);
            if which == 1 {
                g.players[0].trash = vec![card.number.into()];
            }
            if which == 4 {
                g.players[0].security.push(SecCard {
                    card: card.number.into(),
                    faceup: true,
                });
            }
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let result = if which < 2 {
                sim.try_prevent_leave(1, Cause::Effect, Some(1), 0)
            } else {
                sim.prevent_leaves(&[1], None, Some(1), false, LeaveKind::Deleted, 0)
                    .map(|members| members.first().copied().unwrap_or(false))
            };
            assert_two_reactions(result);
        }
    }
}

#[test]
fn redirect_unknown_must_not_shrink_menu_to_serial() {
    static REDIRECT: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| prevent(ctx),
                ..(BASE).definition()
            },
        )],
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &REDIRECT]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&MATCH, card);
        for iid in [2, 3] {
            g.players[0]
                .battle
                .push(Instance::new(iid, vec![REDIRECT.number.into()]));
        }
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let result = sim
            .poll_would_trash_digivolution(&[1], TrashDigivolutionShape::Top(1), 0)
            .map(|r| r.is_some());
        assert_two_reactions(result);
    }
}

#[test]
fn leave_field() {
    assert_leave_consumer(0);
}
#[test]
fn leave_trash() {
    assert_leave_consumer(1);
}
#[test]
fn leave_self() {
    assert_leave_consumer(2);
}
#[test]
fn leave_board() {
    assert_leave_consumer(3);
}
#[test]
fn leave_security() {
    assert_leave_consumer(4);
}

#[test]
fn observed_unknown_false_and_nothing_are_not_adopted() {
    let reg = Registry::new(vec![&MATCH, &MISS, &GATE]);
    for eff in [&CONDITION, &RUN] {
        let mut g = board(&GATE, MATCH.number);
        let sim = Sim::new(&mut g, &reg, &[]);
        assert_eq!(
            EffectProbe::decision(&sim, 0, None).immediate(site(eff)),
            ProbeVerdict::Unknown
        );
    }
}

#[test]
fn public_engine_play_pause_and_decline_replay() {
    static PLAY: CardDef = CardDef {
        play_cost: CardNumber::new(0),
        effects: GATE.effects,
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &PLAY]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&PLAY, card);
        g.next_iid = 10;
        g.players[0].hand = vec![PLAY.number.into()];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().map(|d| (&d.kind, d.chooser)),
            Some((&DecisionKind::YesNo, 0))
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.game().memory, 5);
    }
}

#[test]
fn known_empty_free_prevent_and_cap_controls() {
    static FREE: Effect = Effect::new(
        (BASE).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
            ..(BASE).definition()
        },
    );
    static CAPPED: CardDef = CardDef {
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                run: RUN.definition().run,
                ..(BASE).definition()
            },
        )],
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &CAPPED]);
    let mut g = board(&CAPPED, MISS.number);
    g.players[0].security.clear();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    assert_eq!(
        EffectProbe::decision(&sim, 0, None).immediate(site(&RUN)),
        ProbeVerdict::Dead
    );
    assert_eq!(
        EffectProbe::decision(&sim, 0, None).immediate(site(&FREE)),
        ProbeVerdict::Live
    );
    sim.game.set_top_use_count(1, 0, 1);
    assert!(sim.counter_options(0, None).is_empty());
    assert!(sim.run_effect(&pending(&CAPPED)).is_ok());
    assert!(sim.events.is_empty());
}

#[test]
fn unknown_shapes_never_claim_live_paid_or_run_continuations() {
    static SHAPES: CardDef = CardDef {
        effects: &[
            Effect::new(
                (BASE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        hidden(ctx);
                        Ok(crate::OutcomeData::paid_sequence(vec![gain()], |_, _| {
                            unreachable!("shallow probe must not continue")
                        }))
                    },
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                (BASE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        hidden(ctx);
                        Ok(crate::OutcomeData::paid_sequence(vec![], |_, _| {
                            unreachable!("shallow probe must not continue")
                        }))
                    },
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                (BASE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        hidden(ctx);
                        Ok(crate::OutcomeData::then_sequence(vec![gain()], |_, _| {
                            unreachable!("shallow probe must not continue")
                        }))
                    },
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                (BASE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        hidden(ctx);
                        Ok(crate::OutcomeData::Sequence(vec![]))
                    },
                    ..(BASE).definition()
                },
            ),
            Effect::new(
                (BASE).timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    run: |ctx| {
                        hidden(ctx);
                        ctx.activation_gate(&ASK)?;
                        ctx.pick_yesno_prompt(&ASK)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                    ..(BASE).definition()
                },
            ),
        ],
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &SHAPES]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&SHAPES, card);
        let sim = Sim::new(&mut g, &reg, &[]);
        for (effect_idx, eff) in SHAPES.effects.iter().enumerate() {
            let pe = PendingEffect {
                display_grant: None,
                effect_idx,
                ..pending(&SHAPES)
            };
            assert_eq!(
                EffectProbe::decision(&sim, 0, None).pending(&pe),
                ProbeVerdict::Unknown
            );
            assert_eq!(
                EffectProbe::row(&sim, 0).pending(&pe),
                ProbeVerdict::Unknown
            );
            assert_eq!(
                EffectProbe::decision(&sim, 0, None).immediate(site(eff)),
                ProbeVerdict::Unknown
            );
            assert_eq!(sim.probe_row_no_effect(0, &pe, 0), None);
        }
    }
}

#[test]
fn selected_unknown_replacement_still_must_pay_real_cost() {
    static COST: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    if !ctx.activation_gate(&ASK)? || !hidden(ctx) {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(999),
                        }],
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                },
                ..(BASE).definition()
            },
        )],
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &COST]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&COST, card);
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        assert!(!sim.try_prevent_leave(1, Cause::Effect, Some(1), 0).unwrap());
        assert_eq!(sim.used, 1);
        assert_eq!(sim.game.memory, 5);
    }
}

#[test]
fn known_faceup_and_defender_hand_keep_definite_verdicts() {
    static HAND_COUNTER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                condition: Some(EffectCondition::AtActivation(hand)),
                run: CONDITION.definition().run,
                ..(BASE).definition()
            },
        )],
        ..BODY
    };
    let reg = Registry::new(vec![&MATCH, &MISS, &HAND_COUNTER]);
    for card in [MISS.number, MATCH.number] {
        let mut g = board(&HAND_COUNTER, card);
        g.players[0].security[0].faceup = true;
        {
            let sim = Sim::new(&mut g, &reg, &[]);
            let expected = if card == MATCH.number {
                ProbeVerdict::Live
            } else {
                ProbeVerdict::Dead
            };
            assert_eq!(
                EffectProbe::decision(&sim, 1, None).immediate(site(&RUN)),
                expected
            );
        }
        g.players.swap(0, 1);
        let sim = Sim::new(&mut g, &reg, &[]);
        assert_eq!(
            sim.counter_options(1, None),
            if card == MATCH.number {
                vec![(1, false)]
            } else {
                vec![]
            },
            "defender knows their own hand even when turn belongs to the other seat"
        );
    }
}

#[test]
fn gateway_engine_malformed_then_correct_recovers_without_eating_next_question() {
    static CHOOSE: CardDef = CardDef {
        number: "T-473-VALIDATION",
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            (BASE).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    let picked = ctx.pick_mode(&[&ASK, &ASK])?;
                    if ctx.pick_yesno_prompt(&ASK)? {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: picked as i32 + 1,
                            },
                        ]))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
                ..(BASE).definition()
            },
        )],
        ..BODY
    };
    let registry = Registry::new(vec![&CHOOSE]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 5;
    game.players[0].hand.push(CHOOSE.number.into());
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    for answer in [Answer::Indices(vec![]), Answer::Number(99)] {
        assert_eq!(engine.answer_choice(answer), StepResult::AwaitDecision);
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseMode { .. }
        ));
    }
    assert_eq!(
        engine.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.game().memory, 7);
}

#[test]
fn gateway_sim_malformed_then_correct_uses_specialized_distinct_validation() {
    static A: CardDef = CardDef {
        number: "A",
        name: "same",
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "B",
        name: "same",
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "C",
        name: "other",
        ..CardDef::EMPTY
    };
    static RESULT: CardDef = CardDef {
        number: "T-473",
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&A, &B, &C, &RESULT]);
    let req = AssemblyReq {
        discount: 2,
        distinct_names: true,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: |d| d.definition().name == "same",
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: |d| d.definition().name == "other",
                count: 1,
            },
        ]),
    };
    let pricing = (Payment::FULL, 0, Zone::BattleArea);
    let answers = [
        Answer::Indices(vec![0, 1]),
        Answer::Indices(vec![1, 2]),
        Answer::Bool(true),
    ];
    let mut game = Game::new();
    game.players[0].trash = vec!["A".into(), "B".into(), "C".into()];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert!(
        sim.choose_assembly_materials(0, &"T-473".into(), &req, &[], &[], pricing)
            .is_err()
    );
    assert_eq!(
        sim.used, 0,
        "invalid input pauses without accepting a later question's entry"
    );
    // Model Engine's truncate-at-pause contract, then submit the corrected answer.
    let corrected = [Answer::Indices(vec![1, 2]), Answer::Bool(true)];
    let mut sim = Sim::new(&mut game, &registry, &corrected);
    assert_eq!(
        sim.choose_assembly_materials(0, &"T-473".into(), &req, &[], &[], pricing)
            .unwrap(),
        Some(vec![
            crate::XrosMaterialData::Trash(2),
            crate::XrosMaterialData::Trash(1)
        ])
    );
    assert_eq!(sim.used, 1);
    assert!(sim.ask_yesno_labeled(0, "T-473", &ASK).unwrap());
    assert_eq!(sim.used, 2);
}

#[test]
fn declaration_choices_do_not_disclose_hidden_conditions_in_any_main_zone_or_counter() {
    static DECLARER: CardDef = CardDef {
        effects: &[
            Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    ..(CONDITION).definition()
                },
            ),
            Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::TestHand,
                    ..(CONDITION).definition()
                },
            ),
            Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    ..(CONDITION).definition()
                },
            ),
            Effect::new(
                When::Counter,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    ..(CONDITION).definition()
                },
            ),
        ],
        ..BODY
    };
    let registry = Registry::new(vec![&DECLARER, &MATCH, &MISS]);
    for face_up in [false, true] {
        for card in [MISS.number, MATCH.number] {
            let mut g = board(&DECLARER, card);
            g.players[0].security[0].faceup = face_up;
            g.players[0].hand = vec![DECLARER.number.into()];
            g.players[0].trash = vec![DECLARER.number.into()];
            let available = !face_up || card == MATCH.number;
            let actions = legal_actions(&g, &registry).expect("board query settles");
            for action in [
                Action::ActivateMain { iid: 1 },
                Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0,
                },
                Action::ActivateTrashMain {
                    player: 0,
                    trash_idx: 0,
                },
            ] {
                assert_eq!(
                    actions.contains(&action),
                    available,
                    "{action:?}, face_up={face_up}, {card}"
                );
            }
            let sim = Sim::new(&mut g, &registry, &[]);
            assert_eq!(!sim.counter_options(0, None).is_empty(), available);
        }
    }
}
