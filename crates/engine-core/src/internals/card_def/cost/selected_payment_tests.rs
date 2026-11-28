//! Public-engine selected-quantity checks for the shared typed payment executor.
use super::*;
use crate::cards::prelude::{Op, Outcome, PendingReplacement, Replace};

static PICK: PromptRef = PromptRef::fixture(PromptText::new(
    "Choose Tamers and their receiving Digimon",
    "テイマーと置くデジモンを選ぶ",
    "選擇馴獸師與接受的數碼寶貝",
    "选择驯兽师与接受的数码宝贝",
));
static STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceDistinctColorFieldUnder {
        host: CostPlacementHost::Field {
            candidates: |ctx| vec![ctx.game.test_reference(1)],
            prompt: &PICK,
            auto_single: false,
        },
        candidates: |ctx| vec![ctx.game.test_reference(2), ctx.game.test_reference(3)],
        max: 2,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 3,
        }]))
    }),
});
static DRIVER: CardDef = CardDef {
    number: "T-SELECTED-PAYMENT",
    name: "Selected payment",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    effects: &[Effect::staged_option_use(StagedProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        stages: &STAGE,
    })],
    ..CardDef::EMPTY
};
static HOST: CardDef = CardDef {
    number: "T-SELECTED-HOST",
    name: "Selected host",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    ..CardDef::EMPTY
};
static RED: CardDef = CardDef {
    number: "T-SELECTED-RED",
    name: "Red Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    ..CardDef::EMPTY
};
static BLUE: CardDef = CardDef {
    number: "T-SELECTED-BLUE",
    name: "Blue Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    ..CardDef::EMPTY
};
static PROTECTED: CardDef = CardDef {
    number: "T-SELECTED-BLUE-PROTECTED",
    name: "Protected blue Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(Outcome::Prevent(PendingReplacement {
                    cost_sequence: vec![],
                    replace: Replace::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn field(iid: u32, card: &'static str) -> Instance {
    Instance::new(iid, vec![card.into()])
}
fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
    let answer = engine.decision().unwrap().kind.selected_answer(raw);
    let mut restored = Engine::restore(
        serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
        registry,
    );
    assert_eq!(engine.decision(), restored.decision());
    let result = engine.resume(answer.clone());
    assert_eq!(result, restored.resume(answer));
    assert_eq!(
        serde_json::to_value(engine.snapshot()).unwrap(),
        serde_json::to_value(restored.snapshot()).unwrap()
    );
    assert_eq!(
        serde_json::to_value(engine.events()).unwrap(),
        serde_json::to_value(restored.events()).unwrap()
    );
    for seat in 0..2 {
        assert_eq!(
            serde_json::to_value(crate::player_view(engine.committed(), seat, registry).unwrap())
                .unwrap(),
            serde_json::to_value(crate::player_view(restored.committed(), seat, registry).unwrap())
                .unwrap(),
        );
    }
    result
}

#[test]
fn selected_up_to_field_payment_requires_all_selected_leaves() {
    let registry = Registry::new(vec![&DRIVER, &HOST, &RED, &BLUE, &PROTECTED]);
    for protected in [false, true] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 5;
        game.next_iid = 50;
        game.players[0].hand = vec![DRIVER.number.into()];
        game.players[0].deck = vec![RED.number.into(); 8];
        game.players[0].security = vec![RED.number.into(); 5];
        game.players[0].battle = vec![
            field(1, HOST.number),
            field(2, RED.number),
            field(
                3,
                if protected {
                    PROTECTED.number
                } else {
                    BLUE.number
                },
            ),
        ];
        let mut engine = Engine::new(game, &registry);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        let DecisionKind::ChooseMaterials { locations, .. } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("material selection")
        };
        let chosen = [2, 3, 1]
            .into_iter()
            .map(|iid| {
                locations
                    .iter()
                    .position(|location| location.as_ref().is_some_and(|l| l.iid == iid))
                    .unwrap()
            })
            .collect();
        let mut result = answer(&mut engine, &registry, Answer::Indices(chosen));
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                other => panic!("unexpected decision {other:?}"),
            };
            result = answer(&mut engine, &registry, raw);
        }
        assert_eq!(result, StepResult::Idle);
        let host = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(host.stack().len(), if protected { 2 } else { 3 });
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 3),
            protected
        );
        assert_eq!(
            engine.committed().players[0].hand.len(),
            if protected { 0 } else { 3 }
        );
        assert_eq!(
            engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            protected
        );
    }
}
