//! Keyword deletion costs attribute the actual deletion to the keyword holder.

use crate::*;

fn instance(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|card| card.to_string()).collect())
}

fn board(host: &str, protect_sacrifice: bool) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 4;
    game.memory = 3;
    game.next_iid = 50;
    game.players[0]
        .battle
        .push(instance(1, &["BT16-061", host]));
    let mut sacrifice = instance(2, &["BT2-053"]);
    if protect_sacrifice {
        sacrifice.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::Deletion),
            crate::DurationData::Permanent,
        ));
    }
    game.players[0].battle.push(sacrifice);
    game.players[0].trash = vec!["BT16-051".into()];
    for player in &mut game.players {
        player.deck = vec!["BT2-053".into(); 6];
        player.security = vec![SecCard::down("BT2-053".into()); 3];
    }
    game
}

fn finish(engine: &mut Engine<'_>, mut step: StepResult) {
    for _ in 0..50 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return;
        }
        let answer = match engine
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(options.contains(&2), "the keyword asks for the sacrifice");
                Answer::Iids(vec![2])
            }
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            other => panic!("unexpected decision: {other:?}"),
        };
        step = engine.answer_choice(answer);
    }
    panic!("keyword resolution did not finish");
}

fn assert_sacrifice_result(engine: &Engine<'_>, host: &str, cause: Cause, protected: bool) {
    let deleted: Vec<_> = engine
        .events()
        .iter()
        .filter_map(|event| match event {
            ClientEvent::Deleted {
                card, cause, by, ..
            } if card.iid == Some(2) => Some((*cause, by.as_deref())),
            _ => None,
        })
        .collect();
    if protected {
        assert!(deleted.is_empty(), "a blocked cost has no deletion receipt");
    } else {
        assert_eq!(
            deleted,
            vec![(cause, Some(host))],
            "the keyword holder caused the deletion"
        );
    }
    let played = engine.committed().players[0]
        .battle
        .iter()
        .any(|card| card.stack_top().map(String::as_str) == Some("BT16-051"));
    assert_eq!(
        played, !protected,
        "BT16-061 triggers only for an actual deletion by its host"
    );
    assert_eq!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.iid == 2),
        protected
    );
}

#[test]
fn overclock_cost_credits_dorugreymons_host_only_when_paid() {
    let registry = card_registry();
    for protected in [false, true] {
        let game = board("BT24-065", protected);
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::Pass);
        finish(&mut engine, step);
        assert_sacrifice_result(&engine, "BT24-065", Cause::Overclock, protected);
        assert_eq!(
            engine.committed().players[1].security.len(),
            if protected { 3 } else { 2 }
        );
    }
}

#[test]
fn scapegoat_cost_credits_dorugreymons_host_only_when_paid() {
    let registry = card_registry();
    for protected in [false, true] {
        // Barbamon's purple Lv.5 line accepts BT16-061; its On Play box is not involved.
        let mut game = board("EX6-059", protected);
        game.turn = 1;
        game.memory = -3;
        game.players[0].battle[0].suspended = true;
        game.players[1].battle.push(instance(10, &["BT1-083"]));
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        finish(&mut engine, step);
        assert_sacrifice_result(&engine, "EX6-059", Cause::Effect, protected);
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|card| card.iid == 1),
            !protected,
            "Scapegoat prevents the battle deletion only when its cost was paid"
        );
    }
}

#[test]
fn execute_keeps_its_original_source_until_the_attack_ends() {
    static OBSERVER: CardDef = CardDef {
        number: "KEYWORD-OBSERVER",
        name: "KEYWORD-OBSERVER",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if matches!(ctx.event.single_deletion(), Some(crate::DeletionData { by: Some(by), .. })
                    if by.actor == Some(ctx.game.test_reference(1)) && by.printed_source_is("BT20-072"))
                    {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: 0,
                            n: 1,
                        }]))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let real = card_registry();
    let reg = Registry::new(vec![
        &OBSERVER,
        real.get("BT20-072").unwrap(),
        real.get("BT2-053").unwrap(),
    ]);
    let mut game = board("BT20-072", false);
    game.players[0].battle = vec![instance(1, &["BT20-072"]), instance(2, &[OBSERVER.number])];
    game.players[0].trash.clear();
    let mut engine = Engine::new(game, &reg);
    let mut step = engine.act(Action::Pass);
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let wire = serde_json::to_string(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_str(&wire).unwrap(), &reg);
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseMode { .. } => Answer::Number(1),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            other => panic!("unexpected Execute decision: {other:?}"),
        };
        step = engine.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
    assert!(engine.events().iter().any(|event| matches!(event,
        ClientEvent::Deleted { card, by: Some(source), .. }
            if card.iid == Some(1) && source == "BT20-072")));
}
