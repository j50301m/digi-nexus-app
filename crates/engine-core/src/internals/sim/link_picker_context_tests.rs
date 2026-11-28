mod real {
    use crate::*;

    fn instance(iid: Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
            .with_links(links.iter().map(|card| (*card).into()).collect())
    }

    pub fn setup(scene: &str, variant: &str) -> Result<(Game, Vec<Action>), String> {
        if scene != "link-pickers" {
            return Err("Unknown prepared scenario".into());
        }
        let (seat, mode) = variant.split_once('-').ok_or("Unknown variant")?;
        let owner = match seat {
            "0" => 0,
            "1" => 1,
            _ => return Err("Unknown owner".into()),
        };
        let opponent = 1 - owner;
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = owner;
        game.turn_count = 6;
        game.ensure_next_iid(100);
        game.memory = if owner == 0 { 5 } else { -5 };
        let mut players = game.players.clone();
        for player in &mut players {
            player.deck = vec!["ST5-02".into(); 12];
        }
        players[opponent].security = vec![SecCard::down("ST5-02".into()); 4];
        players[owner].battle = vec![
            instance(1, &["BT21-101"], &[]),
            instance(2, &["BT21-101"], &["EX10-017", "EX10-016"]),
        ];
        players[opponent].battle = vec![
            instance(10, &["ST5-02"], &[]),
            instance(11, &["ST5-02"], &[]),
        ];
        match mode {
            "mienu" => {
                players[owner].battle[0] = instance(1, &["BT21-101"], &["EX10-016"]);
            }
            "mirror" => {
                players[owner].battle[1] = instance(2, &["BT21-101"], &["EX10-016", "EX10-017"]);
            }
            "capacity" => {
                players[owner].battle[0] = instance(1, &["EX10-016", "BT21-101"], &[]);
            }
            "maquinamon" => {
                game.turn = opponent;
                game.memory = if opponent == 0 { 10 } else { -10 };
                players[owner].battle = vec![
                    instance(1, &["EX11-073"], &[]),
                    instance(2, &["EX11-073"], &["EX11-027", "EX11-027"]),
                ];
                players[opponent].battle = vec![instance(10, &["ST1-03"], &[])];
                players[opponent].hand = vec!["ST1-16".into()];
            }
            "rule-trim" => {
                game.turn = opponent;
                game.memory = if opponent == 0 { 10 } else { -10 };
                players[owner].battle = vec![
                    instance(1, &["BT21-023"], &[]),
                    instance(2, &["BT21-023", "BT21-101"], &["EX10-016", "EX10-017"]),
                ];
                players[opponent].battle.clear();
                players[opponent].hand = vec!["EX12-051".into()];
            }
            _ => return Err("Unknown variant".into()),
        }
        Ok((game.with_players(players), vec![]))
    }
}

use crate::*;

fn real_picker<'r>(mode: &str, owner: Pid, registry: &'r Registry) -> Engine<'r> {
    let (game, prepared) = real::setup("link-pickers", &format!("{owner}-{mode}")).unwrap();
    assert!(prepared.is_empty());
    let mut engine = Engine::new(game, registry);
    let action = match mode {
        "maquinamon" => Action::UseOption {
            player: 1 - owner,
            hand_idx: 0,
        },
        "rule-trim" => Action::PlayFromHand {
            player: 1 - owner,
            idx: 0,
        },
        _ => Action::Attack {
            attacker: if mode == "mirror" { 2 } else { 1 },
            target: AttackTarget::Player,
        },
    };
    assert!(
        legal_actions(engine.committed(), registry)
            .unwrap()
            .contains(&action)
    );
    assert_eq!(engine.act(action), StepResult::AwaitDecision);
    let mut field_picks = 0;
    for _ in 0..24 {
        let decision = engine.decision().unwrap().clone();
        if matches!(decision.kind, DecisionKind::ChooseCards { .. }) {
            return engine;
        }
        let answer = match decision.kind {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                options
                    .iter()
                    .position(|o| o.effect_ref.as_ref().is_some_and(|r| r.card == "EX10-016"))
                    .unwrap_or(options.len()) as i32,
            ),
            DecisionKind::ChooseReaction { .. } => Answer::Number(0),
            DecisionKind::Optional { selection } => {
                let answer = if matches!(*selection, DecisionKind::Confirm | DecisionKind::YesNo)
                    && matches!(
                        decision.prompt.inherited_from.as_deref(),
                        Some("EX10-016" | "EX10-017" | "EX11-027")
                    ) {
                    Some(Box::new(Answer::Bool(true)))
                } else if mode == "capacity"
                    && matches!(*selection, DecisionKind::ChooseGrouped { .. })
                {
                    Some(Box::new(Answer::Indices(vec![0, 2])))
                } else {
                    None
                };
                Answer::Optional(answer)
            }
            DecisionKind::ChooseDigimon { .. } => {
                let picks = if mode == "rule-trim" {
                    vec![if field_picks == 0 { 1 } else { 2 }]
                } else if mode == "maquinamon" {
                    vec![2]
                } else {
                    vec![10, 11]
                };
                field_picks += 1;
                Answer::Iids(picks)
            }
            other => panic!("unexpected prepared-board prefix: {other:?}"),
        };
        assert_eq!(engine.resume(answer), StepResult::AwaitDecision);
    }
    panic!("real-card route did not reach its link picker")
}

fn assert_link_slots(decision: &Decision, host: Iid, slots: &[usize]) {
    let DecisionKind::ChooseCards {
        options,
        locations,
        zones,
        min,
        max,
        piles,
        positions,
        ..
    } = &decision.kind
    else {
        panic!("link-card selection expected")
    };
    assert_eq!((*min, *max), (1, 1));
    assert_eq!(options.len(), slots.len());
    assert_eq!(
        locations,
        &slots
            .iter()
            .map(|position| Some(PickLocation {
                iid: host,
                position: Some(*position)
            }))
            .collect::<Vec<_>>()
    );
    assert_eq!(zones, &vec![CardZone::Link; slots.len()]);
    assert!(
        piles.is_empty() && positions.is_empty(),
        "links must not masquerade as under-stack cards"
    );
}

fn assert_real_origin(mode: &str, source_card: Option<&str>) {
    let registry = card_registry();
    for owner in [0, 1] {
        let engine = real_picker(mode, owner, &registry);
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, owner);
        if let Some(card) = source_card {
            assert_eq!(decision.prompt.source_iid, Some(2));
            assert_eq!(decision.prompt.inherited_from.as_deref(), Some(card));
            assert!(decision.prompt.link);
            assert_eq!(
                decision.prompt.effect_ref,
                Some(EffectRef {
                    card: card.into(),
                    id: "link-1".into()
                })
            );
        } else {
            assert!(decision.prompt.source_iid.is_none() && decision.prompt.effect_ref.is_none());
            assert!(decision.prompt.inherited_from.is_none() && !decision.prompt.link);
        }
        assert_link_slots(decision, 2, &[0, 1]);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(restored.decision(), engine.decision());
        for viewer in [0, 1] {
            assert_eq!(
                serde_json::to_value(player_view(restored.game(), viewer, &registry).unwrap())
                    .unwrap(),
                serde_json::to_value(player_view(engine.game(), viewer, &registry).unwrap())
                    .unwrap()
            );
        }
        if mode == "mienu" {
            assert_eq!(decision.prompt.attack.as_ref().unwrap().attacker, 1);
        }
    }
}

#[test]
fn mienumon_payment_keeps_its_origin_instead_of_the_other_attacker() {
    assert_real_origin("mienu", Some("EX10-017"));
}
#[test]
fn mirrormon_payment_keeps_the_printed_link_effect() {
    assert_real_origin("mirror", Some("EX10-016"));
}
#[test]
fn maquinamon_under_placement_keeps_its_link_effect_and_payer() {
    assert_real_origin("maquinamon", Some("EX11-027"));
}
#[test]
fn incoming_capacity_replacement_names_the_host_without_a_firing_effect() {
    assert_real_origin("capacity", None);
}
#[test]
fn rule_cleanup_names_the_host_without_inventing_an_effect() {
    assert_real_origin("rule-trim", None);
}

// Synthetic public-Engine controls isolate foreign payers and filtered link slots.
static SOURCE: CardDef = CardDef {
    number: "LINK-ORIGIN-SOURCE",
    name: "Originmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashLinks {
                        iid: ctx.game.test_reference(42),
                        amount: LinkTrashAmount::Exact(1),
                        picked: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static PAYER: CardDef = CardDef {
    number: "LINK-ORIGIN-PAYER",
    name: "Payermon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    properties: &[Property::LinkPlus(1)],
    ..CardDef::EMPTY
};
static HIGH: CardDef = CardDef {
    number: "LINK-ORIGIN-HIGH",
    name: "Highmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    properties: &[Property::LinkPlus(2)],
    ..CardDef::EMPTY
};
static LOW: CardDef = CardDef {
    number: "LINK-ORIGIN-LOW",
    name: "Lowmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    ..CardDef::EMPTY
};
static LINK0: CardDef = CardDef {
    number: "LINK-ORIGIN-L0",
    name: "Linkzero",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    link: Some(LinkReq::EMPTY),
    ..CardDef::EMPTY
};
static LINK1: CardDef = CardDef {
    number: "LINK-ORIGIN-L1",
    name: "Linkone",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    link: Some(LinkReq::EMPTY),
    ..CardDef::EMPTY
};
static LEVEL_LINK: CardDef = CardDef {
    number: "LINK-ORIGIN-LEVEL",
    name: "Levelmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    link: Some(LinkReq {
        min_level: Some(5),
        ..LinkReq::EMPTY
    }),
    ..CardDef::EMPTY
};
static DOWN: CardDef = CardDef {
    number: "LINK-ORIGIN-DOWN",
    name: "Demote",
    card_type: CardType::Option,
    colors: &[],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::DeDigivolve {
                    iid: ctx.game.test_reference(42),
                    max: 1,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};
fn synthetic_registry() -> Registry {
    Registry::new(vec![
        &SOURCE,
        &PAYER,
        &HIGH,
        &LOW,
        &LINK0,
        &LINK1,
        &LEVEL_LINK,
        &DOWN,
    ])
}
fn synthetic_game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 6;
    game.memory = 5;
    game.ensure_next_iid(100);
    game
}

#[test]
fn effect_origin_and_foreign_payment_host_remain_independent() {
    let registry = synthetic_registry();
    let mut game = synthetic_game();
    game.players[0].battle = vec![
        Instance::new(11, vec![SOURCE.number.into()]),
        Instance::new(42, vec![PAYER.number.into()])
            .with_links(vec![LINK0.number.into(), LINK1.number.into()]),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 11 }),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap();
    assert_eq!(decision.prompt.source_iid, Some(11));
    assert_eq!(decision.prompt.source.as_deref(), Some(SOURCE.number));
    assert_link_slots(decision, 42, &[0, 1]);
    assert_eq!(engine.resume(Answer::Indices(vec![1])), StepResult::Idle);
    assert_eq!(
        engine.committed().players[0].battle[1].links(),
        vec![LINK0.number.to_string()]
    );
    assert_eq!(
        engine.committed().players[0].trash,
        vec![LINK1.number.to_string()]
    );
}

#[test]
fn filtered_rule_choices_preserve_noncontiguous_original_link_slots() {
    let registry = synthetic_registry();
    let mut game = synthetic_game();
    game.players[0].battle = vec![
        Instance::new(42, vec![LOW.number.into(), HIGH.number.into()]).with_links(vec![
            LINK0.number.into(),
            LEVEL_LINK.number.into(),
            LINK1.number.into(),
        ]),
    ];
    game.players[0].hand = vec![DOWN.number.into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    assert_link_slots(engine.decision().unwrap(), 42, &[0, 2]);
    assert!(engine.decision().unwrap().prompt.source_iid.is_none());
    assert_eq!(engine.resume(Answer::Indices(vec![1])), StepResult::Idle);
    let host = &engine.committed().players[0].battle[0];
    assert_eq!(host.stack(), vec![LOW.number.to_string()]);
    assert_eq!(host.links(), vec![LINK0.number.to_string()]);
    let trash = &engine.committed().players[0].trash;
    assert!(trash.iter().any(|card| card.number() == LEVEL_LINK.number));
    assert!(trash.iter().any(|card| card.number() == LINK1.number));
}

#[test]
fn a_forced_single_link_payment_does_not_add_a_decision() {
    let registry = synthetic_registry();
    let mut game = synthetic_game();
    game.players[0].battle = vec![
        Instance::new(11, vec![SOURCE.number.into()]),
        Instance::new(42, vec![PAYER.number.into()]).with_links(vec![LINK0.number.into()]),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 11 }),
        StepResult::Idle
    );
    assert!(engine.decision().is_none());
    assert!(engine.committed().players[0].battle[1].links().is_empty());
    assert_eq!(
        engine.committed().players[0].trash,
        vec![LINK0.number.to_string()]
    );
}
