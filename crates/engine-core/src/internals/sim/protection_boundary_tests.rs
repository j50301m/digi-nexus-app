//! Public-engine checks for effect immunity and the different kinds of stored cards.
use crate::*;

const PROBE: CardDef = CardDef {
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};
const MAIN: Effect = Effect::option_use(EffectProgram {
    turn: TurnScope::Unmarked,
    uses_per_turn: 0,
    condition: None,
    run: |_| Ok(crate::OutcomeData::Nothing),
});
static FILLER: CardDef = CardDef {
    number: "BOUNDARY-FILLER",
    name: "Boundary filler",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(5),
    dp: CardNumber::new(20000),
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};
static UNSUSPEND: CardDef = CardDef {
    number: "BOUNDARY-UNSUSPEND",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static UNSUSPEND_BATCH: CardDef = CardDef {
    number: "BOUNDARY-UNSUSPEND-BATCH",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Unsuspend {
                        targets: vec![
                            ctx.game.test_reference(10),
                            ctx.game.test_reference(11),
                            ctx.game.test_reference(11),
                        ],
                    }
                    .into_ops(),
                ))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static TRASH_OPTION: CardDef = CardDef {
    number: "BOUNDARY-TRASH-OPTION",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashOptionInBattle {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static TRASH_OPTIONS: CardDef = CardDef {
    number: "BOUNDARY-TRASH-OPTIONS",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::TrashOptions {
                        targets: vec![ctx.game.test_reference(10), ctx.game.test_reference(11)],
                    }
                    .into_ops(),
                ))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static RETURN_SOURCES: CardDef = CardDef {
    number: "BOUNDARY-RETURN-SOURCES",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                        order: PlacementOrder::Choose,
                        host: ctx.game.test_reference(10),
                        cards: crate::UnderCardSetData::Chosen(
                            vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(10),
                                        position,
                                    )
                                })
                                .collect(),
                        ),
                    }],
                    |ctx, applied| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: applied.trashed_dv(ctx.game.test_reference(10)) as i32,
                            },
                        ]))
                    },
                ))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static TRASH_STORED: CardDef = CardDef {
    number: "BOUNDARY-TRASH-STORED",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(10),
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static SAVE: CardDef = CardDef {
    number: "BOUNDARY-SAVE",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SaveDigivolutionCardsUnderTamer {
                        order: PlacementOrder::Choose,
                        from: ctx.game.test_reference(1),
                        tamer: ctx.game.test_reference(10),
                        cards: crate::UnderCardSetData::Chosen(
                            vec![0]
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
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};

fn registry() -> Registry {
    let real = card_registry();
    let mut defs = vec![
        &END_DELETE,
        &FUTURE_DELETE,
        &DIGIMON_DELETE,
        &TAMER_DELETE,
        &TRASH_LINKS,
        &TRASH_LINK_AT,
        &FILLER,
        &UNSUSPEND,
        &UNSUSPEND_BATCH,
        &TRASH_OPTION,
        &TRASH_OPTIONS,
        &RETURN_SOURCES,
        &TRASH_STORED,
        &SAVE,
    ];
    for number in [
        "BT22-014", "BT12-112", "BT12-026", "BT25-020", "ST13-14", "ST13-06", "ST13-04",
        "BT12-092", "BT10-084", "BT9-109", "BT18-100", "BT1-084", "BT13-058", "BT13-107",
        "BT20-084", "BT17-098", "BT17-034",
    ] {
        defs.push(real.get(number).unwrap());
    }
    Registry::new(defs)
}
fn board() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 5;
    game.next_iid = 100;
    for player in &mut game.players {
        player.deck = vec![FILLER.number.into(); 12];
    }
    game.players[0]
        .battle
        .push(Instance::new(1, vec![FILLER.number.into()]));
    game
}
fn protected(mut inst: Instance, immunity: Immunity) -> Instance {
    inst.buffs.push(Buff::rule(
        BuffKind::Immune(immunity),
        crate::DurationData::Permanent,
    ));
    inst
}
fn restore(engine: &mut Engine<'_>) {
    let wire = serde_json::to_vec(&engine.snapshot()).unwrap();
    *engine = Engine::restore(serde_json::from_slice(&wire).unwrap(), engine.registry());
}
fn drive(engine: &mut Engine<'_>, mut result: StepResult) {
    for _ in 0..40 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect(),
            ),
            DecisionKind::ChooseCards { min, .. } => {
                Answer::Indices((0..usize::from((*min).max(1))).collect())
            }
            DecisionKind::ChooseMode { .. } => Answer::Number(0),
            DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
            kind => panic!("unexpected {kind:?}"),
        };
        restore(engine);
        result = engine.answer_choice(answer);
    }
    assert_eq!(result, StepResult::Idle);
}
fn act(engine: &mut Engine<'_>, action: Action) {
    let result = engine.act(action);
    drive(engine, result);
}
fn option<'a>(mut game: Game, reg: &'a Registry, card: &'static CardDef) -> Engine<'a> {
    game.players[0].hand = vec![card.number.into()];
    let mut engine = Engine::new(game, reg);
    act(
        &mut engine,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
    );
    engine
}

#[test]
fn single_and_simultaneous_unsuspend_respect_immunity_but_rule_unsuspend_does_not() {
    let reg = registry();
    for card in [&UNSUSPEND, &UNSUSPEND_BATCH] {
        let mut game = board();
        for iid in [10, 11] {
            let mut inst = Instance::new(iid, vec![FILLER.number.into()]);
            inst.suspended = true;
            game.players[1].battle.push(if iid == 10 {
                protected(inst, Immunity::OpponentOptionEffects)
            } else {
                inst
            });
        }
        let mut engine = option(game, &reg, card);
        assert!(engine.committed().players[1].battle[0].suspended);
        assert_eq!(
            engine.committed().players[1].battle[1].suspended,
            card.number == UNSUSPEND.number
        );
        assert!(!engine.events().iter().any(
            |e| matches!(e, ClientEvent::SuspendChanged { card, .. } if card.iid == Some(10))
        ));
        act(&mut engine, Action::Pass);
        assert!(
            !engine.committed().players[1].battle[0].suspended,
            "the rule unsuspend ignores effect immunity"
        );
    }
}

#[test]
fn real_gaiomon_cannot_unsuspend_ragnaloardmon_with_bryweludramon_inherited_immunity() {
    let reg = registry();
    let mut game = board();
    game.players[0].battle[0] = Instance::new(1, vec!["ST13-04".into()]);
    game.players[0].hand = vec!["BT22-014".into()];
    let mut target = Instance::new(10, vec!["ST13-14".into(), "ST13-06".into()]);
    target.suspended = true;
    game.players[1].battle.push(target);
    let mut engine = Engine::new(game, &reg);
    act(
        &mut engine,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
    );
    assert_eq!(
        engine.committed().players[0].battle[0]
            .stack_top()
            .map(String::as_str),
        Some("BT22-014")
    );
    assert!(engine.committed().players[1].battle[0].suspended);
}

#[test]
fn returning_sources_obeys_current_effect_immunity_and_reports_zero() {
    let reg = registry();
    for immune in [false, true] {
        let mut game = board();
        let target =
            Instance::new(10, vec!["BT9-109".into(), FILLER.number.into()]).with_effect_placement();
        game.players[1].battle.push(if immune {
            protected(target, Immunity::OpponentOptionEffects)
        } else {
            target
        });
        let engine = option(game, &reg, &RETURN_SOURCES);
        assert_eq!(
            engine.committed().players[1].battle[0].stack.len(),
            if immune { 2 } else { 1 }
        );
        assert_eq!(engine.committed().memory, if immune { 5 } else { 6 });
        assert_eq!(
            engine.committed().players[1]
                .deck
                .iter()
                .filter(|card| *card == "BT9-109")
                .count(),
            usize::from(!immune)
        );
    }
}

#[test]
fn real_shoutmon_x7_cannot_strip_an_immune_ragnaloardmon() {
    let reg = registry();
    let mut game = board();
    game.players[0].hand = vec!["BT12-112".into()];
    game.players[1]
        .battle
        .push(Instance::new(10, vec!["ST13-14".into(), "ST13-06".into()]));
    let mut engine = Engine::new(game, &reg);
    act(&mut engine, Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(engine.committed().players[1].battle[0].stack.len(), 2);
}

#[test]
fn single_and_simultaneous_option_trash_respect_immunity() {
    let reg = registry();
    for card in [&TRASH_OPTION, &TRASH_OPTIONS] {
        let mut game = board();
        game.players[1].battle.push(protected(
            Instance::new(10, vec!["BT18-100".into()]).with_effect_placement(),
            Immunity::OpponentOptionEffects,
        ));
        game.players[1]
            .battle
            .push(Instance::new(11, vec!["BT18-100".into()]).with_effect_placement());
        let engine = option(game, &reg, card);
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10)
        );
        assert_eq!(
            engine.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11),
            card.number == TRASH_OPTION.number
        );
    }
}

#[test]
fn real_marsmon_battles_an_immune_digimon_without_declaring_an_attack() {
    let reg = registry();
    let mut game = board();
    game.players[0].hand = vec!["BT25-020".into()];
    game.players[1].battle.push(protected(
        Instance::new(10, vec!["ST13-14".into(), "ST13-06".into()]),
        Immunity::BeingAttacked,
    ));
    let mut engine = Engine::new(game, &reg);
    act(&mut engine, Action::PlayFromHand { player: 0, idx: 0 });
    assert!(engine.committed().players[1].battle.is_empty());
    assert!(
        engine
            .events()
            .iter()
            .any(|e| matches!(e, ClientEvent::BattleByEffect { .. }))
    );
    assert!(
        !engine
            .events()
            .iter()
            .any(|e| matches!(e, ClientEvent::AttackDeclared { .. }))
    );
    assert!(!engine.committed().players[0].battle[0].suspended);
}

#[test]
fn stored_tamer_cards_only_offer_tactimon_redirect_while_treated_as_digimon() {
    let reg = registry();
    for treated in [false, true] {
        let mut game = board();
        let mut tamer = Instance::new(10, vec!["BT9-109".into(), "BT12-092".into()]);
        tamer.stack[0].face_down = true;
        if treated {
            tamer.buffs.push(Buff::rule(
                BuffKind::TreatTamerAsDigimon { dp: 3000 },
                crate::DurationData::Permanent,
            ));
        }
        game.players[1].battle.push(tamer);
        game.players[1].battle.push(Instance::new(
            11,
            vec![FILLER.number.into(), "BT10-084".into()],
        ));
        let engine = option(game, &reg, &TRASH_STORED);
        assert_eq!(
            engine.committed().players[1].battle[0].stack.len(),
            if treated { 2 } else { 1 }
        );
        assert_eq!(
            engine.committed().players[1].battle[1].stack.len(),
            if treated { 1 } else { 2 }
        );
        assert_eq!(engine.committed().players[1].trash.len(), 1);
    }
}

#[test]
fn saving_sources_never_removes_cards_when_the_destination_is_missing() {
    let reg = registry();
    let mut game = board();
    game.players[0].battle[0] =
        Instance::new(1, vec!["BT9-109".into(), FILLER.number.into()]).with_effect_placement();
    let engine = option(game, &reg, &SAVE);
    assert_eq!(engine.committed().players[0].battle[0].stack.len(), 2);
}

fn schedule_end_delete(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::DeleteAtEndOfTurn {
            iid: ctx.game.test_reference(10),
            duration: EndOfTurnDuration::ThisTurn,
        },
    ]))
}
fn schedule_future(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ScheduleFutureLeave {
            iid: ctx.game.test_reference(10),
            repeat: false,
            when_turn_count: ctx.game.turn_count(),
            kind: FutureLeaveKind::Delete,
            at: FutureLeaveAt::OwnTurnEnd,
        },
    ]))
}
static END_DELETE: CardDef = CardDef {
    number: "BOUNDARY-END-DELETE",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| schedule_end_delete(ctx),
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static FUTURE_DELETE: CardDef = CardDef {
    number: "BOUNDARY-FUTURE-DELETE",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| schedule_future(ctx),
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static DIGIMON_DELETE: CardDef = CardDef {
    number: "BOUNDARY-DIGIMON-DELETE",
    name: "Scheduler",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            run: |ctx| {
                let mut ops = vec![crate::OpData::DeleteAtEndOfTurn {
                    iid: ctx.game.test_reference(10),
                    duration: EndOfTurnDuration::ThisTurn,
                }];
                if let Some(iid) = ctx.self_iid.clone() {
                    ops.push(crate::OpData::ReturnToHand { iid });
                }
                Ok(crate::OutcomeData::Sequence(ops))
            },
            ..(MAIN).definition()
        },
    )],
    ..CardDef::EMPTY
};
static TAMER_DELETE: CardDef = CardDef {
    number: "BOUNDARY-TAMER-DELETE",
    card_type: CardType::Tamer,
    effects: DIGIMON_DELETE.effects,
    ..PROBE
};
static TRASH_LINKS: CardDef = CardDef {
    number: "BOUNDARY-TRASH-LINKS",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashLinks {
                        iid: ctx.game.test_reference(10),
                        amount: LinkTrashAmount::Exact(1),
                        picked: false,
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static TRASH_LINK_AT: CardDef = CardDef {
    number: "BOUNDARY-TRASH-LINK-AT",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashLinkAt {
                        iid: ctx.game.test_reference(10),
                        index: 0,
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};

#[test]
fn deferred_deletions_keep_source_type_after_source_leaves_and_snapshot_restores() {
    let reg = registry();
    for scheduler in [&END_DELETE, &FUTURE_DELETE, &DIGIMON_DELETE, &TAMER_DELETE] {
        for immunity in [
            Immunity::OpponentOptionEffects,
            Immunity::OpponentDigimonEffects,
        ] {
            let mut game = board();
            game.players[1].battle.push(protected(
                Instance::new(10, vec![FILLER.number.into()]),
                immunity,
            ));
            let mut engine = if scheduler.card_type != CardType::Option {
                let mut source = Instance::new(2, vec![scheduler.number.into()]);
                if scheduler.card_type == CardType::Tamer {
                    source.buffs.push(Buff::rule(
                        BuffKind::TreatTamerAsDigimon { dp: 3000 },
                        crate::DurationData::Permanent,
                    ));
                }
                game.players[0].battle.push(source);
                let mut engine = Engine::new(game, &reg);
                act(&mut engine, Action::ActivateMain { iid: 2 });
                assert!(
                    !engine.committed().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2)
                );
                engine
            } else {
                option(game, &reg, scheduler)
            };
            restore(&mut engine);
            act(&mut engine, Action::Pass);
            let blocked = (scheduler.card_type != CardType::Option)
                == (immunity == Immunity::OpponentDigimonEffects);
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10),
                blocked,
                "{} {immunity:?}",
                scheduler.number
            );
        }
    }
}

#[test]
fn links_are_neither_guarded_digivolution_cards_nor_redirectable_trashes() {
    let reg = registry();
    for card in [&TRASH_LINKS, &TRASH_LINK_AT] {
        let mut game = board();
        let mut target =
            Instance::new(10, vec!["BT9-109".into(), FILLER.number.into()]).with_effect_placement();
        target.links.push("BT9-109".into());
        game.players[1].battle.push(target);
        game.players[1].battle.push(Instance::new(
            11,
            vec![FILLER.number.into(), "BT10-084".into()],
        ));
        let engine = option(game, &reg, card);
        assert!(engine.committed().players[1].battle[0].links.is_empty());
        assert_eq!(engine.committed().players[1].battle[0].stack.len(), 2);
        assert_eq!(engine.committed().players[1].battle[1].stack.len(), 2);
        assert_eq!(engine.committed().players[1].trash.len(), 1);
    }
}

#[test]
fn shogungekomon_observes_a_stored_card_only_when_the_tamer_is_also_a_digimon() {
    let reg = registry();
    for treated in [false, true] {
        let mut game = board();
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT12-026".into()]));
        let mut tamer = Instance::new(10, vec!["BT9-109".into(), "BT12-092".into()]);
        tamer.stack[0].face_down = true;
        if treated {
            tamer.buffs.push(Buff::rule(
                BuffKind::TreatTamerAsDigimon { dp: 3000 },
                crate::DurationData::Permanent,
            ));
        }
        game.players[1].battle.push(tamer);
        let engine = option(game, &reg, &TRASH_STORED);
        assert_eq!(engine.committed().players[1].battle[0].stack.len(), 1);
        assert_eq!(engine.committed().memory, if treated { 6 } else { 5 });
    }
}

#[test]
fn vulcan_crusher_returns_only_the_top_despite_whole_digimon_return_protection() {
    let reg = registry();
    let mut game = board();
    let mut host = protected(
        protected(
            Instance::new(2, vec![FILLER.number.into(), "BT13-058".into()]),
            Immunity::ReturnByEffects,
        ),
        Immunity::NonDeletionLeave,
    );
    host.suspended = true;
    game.players[0].battle.push(host);
    let mut opponent = protected(
        Instance::new(10, vec![FILLER.number.into()]),
        Immunity::ReturnByEffects,
    );
    opponent.suspended = true;
    game.players[1].battle.push(opponent);
    let engine = option(game, &reg, reg.get("BT13-107").unwrap());
    let own = &engine.committed().players[0];
    let host = own.battle.iter().find(|i| i.iid == 2).unwrap();
    assert_eq!(host.stack.len(), 1);
    assert_eq!(host.stack_top().map(String::as_str), Some(FILLER.number));
    assert!(
        !host.suspended,
        "the top-card cost was paid, so the benefit resolves"
    );
    assert!(own.hand.iter().any(|card| card == "BT13-058"));
    assert!(own.trash.iter().all(|card| card != FILLER.number));
    assert!(
        engine.committed().players[1]
            .battle
            .iter()
            .any(|i| i.iid == 10),
        "the same effect still cannot return a whole protected Digimon"
    );
}

#[test]
fn awakened_ciel_moves_only_a_stacked_top_without_leaving_or_deleting_the_host() {
    let reg = registry();
    for turn in [0, 1] {
        for has_under in [false, true] {
            let mut game = board();
            game.turn = turn;
            game.memory = if turn == 0 { 5 } else { -5 };
            let stack = if has_under {
                vec![FILLER.number.into(), "BT20-084".into()]
            } else {
                vec!["BT20-084".into()]
            };
            game.players[0].battle.push(protected(
                Instance::new(2, stack),
                Immunity::NonDeletionLeave,
            ));
            let mut engine = Engine::new(game, &reg);
            act(&mut engine, Action::Pass);
            let own = &engine.committed().players[0];
            let host = own.battle.iter().find(|i| i.iid == 2).unwrap();
            assert_eq!(host.stack.len(), 1);
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some(if has_under { FILLER.number } else { "BT20-084" })
            );
            assert_eq!(own.security.len(), usize::from(has_under));
            assert!(own.trash.is_empty(), "peeling never deletes the host");
        }
    }
}

#[test]
fn top_security_moves_obey_the_issuer_lock_and_do_not_pay_a_blocked_cost() {
    let reg = registry();
    for lock in [None, Some(0), Some(1)] {
        for delay in [false, true] {
            let mut game = board();
            game.no_effect_security_adds_for = lock;
            let top = if delay { "BT17-034" } else { "BT20-084" };
            game.players[0]
                .battle
                .push(Instance::new(2, vec![FILLER.number.into(), top.into()]));
            let action = if delay {
                game.players[0]
                    .battle
                    .push(Instance::new(3, vec!["BT17-098".into()]).with_effect_placement());
                Action::ActivateMain { iid: 3 }
            } else {
                Action::Pass
            };
            let mut engine = Engine::new(game, &reg);
            let blocked = lock == Some(0);
            if delay && blocked {
                assert_eq!(engine.act(action), StepResult::AwaitDecision);
                restore(&mut engine);
                assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
            } else {
                act(&mut engine, action);
            }
            let own = &engine.committed().players[0];
            let host = own.battle.iter().find(|i| i.iid == 2).unwrap();
            assert_eq!(host.stack.len(), if blocked { 2 } else { 1 });
            assert_eq!(own.security.len(), usize::from(!blocked));
            if delay {
                assert_eq!(own.trash, vec!["BT17-098"]);
                assert_eq!(engine.committed().memory, if blocked { 5 } else { 7 });
            } else {
                assert!(own.trash.is_empty());
            }
        }
    }
}
