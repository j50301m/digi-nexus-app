//! Effect-source identity and stacked-card scope regressions.
use super::{BoxIdx, EffectSource, Sim};
use crate::*;

const fn digimon(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    }
}
static HOST: CardDef = digimon("T546-HOST");
static OTHER: CardDef = digimon("T546-OTHER");
static OPTION: CardDef = CardDef {
    card_type: CardType::Option,
    ..digimon("T546-OPTION")
};
static TAMER: CardDef = CardDef {
    card_type: CardType::Tamer,
    ..digimon("T546-TAMER")
};
static UNDER: CardDef = CardDef {
    level: CardNumber::new(4),
    ..digimon("T546-UNDER")
};

fn fixture() -> (Game, Registry) {
    let registry = Registry::new(vec![&HOST, &OTHER, &OPTION, &TAMER, &UNDER]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 5;
    game.players[0].battle = vec![
        Instance::new(1, vec![UNDER.number.into(), HOST.number.into()]),
        Instance::new(2, vec![HOST.number.into()]),
        Instance::new(3, vec![OTHER.number.into()]),
    ];
    game.players[1].battle = vec![Instance::new(4, vec![OTHER.number.into()])];
    (game, registry)
}

fn source(card: &'static CardDef, iid: Option<Iid>) -> EffectSource<'static> {
    EffectSource::effect(card.number, BoxIdx::Effect(0)).on_instance(iid)
}

fn grant(sim: &mut Sim, immunity: Immunity, by: EffectSource, controller: Pid) {
    sim.apply_sequence(
        vec![crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity,
            duration: crate::DurationData::Permanent,
        }],
        Some(by),
        controller,
        0,
    )
    .unwrap();
}

#[test]
fn either_player_is_barred_but_self_and_other_categories_are_not() {
    for (category, blocked, passing) in [
        (CardType::Digimon, &OTHER, &OPTION),
        (CardType::Option, &OPTION, &TAMER),
        (CardType::Tamer, &TAMER, &OTHER),
    ] {
        let (mut game, reg) = fixture();
        let mut sim = Sim::new(&mut game, &reg, &[]);
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(category),
            source(&HOST, Some(1)),
            0,
        );
        for controller in [0, 1] {
            sim.apply_sequence(
                vec![crate::OpData::Suspend { iid: 1 }],
                Some(source(blocked, None)),
                controller,
                0,
            )
            .unwrap();
            assert!(!sim.game.players[0].battle[0].suspended);
            sim.apply_sequence(
                vec![crate::OpData::ModifyDp {
                    iid: 1,
                    delta: -1000,
                    duration: crate::DurationData::Permanent,
                }],
                Some(source(blocked, None)),
                controller,
                0,
            )
            .unwrap();
            assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 9000);
        }
        sim.apply_sequence(
            vec![crate::OpData::Suspend { iid: 1 }],
            Some(source(passing, None)),
            0,
            0,
        )
        .unwrap();
        assert!(sim.game.players[0].battle[0].suspended);
    }
    let (mut game, reg) = fixture();
    let mut sim = Sim::new(&mut game, &reg, &[]);
    grant(
        &mut sim,
        Immunity::OtherEffectsOfType(CardType::Digimon),
        source(&HOST, Some(1)),
        0,
    );
    sim.apply_sequence(
        vec![crate::OpData::Suspend { iid: 1 }],
        Some(source(&HOST, Some(2))),
        0,
        0,
    )
    .unwrap();
    assert!(
        !sim.game.players[0].battle[0].suspended,
        "another copy is not this Digimon"
    );
    sim.apply_sequence(
        vec![crate::OpData::Suspend { iid: 1 }],
        Some(source(&HOST, Some(1))),
        0,
        0,
    )
    .unwrap();
    assert!(sim.game.players[0].battle[0].suspended);
}

#[test]
fn friendly_protection_sleeps_and_recovers_without_being_reapplied() {
    for grant_first in [true, false] {
        let (mut game, reg) = fixture();
        let mut sim = Sim::new(&mut game, &reg, &[]);
        if grant_first {
            grant(
                &mut sim,
                Immunity::ReturnByOpponentEffects,
                source(&OTHER, Some(3)),
                0,
            );
        }
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(CardType::Digimon),
            source(&HOST, Some(1)),
            0,
        );
        if !grant_first {
            grant(
                &mut sim,
                Immunity::ReturnByOpponentEffects,
                source(&OTHER, Some(3)),
                0,
            );
        }
        assert!(
            !crate::collect_modifiers(&*sim.game, &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects))
        );
        sim.game.players[0].battle[0]
            .buffs
            .retain(|b| !matches!(b.kind, BuffKind::Immune(Immunity::OtherEffectsOfType(_))));
        assert!(
            crate::collect_modifiers(&*sim.game, &reg, 1)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects))
        );
        sim.apply_sequence(
            vec![crate::OpData::ReturnToHand { iid: 1 }],
            Some(source(&OPTION, None)),
            1,
            0,
        )
        .unwrap();
        assert!(sim.find_instance(1).is_some());
    }
}

#[test]
fn timed_aura_protection_sleeps_per_recipient_and_recovers() {
    let (mut game, reg) = fixture();
    let mut sim = Sim::new(&mut game, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: 0,
            dp: 0,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: Some(Immunity::DigivolutionTrashByEffects),
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: crate::DurationData::Permanent,
        }],
        Some(source(&OTHER, Some(3))),
        0,
        0,
    )
    .unwrap();
    let protected = |game: &Game, iid| {
        crate::collect_modifiers(game, &reg, iid)
            .contains(&Modifier::Immune(Immunity::DigivolutionTrashByEffects))
    };
    assert!(protected(sim.game, 1));
    assert!(protected(sim.game, 2));
    grant(
        &mut sim,
        Immunity::OtherEffectsOfType(CardType::Digimon),
        source(&HOST, Some(1)),
        0,
    );
    assert!(!protected(sim.game, 1));
    assert!(protected(sim.game, 2));
    sim.game.players[0].battle[0]
        .buffs
        .retain(|b| !matches!(b.kind, BuffKind::Immune(Immunity::OtherEffectsOfType(_))));
    assert!(protected(sim.game, 1));
    assert!(protected(sim.game, 2));
    assert_eq!(sim.game.timed_auras().len(), 1);
}

#[test]
fn dormant_source_protection_cannot_suppress_a_different_categories_modifier() {
    let (mut game, reg) = fixture();
    let mut sim = Sim::new(&mut game, &reg, &[]);
    grant(
        &mut sim,
        Immunity::OpponentOptionEffects,
        source(&OTHER, Some(3)),
        0,
    );
    sim.apply_sequence(
        vec![crate::OpData::ModifyDp {
            iid: 1,
            delta: -1000,
            duration: crate::DurationData::Permanent,
        }],
        Some(source(&OPTION, None)),
        1,
        0,
    )
    .unwrap();
    assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 9000);
    grant(
        &mut sim,
        Immunity::OtherEffectsOfType(CardType::Digimon),
        source(&HOST, Some(1)),
        0,
    );
    assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 8000);
}

#[test]
fn dormant_dp_protection_does_not_keep_a_reduction_inactive() {
    let (mut game, reg) = fixture();
    let mut sim = Sim::new(&mut game, &reg, &[]);
    grant(
        &mut sim,
        Immunity::DpReductionByOpponentEffects,
        source(&OTHER, Some(3)),
        0,
    );
    sim.apply_sequence(
        vec![crate::OpData::ModifyDp {
            iid: 1,
            delta: -1000,
            duration: crate::DurationData::Permanent,
        }],
        Some(source(&OPTION, None)),
        1,
        0,
    )
    .unwrap();
    assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 9000);
    grant(
        &mut sim,
        Immunity::OtherEffectsOfType(CardType::Digimon),
        source(&HOST, Some(1)),
        0,
    );
    assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 8000);
}

#[test]
fn source_identity_survives_serialization_and_source_departure() {
    let (mut game, reg) = fixture();
    {
        let mut sim = Sim::new(&mut game, &reg, &[]);
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(CardType::Digimon),
            source(&HOST, Some(1)),
            0,
        );
        sim.apply_sequence(
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta: 2000,
                duration: crate::DurationData::Permanent,
            }],
            Some(source(&HOST, Some(1))),
            0,
            0,
        )
        .unwrap();
        sim.apply_sequence(
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta: 1000,
                duration: crate::DurationData::Permanent,
            }],
            Some(source(&HOST, Some(2))),
            0,
            0,
        )
        .unwrap();
        assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 11000);
    }
    game.players[0].battle.retain(|i| i.iid != 2);
    let game: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
    assert_eq!(crate::effective_dp(&game, &reg, 1), 11000);
}

#[test]
fn stacked_returns_block_opponents_only_and_never_whole_digimon_returns() {
    for whole in [false, true] {
        for controller in [0, 1] {
            let (mut game, reg) = fixture();
            let mut sim = Sim::new(&mut game, &reg, &[]);
            grant(
                &mut sim,
                Immunity::StackReturnByOpponentEffects,
                source(&HOST, Some(1)),
                0,
            );
            let op = if whole {
                crate::OpData::ReturnToHand { iid: 1 }
            } else {
                crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                    host: 1,
                    cards: crate::UnderCardSetData::All,
                    order: PlacementOrder::Selected,
                }
            };
            sim.apply_sequence(vec![op], Some(source(&OPTION, None)), controller, 0)
                .unwrap();
            if whole {
                assert!(sim.find_instance(1).is_none());
            } else {
                assert_eq!(
                    sim.game.players[0].battle[0].stack.len(),
                    if controller == 1 { 2 } else { 1 }
                );
            }
        }
    }
}

static SUSPENDER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..digimon("T546-SUSPENDER")
};

#[test]
fn q2362_option_granted_body_executes_as_its_digimon_recipient() {
    let waltz = crate::cards::all_cards()
        .into_iter()
        .find(|c| c.number == "BT13-108")
        .unwrap();
    let reg = Registry::new(vec![&HOST, &OTHER, &SUSPENDER, waltz]);
    for protection in [
        Immunity::OpponentOptionEffects,
        Immunity::OpponentDigimonEffects,
    ] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle = vec![Instance::new(1, vec![HOST.number.into()])];
        g.players[1].battle = vec![
            Instance::new(4, vec![OTHER.number.into()]),
            Instance::new(5, vec![SUSPENDER.number.into()]),
        ];
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_sequence(
                vec![crate::OpData::GrantEffect {
                    targets: vec![1],
                    source: waltz.number.into(),
                    effect_idx: 1,
                    expires: crate::DurationData::Permanent,
                }],
                Some(source(waltz, None)),
                0,
                0,
            )
            .unwrap();
            sim.apply_sequence(
                vec![crate::OpData::GrantImmunity {
                    targets: vec![4],
                    immunity: protection,
                    duration: crate::DurationData::Permanent,
                }],
                Some(source(&OTHER, Some(4))),
                1,
                0,
            )
            .unwrap();
        }
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::ActivateMain { iid: 5 });
        for _ in 0..8 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = if let DecisionKind::ChoosePendingEffect { options } =
                e.decision().unwrap().kind.selection_kind()
            {
                Answer::Number(options.len() as i32)
            } else {
                crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind)
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 4),
            protection == Immunity::OpponentDigimonEffects
        );
    }
}

#[test]
fn own_inherited_box_is_self_but_another_hosts_inherited_box_is_other() {
    let (mut g, reg) = fixture();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    grant(
        &mut sim,
        Immunity::OtherEffectsOfType(CardType::Digimon),
        source(&HOST, Some(1)),
        0,
    );
    for (host, delta) in [(1, 1000), (2, 2000)] {
        sim.apply_sequence(
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta,
                duration: crate::DurationData::Permanent,
            }],
            Some(source(&UNDER, Some(host)).resolving(When::WhenAttacking, ActiveAt::Inherited)),
            0,
            0,
        )
        .unwrap();
    }
    assert_eq!(crate::effective_dp(&*sim.game, &reg, 1), 10000);
}

#[test]
fn link_removal_targets_the_link_but_under_placement_targets_the_holder() {
    for op in [
        crate::OpData::TrashLinkAt { iid: 1, index: 0 },
        crate::OpData::PlaceLinkCardUnder {
            iid: 1,
            picked: false,
        },
    ] {
        let (mut g, reg) = fixture();
        g.players[0].battle[0].links = vec![OPTION.number.into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(CardType::Digimon),
            source(&HOST, Some(1)),
            0,
        );
        let removal = matches!(op, crate::OpData::TrashLinkAt { .. });
        sim.apply_sequence(vec![op], Some(source(&OTHER, Some(3))), 0, 0)
            .unwrap();
        assert_eq!(sim.game.players[0].battle[0].links.is_empty(), removal);
        assert_eq!(sim.game.players[0].battle[0].stack.len(), 2);
    }
}

#[test]
fn bt17_077_blast_is_another_digimon_effect_but_normal_digivolution_is_a_rule() {
    let ace = crate::cards::all_cards()
        .into_iter()
        .find(|c| c.number == "BT17-077")
        .unwrap();
    let reg = Registry::new(vec![&HOST, ace]);
    for by_effect in [true, false] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle = vec![Instance::new(1, vec![HOST.number.into()])];
        g.players[0].hand = vec![ace.number.into()];
        g.players[0].deck = vec![HOST.number.into(); 4];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(CardType::Digimon),
            source(&HOST, Some(1)),
            0,
        );
        if by_effect {
            sim.apply_sequence(
                vec![crate::OpData::BlastDigivolve {
                    target: 1,
                    hand_index: 0,
                    payment: Payment::WithoutPaying,
                }],
                Some(source(ace, None)),
                0,
                0,
            )
            .unwrap();
            assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
            assert_eq!(sim.game.players[0].hand.len(), 1);
        } else {
            assert!(
                legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    })
            );
        }
    }
}

#[test]
fn batch_under_play_and_security_placement_respect_the_original_host() {
    for security in [false, true] {
        let (mut g, reg) = fixture();
        let mut sim = Sim::new(&mut g, &reg, &[]);
        grant(
            &mut sim,
            Immunity::OtherEffectsOfType(CardType::Option),
            source(&HOST, Some(1)),
            0,
        );
        let op = if security {
            crate::OpData::Simultaneous(crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                host: 1,
                cards: vec![SelectedUnderCard::at(sim.game, 1, 0)],
                bottom: false,
                order: PlacementOrder::Selected,
            })
        } else {
            crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![crate::PlaySourceData::Under {
                    card: SelectedUnderCard::at(sim.game, 1, 0),
                }],
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            })
        };
        sim.apply_sequence(vec![op], Some(source(&OPTION, None)), 0, 0)
            .unwrap();
        assert_eq!(sim.game.players[0].battle[0].stack.len(), 2);
        assert_eq!(sim.game.players[0].battle.len(), 3);
        assert!(sim.game.players[0].security.is_empty());
    }
}

#[test]
fn batch_link_checks_recipient_and_original_under_host_independently() {
    static LINK: CardDef = CardDef {
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 1,
            name_exact: None,
            in_text: None,
        }),
        ..digimon("T546-LINK")
    };
    for (protected, blocked) in [(1, true), (2, true), (3, false)] {
        let reg = Registry::new(vec![&HOST, &LINK, &OPTION]);
        let mut g = Game::new();
        g.next_iid = 100;
        g.players[0].battle = vec![
            Instance::new(1, vec![LINK.number.into(), HOST.number.into()]),
            Instance::new(2, vec![HOST.number.into()]),
            Instance::new(3, vec![HOST.number.into()]),
        ];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GrantImmunity {
                targets: vec![protected],
                immunity: Immunity::OtherEffectsOfType(CardType::Option),
                duration: crate::DurationData::Permanent,
            }],
            Some(source(&HOST, Some(protected))),
            0,
            0,
        )
        .unwrap();
        let card = SelectedUnderCard::at(sim.game, 1, 0);
        sim.apply_sequence(
            vec![crate::OpData::Simultaneous(
                crate::SimultaneousData::LinkWithoutPaying {
                    placements: vec![crate::LinkPlacementData::Digivolution { host: 2, card }],
                },
            )],
            Some(source(&OPTION, None)),
            0,
            0,
        )
        .unwrap();
        assert_eq!(
            sim.game.players[0].battle[0].stack.len(),
            if blocked { 2 } else { 1 }
        );
        assert_eq!(
            sim.game.players[0].battle[1].links.len(),
            usize::from(!blocked)
        );
    }
}
