//! Link recipient identity and field-wide rule processing. Synthetic cards isolate the rules.
use crate::*;

static LINK: CardDef = CardDef {
    number: "LINK-RULE-LINK",
    card_type: CardType::Option,
    link: Some(LinkReq::EMPTY),
    link_dp: 2000,
    ..CardDef::EMPTY
};
static OTHER_LINK: CardDef = CardDef {
    number: "LINK-RULE-OTHER",
    card_type: CardType::Tamer,
    link: Some(LinkReq::EMPTY),
    ..CardDef::EMPTY
};
static LEVEL_LINK: CardDef = CardDef {
    number: "LINK-RULE-LEVEL",
    card_type: CardType::Digimon,
    link: Some(LinkReq {
        min_level: Some(4),
        ..LinkReq::EMPTY
    }),
    ..CardDef::EMPTY
};
static HOST: CardDef = CardDef {
    number: "LINK-RULE-HOST",
    card_type: CardType::Digimon,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    ..CardDef::EMPTY
};
static EGG: CardDef = CardDef {
    number: "LINK-RULE-EGG",
    card_type: CardType::DigiEgg,
    level: CardNumber::new(2),
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    Registry::new(vec![
        &LINK,
        &OTHER_LINK,
        &LEVEL_LINK,
        &HOST,
        &EGG,
        crate::cards::card("BT12-092").unwrap(),
    ])
}

fn game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 5;
    game.next_iid = 10;
    game
}

#[test]
fn link_rule_rechecks_a_treated_tamer_when_its_treatment_ends() {
    let registry = registry();
    let mut game = game();
    game.players[0]
        .battle
        .push(Instance::new(1, vec!["BT12-092".into()]));
    let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
    assert!(!sim.reader().link_condition_ok(&LINK.number.into(), 0, 1));
    sim.apply_op(
        crate::OpData::TreatTamerAsDigimon {
            iid: 1,
            dp: 3000,
            duration: crate::DurationData::ThisTurn,
        },
        None,
        1,
        0,
    )
    .unwrap();
    assert!(sim.reader().link_condition_ok(&LINK.number.into(), 0, 1));
    sim.complete_link(0, 1, LINK.number.into(), 0).unwrap();
    sim.settle().unwrap();
    assert_eq!(sim.reader().effective_dp(1), 5000);
    sim.game.players[0].battle[0].buffs.clear();
    assert!(!sim.reader().link_condition_ok(&LINK.number.into(), 0, 1));
    sim.settle().unwrap();
    assert!(sim.game.players[0].battle[0].links.is_empty());
    assert_eq!(sim.game.players[0].battle[0].iid, 1);
    assert_eq!(sim.game.players[0].trash, vec![LINK.number.to_string()]);
    let events = sim.take_events();
    assert_eq!(
        events
            .iter()
            .filter(
                |e| matches!(e, ClientEvent::StackTrashed { card, cards, .. }
        if card.iid == Some(1) && cards == &vec![LINK.number.to_string()])
            )
            .count(),
        1
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, ClientEvent::Deleted { .. }))
    );
    sim.settle().unwrap();
    assert!(sim.take_events().is_empty());
}

#[test]
fn link_rule_trashes_links_when_de_digivolution_exposes_a_tamer() {
    let registry = registry();
    let mut game = game();
    let mut host = Instance::new(1, vec!["BT12-092".into(), HOST.number.into()]);
    host.links.push(LINK.number.into());
    game.players[0].battle.push(host);
    let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
    sim.apply_op(crate::OpData::DeDigivolve { iid: 1, max: 1 }, None, 1, 0)
        .unwrap();
    sim.settle().unwrap();
    assert_eq!(
        sim.game.players[0].battle[0].stack(),
        vec!["BT12-092".to_string()]
    );
    assert!(sim.game.players[0].battle[0].links.is_empty());
    assert!(
        sim.game.players[0]
            .trash
            .iter()
            .any(|c| c.number() == LINK.number)
    );
}

#[test]
fn link_rule_keeps_a_dp_less_breeding_digimon_and_rechecks_its_conditions() {
    let registry = registry();
    let mut game = game();
    let mut host = Instance::new(1, vec![EGG.number.into()]);
    host.links = vec![LEVEL_LINK.number.into(), LINK.number.into()];
    game.players[0].breeding.push(host);
    let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
    // Q6480: no printed DP does not prevent an effect Link in breeding.
    assert!(sim.reader().link_condition_ok(&LINK.number.into(), 0, 1));
    sim.settle().unwrap();
    assert_eq!(
        sim.game.players[0].breeding[0].links,
        vec![LINK.number.to_string()]
    );
    assert_eq!(
        sim.game.players[0].trash,
        vec![LEVEL_LINK.number.to_string()]
    );
    assert!(!sim.reader().has_dp(1));
    assert!(sim.game.pending.is_empty());
    assert!(sim.take_events().iter().any(
        |e| matches!(e, ClientEvent::StackTrashed { card, cards, .. }
        if card.iid == Some(1) && card.card.as_deref() == Some(EGG.number)
            && cards == &vec![LEVEL_LINK.number.to_string()])
    ));
}

#[test]
fn link_rule_breeding_excess_choice_survives_save_and_restore() {
    let registry = registry();
    let mut game = game();
    let mut host = Instance::new(1, vec![HOST.number.into()]);
    host.links = vec![
        LEVEL_LINK.number.into(),
        LINK.number.into(),
        OTHER_LINK.number.into(),
    ];
    game.players[1].breeding.push(host);
    let mut invalid = Instance::new(2, vec!["BT12-092".into()]);
    invalid.links.push(LINK.number.into());
    game.players[0].battle.push(invalid);
    let mut engine = Engine::new(game, &registry);
    assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
    let decision = engine.decision().unwrap();
    assert_eq!(decision.chooser, 1);
    let DecisionKind::ChooseCards {
        options, min, max, ..
    } = decision.kind.selection_kind()
    else {
        panic!("expected the excess Link selection");
    };
    assert_eq!(
        options,
        &[LEVEL_LINK.number, LINK.number, OTHER_LINK.number]
    );
    assert_eq!((*min, *max), (2, 2));
    assert_eq!(engine.committed().players[1].breeding[0].links.len(), 3);
    assert!(engine.committed().players[0].trash.is_empty());
    assert_eq!(engine.committed().players[0].battle[0].links.len(), 1);
    let saved = serde_json::to_string(&engine.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
    assert_eq!(
        restored.answer_choice(Answer::Indices(vec![0, 2])),
        StepResult::Idle
    );
    assert_eq!(
        restored.committed().players[1].breeding[0].links,
        vec![LINK.number.to_string()]
    );
    assert_eq!(restored.committed().players[1].trash.len(), 2);
    assert_eq!(
        restored.committed().players[0].trash,
        vec![LINK.number.to_string()]
    );
    assert!(restored.committed().players[0].battle[0].links.is_empty());
    assert_eq!(
        restored
            .events()
            .iter()
            .filter(|e| matches!(e, ClientEvent::StackTrashed { .. }))
            .count(),
        2
    );
}

#[test]
fn link_rule_removes_links_from_non_digimon_effect_placed_field_cards() {
    let registry = registry();
    for breeding in [false, true] {
        for recipient in [OTHER_LINK.number, LINK.number] {
            let mut game = game();
            let mut host = Instance::new(1, vec![recipient.into()]).with_effect_placement();
            host.links.push(LEVEL_LINK.number.into());
            let area = if breeding {
                &mut game.players[0].breeding
            } else {
                &mut game.players[0].battle
            };
            area.push(host);
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            // The effect placement exempts the host, not its invalid Link (§17-1-3-2).
            sim.settle().unwrap();
            let host = crate::state::field_instance(sim.game, 1).unwrap();
            assert!(host.links.is_empty());
            assert_eq!(host.stack(), vec![recipient.to_string()]);
            assert_eq!(
                sim.game.players[0].trash,
                vec![LEVEL_LINK.number.to_string()]
            );
        }
    }
}

#[test]
fn link_rule_capacity_reads_only_active_keyword_copies() {
    let registry = Registry::new(vec![
        &HOST,
        &LINK,
        &OTHER_LINK,
        crate::cards::card("BT21-101").unwrap(),
        crate::cards::card("BT25-103").unwrap(),
    ]);
    for (breeding, stack, expected) in [
        (false, vec!["BT21-101"], 2),
        (true, vec!["BT21-101"], 1),
        (false, vec!["BT21-101", "BT25-103"], 1),
        (true, vec!["BT21-101", "BT25-103"], 1),
    ] {
        let mut game = game();
        let mut host = Instance::new(1, stack.into_iter().map(Into::into).collect());
        host.links = vec![LINK.number.into(), OTHER_LINK.number.into()];
        let area = if breeding {
            &mut game.players[0].breeding
        } else {
            &mut game.players[0].battle
        };
        area.push(host);
        let sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        assert_eq!(sim.reader().link_limit(1), expected, "breeding={breeding}");
    }
}

#[test]
fn link_rule_new_link_replaces_only_existing_links_before_linking() {
    let registry = registry();
    for breeding in [false, true] {
        let mut game = game();
        let mut host = Instance::new(1, vec![HOST.number.into()]);
        host.links.push(LINK.number.into());
        let area = if breeding {
            &mut game.players[0].breeding
        } else {
            &mut game.players[0].battle
        };
        area.push(host);
        let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        sim.complete_link(0, 1, OTHER_LINK.number.into(), 0)
            .unwrap();
        assert_eq!(
            crate::state::field_instance(sim.game, 1).unwrap().links,
            vec![OTHER_LINK.number.to_string()]
        );
        assert_eq!(sim.game.players[0].trash, vec![LINK.number.to_string()]);
        let events = sim.take_events();
        let discarded = events
            .iter()
            .position(|e| matches!(e, ClientEvent::StackTrashed { .. }))
            .unwrap();
        let linked = events
            .iter()
            .position(|e| matches!(e, ClientEvent::LinkAdded { .. }))
            .unwrap();
        assert!(discarded < linked);
    }
}

#[test]
fn link_rule_simultaneous_replacement_trashes_the_incoming_count_not_just_excess() {
    static THREE: CardDef = CardDef {
        number: "LINK-RULE-HOST",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        properties: &[Property::LinkPlus(2)],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&THREE, &LINK, &OTHER_LINK, &LEVEL_LINK]);
    let mut game = game();
    let mut host = Instance::new(1, vec![HOST.number.into()]);
    host.links = vec![LINK.number.into(), LEVEL_LINK.number.into()];
    game.players[0].battle.push(host);
    game.players[0].hand = vec![OTHER_LINK.number.into(), OTHER_LINK.number.into()];
    let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
    sim.link_cards_together(
        vec![
            crate::LinkPlacementData::Hand { host: 1, index: 0 },
            crate::LinkPlacementData::Hand { host: 1, index: 1 },
        ],
        None,
        0,
        0,
    )
    .unwrap();
    assert_eq!(
        sim.game.players[0].battle[0].links,
        vec![OTHER_LINK.number.to_string(); 2]
    );
    assert_eq!(sim.game.players[0].trash.len(), 2);
}

#[test]
fn link_rule_replacement_choice_keeps_new_links_and_survives_save() {
    static THREE: CardDef = CardDef {
        number: "LINK-RULE-HOST",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        properties: &[Property::LinkPlus(1), Property::LinkPlus(1)],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&THREE, &LINK, &OTHER_LINK, &LEVEL_LINK]);
    let mut game = game();
    let mut host = Instance::new(1, vec![HOST.number.into()]);
    host.links = vec![
        LINK.number.into(),
        LEVEL_LINK.number.into(),
        LINK.number.into(),
    ];
    game.players[0].battle.push(host);
    game.players[0].hand.push(OTHER_LINK.number.into());
    let mut engine = Engine::new(game, &registry);
    let old_copies: Vec<_> = engine.committed().players[0].battle[0]
        .links
        .iter()
        .map(|card| card.identity)
        .collect();
    assert_eq!(
        engine.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        }),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap();
    let DecisionKind::ChooseCards {
        options, min, max, ..
    } = decision.kind.selection_kind()
    else {
        panic!("expected old Link selection");
    };
    assert_eq!(options, &[LINK.number, LEVEL_LINK.number, LINK.number]);
    assert_eq!((*min, *max), (1, 1));
    assert_eq!(engine.committed().players[0].battle[0].links.len(), 3);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
    assert_eq!(
        engine.events(),
        &[ClientEvent::CardDeclared {
            player: 0,
            card: OTHER_LINK.number.into(),
            from: CardZone::Hand,
        }]
    );
    let saved = serde_json::to_string(&engine.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
    assert_eq!(
        restored.answer_choice(Answer::Indices(vec![1])),
        StepResult::Idle
    );
    let host = &restored.committed().players[0].battle[0];
    assert_eq!(
        host.links,
        vec![
            LINK.number.to_string(),
            LINK.number.to_string(),
            OTHER_LINK.number.to_string()
        ]
    );
    assert_eq!(host.links[0].identity, old_copies[0]);
    assert_eq!(host.links[1].identity, old_copies[2]);
    assert_eq!(
        restored.committed().players[0].trash,
        vec![LEVEL_LINK.number.to_string()]
    );
    assert_eq!(
        restored
            .events()
            .iter()
            .filter(|e| matches!(e, ClientEvent::LinkAdded { .. }))
            .count(),
        1
    );
}
