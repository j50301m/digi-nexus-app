use super::*;

const PLAIN: CardDef = CardDef {
    number: "HOST-PLAIN",
    card_type: CardType::Digimon,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    ..CardDef::EMPTY
};
const ROCK: CardDef = CardDef {
    number: "HOST-ROCK",
    traits: &[crate::TypeTrait::ROCK],
    ..PLAIN
};
static MINERAL_RULE: CardDef = CardDef {
    number: "HOST-MINERAL-RULE",
    rule_traits: &["鉱物型"],
    ..PLAIN
};
static BAGRA: CardDef = CardDef {
    number: "HOST-BAGRA",
    traits: &[crate::TypeTrait::BAGRA_ARMY],
    ..PLAIN
};
static GRANT: CardDef = CardDef {
    number: "HOST-GRANT",
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddTrait("鉱物型")]),
    }],
    ..PLAIN
};
static FRAGMENT: CardDef = CardDef {
    number: "HOST-FRAGMENT",
    properties: &[Property::Fragment { count: 1 }],
    ..ROCK
};
fn registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([&PLAIN, &ROCK, &MINERAL_RULE, &BAGRA, &GRANT, &FRAGMENT]);
    Registry::new(cards)
}
fn field(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
}
fn trash_top(iid: Iid) -> Op {
    crate::OpData::TrashTopDigivolution { iid, count: 9 }
}

#[test]
fn all_qualified_self_triggers_use_original_host_not_trashed_card_or_actor() {
    let registry = registry();
    for number in [
        "EX8-005", "EX8-047", "EX8-048", "EX8-051", "EX10-025", "EX10-028", "EX10-032", "EX10-039",
        "EX10-044", "EX10-045", "EX11-038", "BT21-055",
    ] {
        let bagra = ["EX10-039", "EX10-044", "EX10-045"].contains(&number);
        for host in [&PLAIN, &ROCK, &MINERAL_RULE, &BAGRA] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(field(1, &[number, host.number]));
            // The actor deliberately has the opposite qualifier to the victim.
            let actor = if host.number == PLAIN.number {
                &ROCK
            } else {
                &PLAIN
            };
            game.players[1].battle.push(field(2, &[actor.number]));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.apply_sequence(
                vec![trash_top(1)],
                Some(EffectSource::effect(actor.number, BoxIdx::Effect(0)).on_instance(Some(2))),
                1,
                0,
            )
            .unwrap();
            assert_eq!(sim.game.players[0].trash.len(), 1);
            let expected = if bagra {
                host.number == BAGRA.number
            } else {
                [ROCK.number, MINERAL_RULE.number].contains(&host.number)
            };
            assert_eq!(
                sim.game
                    .pending
                    .iter()
                    .filter(|p| p.source == number)
                    .count(),
                usize::from(expected),
                "{number} under {}",
                host.number
            );
        }
    }
}

#[test]
fn simultaneous_hosts_freeze_effective_traits_before_any_source_is_removed() {
    let registry = registry();
    for targets in [vec![1, 2], vec![2, 1]] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[GRANT.number, PLAIN.number]),
            field(2, &["EX8-005", PLAIN.number]),
            field(3, &["EX10-063"]),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(
            crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Top {
                targets,
                count: 1,
            })
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
        assert!(
            !FieldCard::at(sim.game, &registry, 2)
                .unwrap()
                .has_trait("鉱物型")
        );
        let pending = sim
            .game
            .pending
            .iter()
            .find(|p| p.source == "EX8-005")
            .unwrap();
        let crate::LiveEvent::ThisDigivolutionCardTrashed { source_host, .. } = &pending.event
        else {
            panic!("wrong event")
        };
        assert!(source_host.has_trait("鉱物型"));
        let close = sim
            .game
            .pending
            .iter()
            .find(|p| p.source == "EX10-063")
            .unwrap();
        let crate::LiveEvent::DigivolutionCardTrashed { hosts } = &close.event else {
            panic!("wrong event")
        };
        assert_eq!(hosts.len(), 2);
        assert!(hosts.iter().all(|(_, facts)| facts.has_trait("鉱物型")));
        let event = pending.event.clone();
        sim.game.players[0].battle.clear();
        let restored: Game =
            serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
        assert_eq!(
            restored
                .pending
                .iter()
                .find(|p| p.source == "EX8-005")
                .unwrap()
                .event,
            event
        );
    }
}

#[test]
fn all_explicit_trash_paths_preserve_original_host_and_empty_attempts_do_not_fire() {
    let registry = registry();
    let ops = [
        crate::OpData::TrashBottomDigivolution {
            iid: 1,
            count: Declared::Fixed(1),
        },
        crate::OpData::TrashTopDigivolution { iid: 1, count: 1 },
        crate::OpData::TrashDigivolutionAt {
            iid: 1,
            stack_indices: vec![0]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                .collect(),
            count: None,
        },
        crate::OpData::TrashChosenDigivolution {
            iid: 1,
            count: Declared::Fixed(1),
            digiburst: false,
            selected: Some(vec![crate::SelectedUnderCardData::test_selected(1, 0)]),
        },
        crate::OpData::TrashChosenDigivolution {
            iid: 1,
            count: Declared::Fixed(1),
            digiburst: true,
            selected: Some(vec![crate::SelectedUnderCardData::test_selected(1, 0)]),
        },
    ];
    for op in ops {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(field(1, &["EX8-005", ROCK.number]));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(vec![op.clone()], None, 0, 0).unwrap();
        assert_eq!(sim.game.pending.len(), 1, "{op:?}");
        sim.game.pending.clear();
        sim.apply_sequence(vec![op], None, 0, 0).unwrap();
        assert!(sim.game.pending.is_empty());
    }
    let mut game = Game::new();
    game.players[0]
        .battle
        .push(field(1, &["EX8-005", FRAGMENT.number]));
    let answers = [Answer::Indices(vec![0])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert!(!sim.delete(1, Cause::Effect, Some(1), None, 0).unwrap());
    assert!(
        sim.game.pending.iter().any(|p| matches!(&p.event,
        crate::LiveEvent::ThisDigivolutionCardTrashed { source_host, .. } if source_host.has_trait("鉱石型")))
    );
}

#[test]
fn broadcast_qualifiers_use_the_actual_host_and_do_not_queue_unrelated_reactors() {
    let registry = registry();
    for host in [&PLAIN, &ROCK] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[PLAIN.number, host.number]),
            field(2, &["EX10-063"]),
            field(3, &["EX11-044"]),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(vec![trash_top(1)], None, 0, 0).unwrap();
        assert_eq!(
            sim.game.pending.iter().any(|p| p.source == "EX10-063"),
            host.number == ROCK.number
        );
        assert!(!sim.game.pending.iter().any(|p| p.source == "EX11-044"));
        sim.game.pending.clear();
        sim.game.players[0].battle[2]
            .stack
            .insert(0, PLAIN.number.into());
        sim.apply_sequence(vec![trash_top(3)], None, 0, 0).unwrap();
        assert!(sim.game.pending.iter().any(|p| p.source == "EX11-044"));
    }
}

#[test]
fn mixed_hosts_keep_distinct_facts_and_same_host_cards_share_one_broadcast() {
    let registry = registry();
    let mut game = Game::new();
    game.players[0].battle = vec![
        field(1, &["EX8-005", "EX11-038", ROCK.number]),
        field(2, &["EX10-063"]),
    ];
    game.players[1]
        .battle
        .push(field(3, &["EX8-005", PLAIN.number]));
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.apply_sequence(
        crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Top {
            targets: vec![1, 3, 99],
            count: 9,
        })
        .into_ops(),
        None,
        0,
        0,
    )
    .unwrap();
    assert_eq!(
        sim.game
            .pending
            .iter()
            .filter(|p| p.source == "EX8-005")
            .count(),
        1
    );
    assert_eq!(
        sim.game
            .pending
            .iter()
            .filter(|p| p.source == "EX11-038")
            .count(),
        1
    );
    let events: Vec<_> = sim
        .game
        .pending
        .iter()
        .filter(|p| p.source == "EX10-063")
        .collect();
    assert_eq!(events.len(), 1);
    let crate::LiveEvent::DigivolutionCardTrashed { hosts } = &events[0].event else {
        panic!("wrong event")
    };
    assert_eq!(hosts.len(), 2);
    assert!(
        hosts
            .iter()
            .any(|(iid, f)| *iid == 1 && f.owner == 0 && f.has_trait("鉱石型"))
    );
    assert!(
        hosts
            .iter()
            .any(|(iid, f)| *iid == 3 && f.owner == 1 && !f.has_trait("鉱石型"))
    );
}

#[test]
fn facedown_trash_preserves_host_but_tamer_storage_does_not_emit_digivolution_events() {
    let registry = registry();
    for (top, expected) in [(ROCK.number, 1), ("EX10-063", 0)] {
        let mut game = Game::new();
        game.players[0].battle.push(field(1, &["EX8-005", top]));
        game.players[0].battle[0].stack[0].face_down = true;
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if expected == 1 {
            sim.apply_sequence(
                vec![crate::OpData::TrashBottomFacedownDigivolution { iid: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
        } else {
            sim.op_trash_digivolution_at(1, &[0], None, 0).unwrap();
        }
        assert_eq!(sim.game.players[0].trash.len(), 1);
        assert_eq!(sim.game.pending.len(), expected);
    }
}
