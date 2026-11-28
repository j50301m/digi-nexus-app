use super::*;
use crate::cards::prelude::{Duration as CardDuration, Op as CardOp, Outcome as CardOutcome};
use crate::state_selection_test_support::{answer, input, instance};
use crate::*;

fn game(owner: Pid) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn = owner;
    game.turn_count = 2;
    game.memory = if owner == 0 { 10 } else { -10 };
    game.ensure_next_iid(100);
    for side in &mut game.players {
        side.deck = vec!["ST1-03".into(); 20];
        side.security = vec!["ST1-03".into(); 5];
    }
    game
}

fn finish<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    mut step: StepResult,
    target: Option<Iid>,
) {
    for _ in 0..48 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return;
        }
        let choice = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
            DecisionKind::ChooseCards { min, options, .. } => Answer::Indices(
                (0..usize::from(*min).max(usize::from(!options.is_empty()))).collect(),
            ),
            DecisionKind::ChooseDigimon { options, min, .. } => {
                let selected = target
                    .filter(|target| options.contains(target))
                    .map(|target| vec![target])
                    .unwrap_or_else(|| {
                        options
                            .iter()
                            .take(usize::from(*min).max(1))
                            .copied()
                            .collect()
                    });
                Answer::Iids(selected)
            }
            DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
            other => panic!("unexpected selection {other:?}"),
        };
        step = answer(engine, registry, choice);
    }
    panic!("did not finish actual decisions");
}

fn effects(game: &Game, registry: &Registry, iid: Iid) -> Vec<InstanceEffectView> {
    let mut seats = (0..2).map(|seat| {
        let view = player_view(game, seat, registry).unwrap();
        view.players
            .iter()
            .flat_map(|side| side.battle.iter().chain(side.breeding.iter()))
            .find(|inst| inst.iid == iid)
            .map(|inst| inst.lasting_effects.clone())
            .unwrap_or_default()
    });
    let first = seats.next().unwrap();
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::to_value(seats.next().unwrap()).unwrap()
    );
    first
}

#[test]
fn actual_hybrid_evolutions_leave_a_visible_reservation_before_turn_end_on_both_seats() {
    let registry = Registry::new(crate::cards::all_cards());
    for owner in 0..2 {
        for (source, ancient, attack) in [("P-029", "BT4-113", true), ("P-030", "BT4-114", false)] {
            let mut state = game(owner);
            state.players[owner].battle = vec![instance(
                1,
                &[if attack { source } else { "ST2-02" }],
                false,
            )];
            state.players[owner].hand = if attack {
                vec![ancient.into()]
            } else {
                vec![source.into(), ancient.into()]
            };
            let mut engine = Engine::new(state, &registry);
            let action = if attack {
                Action::Attack {
                    attacker: 1,
                    target: AttackTarget::Player,
                }
            } else {
                Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                }
            };
            let step = input(&mut engine, &registry, Ok(action));
            finish(&mut engine, &registry, step, None);
            assert_eq!(
                engine.committed().players[owner].battle[0].top().unwrap(),
                ancient
            );
            let rows = effects(engine.committed(), &registry, 1);
            let reservation = rows
                .iter()
                .find(|row| matches!(row.kind, InstanceEffectKind::Processing(_)))
                .expect("real scheduled deletion");
            assert!(matches!(reservation.state, InstanceEffectState::Scheduled));
            let origin = reservation.origin.as_ref().unwrap();
            assert_eq!(origin.card, source);
            assert_eq!(origin.controller, Some(owner));
            assert_eq!(origin.actor, Some(1));
            assert_eq!(origin.effect_ref.as_ref().unwrap().card, source);
            assert!(
                matches!(reservation.expiry, Some(FieldEffectExpiry::TurnEnd { turn_count: 2, player }) if player == owner)
            );
            assert!(reservation.modifiers.is_empty());
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, None);
            assert!(effects(engine.committed(), &registry, 1).is_empty());
        }
    }
}

#[test]
fn real_vikemon_and_paid_rosemon_restrictions_name_the_applier_and_exact_expiry() {
    let registry = Registry::new(crate::cards::all_cards());
    for owner in 0..2 {
        for (source, base, restrictions) in [("P-052", "ST2-09", 1), ("P-056", "ST4-10", 2)] {
            let mut state = game(owner);
            state.players[owner].battle = vec![
                instance(1, &[base], false),
                instance(2, &["BT1-085"], false),
            ];
            state.players[owner].hand = vec![source.into()];
            state.players[1 - owner].battle = vec![instance(11, &["ST1-03"], false)];
            state.players[1 - owner].hand = vec!["ST1-07".into()];
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut engine, &registry, step, Some(11));
            let rows = effects(engine.committed(), &registry, 11);
            assert_eq!(rows.len(), restrictions);
            for row in rows {
                assert!(matches!(row.state, InstanceEffectState::Active));
                let origin = row.origin.unwrap();
                assert_eq!(origin.card, source);
                assert_eq!(origin.actor, Some(1));
                assert_eq!(origin.source_instance, Some(1));
                assert_eq!(
                    origin.effect_ref.unwrap().id,
                    if source == "P-052" {
                        "main-1"
                    } else {
                        "main-2"
                    }
                );
                assert!(
                    matches!(row.expiry, Some(FieldEffectExpiry::TurnEnd { turn_count: 3, player }) if player == 1-owner)
                );
            }
            if source == "P-056" {
                assert!(
                    engine.committed().players[owner].battle[0].suspended,
                    "real Digisorption payment"
                );
            }
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, None);
            assert_eq!(
                effects(engine.committed(), &registry, 11).len(),
                restrictions
            );
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: 1 - owner,
                    hand_idx: 0,
                    target: 11,
                }),
            );
            finish(&mut engine, &registry, step, None);
            assert_eq!(
                engine.committed().players[1 - owner].battle[0]
                    .top()
                    .unwrap(),
                "ST1-07"
            );
            let continued = effects(engine.committed(), &registry, 11);
            assert_eq!(continued.len(), restrictions);
            assert!(
                continued
                    .iter()
                    .all(|row| row.origin.as_ref().unwrap().card == source)
            );
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, None);
            assert!(effects(engine.committed(), &registry, 11).is_empty());
        }
    }
}

#[test]
fn same_named_sources_keep_separate_lifetimes_and_frozen_identity_after_their_departure() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    let mut host = instance(1, &["ST1-03"], false);
    for (source, duration) in [(11, Duration::ThisTurn), (12, Duration::UntilNextTurn)] {
        let mut buff = Buff::rule(BuffKind::Restrict(Restriction::Attack), duration);
        buff.origin = Some(FieldEffectOrigin {
            card: "P-052".into(),
            controller: Some(1),
            actor: Some(source),
            source_instance: Some(source),
            effect_ref: Some(EffectRef {
                card: "P-052".into(),
                id: "main-1".into(),
            }),
            ..FieldEffectOrigin::default()
        });
        host.buffs.push(buff);
    }
    state.players[0].battle.push(host);
    let before = effects(&state, &registry, 1);
    assert_eq!(before.len(), 2);
    assert_ne!(
        serde_json::to_value(&before[0].expiry).unwrap(),
        serde_json::to_value(&before[1].expiry).unwrap()
    );
    assert_eq!(before[0].origin.as_ref().unwrap().actor, Some(11));
    assert_eq!(before[1].origin.as_ref().unwrap().actor, Some(12));
    state.players[1].battle = vec![instance(11, &["ST1-07"], false)];
    assert_eq!(
        serde_json::to_value(effects(&state, &registry, 1)).unwrap(),
        serde_json::to_value(before).unwrap(),
        "no lookup of a new top or same-number source"
    );
}

#[test]
fn immunity_marks_only_the_actual_source_contribution_inactive() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    let mut host = instance(1, &["ST1-03"], false);
    host.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::OpponentAllEffects),
        Duration::ThisTurn,
    ));
    for (owner, delta) in [(1, -1000), (0, -1000)] {
        let mut buff = Buff::from_effect(
            BuffKind::Dp(delta),
            Duration::UntilNextTurn,
            Some(EffectProvenance {
                granter: owner,
                source_iid: None,
                source_types: EffectTypeSet::classify(CardType::Option, SourceStanding::OffField),
            }),
        );
        buff.origin = Some(FieldEffectOrigin {
            card: "ST1-15".into(),
            controller: Some(owner),
            ..FieldEffectOrigin::default()
        });
        host.buffs.push(buff);
    }
    state.players[0].battle.push(host);
    let rows = effects(&state, &registry, 1);
    assert_eq!(rows.len(), 3);
    assert!(matches!(rows[1].state, InstanceEffectState::Inactive));
    assert!(matches!(rows[2].state, InstanceEffectState::Active));
    assert!(matches!(rows[1].modifiers[0], ModifierView::Superseded(_)));
    assert!(matches!(rows[2].modifiers[0], ModifierView::Dp(-1000)));
    state.players[0].battle[0].buffs.remove(0);
    assert!(
        effects(&state, &registry, 1)
            .iter()
            .all(|row| matches!(row.state, InstanceEffectState::Active))
    );
}

#[test]
fn legacy_buffers_and_views_keep_known_effects_and_expiry_without_guessing_a_source() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    let mut host = instance(1, &["ST1-03"], false);
    host.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::Block),
        Duration::UntilNextTurn,
    ));
    state.players[0].battle.push(host);
    let saved = serde_json::to_vec(&state).unwrap();
    let restored: Game = serde_json::from_slice(&saved).unwrap();
    let rows = effects(&restored, &registry, 1);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].origin.is_none());
    assert!(matches!(
        rows[0].expiry,
        Some(FieldEffectExpiry::TurnEnd {
            turn_count: 3,
            player: 1
        })
    ));
    let mut old = serde_json::to_value(player_view(&restored, 0, &registry).unwrap()).unwrap();
    old["players"][0]["battle"][0]
        .as_object_mut()
        .unwrap()
        .remove("lasting_effects");
    let view: PlayerView = serde_json::from_value(old).unwrap();
    assert!(view.players[0].battle[0].lasting_effects.is_empty());
}

#[test]
fn competing_original_dp_contributions_keep_the_losing_origin_visible_but_not_in_force() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    let mut host = instance(1, &["ST1-03"], false);
    for amount in [3000, 5000] {
        host.buffs
            .push(Buff::rule(BuffKind::SetBaseDp(amount), Duration::ThisTurn));
    }
    state.players[0].battle.push(host);
    let rows = effects(&state, &registry, 1);
    assert_eq!(rows.len(), 2);
    assert!(matches!(rows[0].state, InstanceEffectState::Inactive));
    assert!(matches!(rows[0].modifiers[0], ModifierView::Superseded(_)));
    assert!(matches!(rows[1].state, InstanceEffectState::Active));
    assert!(matches!(rows[1].modifiers[0], ModifierView::BaseDp(5000)));
    assert_eq!(
        player_view(&state, 0, &registry).unwrap().players[0].battle[0].effective_dp,
        Some(5000)
    );
}

#[test]
fn display_history_cannot_add_references_to_a_processing_certificate() {
    use crate::internals::loop_references::{LoopReferences, ReferenceGraph};
    let mut buff = Buff::rule(BuffKind::Restrict(Restriction::Attack), Duration::ThisTurn);
    buff.origin = Some(FieldEffectOrigin {
        actor: Some(998),
        source_instance: Some(999),
        card: "P-052".into(),
        ..FieldEffectOrigin::default()
    });
    let mut baseline = buff.clone();
    baseline.origin = None;
    let baseline = ReferenceGraph::capture(&baseline).unwrap();
    let before = serde_json::to_value(&buff).unwrap();
    let mut graph = ReferenceGraph::default();
    buff.map_loop_references(&mut graph).unwrap();
    assert!(buff.origin.is_none());
    assert_eq!(graph, baseline);
    assert!(before["origin"]["actor"].is_number());
    let mut origin: FieldEffectOrigin = serde_json::from_value(before["origin"].clone()).unwrap();
    origin.map_loop_references(&mut graph).unwrap();
    assert_eq!(origin.actor, None);
    assert_eq!(origin.source_instance, None);
    assert_eq!(graph, baseline);
}

#[test]
fn old_burst_reservations_keep_an_unknown_source_and_are_consumed_by_real_end_processing() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    state.players[0]
        .battle
        .push(instance(1, &["ST1-03", "ST1-07"], false));
    let mut saved = serde_json::to_value(state).unwrap();
    saved["burst_pending"] = serde_json::json!([1]);
    let restored: Game = serde_json::from_value(saved).unwrap();
    let rows = effects(&restored, &registry, 1);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].origin.is_none());
    let InstanceEffectKind::Processing(label) = &rows[0].kind else {
        panic!("scheduled processing")
    };
    assert_eq!(
        label.en,
        crate::decision::prompt::catalog::engine_sim_pending_processing::BURST_TOP
            .text()
            .en
    );
    let mut engine = Engine::new(restored, &registry);
    let step = input(&mut engine, &registry, Ok(Action::Pass));
    finish(&mut engine, &registry, step, None);
    assert_eq!(
        engine.committed().players[0].battle[0].top().unwrap(),
        "ST1-03"
    );
    assert_eq!(
        engine.committed().players[0].trash,
        vec!["ST1-07".to_string()]
    );
    assert!(effects(engine.committed(), &registry, 1).is_empty());
}

#[test]
fn two_grant_levels_outlive_their_actors_without_pretending_the_printed_program_is_a_physical_source()
 {
    // Synthetic programs isolate source threading; only public actions/answers execute them.
    static HOST: CardDef = CardDef {
        number: "T572-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        dp: CardNumber::new(5000),
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    const BOX: EffectBox = EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(CardOutcome::Nothing);
            };
            Ok(CardOutcome::Sequence(vec![
                CardOp::Restrict {
                    iid: me.clone(),
                    restriction: Restriction::Attack,
                    duration: CardDuration::UntilNextTurn,
                },
                CardOp::DeleteAtEndOfTurn {
                    iid: me.clone(),
                    duration: crate::EndOfTurnDuration::ThisTurn,
                },
            ]))
        },
    };
    static PROGRAM_C: CardDef = CardDef {
        number: "T572-PROGRAM-C",
        name: "Program C",
        card_type: CardType::Digimon,
        effects: &[Effect::new(When::Main, BOX)],
        effect_texts: &[EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "Restrict this Digimon and delete it at turn end.",
                "次のターン終了までアタックできず、このターン終了時に消滅する。",
                "在下一個回合結束前無法攻擊，本回合結束時消滅。",
                "在下个回合结束前无法攻击，本回合结束时消灭。",
            ),
        }],
        ..CardDef::EMPTY
    };
    static PROGRAM_B: CardDef = CardDef {
        number: "T572-PROGRAM-B",
        name: "Program B",
        card_type: CardType::Digimon,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(CardOutcome::Nothing);
                    };
                    let target = ctx
                        .game
                        .battle(ctx.controller)
                        .map(|host| host.iid())
                        .find(|iid| *iid != me);
                    Ok(target.map_or(CardOutcome::Nothing, |iid| {
                        CardOutcome::Sequence(vec![
                            CardOp::GrantEffect {
                                targets: vec![iid],
                                source: "T572-PROGRAM-C".into(),
                                effect_idx: 0,
                                expires: CardDuration::ThisTurn,
                            },
                            CardOp::ReturnToHand { iid: me.clone() },
                        ])
                    }))
                },
                ..BOX
            },
        )],
        effect_texts: &[EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "Give the other host Program C, then return this actor to hand.",
                "もう1体にテスト効果Cを与え、このカードを手札に戻す。",
                "讓另一隻獲得測試效果C，將此卡放回手牌。",
                "让另一只获得测试效果C，将此卡牌放回手牌。",
            ),
        }],
        ..CardDef::EMPTY
    };
    static GRANTER: CardDef = CardDef {
        number: "T572-GRANTER-A",
        name: "Granter A",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(CardOutcome::Nothing);
                    };
                    let target = ctx
                        .game
                        .battle(1 - ctx.controller)
                        .next()
                        .map(|host| host.iid());
                    Ok(target.map_or(CardOutcome::Nothing, |iid| {
                        CardOutcome::Sequence(vec![
                            CardOp::GrantEffect {
                                targets: vec![iid],
                                source: "T572-PROGRAM-B".into(),
                                effect_idx: 0,
                                expires: CardDuration::UntilNextTurn,
                            },
                            CardOp::ReturnToHand { iid: me.clone() },
                        ])
                    }))
                },
                ..BOX
            },
        )],
        effect_texts: &[EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "Give the first opponent host Program B, then return this actor to hand.",
                "相手の1体にテスト効果Bを与え、このカードを手札に戻す。",
                "讓對方1隻獲得測試效果B，將此卡放回手牌。",
                "让对方1只获得测试效果B，将此卡牌放回手牌。",
            ),
        }],
        ..CardDef::EMPTY
    };
    let mut definitions = crate::cards::all_cards();
    definitions.extend([&HOST, &GRANTER, &PROGRAM_B, &PROGRAM_C]);
    let registry = Registry::new(definitions);
    let mut state = game(1);
    state.players[0].battle = vec![
        instance(1, &[HOST.number], false),
        instance(3, &[HOST.number], false),
    ];
    state.players[1].battle = vec![instance(10, &[GRANTER.number], false)];
    let mut engine = Engine::new(state, &registry);
    for action in [
        Action::ActivateMain { iid: 10 },
        Action::Pass,
        Action::ActivateMain { iid: 1 },
        Action::ActivateMain { iid: 3 },
    ] {
        let step = input(&mut engine, &registry, Ok(action));
        finish(&mut engine, &registry, step, None);
    }
    assert!(engine.committed().players[1].battle.is_empty());
    assert_eq!(engine.committed().players[0].battle.len(), 1);
    assert_eq!(engine.committed().players[0].battle[0].iid, 3);
    let rows = effects(engine.committed(), &registry, 3);
    let timed = rows
        .iter()
        .find(|row| matches!(row.kind, InstanceEffectKind::Modifier))
        .unwrap();
    let scheduled = rows
        .iter()
        .find(|row| matches!(row.kind, InstanceEffectKind::Processing(_)))
        .unwrap();
    for row in [timed, scheduled] {
        let origin = row.origin.as_ref().unwrap();
        assert_eq!(origin.card, PROGRAM_C.number);
        assert_eq!(origin.actor, Some(3));
        assert_eq!(origin.source_instance, None);
        assert_eq!(origin.controller, Some(0));
        assert_eq!(origin.effect_ref.as_ref().unwrap().id, "main-1");
        assert_eq!(origin.granted_by.len(), 2);
        assert_eq!(origin.granted_by[0].card, PROGRAM_B.number);
        assert_eq!(origin.granted_by[0].actor, Some(1));
        assert_eq!(origin.granted_by[0].source_instance, None);
        assert_eq!(origin.granted_by[1].card, GRANTER.number);
        assert_eq!(origin.granted_by[1].actor, Some(10));
        assert_eq!(origin.granted_by[1].source_instance, Some(10));
        assert!(
            origin
                .granted_by
                .iter()
                .all(|parent| parent.granted_by.is_empty())
        );
    }
    let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
    let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
    assert_eq!(
        serde_json::to_value(rows).unwrap(),
        serde_json::to_value(effects(restored.committed(), &registry, 3)).unwrap()
    );
    if let Ok(path) = std::env::var("DTCG_LASTING_FIXTURE_EXPORT") {
        let mut samples = serde_json::Map::new();
        for (language, index) in [("en", 0usize), ("ja", 1), ("zh-Hant", 2), ("zh-Hans", 3)] {
            let mut metadata = serde_json::Map::new();
            let text = |value: &PromptText| match index {
                1 => value.ja.to_string(),
                2 => value.zh_hant.to_string(),
                3 => value.zh_hans.to_string(),
                _ => value.en.to_string(),
            };
            for (def, names) in [
                (
                    &HOST,
                    [
                        "Test: Recipient",
                        "テスト：受け手",
                        "測試：承接者",
                        "测试：承接者",
                    ],
                ),
                (
                    &GRANTER,
                    [
                        "Test: Giver A",
                        "テスト：与える側A",
                        "測試：授予者A",
                        "测试：赋予者A",
                    ],
                ),
                (
                    &PROGRAM_B,
                    [
                        "Test: Effect B",
                        "テスト：効果B",
                        "測試：效果B",
                        "测试：效果B",
                    ],
                ),
                (
                    &PROGRAM_C,
                    [
                        "Test: Effect C",
                        "テスト：効果C",
                        "測試：效果C",
                        "测试：效果C",
                    ],
                ),
            ] {
                let texts: serde_json::Map<String,serde_json::Value> = def.effect_texts.iter().map(|effect| (effect.id.to_owned(),serde_json::json!({"text":text(&effect.text),"heading":null,"origin":null}))).collect();
                metadata.insert(def.number.into(),serde_json::json!({"card_number":def.number,"name":names[index],"card_type":if def.card_type==CardType::Tamer {"tamer"} else {"digimon"},"colors":[],"level":def.level.raw(),"dp":def.dp.raw(),"play_cost":def.play_cost.raw(),"effect":def.effect_texts.first().map(|effect|text(&effect.text)),"inherited_effect":null,"security_effect":null,"effect_texts":texts}));
            }
            let views: Vec<_> = (0..2)
                .map(|seat| player_view(engine.committed(), seat, &registry).unwrap())
                .collect();
            samples.insert(
                language.into(),
                serde_json::json!({"views":views,"cards":metadata}),
            );
        }
        std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"kind":"synthetic fixture, actual public Engine actions; not official cards or a natural match","samples":samples})).unwrap()).unwrap();
    }
}

#[test]
fn frozen_event_display_survives_storage_but_never_becomes_card_program_input() {
    use crate::internals::reference::{ExposeReferences, LowerReferences};
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(0);
    state.players[0]
        .battle
        .push(instance(1, &["ST1-03"], false));
    let engine = Engine::new(state, &registry);
    let mut by: crate::EventEffect = crate::EventEffectData {
        display_origin: Some(FieldEffectOrigin {
            card: "P-052".into(),
            actor: Some(999),
            ..FieldEffectOrigin::default()
        }),
        source_iid: Some(1),
        source_types: None,
        effect_ref: None,
        source: "ST1-03".into(),
        actor: Some(1),
        actor_facts: None,
        controller: 0,
        granter: None,
    };
    let stored: crate::EventEffect =
        serde_json::from_slice(&serde_json::to_vec(&by).unwrap()).unwrap();
    assert_eq!(stored, by);
    let first = by
        .clone()
        .map_references(&mut ExposeReferences::new(engine.committed()))
        .unwrap();
    by.display_origin = Some(FieldEffectOrigin {
        card: "P-056".into(),
        actor: Some(998),
        ..FieldEffectOrigin::default()
    });
    let second = by
        .clone()
        .map_references(&mut ExposeReferences::new(engine.committed()))
        .unwrap();
    assert_eq!(first, second);
    assert!(first.display_origin.is_none());
    let lowered = first
        .map_references(&mut LowerReferences::new(engine.committed()))
        .unwrap();
    by.display_origin = None;
    assert_eq!(
        lowered, by,
        "all original gameplay facts and references round-trip exactly"
    );
}

#[test]
fn actual_de_digivolution_keeps_the_same_instance_restriction() {
    static TOP: CardDef = CardDef {
        number: "T572-DEGI",
        name: "De-digivolving host",
        card_type: CardType::Digimon,
        dp: CardNumber::new(6000),
        level: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(CardOutcome::Nothing);
                    };
                    Ok(CardOutcome::Sequence(vec![CardOp::DeDigivolve {
                        iid: me.clone(),
                        max: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&TOP);
    let registry = Registry::new(cards);
    let mut state = game(0);
    let mut host = instance(1, &["ST1-07", TOP.number], false);
    host.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::Attack),
        Duration::UntilNextTurn,
    ));
    state.players[0].battle.push(host);
    let mut engine = Engine::new(state, &registry);
    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 1 }));
    finish(&mut engine, &registry, step, None);
    assert_eq!(
        engine.committed().players[0].battle[0].top().unwrap(),
        "ST1-07"
    );
    let rows = effects(engine.committed(), &registry, 1);
    assert_eq!(rows.len(), 1);
    assert!(matches!(rows[0].modifiers[0],ModifierView::Restrict(ref tag) if tag=="Attack"));
    assert!(matches!(rows[0].state, InstanceEffectState::Active));
}

#[test]
fn returning_and_replaying_the_same_printing_does_not_transfer_a_lasting_effect() {
    static BOUNCE: CardDef = CardDef {
        number: "T572-BOUNCE",
        name: "Returning host",
        card_type: CardType::Digimon,
        dp: CardNumber::new(5000),
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(CardOutcome::Nothing);
                    };
                    Ok(CardOutcome::Sequence(vec![CardOp::ReturnToHand {
                        iid: me.clone(),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&BOUNCE);
    let registry = Registry::new(cards);
    let mut state = game(0);
    let mut host = instance(1, &[BOUNCE.number], false);
    host.buffs.push(Buff::rule(
        BuffKind::Restrict(Restriction::Attack),
        Duration::UntilNextTurn,
    ));
    state.players[0].battle.push(host);
    let mut engine = Engine::new(state, &registry);
    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 1 }));
    finish(&mut engine, &registry, step, None);
    assert!(engine.committed().players[0].battle.is_empty());
    let step = input(
        &mut engine,
        &registry,
        Ok(Action::PlayFromHand { player: 0, idx: 0 }),
    );
    finish(&mut engine, &registry, step, None);
    let replayed = &engine.committed().players[0].battle[0];
    assert_ne!(replayed.iid, 1);
    assert_eq!(replayed.top().unwrap(), BOUNCE.number);
    assert!(effects(engine.committed(), &registry, replayed.iid).is_empty());
}

#[test]
fn old_aura_data_keeps_known_text_but_never_invents_an_effect_controller() {
    let mut aura: crate::TimedAura = serde_json::from_value(serde_json::json!({
        "id":1,"controller":1,"dp":0,"play_cost":0,"digimon_only":true,"side":"Own","until":"ThisTurn",
        "dp_source":{"source":"EX1-068","source_owner":1,"effect_ref":null,"invoked_from":null,"when":null,"inherited":false,"link":false,"granted":true,"delta":0,"count":1,"persistent_index":null}
    })).unwrap();
    let legacy = crate::view::timed_aura_origin(&aura).unwrap();
    assert_eq!(legacy.card, "EX1-068");
    assert_eq!(legacy.controller, None);
    assert_eq!(legacy.granter, Some(1));
    aura.provenance = Some(EffectProvenance {
        granter: 0,
        source_iid: None,
        source_types: EffectTypeSet::classify(CardType::Tamer, SourceStanding::OffField),
    });
    assert_eq!(
        crate::view::timed_aura_origin(&aura).unwrap().controller,
        Some(0),
        "effect controller differs from the recipient-axis controller"
    );
}

#[test]
fn waltz_granted_effect_display_tracks_its_recipient_turn() {
    let registry = crate::card_registry();
    for owner in [0, 1] {
        let mut state = game(owner);
        state.players[owner].battle = vec![instance(1, &["ST5-02"], false)];
        state.players[owner].hand = vec!["BT13-108".into()];
        let mut engine = Engine::new(state, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: owner,
                hand_idx: 0,
            }),
        );
        finish(&mut engine, &registry, step, Some(1));
        let rows = effects(engine.committed(), &registry, 1);
        let granted = rows
            .iter()
            .find(|row| matches!(row.kind, InstanceEffectKind::GrantedEffect))
            .unwrap();
        assert!(
            matches!(granted.state, InstanceEffectState::Inactive),
            "the OpponentTurn trigger must not be labeled active on its holder's own turn"
        );
        assert_eq!(granted.granted_effect.as_ref().unwrap().card, "BT13-108");
        let step = input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, step, None);
        let rows = effects(engine.committed(), &registry, 1);
        let granted = rows
            .iter()
            .find(|row| matches!(row.kind, InstanceEffectKind::GrantedEffect))
            .unwrap();
        assert!(matches!(granted.state, InstanceEffectState::Active));
        let step = input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, step, None);
        assert!(effects(engine.committed(), &registry, 1).is_empty());
    }
}

#[test]
fn granted_display_uses_recipient_turn_and_preserves_unmarked_windows() {
    static WINDOWS: CardDef = CardDef {
        number: "T-VIEW-WINDOWS",
        name: "Granted window fixture",
        card_type: CardType::Option,
        effects: &[
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::YourTurn,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(OutcomeData::Nothing),
                },
            ),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(OutcomeData::Nothing),
                },
            ),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(OutcomeData::Nothing),
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![
        &WINDOWS,
        crate::cards::card("ST5-02").unwrap(),
        crate::cards::card("BT13-108").unwrap(),
    ]);
    for owner in [0, 1] {
        for (source, index, own_active, opponent_active) in [
            ("BT13-108", 1, false, true),
            ("T-VIEW-WINDOWS", 0, true, false),
            ("T-VIEW-WINDOWS", 1, true, true),
            ("T-VIEW-WINDOWS", 2, true, true),
        ] {
            for (turn, active) in [(owner, own_active), (1 - owner, opponent_active)] {
                let mut state = game(owner);
                state.turn = turn;
                let mut host = instance(1, &["ST5-02"], false);
                host.installed_mut().push(Installed {
                    display_origin: None,
                    id: 0,
                    granter: Some(1 - owner),
                    granted_source: None,
                    source: source.into(),
                    effect_idx: index,
                    expires: DurationData::Permanent,
                });
                state.players[owner].battle = vec![host];
                let restored: Game =
                    serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
                for state in [&state, &restored] {
                    let rows = effects(state, &registry, 1);
                    assert_eq!(rows.len(), 1);
                    assert_eq!(
                        matches!(rows[0].state, InstanceEffectState::Active),
                        active,
                        "source={source} index={index}, turn={turn} owner={owner}; grant came from the other player"
                    );
                }
            }
        }
    }
}
