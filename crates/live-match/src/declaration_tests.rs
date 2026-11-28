use crate::{
    EngineInput, MatchInput, MatchOrigin, MatchRecord, StepOp, advance_record, run_step,
    to_engine_deck,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Trace {
    origin: MatchOrigin,
    inputs: Vec<MatchInput>,
}

fn declared_record(input: &str) -> MatchRecord {
    let registry = engine_core::card_registry();
    let trace: Trace = serde_json::from_str(input).unwrap();
    let (cont, _) = run_step(
        &registry,
        EngineInput::Begin {
            d0: to_engine_deck(&deck_codec::decode(&trace.origin.deck_a).unwrap()),
            d1: to_engine_deck(&deck_codec::decode(&trace.origin.deck_b).unwrap()),
            first: trace.origin.first,
            seed: trace.origin.seed,
        },
    )
    .unwrap();
    let mut record = MatchRecord {
        cont,
        log: vec![],
        inputs: vec![],
        next_seq: 0,
        origin: trace.origin,
        replay_id: None,
        recording: None,
        events_delivered: 0,
        board_seq: 0,
    };
    for input in trace.inputs {
        let op = match input {
            MatchInput::Act(action) => StepOp::Act(action),
            MatchInput::Resume(answer) => StepOp::Resume(answer),
        };
        record = advance_record(&registry, record, op).unwrap().0;
    }
    record
}

#[test]
fn dna_declaration_survives_storage_and_both_seat_snapshots() {
    assert_declaration(
        include_str!("../fixtures/dna-declaration-public-view.json"),
        7,
        6,
        [2, 4],
    );
}

#[test]
fn dna_material_order_survives_storage_and_both_seat_snapshots() {
    assert_declaration(
        include_str!("../fixtures/dna-material-order-public-view.json"),
        9,
        8,
        [1, 3],
    );
}

#[test]
fn declaration_history_is_not_duplicated_by_snapshots_or_answers() {
    let registry = engine_core::card_registry();
    let mut record = declared_record(include_str!("../fixtures/dna-declaration-public-view.json"));
    let first_new_entry = record.log.len();
    let (cont, first) = run_step(
        &registry,
        EngineInput::step(record.cont.clone(), StepOp::Read),
    )
    .unwrap();
    let (_, mut projection) = run_step(&registry, EngineInput::step(cont, StepOp::Read)).unwrap();
    assert_eq!(
        first.output.in_flight_events,
        projection.output.in_flight_events
    );
    let brain = match_ai::make_brain(match_ai::Difficulty::Easy, 0);
    let mut rng = match_ai::SplitMix64::seeded(671);
    for _ in 0..32 {
        if record.log.len() > first_new_entry {
            break;
        }
        let decision = projection.output.decision.as_ref().unwrap();
        let choice = brain
            .decide_with_cont(
                match_ai::BotInput::Answer {
                    view: &projection.views[decision.chooser].view,
                    decision,
                },
                Some(&record.cont),
                &registry,
                &mut rng,
            )
            .unwrap();
        let match_ai::BotChoice::Answer(answer) = choice else {
            panic!("answer required")
        };
        (record, projection) = advance_record(&registry, record, StepOp::Resume(answer)).unwrap();
    }
    let events: Vec<_> = record
        .log
        .iter()
        .skip(first_new_entry)
        .flat_map(|entry| entry.events.project(engine_core::EventViewer::Public))
        .collect();
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event,
                engine_core::ClientEvent::CardDeclared { card, .. } if card == "BT16-025"
            ))
            .count(),
        1
    );
    let mut ids = std::collections::HashSet::new();
    crate::collect_event_ids(&events, &mut ids);
    assert!(ids.contains("BT16-025"));
}

fn assert_declaration(
    input: &str,
    total: usize,
    selectable: usize,
    materials: [engine_core::Iid; 2],
) {
    let registry = engine_core::card_registry();
    let record = declared_record(input);
    let record: MatchRecord =
        serde_json::from_value(serde_json::to_value(record).unwrap()).unwrap();
    let (_, projection) =
        run_step(&registry, EngineInput::step(record.cont, StepOp::Read)).unwrap();
    let events = serde_json::to_value(
        projection
            .output
            .in_flight_events
            .project(engine_core::EventViewer::Public),
    )
    .unwrap();
    assert_eq!(
        events
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["CardDeclared"]["card"] == "BT16-025")
            .count(),
        1,
        "the public declaration must survive in its action history"
    );
    for seat in [0, 1] {
        let view = &projection.views[seat];
        let side = serde_json::to_value(&view.view.players[1]).unwrap();
        assert_eq!(
            side["hand_count"], total,
            "seat {seat} needs the physical total"
        );
        assert_eq!(side["declared_cards"][0]["card"], "BT16-025");
        assert!(view.card_ids.contains("BT16-025"));
        for iid in materials {
            assert!(view.view.players[1].battle.iter().any(|i| i.iid == iid));
        }
    }
    match &projection.views[1].view.players[1].hand {
        engine_core::HandView::Owned(hand) => {
            assert_eq!(hand.len(), selectable);
            assert!(!hand.iter().any(|card| card == "BT16-025"));
        }
        _ => panic!("owner's selectable hand must remain visible"),
    }
    assert!(matches!(
        projection.views[0].view.players[1].hand,
        engine_core::HandView::Hidden { count } if count == total
    ));
}
