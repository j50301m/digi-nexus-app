use crate::*;

static ROLEPLAY: &CardDef = &crate::cards::card_bt26_010::CARD;
static PLAIN: CardDef = CardDef {
    number: "T-DETACH-PLAIN",
    name: "Plain",
    card_type: CardType::Digimon,
    dp: CardNumber::new(7000),
    level: CardNumber::new(4),
    ..CardDef::EMPTY
};
static REMOVER: CardDef = CardDef {
    number: "T-DETACH-REMOVER",
    name: "Remover",
    card_type: CardType::Tamer,
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToDeckBottom {
                            iid: ctx.game.test_reference(2),
                            top: false,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(2),
                            delta: -7000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
fn registry() -> Registry {
    Registry::new(vec![ROLEPLAY, &PLAIN, &REMOVER])
}
fn game(owner: Pid, links: &[&str]) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn = 0;
    g.memory = 5;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![REMOVER.number.into()]));
    let mut host = Instance::new(2, vec![ROLEPLAY.number.into()]);
    *host.links_mut() = links.iter().map(|s| (*s).into()).collect();
    g.players[owner].battle.push(host);
    g
}
fn begin(e: &mut Engine<'_>, effect: usize) -> StepResult {
    let first = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(first, StepResult::AwaitDecision);
    e.answer_choice(Answer::Number(effect as i32))
}
fn assert_pick(e: &Engine<'_>, count: usize) {
    let d = e.decision().expect("link payment");
    assert_eq!(d.chooser, 1);
    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
    assert_eq!(d.prompt.source_iid, Some(2));
    match d.kind.selection_kind() {
        DecisionKind::ChooseCards {
            options,
            min,
            max,
            allow_none,
            ..
        } => {
            assert_eq!(options.len(), count);
            assert_eq!((*min, *max, *allow_none), (1, 1, true));
            assert!(options.iter().all(|c| c == ROLEPLAY.number));
        }
        other => panic!("expected link cards, got {other:?}"),
    }
}
#[test]
fn detach_payment_prevents_each_effect_departure_and_replays() {
    let reg = registry();
    for effect in 0..3 {
        let mut e = Engine::new(game(1, &[ROLEPLAY.number]), &reg);
        assert_eq!(begin(&mut e, effect), StepResult::AwaitDecision);
        assert_pick(&e, 1);
        let tape = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&tape).unwrap(), &reg);
        assert_pick(&restored, 1);
        for engine in [&mut e, &mut restored] {
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0])),
                StepResult::Idle
            );
            let view = player_view(engine.committed(), 1, &reg).expect("board query settles");
            let host = view.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("host remains");
            assert!(matches!(&host.links, LinksView::Visible(cards) if cards.is_empty()));
            assert_eq!(host.effective_dp, Some(4000));
            assert!(!host.modifiers.iter().any(|m| matches!(m,
                ModifierView::Keyword { name, .. } if name == "Piercing" || name == "Progress")));
            assert_eq!(engine.committed().players[1].trash.len(), 1);
            assert!(engine.events().iter().any(|event| matches!(event,
                ClientEvent::EffectActivated { prevent_kw: Some(kw), .. } if kw == "Detach")));
        }
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }
}
#[test]
fn detach_can_decline_a_single_link_and_own_effects_never_offer() {
    let reg = registry();
    let mut e = Engine::new(game(1, &[ROLEPLAY.number]), &reg);
    assert_eq!(begin(&mut e, 0), StepResult::AwaitDecision);
    assert_pick(&e, 1);
    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
    assert!(
        !player_view(e.committed(), 0, &reg)
            .expect("board query settles")
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == 2))
    );
    assert!(!e.events().iter().any(|event| matches!(event,
        ClientEvent::EffectActivated { prevent_kw: Some(kw), .. } if kw == "Detach")));
    let mut own = Engine::new(game(0, &[ROLEPLAY.number]), &reg);
    assert_eq!(begin(&mut own, 0), StepResult::Idle);
    assert!(
        !player_view(own.committed(), 0, &reg)
            .expect("board query settles")
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == 2))
    );
}
#[test]
fn detach_filters_link_traits_and_rejects_invalid_answers() {
    let reg = registry();
    let mut e = Engine::new(game(1, &[PLAIN.number, ROLEPLAY.number]), &reg);
    assert_eq!(begin(&mut e, 0), StepResult::AwaitDecision);
    assert_pick(&e, 1);
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![1])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0, 0])),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    let view = player_view(e.committed(), 1, &reg).expect("board query settles");
    let host = view.players[1].battle.iter().find(|i| i.iid == 2).unwrap();
    let LinksView::Visible(links) = &host.links;
    assert_eq!(
        links.iter().map(String::as_str).collect::<Vec<_>>(),
        vec![PLAIN.number]
    );
    for links in [vec![], vec![PLAIN.number]] {
        let mut e = Engine::new(game(1, &links), &reg);
        assert_eq!(begin(&mut e, 0), StepResult::Idle);
        assert!(
            !player_view(e.committed(), 0, &reg)
                .expect("board query settles")
                .players
                .iter()
                .any(|p| p.battle.iter().any(|i| i.iid == 2))
        );
    }
}
#[test]
fn detach_does_not_cure_zero_dp_after_payment() {
    let reg = registry();
    let mut e = Engine::new(game(1, &[ROLEPLAY.number]), &reg);
    assert_eq!(begin(&mut e, 3), StepResult::AwaitDecision);
    assert_pick(&e, 1);
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert!(
        !player_view(e.committed(), 0, &reg)
            .expect("board query settles")
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == 2))
    );
    assert_eq!(e.committed().players[1].trash.len(), 2);
}
#[test]
fn detach_battle_payment_loses_piercing_before_the_win() {
    let reg = registry();
    let mut g = game(0, &[ROLEPLAY.number]);
    g.players[0].battle.retain(|i| i.iid != 1);
    let mut foe = Instance::new(3, vec![PLAIN.number.into()]);
    foe.suspended = true;
    g.players[1].battle.push(foe);
    g.players[1].security = vec![PLAIN.number.into(); 3];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(3)
        }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::ChooseCards { .. }
    ));
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert!(
        player_view(e.committed(), 0, &reg)
            .expect("board query settles")
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == 2))
    );
    assert!(
        !player_view(e.committed(), 0, &reg)
            .expect("board query settles")
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == 3))
    );
    assert_eq!(
        e.committed().players[1].security.len(),
        3,
        "Q6964: no Piercing after its link card is trashed"
    );
}
