use crate::*;

const fn dgm(number: &'static str, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    }
}
fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack.iter().map(|c| StackCard::up((*c).into())).collect(),
        links: vec![],
        suspended: false,
        installed: vec![],
        buffs: vec![],
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}
fn game() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["PREY435".into(); 10];
    }
    g
}
fn aura<I: crate::IdentityFamily>(controller: Pid, dp: i32) -> crate::OpData<I> {
    crate::OpData::AddTimedAura {
        suspended: None,
        recipient: None,
        controller,
        dp,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
    }
}
static PREY: CardDef = dgm("PREY435", 8000);
static SOURCE: CardDef = CardDef {
    effect_texts: &[EffectText {
        passive: &[],
        id: "main",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "test reduction",
            "test reduction",
            "test reduction",
            "test reduction",
        ),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    aura(ctx.controller, -6000),
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(10),
                        delta: -1000,
                        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
                    },
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(10),
                        delta: -1000,
                        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
                    },
                ]))
            },
        },
    )],
    ..dgm("SOURCE435", 12000)
};
static ARMOR: CardDef = CardDef {
    properties: &[Property::ArmorPurge],
    ..dgm("ARMOR435", 8000)
};
static AURA_ONLY: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![aura(
                    ctx.controller,
                    -9000,
                )]))
            },
        },
    )],
    ..dgm("AURA435", 12000)
};
fn explanation(events: &[ClientEvent]) -> &DpExplanation {
    events
        .iter()
        .find_map(|e| match e {
            ClientEvent::Deleted {
                cause: Cause::DpZero,
                by,
                dp_explanation,
                ..
            } => {
                assert!(by.is_none(), "DP zero must remain a rule deletion");
                dp_explanation.as_ref()
            }
            _ => None,
        })
        .expect("attributed DP-zero deletion")
}

#[test]
fn aura_and_repeated_reductions_are_grouped_and_logged() {
    let reg = Registry::new(vec![&SOURCE, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["SOURCE435"]));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let why = explanation(e.events());
    assert_eq!((why.before, why.after), (8000, 0));
    assert_eq!(why.reductions.len(), 1);
    assert_eq!(
        (why.reductions[0].delta, why.reductions[0].count),
        (-8000, 3)
    );
    assert!(e.game().players[1].battle.is_empty());
}

#[test]
fn live_aura_covers_later_arrivals_and_obeys_immunity() {
    let reg = Registry::new(vec![&AURA_ONLY, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["AURA435"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    let mut later = e.game().clone();
    let mut prey = inst(10, &["PREY435"]);
    prey.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DpReductionByOpponentEffects),
        crate::DurationData::Permanent,
    ));
    later.players[1].battle.push(prey);
    let mut e = Engine::new(later, &reg);
    e.act(Action::Pass);
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Deleted { .. }))
    );
    let mut g = e.game().clone();
    g.turn = 0;
    g.phase = Phase::Main;
    g.players[1].battle[0].buffs.clear();
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);
    assert_eq!(explanation(e.events()).reductions[0].source, "AURA435");
    assert_eq!(explanation(e.events()).reductions[0].delta, -9000);
}

#[test]
fn deletion_pause_carries_per_target_explanation_and_restores() {
    let reg = Registry::new(vec![&SOURCE, &ARMOR, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["SOURCE435"]));
    g.players[1].battle.push(inst(10, &["PREY435", "ARMOR435"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("armor leave choice");
    assert_eq!(d.prompt.dp_explanations.len(), 1);
    assert_eq!(d.prompt.dp_explanations[0].reductions[0].delta, -8000);
    let saved = serde_json::to_string(&e.snapshot()).unwrap();
    let restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
    assert_eq!(restored.decision(), e.decision());
}

#[test]
fn protection_marks_named_and_alias_sources_but_not_hidden_names() {
    let reg = Registry::new(vec![
        &PREY,
        &crate::cards::card_bt9_109::CARD,
        &crate::cards::card_ex5_070::CARD,
    ]);
    let mut g = game();
    let mut host = inst(10, &["BT9-109", "EX5-070", "PREY435", "PREY435"]);
    host.stack.insert(0, StackCard::down("EX5-070".into()));
    g.players[0].battle.push(host);
    for viewer in [0, 1] {
        let view = player_view(&g, viewer, &reg).expect("board query settles");
        let guards = &view.players[0].battle[0].protected_sources;
        assert_eq!(
            guards.iter().map(|p| p.position).collect::<Vec<_>>(),
            [2, 3]
        );
        assert!(!guards[0].alias && guards[1].alias);
        assert_eq!(guards[1].name.as_ref().unwrap().zh_hant, "X抗體");
    }
}

#[test]
fn non_deletion_rule_trash_explains_the_actual_reason() {
    static PEEL: CardDef = CardDef {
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
                            iid: ctx.game.test_reference(10),
                            max: 1,
                        },
                    ]))
                },
            },
        )],
        ..dgm("PEEL435", 8000)
    };
    let reg = Registry::new(vec![&PEEL, &PREY, &crate::cards::card_bt9_109::CARD]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["PEEL435"]));
    g.players[1]
        .battle
        .push(inst(10, &["PREY435", "BT9-109", "PREY435"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
    assert!(e.events().iter().any(|ev| matches!(
        ev,
        ClientEvent::LeftField {
            reason: Some(LeaveReason::OptionOnTop),
            ..
        }
    )));
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Deleted { .. }))
    );
    assert_eq!(e.game().players[1].trash.len(), 3);
}

fn live_why(g: &Game, reg: &Registry, iid: Iid) -> DpExplanation {
    crate::internals::dp_explanation::dp_explanation(crate::Board::full(g, 0), reg, iid)
}

#[test]
fn real_grant_and_borrowed_boxes_keep_identity_and_side() {
    use super::{BoxIdx, EffectSource, Sim};
    let reg = Registry::new(vec![&PREY, &crate::cards::card_bt1_104::CARD]);
    let mut g = game();
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let op = || {
        vec![crate::OpData::ModifyDp {
            iid: 10,
            delta: -1000,
            duration: crate::DurationData::ThisTurn,
        }]
    };
    let mut sim = Sim::new(&mut g, &reg, &[]);
    for _ in 0..2 {
        sim.apply_sequence(
            op(),
            Some(EffectSource::granted("BT1-104", Some(0), BoxIdx::Effect(1))),
            0,
            0,
        )
        .unwrap();
    }
    sim.apply_sequence(
        op(),
        Some(EffectSource::granted("BT1-104", Some(1), BoxIdx::Effect(1))),
        1,
        0,
    )
    .unwrap();
    sim.apply_effect_ops(op(), "BT1-104", BoxIdx::Effect(0), None, 0, 0)
        .unwrap();
    let mut borrowed = EffectSource::effect("PREY435", BoxIdx::Effect(0));
    borrowed.program = Some(("BT1-104", BoxIdx::Effect(0)));
    borrowed.invoked_from = Some("BT1-104");
    sim.apply_sequence(op(), Some(borrowed), 0, 0).unwrap();
    let why = live_why(&g, &reg, 10);
    assert_eq!((why.before, why.after), (8000, 3000));
    assert_eq!(why.reductions.len(), 4);
    let r = &why.reductions[0];
    assert_eq!((r.delta, r.count, r.source_owner), (-2000, 2, 0));
    assert!(r.granted);
    assert_eq!(r.when, Some(When::WhenAttacking));
    assert_eq!(r.effect_ref.as_ref().unwrap().id, "granted-1");
    assert_eq!(why.reductions[1].source_owner, 1);
    assert!(!why.reductions[2].granted);
    assert_eq!(why.reductions[3].invoked_from.as_deref(), Some("BT1-104"));
    assert_eq!(why.reductions[3].source, "PREY435");
}

#[test]
fn immediate_wrapper_resolves_inherited_and_link_metadata() {
    use super::{BoxIdx, Sim};
    const fn effect(active_at: ActiveAt) -> Effect {
        Effect::new(
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::test_from_active_at(active_at),
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )
    }
    static RELATIONS: CardDef = CardDef {
        effects: &[effect(ActiveAt::Inherited), effect(ActiveAt::Link)],
        ..dgm("RELATIONS435", 8000)
    };
    let reg = Registry::new(vec![&RELATIONS, &PREY]);
    let mut g = game();
    g.players[0]
        .battle
        .push(inst(1, &["RELATIONS435", "PREY435"]));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    for idx in 0..2 {
        sim.apply_effect_ops(
            vec![crate::OpData::ModifyDp {
                iid: 10,
                delta: -1000,
                duration: crate::DurationData::ThisTurn,
            }],
            "RELATIONS435",
            BoxIdx::Effect(idx),
            Some(1),
            0,
            0,
        )
        .unwrap();
    }
    let why = live_why(&g, &reg, 10);
    assert_eq!(why.reductions.len(), 2);
    assert!(why.reductions[0].inherited && !why.reductions[0].link);
    assert!(why.reductions[1].link && !why.reductions[1].inherited);
    assert!(
        why.reductions
            .iter()
            .all(|r| r.when == Some(When::WouldLeave))
    );
}

#[test]
fn persistent_trace_tracks_live_scope_and_immunity() {
    static PERSISTENT: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|_, _| true),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-3000)]),
        }],
        ..dgm("PERSISTENT435", 8000)
    };
    let reg = Registry::new(vec![&PERSISTENT, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["PERSISTENT435"]));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let why = live_why(&g, &reg, 10);
    assert_eq!(why.after, 5000);
    assert_eq!(why.reductions[0].persistent_index, Some(0));
    assert!(live_why(&g, &reg, 1).reductions.is_empty());
    g.players[1].battle[0].buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::OpponentDigimonEffects),
        crate::DurationData::Permanent,
    ));
    let why = live_why(&g, &reg, 10);
    assert_eq!(why.after, 8000);
    assert!(why.reductions.is_empty());
    g.players[1].battle[0].buffs.clear();
    g.turn = 1;
    assert!(live_why(&g, &reg, 10).reductions.is_empty());
}

#[test]
fn aura_expires_and_old_save_omits_only_explanation() {
    use super::{BoxIdx, Sim};
    let reg = Registry::new(vec![&SOURCE, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["SOURCE435"]));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let mut a = aura(0, -1000);
    if let crate::OpData::AddTimedAura {
        suspended: None,
        recipient: None,
        duration,
        ..
    } = &mut a
    {
        *duration = crate::DurationData::ThisTurn;
    }
    Sim::new(&mut g, &reg, &[])
        .apply_effect_ops(vec![a], "SOURCE435", BoxIdx::Effect(0), Some(1), 0, 0)
        .unwrap();
    assert_eq!(live_why(&g, &reg, 10).reductions.len(), 1);
    let mut old = serde_json::to_value(&g).unwrap();
    for aura in old["timed_auras"].as_array_mut().unwrap() {
        aura.as_object_mut().unwrap().remove("dp_source");
    }
    let old: Game = serde_json::from_value(old).unwrap();
    assert_eq!(live_why(&old, &reg, 10).after, 7000);
    assert!(live_why(&old, &reg, 10).reductions.is_empty());
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);
    assert_eq!(live_why(e.game(), &reg, 10).after, 8000);
    assert!(live_why(e.game(), &reg, 10).reductions.is_empty());
    let old: ClientEvent = serde_json::from_value(
        serde_json::json!({"LeftField":{"card":{"iid":10,"card":"PREY435"},"to":"Trash"}}),
    )
    .unwrap();
    assert!(matches!(old, ClientEvent::LeftField { reason: None, .. }));
}

#[test]
fn blanket_guard_marks_hidden_positions_without_names() {
    let reg = Registry::new(vec![&PREY]);
    let mut g = game();
    let mut host = inst(10, &["PREY435", "PREY435", "PREY435"]);
    host.stack[0].face_down = true;
    host.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(host);
    for viewer in [0, 1] {
        let view = player_view(&g, viewer, &reg).expect("board query settles");
        let guards = &view.players[0].battle[0].protected_sources;
        assert_eq!(guards.len(), 2);
        assert!(
            guards
                .iter()
                .all(|p| p.opponent_only && p.name.is_none() && !p.alias)
        );
    }
}

#[test]
fn multiple_doomed_cards_keep_separate_amounts() {
    let reg = Registry::new(vec![&AURA_ONLY, &ARMOR, &PREY]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["AURA435"]));
    for iid in [10, 11] {
        g.players[1]
            .battle
            .push(inst(iid, &["PREY435", "ARMOR435"]));
    }
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let explanations = &e.decision().unwrap().prompt.dp_explanations;
    assert_eq!(explanations.len(), 2);
    assert_ne!(explanations[0].card.iid, explanations[1].card.iid);
    assert!(
        explanations
            .iter()
            .all(|e| e.reductions[0].delta == -9000 && e.reductions[0].count == 1)
    );
}

#[test]
fn each_non_deletion_path_carries_its_reason() {
    use super::{BoxIdx, Sim};
    static NO_DP: CardDef = CardDef {
        dp: CardNumber::ABSENT,
        ..dgm("NODP435", 8000)
    };
    let reg = Registry::new(vec![
        &NO_DP,
        &SOURCE,
        &PREY,
        &crate::cards::card_bt7_092::CARD,
    ]);
    for (card, facedown, expected) in [
        ("NODP435", false, LeaveReason::DigimonWithoutDp),
        ("PREY435", true, LeaveReason::FaceDown),
    ] {
        let mut g = game();
        let mut target = inst(10, &[card]);
        target.stack[0].face_down = facedown;
        g.players[1].battle.push(target);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.rule_check_step().unwrap();
        assert!(sim.events.iter().any(
            |e| matches!(e, ClientEvent::LeftField { reason: Some(r), .. } if *r == expected)
        ));
    }
    for (op, expected) in [
        (
            crate::OpData::ReturnToHand { iid: 10 },
            LeaveReason::EffectMove,
        ),
        (
            crate::OpData::TrashOptionInBattle { iid: 10 },
            LeaveReason::EffectTrash,
        ),
    ] {
        let mut g = game();
        g.players[1]
            .battle
            .push(if matches!(op, crate::OpData::TrashOptionInBattle { .. }) {
                inst(10, &["BT7-092"]).with_effect_placement()
            } else {
                inst(10, &["PREY435"])
            });
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_effect_ops(vec![op], "SOURCE435", BoxIdx::Effect(0), None, 0, 0)
            .unwrap();
        assert!(sim.events.iter().any(
            |e| matches!(e, ClientEvent::LeftField { reason: Some(r), .. } if *r == expected)
        ));
    }
}

#[test]
fn immediate_sources_keep_live_host_identity_and_grant_donor_identity() {
    use super::{BoxIdx, EffectSource, Sim};
    static TAMER: CardDef = CardDef {
        card_type: CardType::Tamer,
        dp: CardNumber::ABSENT,
        effects: SOURCE.effects,
        ..dgm("SOURCE435", 8000)
    };
    let reg = Registry::new(vec![
        &PREY,
        &TAMER,
        &crate::cards::card_ex5_070::CARD,
        &crate::cards::card_bt1_104::CARD,
    ]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["EX5-070", "PREY435"]));
    g.players[0].battle.push(inst(2, &["SOURCE435"]));
    g.players[0].battle[1].buffs.push(Buff::rule(
        BuffKind::TreatTamerAsDigimon { dp: 8000 },
        crate::DurationData::Permanent,
    ));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let op = || {
        vec![crate::OpData::ModifyDp {
            iid: 10,
            delta: -1000,
            duration: crate::DurationData::Permanent,
        }]
    };
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_effect_ops(op(), "EX5-070", BoxIdx::Effect(2), Some(1), 0, 0)
        .unwrap();
    sim.apply_effect_ops(op(), "SOURCE435", BoxIdx::Effect(0), Some(2), 0, 0)
        .unwrap();
    let grant =
        EffectSource::granted("BT1-104", Some(0), BoxIdx::Effect(1)).acting_as(Some(1), None);
    sim.apply_sequence(op(), Some(grant), 0, 0).unwrap();
    let types: Vec<_> = g
        .dp_attribution
        .iter()
        .map(|a| a.by_effect.unwrap().source_types)
        .collect();
    assert_eq!(
        types,
        vec![
            EffectTypeSet::of(EffectType::Digimon),
            EffectTypeSet::of(EffectType::Digimon).with(EffectType::Tamer),
            EffectTypeSet::of(EffectType::Option)
        ]
    );
}

#[test]
fn same_printed_box_groups_across_its_registered_timings() {
    use super::{BoxIdx, Sim};
    let reg = Registry::new(vec![&PREY, &crate::cards::card_bt23_035::CARD]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &["BT23-035"]));
    g.players[1].battle.push(inst(10, &["PREY435"]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    for index in 0..2 {
        sim.apply_effect_ops(
            vec![crate::OpData::ModifyDp {
                iid: 10,
                delta: -1000,
                duration: crate::DurationData::ThisTurn,
            }],
            "BT23-035",
            BoxIdx::Effect(index),
            Some(1),
            0,
            0,
        )
        .unwrap();
    }
    let why = live_why(&g, &reg, 10);
    assert_eq!(why.reductions.len(), 1);
    assert_eq!(
        (why.reductions[0].delta, why.reductions[0].count),
        (-2000, 2)
    );
    assert_eq!(why.reductions[0].effect_ref.as_ref().unwrap().id, "main-2");
    assert_eq!(why.reductions[0].when, None);
}
