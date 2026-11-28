use crate::*;

const fn observer(active_at: ActiveAt, when: When) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(active_at),
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )
}

static OBSERVER: CardDef = CardDef {
    number: "FIELD-IDENTITY-OBSERVER",
    dp: CardNumber::new(1000),
    card_type: CardType::DigiEgg,
    effects: &[
        observer(ActiveAt::Top, When::CardAddedToHand),
        observer(ActiveAt::Inherited, When::CardAddedToHand),
        observer(ActiveAt::Top, When::OpponentCardAddedToHand),
        observer(ActiveAt::Top, When::CardAddedToEitherHand),
        observer(ActiveAt::BreedingTop, When::CardAddedToHand),
        observer(ActiveAt::Breeding, When::CardAddedToHand),
        observer(ActiveAt::BreedingTop, When::OpponentCardAddedToHand),
        observer(ActiveAt::BreedingTop, When::CardAddedToEitherHand),
    ],
    ..CardDef::EMPTY
};
static DRAWER: CardDef = CardDef {
    number: "FIELD-IDENTITY-DRAWER",
    card_type: CardType::Digimon,
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn hand_growth_reaches_only_the_explicit_breeding_roles() {
    let registry = Registry::new(vec![&OBSERVER, &DRAWER]);
    for (owner, breeding) in [(0, true), (1, true), (0, false), (1, false)] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.next_iid = 10;
        game.players[0].hand.push(DRAWER.number.into());
        game.players[0].deck = vec![DRAWER.number.into(); 3];
        let area = if breeding {
            &mut game.players[owner].breeding
        } else {
            &mut game.players[owner].battle
        };
        area.push(Instance::new(
            1,
            vec![OBSERVER.number.into(), OBSERVER.number.into()],
        ));
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..10 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind
            else {
                panic!("only trigger ordering is required");
            };
            result = engine.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(result, StepResult::Idle);
        // Own hand: top + inherited + either. Opponent hand: opponent + either, never own.
        assert_eq!(engine.committed().memory, if owner == 0 { 6 } else { 1 });
        assert_eq!(engine.committed().players[0].hand.len(), 1);
    }
}
