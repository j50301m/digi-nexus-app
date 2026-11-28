//! Source/turn regressions: the Astral Snatcher case uses real cards and Engine actions.
//! The egg matrix and operation-source matrix are explicit mechanism controls, not proof
//! that every source/controller combination has a reachable printed-card play sequence.
use super::*;

fn game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 10;
    game.next_iid = 10;
    for player in &mut game.players {
        player.deck = vec!["ST1-03".into(); 8];
        player.security = vec![SecCard::down("ST1-03".into()); 3];
    }
    game
}

#[test]
fn real_alphamon_does_not_trigger_from_own_security_on_opponents_turn() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut game = game();
    game.turn = 1;
    game.memory = 0;
    game.players[0].battle = vec![Instance::new(1, vec!["BT9-066".into()])];
    game.players[0].trash = vec!["BT10-076".into()];
    game.players[0].security = vec![SecCard::down("BT11-109".into())];
    // A level 4 attacker with an evolution card makes the erroneous De-Digivolve
    // observable, rather than relying on a target that could not lose its top.
    game.players[1].battle = vec![Instance::new(2, vec!["ST1-03".into(), "ST1-06".into()])];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseGrouped { locations, .. } =
        engine.decision().unwrap().kind.selection_kind()
    else {
        panic!("Astral Snatcher must offer its trash card and destination together");
    };
    let host = locations
        .iter()
        .position(|location| location.as_ref().is_some_and(|location| location.iid == 1))
        .unwrap();
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0, host])),
        StepResult::Idle,
        "Alphamon's Your Turn effect must not offer a De-Digivolve target"
    );
    let host = engine.game().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .unwrap();
    assert_eq!(host.stack().len(), 2, "the placement really occurred");
    assert_eq!(host.stack()[0].as_str(), "BT10-076");
    let attacker = engine.game().players[1]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .unwrap();
    assert_eq!(attacker.stack_top().map(String::as_str), Some("ST1-06"));
}

#[test]
fn synthetic_egg_receipts_separate_turn_from_effect_controller() {
    let registry = Registry::new(crate::cards::all_cards());
    for number in ["BT17-003", "BT17-006"] {
        for turn in [0, 1] {
            for by in [0, 1] {
                for (host, tamer) in [(1, true), (2, true), (1, false)] {
                    let mut game = game();
                    game.turn = turn;
                    game.players[0].battle =
                        vec![Instance::new(1, vec![number.into(), "BT14-071".into()])];
                    game.players[0].trash = vec!["BT14-074".into()];
                    let event = crate::LiveEvent::UnderPlaced {
                        host,
                        by,
                        tamer,
                        placed: vec!["BT14-087".into()],
                        face_down: 0,
                        self_cycle: false,
                        origin: crate::UnderPlacementOriginData::default(),
                    };
                    let ctx = Ctx::new(
                        &game,
                        &registry,
                        Some(1),
                        Some(number.into()),
                        0,
                        event,
                        When::WhenUnderPlaced,
                        None,
                        None,
                        None,
                        &[],
                        0,
                    )
                    .test_activation();
                    let effect = &crate::cards::card(number).unwrap().effects[0];
                    let verdict = ProbeVerdict::from_run(effect.test_run(&ctx));
                    let expected = if turn == 0 && host == 1 && tamer {
                        ProbeVerdict::Live
                    } else {
                        ProbeVerdict::Dead
                    };
                    assert_eq!(
                        verdict, expected,
                        "{number}: turn={turn}, effect controller={by}, host={host}, tamer={tamer}"
                    );
                }
            }
        }
    }
}

fn under_origin(game: &Game, observer: &str) -> UnderPlacementOrigin {
    game.pending
        .iter()
        .find_map(|pending| {
            if pending.source != observer {
                return None;
            }
            match &pending.event {
                crate::LiveEvent::UnderPlaced { origin, .. } => Some(origin.clone()),
                _ => None,
            }
        })
        .expect("the real observer must retain the placement receipt in its pending effect")
}

#[test]
fn synthetic_placement_operations_preserve_shared_source_classification() {
    let registry = Registry::new(crate::cards::all_cards());
    let sources = [
        (
            EffectSource::effect("BT17-006", BoxIdx::Effect(0)).on_instance(Some(2)),
            EffectType::Digimon,
        ),
        (
            EffectSource::option_side("ST23-09", BoxIdx::DualOption(0)),
            EffectType::Option,
        ),
        (
            EffectSource::granted("BT1-104", Some(0), BoxIdx::Effect(1)).acting_as(Some(2), None),
            EffectType::Option,
        ),
    ];
    for (source, expected) in sources {
        let mut game = game();
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT17-003".into(), "ST1-03".into()]),
            Instance::new(2, vec!["BT17-006".into(), "ST1-03".into()]),
        ];
        game.players[0].hand = vec!["BT14-087".into()];
        Sim::new(&mut game, &registry, &[])
            .apply_sequence(
                vec![crate::OpData::PlaceHandCardUnderAsDigivolution {
                    host: 1,
                    hand_index: 0,
                    bottom: true,
                }],
                Some(source),
                0,
                0,
            )
            .unwrap();
        let origin = under_origin(&game, "BT17-003");
        assert_eq!(
            origin.effect.as_ref().unwrap().source_types,
            Some(EffectTypeSet::of(expected))
        );
        assert_eq!(origin.effect.as_ref().unwrap().controller, 0);
        assert!(
            origin.field_tops.is_empty(),
            "a hand card is not a moved field top"
        );
        let saved = serde_json::to_string(&game).unwrap();
        let restored: Game = serde_json::from_str(&saved).unwrap();
        assert_eq!(under_origin(&restored, "BT17-003"), origin);
    }
}

#[test]
fn self_placement_receipt_survives_source_departure_and_pending_restore() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut game = game();
    game.players[0].battle = vec![
        Instance::new(1, vec!["BT17-056".into()]),
        Instance::new(2, vec!["ST13-02".into()]),
    ];
    game.players[0].hand = vec!["BT17-058".into()];
    Sim::new(&mut game, &registry, &[])
        .apply_sequence(
            vec![crate::OpData::PlaceUnderAsDigivolution { source: 2, host: 1 }],
            Some(EffectSource::effect("ST13-02", BoxIdx::Effect(0)).on_instance(Some(2))),
            0,
            0,
        )
        .unwrap();
    assert!(
        !game.players[0]
            .battle
            .iter()
            .any(|instance| instance.iid == 2)
    );
    let origin = under_origin(&game, "BT17-056");
    assert!(origin.by_digimon_effect(0));
    assert!(!origin.by_digimon_effect(1));
    assert_eq!(origin.field_tops.len(), 1);
    assert!(origin.moved_digimon_top_owned_by(0));
    let effect = origin.effect.as_ref().unwrap();
    assert_eq!(effect.source, "ST13-02");
    assert_eq!(effect.actor, Some(2));
    assert!(effect.actor_facts.as_ref().unwrap().is_digimon);
    let saved = serde_json::to_string(&game).unwrap();
    let restored: Game = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        under_origin(&restored, "BT17-056"),
        origin,
        "restoring pending effects must not reclassify the now-absent source"
    );
}
