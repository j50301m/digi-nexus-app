use crate::{
    Action, Answer, AttackTargetData, Cause, ClientEvent, DecisionKind, Engine, EventViewer, Game,
    Iid, Instance, ModifierView, Phase, PickIntent, PromptText, Registry, StackView, StepResult,
    legal_actions, player_view,
};
use serde_json::{Value, json};

const ATTACKER: Iid = 1;
const PROTECTOR: Iid = 2;
const PLAYED_CARD: &str = "BT23-037";
const PROTECTOR_CARD: &str = "BT23-073";

// Trusted initial fixture; all later progression uses legal public player actions.
fn hudie_game(inherited: &str) -> Game {
    let mut game = Game::new();
    game.turn = 0;
    game.phase = Phase::Main;
    game.turn_count = 6;
    game.memory = 3;
    game.manual_breeding_skip = true;
    game.ensure_next_iid(100);
    game.players[0].battle = vec![
        Instance::new(ATTACKER, vec![inherited.into(), "ST9-04".into()]),
        Instance::new(PROTECTOR, vec![PROTECTOR_CARD.into()]),
    ];
    game.players[0].hand = vec![PLAYED_CARD.into(), "ST4-07".into()];
    for side in &mut game.players {
        side.deck = vec!["ST1-03".into(); 16];
        side.security = vec!["ST1-03".into(); 5];
    }
    game
}

fn committed(engine: &Engine<'_>) -> Value {
    serde_json::to_value(engine.committed()).unwrap()
}

fn cid(card: &Value) -> u64 {
    card["identity"]["cid"].as_u64().unwrap()
}

fn top_cid(engine: &Engine<'_>, iid: Iid) -> u64 {
    let state = committed(engine);
    let card = state["players"][0]["battle"]
        .as_array()
        .unwrap()
        .iter()
        .find(|card| card["iid"].as_u64() == Some(u64::from(iid)))
        .unwrap();
    cid(&card["stack"].as_array().unwrap().last().unwrap()["card"])
}

fn seat_projection(engine: &Engine<'_>, registry: &Registry, viewer: usize) -> Value {
    json!({
        "view": player_view(engine.game(), viewer, registry).unwrap(),
        "decision": engine.decision(),
        "events": engine.event_log().project(EventViewer::Seat(viewer)),
    })
}

fn assert_same(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
    assert_eq!(committed(left), committed(right));
    assert_eq!(
        serde_json::to_value(left.snapshot()).unwrap(),
        serde_json::to_value(right.snapshot()).unwrap()
    );
    for viewer in [0, 1] {
        assert_eq!(
            seat_projection(left, registry, viewer),
            seat_projection(right, registry, viewer)
        );
    }
}

#[derive(Default)]
struct Trace {
    seats: [Vec<ClientEvent>; 2],
    decisions: Vec<Value>,
}

fn raw_answer(engine: &Engine<'_>, inherited: &str) -> Answer {
    use crate::decision::prompt::catalog::{bt23_017, bt23_037, bt23_048, bt23_073};

    let decision = engine.decision().unwrap();
    match decision.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => {
            assert!(!options.is_empty());
            Answer::Number(0)
        }
        DecisionKind::ChooseCards { options, .. } => {
            assert_eq!(decision.chooser, 0);
            assert_eq!(decision.prompt.source.as_deref(), Some("ST9-04"));
            assert_eq!(decision.prompt.inherited_from.as_deref(), Some(inherited));
            Answer::Indices(vec![
                options.iter().position(|card| card == PLAYED_CARD).unwrap(),
            ])
        }
        DecisionKind::YesNo | DecisionKind::Confirm => {
            assert_eq!(decision.chooser, 0);
            let play_prompt = match inherited {
                "BT23-017" => bt23_017::PLAY_GATE.text(),
                "BT23-037" => bt23_037::PLAY_GATE.text(),
                "BT23-048" => bt23_048::PLAY_GATE.text(),
                _ => unreachable!(),
            };
            assert!(
                decision.prompt.label.as_ref() == Some(play_prompt)
                    || decision.prompt.label.as_ref() == Some(bt23_073::PREVENT_GATE.text())
            );
            Answer::Bool(true)
        }
        DecisionKind::ChooseMode { labels, .. }
            if decision.prompt.intent == PickIntent::Breeding =>
        {
            assert_eq!(labels, &[PromptText::uniform("nothing")]);
            Answer::Number(0)
        }
        DecisionKind::ChooseGrouped {
            options,
            combos,
            locations,
            ..
        } => {
            assert_eq!(decision.chooser, 0);
            assert_eq!(
                decision.prompt.label.as_ref(),
                Some(bt23_073::MODE_PROMPT.text())
            );
            assert_eq!(options, &[PROTECTOR_CARD]);
            assert_eq!(combos, &[vec![0]]);
            assert_eq!(locations[0].as_ref().unwrap().iid, PROTECTOR);
            assert_eq!(decision.prompt.source.as_deref(), Some(PROTECTOR_CARD));
            Answer::Indices(vec![0])
        }
        other => panic!("unexpected formal Hudie decision: {other:?}"),
    }
}

fn drive<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    inherited: &str,
    action: Action,
) -> Trace {
    assert!(
        legal_actions(engine.committed(), registry)
            .unwrap()
            .contains(&action),
        "the control must submit a legal action: {action:?}"
    );
    let mut step = engine.act(action);
    let mut trace = Trace::default();
    for _ in 0..48 {
        // Completed steps are not persisted; retain their public facts before restoring.
        for completed in engine.completed_steps() {
            for viewer in [0, 1] {
                trace.seats[viewer].extend(completed.events.project(EventViewer::Seat(viewer)));
            }
        }
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
            assert_eq!(committed(engine), committed(&restored));
            for viewer in [0, 1] {
                assert_eq!(
                    serde_json::to_value(player_view(engine.game(), viewer, registry).unwrap())
                        .unwrap(),
                    serde_json::to_value(player_view(restored.game(), viewer, registry).unwrap())
                        .unwrap()
                );
            }
            *engine = restored;
            return trace;
        }
        let decision = engine.decision().unwrap().clone();
        trace
            .decisions
            .push(serde_json::to_value(&decision).unwrap());
        let raw = raw_answer(engine, inherited);
        let selected = decision.kind.selected_answer(raw);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        assert_same(engine, &restored, registry);
        step = engine.resume(selected.clone());
        assert_eq!(restored.resume(selected), step);
        assert_same(engine, &restored, registry);
        for viewer in [0, 1] {
            let direct: Vec<_> = engine
                .completed_steps()
                .iter()
                .map(|step| step.events.project(EventViewer::Seat(viewer)))
                .collect();
            let recovered: Vec<_> = restored
                .completed_steps()
                .iter()
                .map(|step| step.events.project(EventViewer::Seat(viewer)))
                .collect();
            assert_eq!(direct, recovered);
        }
        *engine = restored;
    }
    panic!("formal Hudie control did not finish");
}

fn field_iid(engine: &Engine<'_>, registry: &Registry, card: &str) -> Option<Iid> {
    let view = player_view(engine.game(), 0, registry).unwrap();
    view.players[0]
        .battle
        .iter()
        .find(|instance| match &instance.stack {
            StackView::Visible { stack } => {
                stack.last().and_then(|slot| slot.card.as_deref()) == Some(card)
            }
        })
        .map(|instance| instance.iid)
}

fn assert_digivolve_lock(engine: &Engine<'_>, registry: &Registry, iid: Iid) {
    for viewer in [0, 1] {
        let view = player_view(engine.game(), viewer, registry).unwrap();
        let played = view.players[0]
            .battle
            .iter()
            .find(|card| card.iid == iid)
            .unwrap();
        assert!(played.modifiers.iter().any(|modifier| matches!(
            modifier, ModifierView::Restrict(restriction) if restriction == "Digivolve"
        )));
    }
    assert!(
        !legal_actions(engine.committed(), registry)
            .unwrap()
            .contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: iid,
            })
    );
}

fn recurring_hudie(inherited: &str, question: &str) {
    let registry = crate::card_registry();
    let mut engine = Engine::new(hudie_game(inherited), &registry);
    let before = committed(&engine);
    let hand_cid = cid(&before["players"][0]["hand"][0]);
    let protector_cid = top_cid(&engine, PROTECTOR);
    let attack = drive(
        &mut engine,
        &registry,
        inherited,
        Action::Attack {
            attacker: ATTACKER,
            target: AttackTargetData::Player,
        },
    );
    let played = field_iid(&engine, &registry, PLAYED_CARD).unwrap();
    assert_eq!(top_cid(&engine, played), hand_cid);
    assert_eq!(engine.committed().turn_count, 6);
    assert_eq!(engine.committed().memory, 3);
    assert_digivolve_lock(&engine, &registry, played);
    for events in &attack.seats {
        assert!(events.iter().any(|event| matches!(event,
            ClientEvent::Played { player: 0, card }
                if card.iid == Some(played) && card.card.as_deref() == Some(PLAYED_CARD)
        )));
        assert!(events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, inherited_from: Some(donor), .. }
                if source.iid == Some(ATTACKER) && donor.card.as_deref() == Some(inherited)
        )));
    }
    drive(&mut engine, &registry, inherited, Action::Pass);
    assert_eq!(engine.committed().turn, 1);
    assert_eq!(engine.committed().turn_count, 7);
    let first_end = drive(&mut engine, &registry, inherited, Action::Pass);
    assert_eq!(engine.committed().turn, 0);
    assert_eq!(engine.committed().turn_count, 8);
    assert_eq!(field_iid(&engine, &registry, PLAYED_CARD), Some(played));
    assert_eq!(top_cid(&engine, played), hand_cid);
    assert_eq!(field_iid(&engine, &registry, PROTECTOR_CARD), None);
    assert_digivolve_lock(&engine, &registry, played);
    let first_state = committed(&engine);
    assert!(
        first_state["players"][0]["trash"]
            .as_array()
            .unwrap()
            .iter()
            .any(|card| cid(card) == protector_cid)
    );
    assert!(
        first_end
            .decisions
            .iter()
            .any(|decision| decision["prompt"]["source"] == PROTECTOR_CARD)
    );
    for events in &first_end.seats {
        assert!(events.iter().any(|event| matches!(event,
            ClientEvent::Deleted { card, cause: Cause::Effect, by, .. }
                if card.iid == Some(PROTECTOR)
                    && card.card.as_deref() == Some(PROTECTOR_CARD)
                    && by.as_deref() == Some(PROTECTOR_CARD)
        )));
        assert!(!events.iter().any(|event| matches!(event,
            ClientEvent::Deleted { card, .. } if card.iid == Some(played)
        )));
    }
    drive(&mut engine, &registry, inherited, Action::Pass);
    assert_eq!(engine.committed().turn, 1);
    assert_eq!(engine.committed().turn_count, 9);
    let second_end = drive(&mut engine, &registry, inherited, Action::Pass);
    assert_eq!(engine.committed().turn, 0);
    assert_eq!(engine.committed().turn_count, 10);
    assert_eq!(
        field_iid(&engine, &registry, PLAYED_CARD),
        None,
        "{question}: the second opponent end must retry the scheduled Hudie deletion"
    );
    let second_state = committed(&engine);
    assert!(
        second_state["players"][0]["trash"]
            .as_array()
            .unwrap()
            .iter()
            .any(|card| cid(card) == hand_cid)
    );
    for events in &second_end.seats {
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event,
                    ClientEvent::Deleted { card, cause: Cause::Effect, by, .. }
                        if card.iid == Some(played)
                            && card.card.as_deref() == Some(PLAYED_CARD)
                            && by.as_deref() == Some(inherited)
                ))
                .count(),
            1
        );
        assert!(events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated {
                processing_label: Some(_), effect_ref: Some(reference),
                inherited_from: Some(donor), ..
            } if reference.card == inherited && reference.id == "inherited-1"
                && donor.card.as_deref() == Some(inherited)
        )));
    }
}

#[test]
fn hudie_bt23_017_retries_second_opponent_end_after_real_eater_bit_prevention() {
    recurring_hudie("BT23-017", "Q5561");
}

#[test]
fn hudie_bt23_037_retries_second_opponent_end_after_real_eater_bit_prevention() {
    recurring_hudie("BT23-037", "Q5565");
}

#[test]
fn hudie_bt23_048_retries_second_opponent_end_after_real_eater_bit_prevention() {
    recurring_hudie("BT23-048", "Q5567");
}
