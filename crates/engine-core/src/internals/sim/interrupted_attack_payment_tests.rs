//! Original attack-payment regression, including real Option placement and both choices.
use crate::state_selection_test_support::{answer, input, instance};
use crate::*;

fn original_payment(owner: Pid, accept: bool) -> Vec<serde_json::Value> {
    let registry = card_registry();
    let mut game = Game::new();
    game.turn = owner;
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.memory = if owner == 0 { 10 } else { -10 };
    game.next_iid = 100;
    for player in [0, 1] {
        game.players[player].deck = vec!["ST1-03".into(); 12];
        game.players[player].security = vec!["ST1-03".into(); 5];
    }
    game.players[owner].battle = vec![
        instance(1, &["BT19-064"], false),
        instance(2, &["ST1-03"], false),
    ];
    game.players[owner].hand = vec!["BT7-092".into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: owner,
                hand_idx: 0
            })
        ),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut engine, &registry, Answer::Iids(vec![1])),
        StepResult::Idle
    );
    let option = engine.game().players[owner]
        .battle
        .iter()
        .find(|item| item.stack_top().map(String::as_str) == Some("BT7-092"))
        .expect("Option really placed")
        .iid;
    assert_eq!(
        input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player
            })
        ),
        StepResult::AwaitDecision
    );
    let mut scenes = vec![];
    let mut saw_payment = false;
    for step in 0..12 {
        let Some(decision) = engine.decision().cloned() else {
            break;
        };
        let ours = decision
            .prompt
            .effect_ref
            .as_ref()
            .is_some_and(|effect| effect.card == "BT19-064" && effect.id == "main-4");
        if ours {
            saw_payment = true;
            assert_eq!(decision.prompt.timing, Some(EffectTiming::WhenAttacking));
            for viewer in [0, 1] {
                scenes.push(serde_json::json!({"id":format!("P{}-{}-pause{step}",owner+1,if accept {"pay"} else {"decline"}),"owner":owner,"viewer":viewer,"accept":accept,"stage":"payment","decision":if viewer==decision.chooser {Some(&decision)} else {None},"view":player_view(engine.game(),viewer,&registry).unwrap(),"events":engine.event_log().project(EventViewer::Seat(viewer))}));
            }
        }
        let choice = if ours && !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
            Answer::Optional(None)
        } else {
            match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { .. } if ours => Answer::Iids(vec![option]),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(ours && accept),
                kind => panic!("unexpected decision: {kind:?}"),
            }
        };
        let result = answer(&mut engine, &registry, choice);
        assert!(matches!(
            result,
            StepResult::AwaitDecision | StepResult::Idle
        ));
    }
    assert!(saw_payment && engine.decision().is_none());
    let board = engine.game();
    assert_eq!(
        board.players[owner]
            .trash
            .iter()
            .any(|card| card == "BT7-092"),
        accept
    );
    assert_eq!(board.instance(1).unwrap().suspended(), !accept);
    assert_eq!(board.players[1 - owner].security.len(), 3);
    for viewer in [0, 1] {
        let events = engine.event_log().project(EventViewer::Seat(viewer));
        if accept {
            assert!(events.iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, timing: Some(EffectTiming::WhenAttacking), .. } if source.card.as_deref()==Some("BT19-064"))));
        }
        scenes.push(serde_json::json!({"id":format!("P{}-{}-settled",owner+1,if accept {"pay"} else {"decline"}),"owner":owner,"viewer":viewer,"accept":accept,"stage":"settled","decision":null,"view":player_view(board,viewer,&registry).unwrap(),"events":events}));
    }
    scenes
}

#[test]
fn original_attack_payment_uses_actual_timing_after_real_option_placement() {
    for owner in [0, 1] {
        for accept in [false, true] {
            original_payment(owner, accept);
        }
    }
}
