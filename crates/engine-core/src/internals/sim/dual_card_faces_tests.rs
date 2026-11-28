use crate::*;

fn board(hand: &[&str]) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 10;
    game.next_iid = 100;
    game.players[0].hand = hand.iter().map(|c| (*c).into()).collect();
    for side in &mut game.players {
        side.deck = vec!["ST1-03".into(); 10];
        side.security = vec!["ST1-03".into(); 5];
    }
    game
}
fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
}
fn finish(engine: &mut Engine<'_>, mut step: StepResult) {
    for _ in 0..40 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return;
        }
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                options
                    .iter()
                    .copied()
                    .take(usize::from(*min).max(1))
                    .collect(),
            ),
            DecisionKind::ChooseCards { min, .. } => {
                Answer::Indices((0..usize::from(*min).max(1)).collect())
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseMode {
                decline: Some(n), ..
            } => Answer::Number(*n as i32),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            other => panic!("unexpected decision: {other:?}"),
        };
        step = engine.answer_choice(answer);
    }
    panic!("decision loop did not finish");
}

#[test]
fn dual_option_uses_only_its_own_colors_and_pays_its_use_cost() {
    let registry = card_registry();
    for (field, usable) in [("ST4-03", true), ("ST5-03", false)] {
        let mut game = board(&["BT25-057"]);
        game.players[0].battle.push(inst(1, &[field]));
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert_eq!(
            legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&action),
            usable
        );
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(action);
        finish(&mut engine, step);
        let game = engine.committed();
        assert_eq!(
            game.players[0].trash.iter().any(|c| c == "BT25-057"),
            usable
        );
        assert_eq!(game.memory, if usable { 6 } else { 10 });
        if usable {
            crate::persistent_test_support::assert_dp_zero_boundary(game, &registry, 1, 7000);
        }
    }
}

#[test]
fn taomon_can_use_the_monocolor_dual_face_for_free() {
    let registry = card_registry();
    let mut game = board(&["BT19-037", "BT25-057"]);
    game.players[0].battle.push(inst(1, &["ST4-03"]));
    let mut engine = Engine::new(game, &registry);
    let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
    finish(&mut engine, step);
    assert!(
        engine.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT25-057")
    );
    assert_eq!(
        engine.committed().memory,
        10 - registry.get("BT19-037").unwrap().play_cost.raw().unwrap()
    );
}

#[test]
fn reveal_option_search_accepts_dual_but_field_option_search_does_not() {
    let registry = card_registry();
    let mut game = board(&["BT3-084"]);
    game.players[0].deck = vec!["ST1-03".into(), "BT25-057".into(), "ST1-03".into()];
    game.players[0].battle.push(inst(1, &["BT25-057"]));
    let mut engine = Engine::new(game, &registry);
    let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
    finish(&mut engine, step);
    assert!(
        engine.committed().players[0]
            .hand
            .iter()
            .any(|c| c == "BT25-057")
    );
    let top = FieldCard::in_battle(engine.committed(), &registry, 1).unwrap();
    assert!(top.is_digimon());
    assert!(!top.is_option());
    assert!(!top.is_option_card());
    let filter = CardFilter::any()
        .card_type(CardType::Option)
        .color(Color::Green)
        .matches_name(const { &crate::NameRef::test_exact("ファイナルジャッジメント") });
    assert!(filter.matches(registry.read_registry().get("BT25-057")));
    assert!(
        !CardFilter::any()
            .card_type(CardType::Option)
            .color(Color::Black)
            .matches(registry.read_registry().get("BT25-057"))
    );
}

#[test]
fn dna_requires_pulsemon_text_in_both_material_orders() {
    let registry = card_registry();
    for yellow in ["BT17-040", "ST3-11"] {
        for sources in [[1, 2], [2, 1]] {
            let accepted = yellow == "BT17-040";
            let mut game = board(&["BT20-081"]);
            game.players[0].battle = vec![inst(1, &["BT14-081"]), inst(2, &[yellow])];
            let mut engine = Engine::new(game, &registry);
            let step = engine.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources,
            });
            finish(&mut engine, step);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT20-081")),
                accepted,
                "{yellow}, {sources:?}"
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                if accepted { 1 } else { 2 }
            );
        }
    }
}

#[test]
fn skullgreymon_is_an_assembly_level_four_material_only_for_kimeramon() {
    let registry = card_registry();
    for material in ["EX9-062", "EX9-011"] {
        let mut game = board(&["EX9-074"]);
        game.players[0].trash = [
            material, "EX9-009", "EX9-017", "EX9-026", "EX9-037", "EX9-039", "EX9-049",
        ]
        .iter()
        .map(|c| (*c).into())
        .collect();
        let action = Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: (0..7).collect(),
        };
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(action);
        finish(&mut engine, step);
        let accepted = material == "EX9-062";
        assert_eq!(
            engine.committed().players[0].battle.len(),
            usize::from(accepted)
        );
        if accepted {
            assert_eq!(engine.committed().players[0].battle[0].stack().len(), 8);
            assert_eq!(
                engine.committed().memory,
                10 - (registry.get("EX9-074").unwrap().play_cost.raw().unwrap() - 7)
            );
        }
    }
    let skull = registry.get("EX9-062").unwrap();
    let AssemblyMaterials::Slots(slots) = &registry
        .get("EX9-074")
        .unwrap()
        .assembly
        .as_ref()
        .unwrap()
        .materials
    else {
        panic!("fixed printed slots")
    };
    let slot = &slots[0];
    assert!(!slot.matches(skull, registry.get("EX9-073").unwrap()));
    assert!(!skull.is_level(4));
    assert!(skull.is_level(5));
}

#[test]
fn magnamon_rule_adds_free_without_replacing_vaccine() {
    let registry = card_registry();
    let mut game = board(&["ST9-02"]);
    game.players[0].deck = vec!["ST1-03".into(), "BT16-102".into(), "ST1-03".into()];
    let mut engine = Engine::new(game, &registry);
    let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
    finish(&mut engine, step);
    assert!(
        engine.committed().players[0]
            .hand
            .iter()
            .any(|c| c == "BT16-102")
    );
    assert!(
        crate::TraitRef::test_exact("ワクチン種")
            .matches(&LiveCard::loose(registry.get("BT16-102").unwrap()))
    );
}

#[test]
fn soundbirdmon_can_pay_with_a_dual_option_from_hand() {
    let registry = card_registry();
    let mut game = board(&["ST24-07"]);
    game.memory = 3;
    game.players[0].battle.push(inst(1, &["BT4-078"]));
    let mut engine = Engine::new(game, &registry);
    let step = engine.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    finish(&mut engine, step);
    assert!(
        engine.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "ST24-07")
    );
    assert_eq!(engine.committed().memory, 4);
}

#[test]
fn dual_faces_match_the_official_japanese_snapshot() {
    let registry = card_registry();
    let faces: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/dual-card-faces.json")).unwrap();
    for (number, face) in faces.as_object().unwrap() {
        let def = registry.get(number).unwrap();
        let dual = def.dual.as_ref().unwrap();
        assert_eq!(dual.name, face["name"].as_str().unwrap(), "{number}");
        assert_eq!(
            dual.use_cost,
            face["use_cost"].as_i64().unwrap() as i32,
            "{number}"
        );
        let actual: Vec<_> = dual
            .colors
            .iter()
            .map(|c| format!("{c:?}").to_lowercase())
            .collect();
        let expected: Vec<_> = face["colors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c.as_str().unwrap())
            .collect();
        assert_eq!(actual, expected, "{number}");
    }
}
