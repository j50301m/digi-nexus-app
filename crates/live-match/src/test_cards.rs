//! Synthetic `CardDef`s that make the engine ABANDON a step, shared by the tests that cover the
//! fault paths (`engine_step`'s record bookkeeping and `service`'s online delivery).
//!
//! An abandoned step needs an effect that runs past the engine's `Then`-chain bound, and no real
//! card does that on a board a test can build — so the fixture is authored here rather than
//! hunted for in the registry. Test-only; nothing in the shipped registry refers to it.

use engine_core::{
    CardDef, CardIdentities, CardNumber, CardOutcome as Outcome, CardType, Color, Effect,
    EffectBox, EffectLocation, OpData, Phase, Pid, Registry, When, card_registry,
};

type Op = OpData<CardIdentities>;

/// A `Then` chain deep enough to run past any plausible engine bound, so the step is abandoned.
/// `MAX_THEN_STEPS` is engine-internal, so the depth is a number well past it rather than a copy
/// of it — and the fault reports the real bound, which the tests assert.
fn deep_chain(player: Pid, depth: usize) -> Outcome {
    let ops = vec![Op::Draw { player, n: 1 }];
    if depth == 0 {
        return Outcome::Sequence(ops);
    }
    Outcome::then_sequence(ops, move |_ctx, _applied| Ok(deep_chain(player, depth - 1)))
}

/// Overflows on play — the whole action is abandoned, so nothing commits.
pub static CHAIN_FAULT: CardDef = CardDef {
    number: "T-LMFAULT",
    name: "Faultmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: engine_core::TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(deep_chain(ctx.controller, 500)),
        },
    )],
    ..CardDef::EMPTY
};

/// The same overflow on a `[Start of Your Turn]` box (section 6-2-1-1). Held by the seat about to
/// RECEIVE the turn, it faults inside the system `OpenTurn` a turn-ending action chains into —
/// i.e. after that action has already committed.
pub static CHAIN_FAULT_ON_TURN: CardDef = CardDef {
    number: "T-LMTURNFAULT",
    name: "Turnfaultmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: engine_core::TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(deep_chain(ctx.controller, 500)),
        },
    )],
    ..CardDef::EMPTY
};

/// The same overflow on an `[End of Your Turn]` box (section 6-6). Held by the TURN player, it
/// faults inside the turn-end processing the pass runs THROUGH, so the pass never commits — the
/// shape that leaves a seat whose only move is abandoned.
pub static CHAIN_FAULT_ON_END: CardDef = CardDef {
    number: "T-LMENDFAULT",
    name: "Endfaultmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: engine_core::TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| Ok(deep_chain(ctx.controller, 500)),
        },
    )],
    ..CardDef::EMPTY
};

/// A `[Start of Your Turn]` box that hands the gauge straight to the opponent (section 6-1-4), so
/// the turn it just opened ends at once and the turn goes BACK. Held by the seat that receives
/// the turn, it makes one step commit two handovers — the shape where an abandoned chained
/// opening leaves the ORIGINAL player still to act.
pub static TURN_BOUNCER: CardDef = CardDef {
    number: "T-LMBOUNCE",
    name: "Bouncemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: engine_core::TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let opp = if ctx.controller == 0 { 1 } else { 0 };
                Ok(Outcome::Sequence(vec![Op::SetMemory {
                    player: opp,
                    value: 3,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A plain Digimon with no effects — the control, and the filler these decks are made of.
pub static CHAIN_PLAIN: CardDef = CardDef {
    number: "T-LMPLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// The real card pool PLUS the fixtures above — what a test needs when it must both build a
/// match from a real deck code and put a faulting card on the board.
pub fn registry_with_fault_cards() -> Registry {
    let mut cards: Vec<&'static CardDef> = card_registry().all().to_vec();
    cards.extend([
        &CHAIN_FAULT,
        &CHAIN_FAULT_ON_TURN,
        &CHAIN_FAULT_ON_END,
        &TURN_BOUNCER,
        &CHAIN_PLAIN,
        &QUERY_CYCLE,
        &QUERY_ACTOR,
    ]);
    Registry::new(cards)
}

/// DP remains definite while the Tamer's immunity grant oscillates with its own dormancy.
pub static QUERY_CYCLE: CardDef = CardDef {
    number: "T-QUERY-CYCLE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    dp: CardNumber::new(5000),
    ..CardDef::EMPTY
};

/// Two pauses expose a projection failure after a previously saved answer boundary.
pub static QUERY_ACTOR: CardDef = CardDef {
    number: "T-QUERY-ACTOR",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: engine_core::TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                ctx.pick_yesno_prompt(&engine_core::PromptRef::position(1))?;
                Ok(Outcome::then_sequence(
                    vec![
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                        Op::GrantImmunity {
                            // query_cycle_board places the projection target first.
                            targets: ctx
                                .game
                                .battle(ctx.controller)
                                .take(1)
                                .map(|instance| instance.iid())
                                .collect(),
                            immunity: engine_core::Immunity::OtherEffectsOfType(CardType::Tamer),
                            duration: engine_core::DurationData::ThisTurn,
                        },
                    ],
                    |ctx, _| {
                        ctx.pick_yesno_prompt(&engine_core::PromptRef::position(2))?;
                        Ok(Outcome::Nothing)
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

pub fn query_cycle_board(turn: Pid) -> engine_core::Game {
    let mut players = [
        engine_core::Player::default(),
        engine_core::Player::default(),
    ];
    if let Some(player) = players.get_mut(turn) {
        player.battle = vec![
            engine_core::Instance::new(80, vec![QUERY_CYCLE.number.into()]),
            engine_core::Instance::new(81, vec![QUERY_ACTOR.number.into()]),
        ];
        player.deck = vec![CHAIN_PLAIN.number.into(); 5];
    }
    let mut game = engine_core::Game::from_players(players);
    game.phase = Phase::Main;
    game.turn = turn;
    game.memory = if turn == 0 { 10 } else { -10 };
    game.ensure_next_iid(100);
    game
}
