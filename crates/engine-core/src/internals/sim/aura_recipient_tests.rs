use crate::*;

const PLAIN: CardDef = CardDef {
    number: "T-AURA-PLAIN",
    name: "Plain",
    card_type: CardType::Digimon,
    dp: CardNumber::new(3000),
    level: CardNumber::new(3),
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};
const BLOCKER: CardDef = CardDef {
    number: "T-AURA-BLOCKER",
    properties: &[Property::Blocker, Property::Rush],
    level: CardNumber::new(4),
    ..PLAIN
};
static REBOOT: CardDef = CardDef {
    number: "T-AURA-REBOOT",
    properties: &[Property::Reboot],
    ..PLAIN
};
static DONOR: CardDef = CardDef {
    number: "T-AURA-DONOR",
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
    )],
    ..PLAIN
};
static PEELER: CardDef = CardDef {
    number: "T-AURA-PEELER",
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
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(2),
                        max: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static PEELING: CardDef = CardDef {
    number: "T-AURA-PEELING",
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(2),
                        max: 1,
                    },
                ]))
            },
        },
    )],
    ..BLOCKER
};
fn registry() -> Registry {
    Registry::new(vec![&PLAIN, &BLOCKER, &REBOOT, &DONOR, &PEELER, &PEELING])
}
fn aura(id: u64, controller: Pid, side: AuraSide, kw: Kw, requires: Kw) -> TimedAura {
    serde_json::from_value(serde_json::json!({
        "id": id, "controller": controller, "side": side,
        "kw": kw, "requires_keyword": requires, "until": "ThisTurn",
        "dp": if id == 1 { 1000 } else { 0 },
        "effect": if id == 1 { Some((DONOR.number, 0)) } else { None },
    }))
    .unwrap()
}
fn game(player: Pid, card: &str, side: AuraSide) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn = player;
    g.turn_count = 3;
    g.memory = if player == 0 { 3 } else { -3 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![PLAIN.number.into(); 10];
        p.security = vec![PLAIN.number.into(); 3];
    }
    g.players[player]
        .battle
        .push(Instance::new(2, vec![card.into()]));
    let controller = if side == AuraSide::Own {
        player
    } else {
        1 - player
    };
    g.timed_auras
        .push(aura(1, controller, side, Kw::Piercing, Kw::Blocker));
    g
}
fn assert_payloads(g: &Game, player: Pid, reg: &Registry, qualified: bool) {
    let view = player_view(g, player, reg).expect("board query settles");
    let host = view.players[player]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .unwrap();
    assert_eq!(host.effective_dp, Some(if qualified { 4000 } else { 3000 }));
    assert_eq!(
        host.modifiers.iter().any(|m| matches!(m,
        ModifierView::Keyword { name, .. } if name == "Piercing")),
        qualified
    );
    let e = Engine::new(g.clone(), reg);
    let tape = serde_json::to_vec(&e.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_slice(&tape).unwrap(), reg);
    assert_eq!(
        restored.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let expected = 3 + i32::from(qualified);
    assert_eq!(
        restored.committed().memory,
        if player == 0 { expected } else { -expected }
    );
}
#[test]
fn aura_keyword_gate_applies_to_every_payload_and_side_after_restore() {
    let reg = registry();
    for player in [0, 1] {
        for side in [AuraSide::Own, AuraSide::Opponent] {
            for (card, qualified) in [(PLAIN.number, false), (BLOCKER.number, true)] {
                assert_payloads(&game(player, card, side), player, &reg, qualified);
            }
        }
    }
}
#[test]
fn aura_keyword_dependencies_accept_a_seed_but_never_bootstrap_a_cycle() {
    let reg = registry();
    for (card, qualified) in [(PLAIN.number, false), (REBOOT.number, true)] {
        let mut g = game(0, card, AuraSide::Own);
        g.timed_auras
            .push(aura(2, 0, AuraSide::Own, Kw::Blocker, Kw::Reboot));
        g.timed_auras
            .push(aura(3, 0, AuraSide::Own, Kw::Reboot, Kw::Blocker));
        assert_payloads(&g, 0, &reg, qualified);
    }
}
#[test]
fn aura_stops_granting_all_payloads_when_recipient_loses_keyword() {
    let reg = registry();
    let mut g = game(0, BLOCKER.number, AuraSide::Own);
    g.players[0].battle.clear();
    g.players[0].battle.push(Instance::new(
        2,
        vec![PLAIN.number.into(), BLOCKER.number.into()],
    ));
    g.players[0]
        .battle
        .push(Instance::new(3, vec![PEELER.number.into()]));
    assert_payloads(&g, 0, &reg, true);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    assert_payloads(e.committed(), 0, &reg, false);
}

#[test]
fn later_entrant_receives_all_qualifying_aura_payloads() {
    let reg = registry();
    let mut g = game(0, PLAIN.number, AuraSide::Own);
    g.players[0].battle.clear();
    g.players[0].hand.push(BLOCKER.number.into());
    g.next_iid = 2;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_payloads(e.committed(), 0, &reg, true);
}
#[test]
fn queued_aura_effect_is_lost_with_required_keyword_after_restore() {
    let reg = registry();
    let mut g = game(0, PEELING.number, AuraSide::Own);
    g.players[0].battle.clear();
    g.players[0].battle.push(Instance::new(
        2,
        vec![PLAIN.number.into(), PEELING.number.into()],
    ));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    let tape = serde_json::to_vec(&e.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_slice(&tape).unwrap(), &reg);
    for engine in [&mut e, &mut restored] {
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("expected trigger ordering");
        };
        assert_eq!(options.len(), 2);
        let peel = options
            .iter()
            .position(|o| o.card == PEELING.number)
            .unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Number(peel as i32)),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 3);
        assert!(!engine.events().iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(DONOR.number))));
    }
    assert_eq!(
        serde_json::to_value(e.committed()).unwrap(),
        serde_json::to_value(restored.committed()).unwrap()
    );
}
