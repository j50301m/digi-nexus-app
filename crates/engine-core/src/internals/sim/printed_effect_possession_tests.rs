//! Field effect possession includes effects acquired from digivolution cards.
use crate::state_selection_test_support::{answer, input};
use crate::*;
fn registry() -> Registry {
    Registry::new(
        [
            "EX3-005", "EX3-007", "EX3-011", "BT14-018", "BT16-014", "BT26-034", "BT26-036",
        ]
        .map(|number| cards::card(number).expect("formal card"))
        .to_vec(),
    )
}
fn game(owner: Pid) -> Game {
    let mut game = Game::new();
    game.turn = owner;
    game.phase = Phase::Main;
    game.turn_count = 5;
    game.memory = if owner == 0 { 5 } else { -5 };
    game.next_iid = 100;
    for p in &mut game.players {
        p.deck = vec!["BT26-036".into(); 12];
        p.security = vec![SecCard::down("BT26-034".into()); 5];
    }
    game
}
fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, mut step: StepResult) {
    for _ in 0..64 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = engine.decision().expect("real field effect question");
        let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
            Answer::Number(0)
        } else if let DecisionKind::ChooseMode {
            decline: Some(index),
            ..
        } = d.kind.selection_kind()
        {
            Answer::Number(*index as i32)
        } else if matches!(
            d.kind.selection_kind(),
            DecisionKind::ChooseDigimon { min: 0, .. }
                | DecisionKind::ChooseDigimon {
                    allow_none: true,
                    ..
                }
        ) {
            Answer::Iids(vec![])
        } else if matches!(d.kind, DecisionKind::Optional { .. }) {
            Answer::Optional(None)
        } else {
            crate::card_test_choices::first_complete_selection(&d.kind)
        };
        step = answer(engine, registry, a);
    }
    assert_eq!(step, StepResult::Idle, "remaining {:?}", engine.decision());
}
#[test]
fn formal_goldramon_x_acquired_on_play_enables_both_inherited_deletions_and_the_single_memory_gain()
{
    let r = registry();
    for owner in 0..2 {
        for (top, donor, has_on_play) in [
            ("BT14-018", false, true),
            ("BT16-014", true, true),
            ("BT16-014", false, false),
        ] {
            let mut g = game(owner);
            let mut pile = vec!["EX3-005".into(), "EX3-007".into(), "EX3-011".into()];
            if donor {
                pile.push("BT14-018".into());
            }
            pile.push(top.into());
            g.players[owner].battle = vec![Instance::new(1, pile)];
            g.players[1 - owner].battle = vec![
                Instance::new(20, vec!["BT26-034".into()]),
                Instance::new(21, vec!["BT26-034".into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed().players[1 - owner].battle.len(),
                if has_on_play { 0 } else { 2 },
                "top {top}, donor={donor}, owner={owner}"
            );
            let expected = 5 + i32::from(has_on_play);
            assert_eq!(
                e.committed().memory,
                if owner == 0 { expected } else { -expected }
            );
            assert_eq!(e.committed().players[1 - owner].security.len(), 4);
            assert_eq!(
                e.committed().players[1 - owner].trash.len(),
                1 + 2 * usize::from(has_on_play)
            );
        }
    }
}

#[test]
fn actual_link_on_deletion_box_makes_the_host_eligible_for_metalgarurumons_return() {
    let r = Registry::new(
        [
            "EX1-021", "BT26-010", "BT24-036", "BT1-087", "BT26-034", "BT26-036",
        ]
        .map(|number| cards::card(number).expect("formal card"))
        .to_vec(),
    );
    for owner in 0..2 {
        for linked in [false, true] {
            let opponent = 1 - owner;
            let mut g = game(opponent);
            g.players[owner].battle = vec![
                Instance::new(1, vec!["EX1-021".into()]),
                Instance::new(2, vec!["BT1-087".into()]),
            ];
            g.players[owner].hand = vec!["BT26-034".into(); 8];
            g.players[opponent].battle = vec![Instance::new(20, vec!["BT26-010".into()])];
            if linked {
                g.players[opponent].hand = vec!["BT24-036".into()];
            }
            let mut e = Engine::new(g, &r);
            if linked {
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Link {
                        player: opponent,
                        source: LinkSource::Hand(0),
                        target: 20,
                    }),
                );
                finish(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[opponent].battle[0].links(),
                    &["BT24-036"]
                );
            }
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step);
            assert_eq!(e.committed().turn, owner);
            assert!(e.committed().players[owner].hand.len() >= 8);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed().players[opponent].battle.len(),
                usize::from(!linked),
                "linked={linked}, owner={owner}"
            );
            if linked {
                assert_eq!(
                    e.committed().players[opponent]
                        .deck
                        .first()
                        .map(|c| c.number().as_str()),
                    Some("BT26-010")
                );
                assert!(
                    e.committed().players[opponent]
                        .trash
                        .iter()
                        .any(|c| c.number() == "BT24-036")
                );
            }
        }
    }
}

const fn digimon(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
const fn effect(
    when: When,
    turn: TurnScope,
    active_at: EffectLocation,
    run: fn(&ActivationCtx) -> RunResult,
) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn,
            active_at,
            uses_per_turn: 1,
            condition: None,
            run,
        },
    )
}
static PLAIN: CardDef = digimon("T590-PLAIN");
static INSPECTOR: CardDef = CardDef {
    effects: &[effect(
        When::Main,
        TurnScope::Always,
        EffectLocation::Top,
        |ctx| {
            let has =
                ctx.game
                    .has_effect_timing(ctx.registry, &ctx.game.test_reference(1), When::OnPlay);
            Ok(OutcomeData::Sequence(vec![OpData::GainMemory {
                player: ctx.controller,
                delta: i32::from(has),
            }]))
        },
    )],
    ..digimon("T590-INSPECTOR")
};
static IMMUNE_DIGIMON: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..digimon("T590-IMMD")
};
static IMMUNE_OPTION: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
        }),
    }],
    ..digimon("T590-IMMO")
};
const GRANTED_ON_PLAY: Effect = effect(
    When::OnPlay,
    TurnScope::YourTurn,
    EffectLocation::Granted,
    |_| Ok(OutcomeData::Nothing),
);
static GRANTER: CardDef = CardDef {
    effects: &[GRANTED_ON_PLAY],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::Both,
        recipient: |_| true,
        grant_effect_idx: 0,
    }],
    ..digimon("T590-GRANTER")
};
static YOUR_TURN_GRANTER: CardDef = CardDef {
    effects: &[GRANTED_ON_PLAY],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        side: GrantSide::Both,
        recipient: |_| true,
        grant_effect_idx: 0,
    }],
    ..digimon("T590-YOUR-GRANTER")
};
static INSTALLER: CardDef = CardDef {
    effects: &[
        effect(
            When::OnPlay,
            TurnScope::YourTurn,
            EffectLocation::Granted,
            |_| Ok(OutcomeData::Nothing),
        ),
        effect(When::Main, TurnScope::Always, EffectLocation::Top, |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::GrantEffect {
                targets: vec![ctx.game.test_reference(1)],
                source: "T590-INSTALLER".into(),
                effect_idx: 0,
                expires: DurationData::ThisTurn,
            }]))
        }),
    ],
    ..digimon("T590-INSTALLER")
};
static AURA_GIVER: CardDef = CardDef {
    card_type: CardType::Tamer,
    effects: &[
        effect(
            When::OnPlay,
            TurnScope::YourTurn,
            EffectLocation::Top,
            |_| Ok(OutcomeData::Nothing),
        ),
        effect(When::Main, TurnScope::Always, EffectLocation::Top, |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::AddTimedAura {
                suspended: None,
                recipient: None,
                controller: ctx.controller,
                dp: 0,
                keyword: None,
                requires_keyword: None,
                attack_unsuspended_scope: None,
                restriction: None,
                immunity: None,
                max_digivolution_cards: None,
                min_level: None,
                max_level: None,
                required_trait: None,
                effect: Some(("T590-AURA".into(), 0)),
                side: AuraSide::Opponent,
                duration: DurationData::ThisTurn,
            }]))
        }),
    ],
    ..digimon("T590-AURA")
};
fn control_registry() -> Registry {
    Registry::new(vec![
        &PLAIN,
        &INSPECTOR,
        &IMMUNE_DIGIMON,
        &IMMUNE_OPTION,
        &GRANTER,
        &YOUR_TURN_GRANTER,
        &INSTALLER,
        &AURA_GIVER,
        cards::card("BT26-034").expect("security"),
        cards::card("BT26-036").expect("deck"),
    ])
}
fn inspect<'r>(engine: &mut Engine<'r>, registry: &'r Registry, inspector: Iid, expected: bool) {
    let before = engine.committed().memory;
    let owner = engine.committed().turn;
    let step = input(
        engine,
        registry,
        Ok(Action::ActivateMain { iid: inspector }),
    );
    finish(engine, registry, step);
    assert_eq!(
        engine.committed().memory,
        before
            + if owner == 0 {
                i32::from(expected)
            } else {
                -i32::from(expected)
            }
    );
}
#[test]
fn continuous_grant_possession_obeys_the_grants_turn_side_and_immunity_but_not_the_box_turn() {
    let r = control_registry();
    for turn in 0..2 {
        for donor in ["T590-GRANTER", "T590-YOUR-GRANTER"] {
            for recipient in ["T590-PLAIN", "T590-IMMD", "T590-IMMO"] {
                for granter_owner in 0..2 {
                    let mut g = game(turn);
                    g.players[0]
                        .battle
                        .push(Instance::new(1, vec![recipient.into()]));
                    g.players[granter_owner]
                        .battle
                        .push(Instance::new(10, vec![donor.into()]));
                    g.players[turn]
                        .battle
                        .push(Instance::new(2, vec!["T590-INSPECTOR".into()]));
                    let expected = (donor == "T590-GRANTER" || turn == granter_owner)
                        && !(recipient == "T590-IMMD" && granter_owner != 0);
                    let mut e = Engine::new(g, &r);
                    inspect(&mut e, &r, 2, expected);
                }
            }
        }
    }
}
#[test]
fn installed_grants_and_timed_auras_use_actual_provenance_and_expire_at_handover() {
    let r = control_registry();
    for owner in 0..2 {
        for source in ["T590-INSTALLER", "T590-AURA"] {
            for recipient in ["T590-PLAIN", "T590-IMMD", "T590-IMMO"] {
                let mut g = game(owner);
                let recipient_owner = 1 - owner;
                g.players[recipient_owner]
                    .battle
                    .push(Instance::new(1, vec![recipient.into()]));
                g.players[owner]
                    .battle
                    .push(Instance::new(10, vec![source.into()]));
                g.players[owner]
                    .battle
                    .push(Instance::new(2, vec!["T590-INSPECTOR".into()]));
                g.players[recipient_owner]
                    .battle
                    .push(Instance::new(3, vec!["T590-INSPECTOR".into()]));
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
                finish(&mut e, &r, step);
                let expected =
                    source == "T590-INSTALLER" && recipient != "T590-IMMD" || source == "T590-AURA";
                inspect(&mut e, &r, 2, expected);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step);
                assert_eq!(e.committed().turn, recipient_owner);
                inspect(&mut e, &r, 3, false);
            }
        }
    }
}
#[test]
fn acquired_on_play_controls_all_three_real_ex3_persistent_bonuses() {
    let r = Registry::new(
        [
            "EX3-047", "EX3-048", "EX3-052", "BT14-018", "BT16-014", "BT26-034", "BT26-036",
        ]
        .map(|number| cards::card(number).expect("formal card"))
        .to_vec(),
    );
    for owner in 0..2 {
        for donor in [false, true] {
            let mut g = game(owner);
            // Trusted mechanism fixture: the unrelated EX3 line isolates its three acquired-box gates.
            let mut pile = vec!["EX3-047".into(), "EX3-048".into(), "EX3-052".into()];
            if donor {
                pile.push("BT14-018".into());
            }
            pile.push("BT16-014".into());
            g.players[owner].battle.push(Instance::new(1, pile));
            assert_eq!(effective_dp(&g, &r, 1), if donor { 15000 } else { 13000 });
            assert_eq!(has_keyword(&g, &r, 1, Property::SecurityAttack(1)), donor);
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed().players[1 - owner].security.len(),
                if donor { 3 } else { 4 }
            );
        }
    }
}

static TOP_ON_PLAY: CardDef = CardDef {
    effects: &[effect(
        When::OnPlay,
        TurnScope::Always,
        EffectLocation::Top,
        |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        },
    )],
    ..digimon("T590-TOP")
};
static INVOKER: CardDef = CardDef {
    effects: &[effect(
        When::Main,
        TurnScope::Always,
        EffectLocation::Top,
        |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::ActivateEffectBox {
                target_iid: ctx.game.test_reference(1),
                invocation: EffectInvocationData::default(),
                when: When::OnPlay,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            }]))
        },
    )],
    ..digimon("T590-INVOKER")
};
static BLOCKER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Restrict(Restriction::OnPlayEffects)]
        }),
    }],
    ..digimon("T590-BLOCKER")
};
#[test]
fn used_once_per_turn_and_prohibited_activation_do_not_remove_a_printed_effect() {
    let r = Registry::new(vec![
        &TOP_ON_PLAY,
        &INVOKER,
        &INSPECTOR,
        &BLOCKER,
        cards::card("BT26-034").unwrap(),
        cards::card("BT26-036").unwrap(),
    ]);
    for owner in 0..2 {
        for blocked in [false, true] {
            let mut g = game(owner);
            g.players[owner].battle = vec![
                Instance::new(1, vec!["T590-TOP".into()]),
                Instance::new(2, vec!["T590-INSPECTOR".into()]),
                Instance::new(10, vec!["T590-INVOKER".into()]),
            ];
            if blocked {
                g.players[1 - owner]
                    .battle
                    .push(Instance::new(20, vec!["T590-BLOCKER".into()]));
            }
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
            finish(&mut e, &r, step);
            assert_eq!(
                e.committed()
                    .used_counts
                    .iter()
                    .filter(|((_, source, index), _)| source == "T590-TOP" && *index == 0)
                    .count(),
                usize::from(!blocked)
            );
            assert_eq!(
                e.committed()
                    .used_counts
                    .iter()
                    .filter(|((_, source, index), _)| source == "T590-TOP" && *index == 0)
                    .map(|(_, count)| usize::from(*count))
                    .sum::<usize>(),
                usize::from(!blocked)
            );
            assert_eq!(
                e.committed().players[owner].hand.len(),
                usize::from(!blocked)
            );
            inspect(&mut e, &r, 2, true);
        }
    }
}
static RETIMER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOther,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::AddTiming {
                from: When::WhenDigivolving,
                added: When::OnPlay,
            }]
        }),
    }],
    ..digimon("T590-RETIMER")
};
static DIGIVOLVING: CardDef = CardDef {
    effects: &[effect(
        When::WhenDigivolving,
        TurnScope::YourTurn,
        EffectLocation::Top,
        |_| Ok(OutcomeData::Nothing),
    )],
    ..digimon("T590-DIGIVOLVING")
};
static DELETE_GRANTER: CardDef = CardDef {
    effects: &[effect(
        When::Main,
        TurnScope::Always,
        EffectLocation::Top,
        |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::Delete {
                iid: ctx.game.test_reference(10),
            }]))
        },
    )],
    ..digimon("T590-DELETE")
};
#[test]
fn added_timing_and_continuous_grants_stop_when_their_actual_source_leaves() {
    let r = Registry::new(vec![
        &DIGIVOLVING,
        &PLAIN,
        &GRANTER,
        &RETIMER,
        &INSPECTOR,
        &DELETE_GRANTER,
        cards::card("BT26-034").unwrap(),
        cards::card("BT26-036").unwrap(),
    ]);
    for owner in 0..2 {
        for (recipient, source) in [
            ("T590-PLAIN", "T590-GRANTER"),
            ("T590-DIGIVOLVING", "T590-RETIMER"),
        ] {
            let mut g = game(owner);
            g.players[owner].battle = vec![
                Instance::new(1, vec![recipient.into()]),
                Instance::new(2, vec!["T590-INSPECTOR".into()]),
                Instance::new(3, vec!["T590-INSPECTOR".into()]),
                Instance::new(4, vec!["T590-DELETE".into()]),
                Instance::new(10, vec![source.into()]),
            ];
            let mut e = Engine::new(g, &r);
            inspect(&mut e, &r, 2, true);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
            finish(&mut e, &r, step);
            assert!(
                !e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
            inspect(&mut e, &r, 3, false);
        }
    }
}
static DP_GRANTER: CardDef = CardDef {
    effects: &[GRANTED_ON_PLAY],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::Both,
        recipient: |card| card.dp().at_least(3000),
        grant_effect_idx: 0,
    }],
    ..digimon("T590-DP-GRANTER")
};
fn has_on_play(ctx: &PersistentCtx) -> bool {
    ctx.self_iid.as_ref().is_some_and(|reference| {
        ctx.game
            .has_effect_timing(ctx.registry, reference, When::OnPlay)
    })
}
static COUPLED: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: has_on_play,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..digimon("T590-COUPLED")
};
static OSCILLATING: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: has_on_play,
            grants: &[Modifier::Dp(-1000)],
        },
    }],
    ..digimon("T590-OSCILLATING")
};
#[test]
fn dp_dependent_possession_settles_through_the_existing_fold_and_preserves_unknown_faults() {
    let r = Registry::new(vec![
        &COUPLED,
        &OSCILLATING,
        &DP_GRANTER,
        &INSPECTOR,
        cards::card("BT26-034").unwrap(),
        cards::card("BT26-036").unwrap(),
    ]);
    for owner in 0..2 {
        for top in ["T590-COUPLED", "T590-OSCILLATING"] {
            let mut g = game(owner);
            g.players[owner].battle = vec![
                Instance::new(1, vec![top.into()]),
                Instance::new(2, vec!["T590-INSPECTOR".into()]),
                Instance::new(10, vec!["T590-DP-GRANTER".into()]),
            ];
            if top == "T590-COUPLED" {
                assert_eq!(effective_dp(&g, &r, 1), 4000);
                let mut e = Engine::new(g, &r);
                inspect(&mut e, &r, 2, true);
            } else {
                for viewer in [0, 1] {
                    assert!(
                        player_view(&g, viewer, &r).is_err(),
                        "oscillating possession must not become a depth-dependent answer"
                    );
                }
                let mut e = Engine::new(g, &r);
                let before = serde_json::to_value(e.committed()).unwrap();
                assert!(matches!(
                    e.act(Action::ActivateMain { iid: 2 }),
                    StepResult::Failed(_)
                ));
                assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
                assert!(e.decision().is_none());
            }
        }
    }
}

static REMOVE_DONOR: CardDef = CardDef {
    effects: &[effect(
        When::Main,
        TurnScope::Always,
        EffectLocation::Top,
        |ctx| {
            Ok(OutcomeData::Sequence(vec![OpData::TrashTopDigivolution {
                iid: ctx.game.test_reference(1),
                count: 1,
            }]))
        },
    )],
    ..digimon("T590-REMOVE-DONOR")
};
#[test]
fn removing_the_actual_goldramon_donor_removes_the_acquired_on_play_effect() {
    let r = Registry::new(vec![
        &REMOVE_DONOR,
        &INSPECTOR,
        cards::card("BT14-018").unwrap(),
        cards::card("BT16-014").unwrap(),
        cards::card("BT26-034").unwrap(),
        cards::card("BT26-036").unwrap(),
    ]);
    for owner in 0..2 {
        let mut g = game(owner);
        g.players[owner].battle = vec![
            Instance::new(1, vec!["BT14-018".into(), "BT16-014".into()]),
            Instance::new(2, vec!["T590-INSPECTOR".into()]),
            Instance::new(3, vec!["T590-INSPECTOR".into()]),
            Instance::new(4, vec!["T590-REMOVE-DONOR".into()]),
        ];
        let mut e = Engine::new(g, &r);
        inspect(&mut e, &r, 2, true);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].battle[0].stack().len(), 1);
        assert!(
            e.committed().players[owner]
                .trash
                .iter()
                .any(|c| c.number() == "BT14-018")
        );
        inspect(&mut e, &r, 3, false);
    }
}
static IMMUNITY_FEEDBACK: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: has_on_play,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..digimon("T590-IMMUNITY-FEEDBACK")
};
#[test]
fn possession_dependent_immunity_preserves_the_existing_indeterminate_read_fault() {
    let r = Registry::new(vec![
        &IMMUNITY_FEEDBACK,
        &GRANTER,
        &INSPECTOR,
        cards::card("BT26-034").unwrap(),
        cards::card("BT26-036").unwrap(),
    ]);
    for owner in 0..2 {
        let mut g = game(owner);
        g.players[owner].battle = vec![
            Instance::new(1, vec!["T590-IMMUNITY-FEEDBACK".into()]),
            Instance::new(2, vec!["T590-INSPECTOR".into()]),
        ];
        g.players[1 - owner].battle = vec![Instance::new(10, vec!["T590-GRANTER".into()])];
        for viewer in [0, 1] {
            assert!(
                player_view(&g, viewer, &r).is_err(),
                "immunity oscillation must not silently choose a depth phase"
            );
        }
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        assert!(matches!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::Failed(_)
        ));
        assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
        assert!(e.decision().is_none());
    }
}
