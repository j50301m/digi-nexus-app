//! Synthetic public-engine payment controls; formal whole P-179 remains in its card batch.
use super::*;
use crate::state_selection_test_support::{answer, input};

static PICK: PromptRef = PromptRef::new(
    "Place a Device Option card from your hand or trash?",
    "手札かトラッシュのデヴァイスのオプションカードを置きますか？",
    "從手牌或廢卡區置放一張裝置行動卡？",
    "从手牌或废弃区放置一张装置选项卡？",
);
fn accepts_device(card: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt19_086::TRAIT_EXACT_1.matches(&card)
}
static BOTH: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceOptionInBattle {
        sources: CostCardSources::HandOrTrash,
        accept: accepts_device,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static HAND: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceOptionInBattle {
        sources: CostCardSources::Hand,
        accept: accepts_device,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static TRASH: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceOptionInBattle {
        sources: CostCardSources::Trash,
        accept: accepts_device,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
macro_rules! driver {
    ($name:ident,$number:literal,$stages:ident) => {
        static $name: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::staged(
                When::OnPlay,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &$stages,
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
driver!(DRIVER_BOTH, "T-OPTION-PLACE-BOTH", BOTH);
driver!(DRIVER_HAND, "T-OPTION-PLACE-HAND", HAND);
driver!(DRIVER_TRASH, "T-OPTION-PLACE-TRASH", TRASH);
fn registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([&DRIVER_BOTH, &DRIVER_HAND, &DRIVER_TRASH]);
    Registry::new(cards)
}
fn board(driver: &'static CardDef, hand: &[&str], trash: &[&str], controller: usize) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn = controller;
    game.turn_count = 4;
    game.memory = if controller == 0 { 10 } else { -10 };
    game.players[controller].hand = std::iter::once(driver.number)
        .chain(hand.iter().copied())
        .map(Into::into)
        .collect();
    game.players[controller].trash = trash.iter().map(|card| (*card).into()).collect();
    game.players[controller].deck = vec!["ST1-03".into(); 4];
    game.players[1 - controller].deck = vec!["ST1-03".into(); 4];
    game
}
#[test]
fn same_option_in_both_zones_chooses_one_source_and_only_actual_placement_draws() {
    let registry = registry();
    for controller in [0, 1] {
        for selected in [0, 1] {
            let game = board(
                &DRIVER_BOTH,
                &["BT19-093", "P-001"],
                &["BT19-093", "P-001"],
                controller,
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: controller,
                        idx: 0
                    })
                ),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().unwrap();
            assert_eq!(decision.chooser, controller);
            let DecisionKind::ChooseCards {
                options,
                zones,
                min,
                max,
                ..
            } = decision.kind.selection_kind()
            else {
                panic!("single source selection");
            };
            assert_eq!((*min, *max), (1, 1));
            assert_eq!(options.as_slice(), ["BT19-093", "BT19-093"]);
            assert_eq!(zones.as_slice(), [CardZone::Hand, CardZone::Trash]);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Indices(vec![selected])),
                StepResult::Idle
            );
            let game = engine.committed();
            assert_eq!(game.players[controller].deck.len(), 3);
            assert_eq!(
                game.players[controller].hand.len(),
                if selected == 0 { 2 } else { 3 }
            );
            assert_eq!(
                game.players[controller].trash.len(),
                if selected == 1 { 1 } else { 2 }
            );
            let placed = game.players[controller]
                .battle
                .iter()
                .find(|inst| inst.top().is_some_and(|card| card == "BT19-093"))
                .unwrap();
            assert_eq!(
                registry.get("BT19-093").unwrap().card_type,
                CardType::Option
            );
            assert_eq!(placed.entered_turn, 4);
            assert_eq!(game.memory, if controller == 0 { 9 } else { -9 });
            assert!(game.players[1 - controller].battle.is_empty());
        }
    }
}
#[test]
fn decline_and_no_payable_device_never_create_payment_or_benefit() {
    let registry = registry();
    for controller in [0, 1] {
        let mut engine = Engine::new(
            board(&DRIVER_BOTH, &["BT19-093"], &[], controller),
            &registry,
        );
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: controller,
                    idx: 0
                })
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Optional(None)),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[controller].deck.len(), 4);
        assert_eq!(engine.committed().players[controller].hand.len(), 1);
        assert_eq!(engine.committed().players[controller].battle.len(), 1);
        for driver in [&DRIVER_BOTH, &DRIVER_HAND, &DRIVER_TRASH] {
            let mut engine = Engine::new(
                board(driver, &["P-001", "ST23-09"], &["P-001"], controller),
                &registry,
            );
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: controller,
                        idx: 0
                    })
                ),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[controller].deck.len(), 4);
            assert_eq!(engine.committed().players[controller].battle.len(), 1);
        }
    }
}
#[test]
fn restricted_source_classes_do_not_offer_the_other_zone() {
    let registry = registry();
    for (driver, expected_zone) in [
        (&DRIVER_HAND, CardZone::Hand),
        (&DRIVER_TRASH, CardZone::Trash),
    ] {
        let mut engine = Engine::new(board(driver, &["BT19-093"], &["BT19-093"], 0), &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, zones, .. } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("card choice");
        };
        assert_eq!(options.len(), 1);
        assert_eq!(zones.as_slice(), [expected_zone]);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].deck.len(), 3);
    }
}
