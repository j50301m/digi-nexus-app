//! Synthetic public payment producers with formal source and destination cards.
use super::*;
use crate::state_selection_test_support::{answer, input};
static PICK: PromptRef = PromptRef::new(
    "Choose digivolution cards to place",
    "置く進化元カードを選ぶ",
    "選擇要置放的進化元卡",
    "选择要放置的进化源卡牌",
);
static HOST: PromptRef = PromptRef::new(
    "Choose your receiving Tamer",
    "受け取る自分のテイマーを選ぶ",
    "選擇接受卡片的我方馴獸師",
    "选择接受卡牌的我方驯兽师",
);
fn accepts(card: LiveCard<'_>) -> bool {
    card.is_digimon_card() && card.has_trait("クロスハート")
}
static ONE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceSelfDigivolutionUnderTamer {
        count: 1,
        accept: accepts,
        prompt: &PICK,
        host_prompt: &HOST,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static TWO: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceSelfDigivolutionUnderTamer {
        count: 2,
        accept: accepts,
        prompt: &PICK,
        host_prompt: &HOST,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static ALL: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PICK),
    payment: CostPlan::One(CostPart::PlaceAllSelfDigivolutionUnderTamer { prompt: &HOST }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
macro_rules! driver {
    ($name:ident,$number:literal,$stage:ident) => {
        static $name: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::YourTurn,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    stages: &$stage,
                },
            )],
            ..CardDef::EMPTY
        };
    };
}
driver!(DRIVER_ONE, "T-UNDER-TAMER-ONE", ONE);
driver!(DRIVER_TWO, "T-UNDER-TAMER-TWO", TWO);
driver!(DRIVER_ALL, "T-UNDER-TAMER-ALL", ALL);
fn registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([&DRIVER_ONE, &DRIVER_TWO, &DRIVER_ALL]);
    Registry::new(cards)
}
fn game(driver: &'static CardDef, under: &[&str], controller: usize) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn = controller;
    game.turn_count = 4;
    game.memory = if controller == 0 { 5 } else { -5 };
    game.next_iid = 20;
    game.players[controller].deck = vec!["ST1-03".into(); 4];
    game.players[1 - controller].deck = vec!["ST1-03".into(); 4];
    game.players[controller].battle = vec![
        Instance::new(
            1,
            under
                .iter()
                .copied()
                .chain(std::iter::once(driver.number))
                .map(Into::into)
                .collect(),
        ),
        Instance::new(2, vec!["P-001".into(), "BT10-087".into()]),
        Instance::new(3, vec!["BT10-087".into()]),
    ];
    game.players[1 - controller].battle = vec![Instance::new(10, vec!["BT10-087".into()])];
    game
}
fn select(engine: &Engine<'_>, positions: &[usize], destination: u32) -> Answer {
    let DecisionKind::ChooseMaterials {
        options, locations, ..
    } = engine.decision().unwrap().kind.selection_kind()
    else {
        panic!("combined source/destination selection");
    };
    assert_eq!(options.len(), locations.len());
    let chosen: Vec<_> = positions
        .iter()
        .map(|position| {
            locations
                .iter()
                .position(|location| {
                    location
                        .as_ref()
                        .is_some_and(|loc| loc.iid == 1 && loc.position == Some(*position))
                })
                .expect("real source position")
        })
        .chain(std::iter::once(
            locations
                .iter()
                .position(|location| {
                    location
                        .as_ref()
                        .is_some_and(|loc| loc.iid == destination && loc.position.is_none())
                })
                .expect("real destination"),
        ))
        .collect();
    Answer::Indices(chosen)
}
#[test]
fn one_matching_card_preserves_other_positions_and_chooses_only_own_tamer() {
    let registry = registry();
    for controller in [0, 1] {
        let mut e = Engine::new(
            game(&DRIVER_ONE, &["BT10-008", "P-001", "BT10-008"], controller),
            &registry,
        );
        let unselected_copy = e.game().players[controller].battle[0].stack[0]
            .card
            .identity
            .cid;
        let selected_copy = e.game().players[controller].battle[0].stack[2]
            .card
            .identity
            .cid;
        assert_ne!(selected_copy, unselected_copy);
        assert_eq!(
            input(&mut e, &registry, Ok(Action::ActivateMain { iid: 1 })),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials { locations, .. } =
            e.decision().unwrap().kind.selection_kind()
        else {
            panic!("material choice");
        };
        assert_eq!(
            locations
                .iter()
                .filter_map(|l| l.as_ref())
                .filter(|l| l.iid == 1)
                .map(|l| l.position.unwrap())
                .collect::<Vec<_>>(),
            vec![0, 2]
        );
        assert!(
            !locations
                .iter()
                .filter_map(|l| l.as_ref())
                .any(|l| l.iid == 10)
        );
        let picked = select(&e, &[2], 2);
        assert_eq!(answer(&mut e, &registry, picked), StepResult::Idle);
        assert_eq!(
            e.game().players[controller].battle[0].stack[0]
                .card
                .identity
                .cid,
            unselected_copy,
            "the unselected physical copy remains under the Digimon"
        );
        assert_eq!(
            e.game().players[controller].battle[1].stack[0]
                .card
                .identity
                .cid,
            selected_copy,
            "the chosen physical copy moves under the receiving Tamer"
        );
        assert_eq!(
            e.game().players[controller].battle[0]
                .stack
                .iter()
                .map(|c| c.card.number().as_str())
                .collect::<Vec<_>>(),
            vec!["BT10-008", "P-001", DRIVER_ONE.number]
        );
        assert_eq!(
            e.game().players[controller].battle[1]
                .stack
                .iter()
                .map(|c| c.card.number().as_str())
                .collect::<Vec<_>>(),
            vec!["BT10-008", "P-001", "BT10-087"]
        );
        assert_eq!(e.game().players[controller].deck.len(), 3);
        assert_eq!(e.game().players[1 - controller].battle[0].stack.len(), 1);
    }
}
#[test]
fn adjacent_same_number_copies_move_the_selected_physical_card() {
    let registry = registry();
    for controller in [0, 1] {
        let mut e = Engine::new(
            game(&DRIVER_ONE, &["BT10-008", "BT10-008", "P-001"], controller),
            &registry,
        );
        let unselected_copy = e.game().players[controller].battle[0].stack[0]
            .card
            .identity
            .cid;
        let selected_copy = e.game().players[controller].battle[0].stack[1]
            .card
            .identity
            .cid;
        assert_ne!(selected_copy, unselected_copy);
        assert_eq!(
            input(&mut e, &registry, Ok(Action::ActivateMain { iid: 1 })),
            StepResult::AwaitDecision
        );
        let picked = select(&e, &[1], 2);
        assert_eq!(answer(&mut e, &registry, picked), StepResult::Idle);
        assert_eq!(
            e.game().players[controller].battle[0]
                .stack
                .iter()
                .map(|c| c.card.number().as_str())
                .collect::<Vec<_>>(),
            vec!["BT10-008", "P-001", DRIVER_ONE.number]
        );
        assert_eq!(
            e.game().players[controller].battle[1]
                .stack
                .iter()
                .map(|c| c.card.number().as_str())
                .collect::<Vec<_>>(),
            vec!["BT10-008", "P-001", "BT10-087"]
        );
        assert_eq!(e.game().players[controller].deck.len(), 3);
        assert_eq!(
            e.game().players[controller].battle[0].stack[0]
                .card
                .identity
                .cid,
            unselected_copy,
            "printed order is unchanged, but the unselected physical copy must remain"
        );
        assert_eq!(
            e.game().players[controller].battle[1].stack[0]
                .card
                .identity
                .cid,
            selected_copy,
            "the selected adjacent physical copy must move"
        );
    }
}
#[test]
fn fixed_two_requires_both_matching_cards_and_decline_never_moves() {
    let registry = registry();
    for decline in [false, true] {
        let mut e = Engine::new(
            game(&DRIVER_TWO, &["BT10-008", "BT10-008", "P-001"], 0),
            &registry,
        );
        assert_eq!(
            input(&mut e, &registry, Ok(Action::ActivateMain { iid: 1 })),
            StepResult::AwaitDecision
        );
        let a = if decline {
            Answer::Optional(None)
        } else {
            select(&e, &[0, 1], 3)
        };
        let mut step = answer(&mut e, &registry, a);
        if step == StepResult::AwaitDecision {
            let DecisionKind::OrderCards { selected, .. } =
                e.decision().unwrap().kind.selection_kind()
            else {
                panic!("actual two-card order");
            };
            let ordering = selected.clone();
            step = answer(&mut e, &registry, Answer::Indices(ordering));
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            e.game().players[0].battle[0].stack.len(),
            if decline { 4 } else { 2 }
        );
        assert_eq!(e.game().players[0].deck.len(), if decline { 4 } else { 3 });
    }
    for under in [vec!["BT10-008", "P-001"], vec!["P-001"]] {
        let e = Engine::new(game(&DRIVER_TWO, &under, 0), &registry);
        assert!(
            !crate::legal_actions(e.game(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }
}
#[test]
fn unavailable_hosts_and_immune_source_or_destination_do_not_offer_cost() {
    let registry = registry();
    for which in [0, 2] {
        let mut g = game(&DRIVER_ONE, &["BT10-008"], 0);
        if which == 0 {
            g.players[0].battle.truncate(1);
        } else if which == 1 {
            g.players[0].battle[0].buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
                Duration::ThisTurn,
            ));
        } else {
            for host in g.players[0].battle.iter_mut().skip(1) {
                host.buffs.push(Buff::rule(
                    BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
                    Duration::ThisTurn,
                ));
            }
        }
        let e = Engine::new(g, &registry);
        assert!(
            !crate::legal_actions(e.game(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }
}
#[test]
fn self_effect_is_not_blocked_by_immunity_to_other_digimon_effects() {
    let registry = registry();
    let mut g = game(&DRIVER_ONE, &["BT10-008"], 0);
    g.players[0].battle[0].buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
        Duration::ThisTurn,
    ));
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        input(&mut e, &registry, Ok(Action::ActivateMain { iid: 1 })),
        StepResult::AwaitDecision
    );
    let selected = select(&e, &[0], 3);
    assert_eq!(answer(&mut e, &registry, selected), StepResult::Idle);
    assert_eq!(e.game().players[0].deck.len(), 3);
}

#[test]
fn existing_all_card_payment_still_moves_every_under_card() {
    let registry = registry();
    let mut e = Engine::new(game(&DRIVER_ALL, &["P-001", "BT10-008"], 0), &registry);
    assert_eq!(
        input(&mut e, &registry, Ok(Action::ActivateMain { iid: 1 })),
        StepResult::AwaitDecision
    );
    let a = select(&e, &[0, 1], 3);
    let mut step = answer(&mut e, &registry, a);
    if step == StepResult::AwaitDecision {
        let DecisionKind::OrderCards { selected, .. } = e.decision().unwrap().kind.selection_kind()
        else {
            panic!("ordered all-card placement");
        };
        let ordering = selected.clone();
        step = answer(&mut e, &registry, Answer::Indices(ordering));
    }
    assert_eq!(step, StepResult::Idle);
    assert_eq!(e.game().players[0].battle[0].stack.len(), 1);
    assert_eq!(e.game().players[0].battle[2].stack.len(), 3);
    assert_eq!(e.game().players[0].deck.len(), 3);
}
