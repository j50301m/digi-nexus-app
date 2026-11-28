//! Actual trigger timing is presentation provenance, separate from a box's usage identity.
use crate::state_selection_test_support::{answer, input, instance};
use crate::*;

static PICK: PromptRef = PromptRef::new("Continue?", "続ける？", "繼續？", "继续？");
const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(2),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        properties: &[Property::Rush],
        ..CardDef::EMPTY
    }
}
fn ask(ctx: &ActivationCtx) -> RunResult {
    if !ctx.pick_yesno_prompt(&PICK)? {
        return Ok(OutcomeData::Nothing);
    }
    Ok(OutcomeData::then_sequence(
        vec![OpData::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            if ctx.pick_yesno_prompt(&PICK)? {
                Ok(OutcomeData::Sequence(vec![OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            } else {
                Ok(OutcomeData::Nothing)
            }
        },
    ))
}
const fn box_effect(when: When, run: fn(&ActivationCtx) -> RunResult) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run,
        },
    )
}
static FILL: CardDef = CardDef {
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    ..body("T586-FILL")
};
static TRIPLE: CardDef = CardDef {
    effects: &[box_effect(When::WhenPlayedDigivolvingOrAttacking, ask)],
    ..body("T586-TRIPLE")
};
static DA: CardDef = CardDef {
    effects: &[box_effect(When::WhenDigivolvingOrAttacking, ask)],
    ..body("T586-DA")
};
static PA: CardDef = CardDef {
    effects: &[box_effect(When::WhenPlayedOrAttacking, ask)],
    ..body("T586-PA")
};
static PD: CardDef = CardDef {
    effects: &[box_effect(When::OnPlayOrDigivolving, ask)],
    ..body("T586-PD")
};
static END: CardDef = CardDef {
    effects: &[box_effect(When::EndOfAttackOrEndOfOpponentTurn, ask)],
    ..body("T586-END")
};
static DE: CardDef = CardDef {
    effects: &[box_effect(When::WhenDigivolvingOrEndOfAttack, ask)],
    ..body("T586-DE")
};
static ORDER: CardDef = CardDef {
    effects: &[
        box_effect(When::WhenDigivolvingOrAttacking, ask),
        box_effect(When::WhenAttacking, ask),
    ],
    effect_texts: &[
        EffectText {
            id: "union",
            registrations: &[0],
            section: EffectSection::Main,
            passive: &[],
            heading: None,
            text: PromptText::new("A", "A", "A", "A"),
        },
        EffectText {
            id: "attack",
            registrations: &[1],
            section: EffectSection::Main,
            passive: &[],
            heading: None,
            text: PromptText::new("B", "B", "B", "B"),
        },
    ],
    ..body("T586-ORDER")
};
static KILL: CardDef = CardDef {
    effects: &[box_effect(When::WhenDigivolvingOrAttacking, |ctx| {
        Ok(OutcomeData::Sequence(vec![OpData::Delete {
            iid: ctx.game.test_reference(20),
        }]))
    })],
    ..body("T586-KILL")
};
static GUARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.pick_yesno_prompt(&PICK)? {
                    Ok(OutcomeData::Prevent(PendingReplacementData {
                        cost_sequence: vec![],
                        replace: ReplaceData::PreventLeave,
                    }))
                } else {
                    Ok(OutcomeData::Nothing)
                }
            },
        },
    )],
    ..body("T586-GUARD")
};
static INSPECT_DP: CardDef = CardDef {
    effects: &[box_effect(When::WhenDigivolvingOrAttacking, |ctx| {
        Ok(OutcomeData::Sequence(vec![
            OpData::InspectOwnTop {
                zone: CardZone::Deck,
                prompt: PICK.clone(),
            },
            OpData::ModifyDp {
                iid: ctx.game.test_reference(20),
                delta: -6000,
                duration: DurationData::ThisTurn,
            },
        ]))
    })],
    ..body("T586-INSPECT-DP")
};
static MAIN: CardDef = CardDef {
    effects: &[box_effect(When::Main, ask)],
    ..body("T586-MAIN")
};
fn registry() -> Registry {
    Registry::new(vec![
        &FILL,
        &TRIPLE,
        &DA,
        &PA,
        &PD,
        &END,
        &DE,
        &ORDER,
        &KILL,
        &GUARD,
        &INSPECT_DP,
        &MAIN,
    ])
}
fn game(owner: Pid) -> Game {
    let mut g = Game::new();
    g.turn = owner;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = if owner == 0 { 8 } else { -8 };
    g.next_iid = 100;
    for p in [0, 1] {
        g.players[p].deck = vec![FILL.number.into(); 12];
        g.players[p].security = vec![FILL.number.into(); 3];
    }
    g
}
fn timing(engine: &Engine, want: EffectTiming) {
    assert_eq!(
        engine.decision().expect("actual pause").prompt.timing,
        Some(want)
    );
}
fn log_timing(engine: &Engine, card: &str, want: EffectTiming) {
    for viewer in [EventViewer::Seat(0), EventViewer::Seat(1)] {
        assert!(engine.event_log().project(viewer).iter().any(|e| matches!(e, ClientEvent::EffectActivated { source, timing, .. } if source.card.as_deref()==Some(card) && *timing==Some(want))));
    }
}
fn finish<'r>(engine: &mut Engine<'r>, r: &'r Registry, want: EffectTiming) {
    timing(engine, want);
    assert_eq!(
        answer(engine, r, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    timing(engine, want);
    assert_eq!(answer(engine, r, Answer::Bool(true)), StepResult::Idle);
}
#[test]
fn union_self_headers_use_the_actual_play_digivolve_or_attack_through_continuation() {
    let r = registry();
    let cases = [
        (&TRIPLE, 0, EffectTiming::OnPlay),
        (&TRIPLE, 1, EffectTiming::OnDigivolve),
        (&TRIPLE, 2, EffectTiming::WhenAttacking),
        (&DA, 1, EffectTiming::OnDigivolve),
        (&DA, 2, EffectTiming::WhenAttacking),
        (&PA, 0, EffectTiming::OnPlay),
        (&PA, 2, EffectTiming::WhenAttacking),
        (&PD, 0, EffectTiming::OnPlay),
        (&PD, 1, EffectTiming::OnDigivolve),
        (&DE, 1, EffectTiming::OnDigivolve),
    ];
    for owner in [0, 1] {
        for (card, route, want) in cases {
            let mut g = game(owner);
            let action = match route {
                0 => {
                    g.players[owner].hand = vec![card.number.into()];
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0,
                    }
                }
                1 => {
                    g.players[owner].hand = vec![card.number.into()];
                    g.players[owner].battle = vec![instance(1, &[FILL.number], false)];
                    Action::Digivolve {
                        player: owner,
                        hand_idx: 0,
                        target: 1,
                    }
                }
                _ => {
                    g.players[owner].battle = vec![instance(1, &[card.number], false)];
                    Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player,
                    }
                }
            };
            let mut e = Engine::new(g, &r);
            assert_eq!(input(&mut e, &r, Ok(action)), StepResult::AwaitDecision);
            finish(&mut e, &r, want);
            log_timing(&e, card.number, want);
            assert_eq!(
                e.committed().players[owner].hand.len(),
                if route == 1 { 3 } else { 2 }
            );
            if route == 1 {
                assert_eq!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: AttackTargetData::Player
                        })
                    ),
                    StepResult::Idle
                );
                assert_eq!(
                    e.committed().players[owner].hand.len(),
                    3,
                    "display branch never mints another OPT key"
                );
            }
        }
    }
}
#[test]
fn simultaneous_order_and_selected_union_prompt_agree_with_actual_attack() {
    let r = registry();
    for owner in [0, 1] {
        let mut g = game(owner);
        g.players[owner].battle = vec![instance(1, &[ORDER.number], false)];
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player
                })
            ),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().expect("order").kind
        else {
            panic!("order menu")
        };
        assert_eq!(options.len(), 2);
        assert!(
            options
                .iter()
                .all(|p| p.timing == Some(EffectTiming::WhenAttacking))
        );
        let index = options
            .iter()
            .position(|p| p.effect_ref.as_ref().is_some_and(|r| r.id == "union"))
            .expect("union row");
        assert_eq!(
            answer(&mut e, &r, Answer::Number(index as i32)),
            StepResult::AwaitDecision
        );
        timing(&e, EffectTiming::WhenAttacking);
        for _ in 0..8 {
            if e.decision().is_none() {
                break;
            }
            assert!(!matches!(
                answer(&mut e, &r, Answer::Bool(true)),
                StepResult::Failed(_)
            ));
        }
        assert!(e.decision().is_none(), "all offered effects completed");
        log_timing(&e, ORDER.number, EffectTiming::WhenAttacking);
        assert_eq!(e.committed().players[owner].hand.len(), 4);
    }
}
#[test]
fn foreign_prevention_cause_keeps_the_actual_attack_branch() {
    let r = registry();
    for owner in [0, 1] {
        let mut g = game(owner);
        g.players[owner].battle = vec![instance(1, &[KILL.number], false)];
        g.players[1 - owner].battle = vec![instance(20, &[GUARD.number], false)];
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player
                })
            ),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("defender protection");
        assert_eq!(d.chooser, 1 - owner);
        assert_eq!(d.prompt.cause.as_deref(), Some(KILL.number));
        assert_eq!(d.prompt.cause_timing, Some(EffectTiming::WhenAttacking));
        assert_eq!(answer(&mut e, &r, Answer::Bool(true)), StepResult::Idle);
        log_timing(&e, KILL.number, EffectTiming::WhenAttacking);
        assert_eq!(e.committed().players[1 - owner].battle.len(), 1);
    }
}
#[test]
fn end_union_uses_attack_end_and_opponent_turn_end_and_main_remains_main() {
    let r = registry();
    for owner in [0, 1] {
        for card in [&END, &DE] {
            let mut g = game(owner);
            g.players[owner].battle = vec![instance(1, &[card.number], false)];
            let mut e = Engine::new(g, &r);
            assert_eq!(
                input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player
                    })
                ),
                StepResult::AwaitDecision
            );
            finish(&mut e, &r, EffectTiming::EndOfAttack);
            log_timing(&e, card.number, EffectTiming::EndOfAttack);
        }
        let mut g = game(1 - owner);
        g.players[owner].battle = vec![instance(1, &[END.number], false)];
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(&mut e, &r, Ok(Action::Pass)),
            StepResult::AwaitDecision
        );
        timing(&e, EffectTiming::EndOfOpponentTurn);
        for _ in 0..8 {
            if e.decision().is_none() {
                break;
            }
            assert!(!matches!(
                answer(&mut e, &r, Answer::Bool(true)),
                StepResult::Failed(_)
            ));
        }
        assert!(e.completed_steps().iter().any(|s|s.events.project(EventViewer::Seat(owner)).iter().any(|v|matches!(v,ClientEvent::EffectActivated {source,timing,..} if source.card.as_deref()==Some(END.number)&&*timing==Some(EffectTiming::EndOfOpponentTurn)))));
        let mut g = game(owner);
        g.players[owner].battle = vec![instance(1, &[MAIN.number], false)];
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 })),
            StepResult::AwaitDecision
        );
        finish(&mut e, &r, EffectTiming::Main);
        log_timing(&e, MAIN.number, EffectTiming::Main);
    }
}
#[test]
fn unrelated_events_and_observers_retain_registration_only_presentation() {
    let placeholder = Event::MainActivated { iid: Some(1) };
    for registered in [
        When::Main,
        When::Counter,
        When::AnyLeftBattle,
        When::WhenPlayedOrYouDigivolve,
        When::WhenDigivolvingOrAttacking,
    ] {
        assert_eq!(
            EffectTiming::trigger_when(registered, &placeholder),
            registered
        );
    }
}

#[test]
fn op_inspection_and_dp_zero_explanation_keep_the_actual_attack_branch() {
    let r = registry();
    for owner in [0, 1] {
        let mut g = game(owner);
        g.players[owner].battle = vec![instance(1, &[INSPECT_DP.number], false)];
        g.players[1 - owner].battle = vec![instance(20, &[GUARD.number], false)];
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player
                })
            ),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("actual Op inspection");
        assert_eq!(d.chooser, owner);
        assert!(d.prompt.inspection.is_some());
        timing(&e, EffectTiming::WhenAttacking);
        assert_eq!(
            answer(&mut e, &r, Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("actual DP-zero leave decision");
        assert_eq!(d.prompt.cause_timing, Some(EffectTiming::WhenAttacking));
        assert_eq!(d.chooser, 1 - owner);
        let reduction = d
            .prompt
            .dp_explanations
            .iter()
            .flat_map(|p| p.reductions.iter())
            .find(|r| r.source == INSPECT_DP.number)
            .expect("the actually applied DP cause");
        assert_eq!(reduction.delta, -6000);
        assert_eq!(reduction.when, Some(When::WhenAttacking));
        assert_eq!(answer(&mut e, &r, Answer::Bool(false)), StepResult::Idle);
        assert!(e.committed().players[1 - owner].battle.is_empty());
        log_timing(&e, INSPECT_DP.number, EffectTiming::WhenAttacking);
    }
}
