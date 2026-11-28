//! Synthetic comparison declarations, exercised only through the public engine boundary.
use crate::*;
const DIGIMON: CardDef = CardDef {
    card_type: CardType::Digimon,
    dp: CardNumber::new(1000),
    level: CardNumber::new(3),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static LOW: CardDef = CardDef {
    number: "T547-LOW",
    ..DIGIMON
};
static HIGH: CardDef = CardDef {
    number: "T547-HIGH",
    dp: CardNumber::new(20000),
    ..DIGIMON
};
static ICE: CardDef = CardDef {
    number: "T547-ICE",
    properties: &[Property::Iceclad],
    dp: CardNumber::new(20000),
    ..DIGIMON
};
static RETALIATE: CardDef = CardDef {
    number: "T547-RET",
    properties: &[Property::Retaliation],
    dp: CardNumber::new(20000),
    ..DIGIMON
};
fn battle(target: Iid, comparison: BattleComparison) -> Op {
    crate::OpData::BattleByEffect {
        attacker: 1,
        target,
        comparison,
    }
}
static DRIVER: CardDef = CardDef {
    number: "T547-DRIVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![ctx.test_expose_op(
                    battle(2, BattleComparison::DigivolutionCards),
                )]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static FOLLOW: CardDef = CardDef {
    number: "T547-FOLLOW",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    ctx.test_expose_op(battle(2, BattleComparison::DigivolutionCards)),
                    ctx.test_expose_op(battle(3, BattleComparison::Rules)),
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static NORMAL: CardDef = CardDef {
    number: "T547-NORMAL",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    ctx.test_expose_op(battle(2, BattleComparison::Rules)),
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static ZERO: CardDef = CardDef {
    number: "T547-ZERO",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(1),
                        delta: -1000,
                        duration: crate::DurationData::ThisTurn,
                    },
                    ctx.test_expose_op(battle(2, BattleComparison::DigivolutionCards)),
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static GONE: CardDef = CardDef {
    number: "T547-GONE",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    },
                    ctx.test_expose_op(battle(2, BattleComparison::DigivolutionCards)),
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static IMMUNE: CardDef = CardDef {
    number: "T547-IMMUNE",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantImmunity {
                        targets: vec![ctx.game.test_reference(2)],
                        immunity: Immunity::OpponentAllEffects,
                        duration: crate::DurationData::ThisTurn,
                    },
                    ctx.test_expose_op(battle(2, BattleComparison::DigivolutionCards)),
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn setup(
    driver: &'static CardDef,
    opponent: &'static CardDef,
    ours: usize,
    theirs: usize,
) -> (Game, Registry) {
    let registry = Registry::new(vec![
        &LOW, &HIGH, &ICE, &RETALIATE, &DRIVER, &FOLLOW, &NORMAL, &ZERO, &GONE, &IMMUNE,
    ]);
    let mut players = [Player::default(), Player::default()];
    for p in &mut players {
        p.deck = vec![LOW.number.into(); 8];
        p.security = vec![SecCard::down(LOW.number.into()); 3];
    }
    let mut a = vec![LOW.number.into(); ours];
    a.push(LOW.number.into());
    let mut b = vec![LOW.number.into(); theirs];
    b.push(opponent.number.into());
    players[0].battle = vec![
        Instance::new(1, a),
        Instance::new(9, vec![driver.number.into()]),
    ];
    players[1].battle = vec![
        Instance::new(2, b),
        Instance::new(3, vec![HIGH.number.into()]),
    ];
    let mut game = Game::from_players(players);
    game.phase = Phase::Main;
    game.memory = 5;
    game.turn_count = 3;
    game.ensure_next_iid(100);
    (game, registry)
}
fn events(game: Game, registry: &Registry) -> (Game, Vec<ClientEvent>) {
    let mut engine = Engine::new(game, registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 9 }),
        StepResult::Idle
    );
    (engine.game().clone(), engine.events().to_vec())
}
#[test]
fn explicit_count_overrides_dp_and_leaves_no_attack_or_keyword() {
    let (g, r) = setup(&DRIVER, &HIGH, 1, 0);
    let (g, e) = events(g, &r);
    assert!(
        g.players[0]
            .battle
            .iter()
            .any(|i| i.iid == 1 && !i.suspended)
    );
    assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
    assert_eq!(g.players[1].security.len(), 3);
    assert!(!e.iter().any(|e| matches!(
        e,
        ClientEvent::AttackDeclared { .. } | ClientEvent::KeywordActivated { .. }
    )));
    assert!(e.iter().any(|e| matches!(
        e,
        ClientEvent::BattleByEffect {
            comparison: BattleComparison::DigivolutionCards,
            ..
        }
    )));
}
#[test]
fn later_rules_battle_uses_dp() {
    let (g, r) = setup(&FOLLOW, &HIGH, 1, 0);
    let (g, e) = events(g, &r);
    assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(g.players[1].battle.iter().any(|i| i.iid == 3));
    assert_eq!(
        e.iter()
            .filter(|e| matches!(e, ClientEvent::BattleByEffect { .. }))
            .count(),
        2
    );
}
#[test]
fn rules_still_honors_iceclad_on_either_battler() {
    for own_iceclad in [false, true] {
        let (mut g, r) = setup(&NORMAL, if own_iceclad { &HIGH } else { &ICE }, 1, 0);
        if own_iceclad {
            g.players[0].battle[0] = Instance::new(1, vec![LOW.number.into(), ICE.number.into()]);
        }
        let (g, _) = events(g, &r);
        assert!(g.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
    }
}
#[test]
fn count_ties_delete_both_despite_different_dp() {
    for count in [0, 2] {
        let (g, r) = setup(&DRIVER, &HIGH, count, count);
        let (g, e) = events(g, &r);
        assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(
            e.iter()
                .filter(|e| matches!(
                    e,
                    ClientEvent::Deleted {
                        cause: Cause::Battle,
                        ..
                    }
                ))
                .count(),
            2
        );
    }
}
#[test]
fn facedown_cards_are_counted_without_revealing_them() {
    let (mut g, r) = setup(&DRIVER, &HIGH, 0, 0);
    g.players[0].battle[0] =
        Instance::new(1, vec![LOW.number.into()]).with_stored_facedown(vec![HIGH.number.into()]);
    let (g, e) = events(g, &r);
    assert!(g.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
    assert!(!e.iter().any(|e| matches!(
        e,
        ClientEvent::Revealed { .. } | ClientEvent::CardsInspected { .. }
    )));
}
#[test]
fn retaliation_uses_the_count_verdict() {
    let (g, r) = setup(&DRIVER, &RETALIATE, 1, 0);
    let (g, _) = events(g, &r);
    assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
}
#[test]
fn zero_dp_does_not_replace_the_battle_axis_but_is_checked_after_processing() {
    let (g, r) = setup(&ZERO, &HIGH, 1, 0);
    let (g, e) = events(g, &r);
    assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
    assert!(e.iter().any(
        |e| matches!(e,ClientEvent::Deleted { card, cause: Cause::Battle, .. } if card.iid==Some(2))
    ));
    assert!(e.iter().any(
        |e| matches!(e,ClientEvent::Deleted { card, cause: Cause::DpZero, .. } if card.iid==Some(1))
    ));
}
#[test]
fn vanished_source_refuses_the_battle() {
    let (g, r) = setup(&GONE, &HIGH, 1, 0);
    let (g, e) = events(g, &r);
    assert!(g.players[1].battle.iter().any(|i| i.iid == 2));
    assert!(
        !e.iter()
            .any(|e| matches!(e, ClientEvent::BattleByEffect { .. }))
    );
}

#[test]
fn an_unaffected_digimon_still_loses_the_count_battle() {
    let (mut g, r) = setup(&DRIVER, &HIGH, 1, 0);
    g.players[1].battle[0].buffs.push(Buff::from_effect(
        BuffKind::Immune(Immunity::OpponentAllEffects),
        crate::DurationData::ThisTurn,
        Some(EffectProvenance {
            source_iid: Some(2),
            granter: 1,
            source_types: EffectTypeSet::of(EffectType::Digimon),
        }),
    ));
    assert!(crate::Board::full(&g, 0).effect_is_dormant(
        &r,
        2,
        EffectProvenance {
            source_iid: Some(9),
            granter: 0,
            source_types: EffectTypeSet::of(EffectType::Tamer),
        }
    ));
    let (g, e) = events(g, &r);
    assert!(!g.players[1].battle.iter().any(|i| i.iid == 2));
    assert!(e.iter().any(
        |e| matches!(e,ClientEvent::Deleted {cause:Cause::Battle,card,..} if card.iid==Some(2))
    ));
}

#[test]
fn an_opponent_immunity_that_silences_its_own_grant_abandons_the_battle() {
    let (g, r) = setup(&IMMUNE, &HIGH, 1, 0);
    let mut engine = Engine::new(g, &r);
    let before = serde_json::to_value(engine.committed()).unwrap();
    assert!(matches!(
        engine.act(Action::ActivateMain { iid: 9 }),
        StepResult::Failed(_)
    ));
    assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
    assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
    assert!(engine.events().is_empty());
    assert!(engine.decision().is_none());
    assert!(engine.game().winner().is_none());
}
