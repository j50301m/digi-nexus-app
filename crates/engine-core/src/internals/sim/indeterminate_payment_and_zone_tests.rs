use super::*;

const BASE: CardDef = CardDef {
    number: "T-RV-BASE",
    name: "T-RV-BASE",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    colors: &[Color::Purple],
    ..CardDef::EMPTY
};
static A: CardDef = BASE;
thread_local! { static IDENTITIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
fn hidden(c: &PersistentCtx) -> bool {
    for _ in c.game.own_security_matching(c.registry, CardFilter::any()) {
        IDENTITIES.set(IDENTITIES.get() + 1);
    }
    false
}
fn gain<I: crate::IdentityFamily>(delta: i32) -> crate::OpData<I> {
    crate::OpData::GainMemory { player: 0, delta }
}
fn board(lock: &str) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.memory = 6;
    g.next_iid = 10;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![A.number.into()]));
    g.players[1]
        .battle
        .push(Instance::new(2, vec![lock.into()]));
    g.players[1].security.push(SecCard::down(A.number.into()));
    g
}

fn post_entry_tamer_consumer(security: bool) {
    thread_local! { static CHILDREN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
    static TAMER: CardDef = CardDef {
        number: "T-RV-TAMER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |_| {
                    CHILDREN.set(CHILDREN.get() + 1);
                    Ok(crate::OutcomeData::Sequence(vec![gain(2)]))
                },
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
            },
        )],
        ..CardDef::EMPTY
    };
    static LOCK: CardDef = CardDef {
        number: "T-RV-PLAY-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentTamerOnPlay,
            condition: Some(hidden),
        }],
        ..BASE
    };
    let reg = Registry::new(vec![&A, &TAMER, &LOCK]);
    for preview in [false, true] {
        let mut g = board(LOCK.number);
        let op = if security {
            g.players[0].security.push(SecCard {
                card: TAMER.number.into(),
                faceup: true,
            });
            crate::OpData::PlaySecurityCardSelf {
                player: 0,
                index: 0,
            }
        } else {
            g.players[0].battle[0]
                .stack_mut()
                .insert(0, TAMER.number.into());
            crate::OpData::PlayUnderCardAsDigimon {
                card: crate::SelectedUnderCardData::test_selected(1, 0),
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }
        };
        IDENTITIES.set(0);
        CHILDREN.set(0);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        let result = sim
            .apply_sequence(vec![gain(1), op, gain(3)], None, 0, 0)
            .and_then(|_| sim.settle());
        assert!(
            sim.game.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.stack() == [TAMER.number])
        );
        assert!(
            sim.events
                .iter()
                .any(|e| matches!(e, ClientEvent::Played { .. }))
        );
        if preview {
            assert_eq!(IDENTITIES.get(), 0, "security={security}");
            assert_eq!(CHILDREN.get(), 0);
            assert!(result.is_err());
            assert_eq!(sim.game.memory, 7);
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
        } else {
            assert!(result.is_ok(), "{result:?}");
            assert!(IDENTITIES.get() > 0);
            assert!(CHILDREN.get() > 0);
        }
    }
}

#[test]
fn review_r1_under_tamer() {
    post_entry_tamer_consumer(false);
}
#[test]
fn review_r1_security_tamer() {
    post_entry_tamer_consumer(true);
}

fn detached_sources_are_owned_by_their_assembly(case: usize) {
    static INTO: CardDef = CardDef {
        number: "T-RV-INTO",
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        app_fusion: &[AppFusionReq {
            from_name: "T-RV-BASE",
            link_card: "T-RV-BASE",
            cost: 3,
        }],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..BASE
    };
    static TAMER: CardDef = CardDef {
        number: "T-RV-HOST",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static LOCK: CardDef = CardDef {
        number: "T-RV-PRICE-LOCK",
        rules: &[
            RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::OpponentDigivolveCostReduction,
                condition: Some(hidden),
            },
            RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: Some(hidden),
            },
        ],
        ..BASE
    };
    let reg = Registry::new(vec![&A, &TAMER, &INTO, &LOCK]);
    for preview in [false, true] {
        let mut g = board(LOCK.number);
        let op = match case {
            0 => {
                g.players[0].battle.push(Instance::new(
                    3,
                    vec![INTO.number.into(), TAMER.number.into()],
                ));
                crate::OpData::DigivolveFromUnderTamer {
                    target: 1,
                    card: crate::SelectedUnderCardData::test_selected(3, 0),
                    payment: Payment::Specified(3),
                }
            }
            1 => {
                g.players[0].battle[0].links.push(A.number.into());
                g.players[0].trash.push(INTO.number.into());
                crate::OpData::AppFusionByEffect {
                    player: 0,
                    target: 1,
                    link_from: 1,
                    source: AppFuseSource::Trash { trash: 0 },
                }
            }
            2 => {
                g.players[0].trash.push(INTO.number.into());
                crate::OpData::DigiXrosFromTrash {
                    player: 0,
                    trash_idx: 0,
                    materials: vec![crate::XrosMaterialData::Battle(1)],
                }
            }
            _ => {
                g.players[0].security.push(SecCard {
                    card: INTO.number.into(),
                    faceup: true,
                });
                crate::OpData::DigivolveFromSecurity {
                    target: 1,
                    sec_index: 0,
                    payment: Payment::FULL,
                }
            }
        };
        g.ensure_card_ids();
        let mut expected = g.clone();
        expected.memory = 7;
        IDENTITIES.set(0);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        let result = sim.apply_sequence(vec![gain(1), op, gain(2)], None, 0, 0);
        if preview {
            if case == 1 {
                // The revealed destination is reserved before pricing; the link remains real.
                let reserved = expected.players[0].trash.remove(0);
                expected.declared_cards.push(crate::state::DeclaredCard(
                    reserved.identity,
                    ZoneId::Trash(0),
                    Some((reserved.number().clone(), 0, KnownIdentity::PUBLIC)),
                ));
                assert_eq!(sim.game.players[0].battle[0].links, [A.number]);
                assert!(
                    sim.decisions
                        .information
                        .capture(&*sim.game, ZoneId::Trash(0), 0)
                        .is_none()
                );
            }
            if case == 3 {
                // Security's prepared incoming card is now held before Would/pricing. The
                // opponent's hidden predicate still stops before identity access or payment.
                // Pin that complete known prefix, including the original public facing.
                let mut reserved = expected.players[0].security.remove(0).card;
                reserved.departure = Some(crate::internals::zone_placement::PlacementDeparture {
                    zone: PlacementZone::Security(0),
                    stored_tamer: None,
                    residue: false,
                    facedown_digivolution: false,
                    known: crate::decision::information::KnownIdentity::PUBLIC,
                });
                expected.owned_reveals.push(Some(crate::state::OwnedReveal {
                    requested: 1,
                    from_hand: false,
                    root: None,
                    player: 0,
                    slots: vec![Some(reserved)],
                    security: Some(crate::state::OwnedSecurityInspection {
                        kind: crate::state::SecurityRevealKind::PrivateInspection,
                        viewer: 0,
                        known: vec![crate::decision::information::KnownIdentity::PUBLIC],
                        faces: vec![true],
                        return_at: 0,
                    }),
                }));
            }
            assert_eq!(
                serde_json::to_value(&*sim.game).unwrap(),
                serde_json::to_value(&expected).unwrap(),
                "case={case}"
            );
            assert!(result.is_err());
            assert_eq!(IDENTITIES.get(), 0);
            let mut expected_events = vec![ClientEvent::MemoryChanged { to: 7 }];
            if matches!(case, 1 | 2) {
                expected_events.push(ClientEvent::CardDeclared {
                    player: 0,
                    card: "T-RV-INTO".into(),
                    from: CardZone::Trash,
                });
            }
            assert_eq!(sim.events.as_slice(), expected_events);
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
        } else {
            assert!(result.is_ok(), "case={case}: {result:?}");
            assert!(IDENTITIES.get() > 0, "case={case}");
            assert!(
                sim.game.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == INTO.number))
            );
        }
    }
}

#[test]
fn review_r2_under_tamer() {
    detached_sources_are_owned_by_their_assembly(0);
}
#[test]
fn review_r2_app_fusion() {
    detached_sources_are_owned_by_their_assembly(1);
}
#[test]
fn review_r2_xros() {
    detached_sources_are_owned_by_their_assembly(2);
}
#[test]
fn review_r2_security() {
    detached_sources_are_owned_by_their_assembly(3);
}

#[test]
fn review_r2_payer_preserves_completed_responder() {
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Sequence(vec![gain(2)])),
            },
        )],
        ..BASE
    };
    static INTO: CardDef = CardDef {
        number: "T-RV-CHILD-INTO",
        digivolve: &[DigivolveReq {
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..BASE
    };
    static LOCK: CardDef = CardDef {
        number: "T-RV-CHILD-LOCK",
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentDigivolveCostReduction,
            condition: Some(|c| c.game.memory() >= 9 && hidden(c)),
        }],
        ..BASE
    };
    let reg = Registry::new(vec![&SOURCE, &INTO, &LOCK]);
    for mode in 0..3 {
        let mut g = board(LOCK.number);
        g.players[0].hand.push(INTO.number.into());
        g.players[0].trash.push(INTO.number.into());
        let op = match mode {
            0 => crate::OpData::EffectDigivolveFromHand {
                target: 1,
                hand_index: 0,
                payment: Payment::Specified(3),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            1 => crate::OpData::EffectDigivolveFromTrash {
                target: 1,
                trash_index: 0,
                payment: Payment::Specified(3),
                controller: 0,
                requirements: RequirementMode::IGNORE_ALL,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            _ => crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 1,
                trash_index: 0,
                payment: Payment::PrintedCost { discount: 0 },
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        };
        IDENTITIES.set(0);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let result = sim.apply_sequence(vec![gain(1), op, gain(1)], None, 0, 0);
        assert!(result.is_err(), "mode={mode}");
        assert_eq!(
            sim.game.memory, 9,
            "mode={mode}: keep completed responder +2"
        );
        assert_eq!(IDENTITIES.get(), 0);
        assert!(sim.refusals.is_empty() && sim.notes.is_empty());
    }
}

fn attached_assembly_keeps_its_sources(xros: bool) {
    static INTO: CardDef = CardDef {
        number: "T-WHOLE-INTO",
        play_cost: CardNumber::new(3),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: None,
            },
            right: DnaSourceSpec {
                color: None,
                level: None,
            },
            cost: 0,
        }],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                max: 2,
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..BASE
    };
    let reg = Registry::new(vec![&A, &INTO]);
    for preview in [false, true] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn = 1;
        g.memory = 6;
        g.next_iid = 10;
        g.players[1].trash.push(INTO.number.into());
        g.players[1]
            .battle
            .push(Instance::new(2, vec![A.number.into(), A.number.into()]));
        let mut second = Instance::new(3, vec![A.number.into()]);
        second.push_facedown_bottom(A.number.into());
        g.players[1].battle.push(second);
        let op = if xros {
            crate::OpData::DigiXrosFromTrash {
                player: 1,
                trash_idx: 0,
                materials: vec![
                    crate::XrosMaterialData::Battle(2),
                    crate::XrosMaterialData::Battle(3),
                ],
            }
        } else {
            crate::OpData::DnaDigivolveFromTrash {
                trash_idx: 0,
                sources: [2, 3],
            }
        };
        let answers = [Answer::Bool(false), Answer::Indices(vec![1, 0])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        let mut expected = sim.game.clone();
        expected.memory = 7;
        sim.used = 1;
        if preview {
            sim.probe = Some(ProbeRun::new(0, 0));
        }
        let result = sim.apply_sequence(vec![gain(1), op, gain(2)], None, 1, 0);
        if preview {
            assert!(result.is_err(), "xros={xros}: {result:?}");
            assert_eq!(
                serde_json::to_value(&*sim.game).unwrap(),
                serde_json::to_value(expected).unwrap(),
                "both material stacks and the into card survive incomplete assembly"
            );
            assert_eq!(
                sim.events.as_slice(),
                &[
                    ClientEvent::MemoryChanged { to: 7 },
                    ClientEvent::CardDeclared {
                        player: 1,
                        card: "T-WHOLE-INTO".into(),
                        from: CardZone::Trash
                    },
                ],
                "completed public memory and declaration survive"
            );
            assert!(sim.refusals.is_empty() && sim.notes.is_empty());
        } else {
            assert!(result.is_ok(), "xros={xros}: {result:?}");
            assert!(
                sim.game.players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && i.stack_top().map(String::as_str) == Some(INTO.number))
            );
            assert!(
                sim.game.players[1]
                    .battle
                    .iter()
                    .all(|i| i.iid != 2 && i.iid != 3)
            );
        }
    }
}

#[test]
fn whole_m1_dna_attached_assembly_is_atomic() {
    attached_assembly_keeps_its_sources(false);
}

#[test]
fn whole_m1_xros_attached_assembly_is_atomic() {
    attached_assembly_keeps_its_sources(true);
}

#[test]
fn whole_m1_attached_return_is_not_a_gone_refusal() {
    let reg = Registry::new(vec![&A]);
    for op in [
        crate::OpData::ReturnToHand { iid: 2 },
        crate::OpData::ReturnToDeckBottom { iid: 2, top: false },
    ] {
        let mut g = Game::new();
        g.memory = 6;
        let mut target = Instance::new(2, vec![A.number.into()]);
        target.push_facedown_bottom(A.number.into());
        g.players[1].battle.push(target);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let mut expected = sim.game.clone();
        expected.memory = 7;
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        assert!(
            sim.apply_sequence(vec![gain(1), op, gain(2)], None, 0, 0)
                .is_err()
        );
        assert_eq!(
            serde_json::to_value(&*sim.game).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        assert!(sim.refusals.is_empty() && sim.notes.is_empty());
        assert_eq!(sim.events.len(), 1);
    }
}

#[test]
fn whole_m1_attached_stray_stops_before_next_stray() {
    static STRAY: CardDef = CardDef {
        number: "T-WHOLE-STRAY",
        dp: CardNumber::ABSENT,
        ..BASE
    };
    let reg = Registry::new(vec![&A, &STRAY]);
    let mut g = Game::new();
    g.memory = 6;
    let mut first = Instance::new(2, vec![STRAY.number.into()]);
    first.push_facedown_bottom(A.number.into());
    g.players[1].battle.push(first);
    g.players[1]
        .battle
        .push(Instance::new(3, vec![STRAY.number.into()]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let before = serde_json::to_value(&*sim.game).unwrap();
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    assert!(sim.rule_check_step().is_err());
    assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
    assert!(sim.events.is_empty() && sim.refusals.is_empty() && sim.notes.is_empty());
}

#[test]
fn other_raw1_flag_without_security_handler_keeps_atomic_trash() {
    static FLAG_ONLY: CardDef = CardDef {
        number: "T-RAW-FLAG-ONLY",
        security_effects_on_effect_trash: true,
        ..BASE
    };
    let reg = Registry::new(vec![&A, &FLAG_ONLY]);
    let mut g = Game::new();
    g.memory = 6;
    g.players[1].security = vec![
        SecCard::down(A.number.into()),
        SecCard::up(FLAG_ONLY.number.into()),
    ];
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let mut expected = sim.game.clone();
    expected.memory = 7;
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    assert!(
        sim.apply_sequence(
            vec![
                gain(1),
                crate::OpData::TrashSecurityTop { player: 1, n: 2 },
                gain(3)
            ],
            None,
            0,
            0
        )
        .is_err()
    );
    assert_eq!(
        serde_json::to_value(&*sim.game).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    assert_eq!(sim.events.len(), 1);
    assert!(sim.refusals.is_empty() && sim.notes.is_empty());
}
