//! Public source receipts for accepted reductions, using synthetic effect-box identities.
use crate::state_selection_test_support::{answer, input};
use crate::*;

static REDUCE: PromptRef = PromptRef::new(
    "Reduce the cost?",
    "コストを軽減する？",
    "減少消耗值？",
    "减少费用？",
);
static DRAW: PromptRef = PromptRef::new("Draw 1 card?", "1枚引く？", "抽1張卡？", "抽1张卡？");

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    }
}
const fn text(id: &'static str, registration: usize, section: EffectSection) -> EffectText {
    EffectText {
        id,
        registrations: if registration == 0 { &[0] } else { &[1] },
        passive: &[],
        section,
        heading: None,
        text: PromptText::new(
            "Reduce the cost by 1.",
            "コストを1軽減する。",
            "減少消耗值1。",
            "减少费用1。",
        ),
    }
}
const fn effect(
    when: When,
    active_at: EffectLocation,
    run: fn(&ActivationCtx) -> RunResult,
) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at,
            uses_per_turn: 1,
            condition: None,
            run,
        },
    )
}
fn replacement(link: bool) -> crate::ReplaceData<crate::CardIdentities> {
    if link {
        crate::ReplaceData::ReduceLinkCost(1)
    } else {
        crate::ReplaceData::ReduceDigivolveCost(1)
    }
}
fn reduce(ctx: &ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::replace(replacement(matches!(
        ctx.event,
        EventData::WouldLink { .. }
    ))))
}
fn optional(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&REDUCE)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    reduce(ctx)
}
fn wrong_window(ctx: &ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::replace(replacement(!matches!(
        ctx.event,
        EventData::WouldLink { .. }
    ))))
}
fn prior_ops(ctx: &ActivationCtx) -> RunResult {
    let link = matches!(ctx.event, EventData::WouldLink { .. });
    Ok(crate::OutcomeData::then_sequence(
        vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |_, actual| {
            assert_eq!(actual.count(0), 1);
            Ok(crate::OutcomeData::replace(replacement(link)))
        },
    ))
}
fn prior_paid(ctx: &ActivationCtx) -> RunResult {
    let link = matches!(ctx.event, EventData::WouldLink { .. });
    Ok(crate::OutcomeData::paid_sequence(
        vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |_, paid| {
            assert!(paid.cost_paid());
            Ok(crate::OutcomeData::replace(replacement(link)))
        },
    ))
}
fn payment(ctx: &ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
        cost_sequence: vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }],
        replace: replacement(matches!(ctx.event, EventData::WouldLink { .. })),
    }))
}

const BASE: CardDef = CardDef {
    properties: &[Property::LinkPlus(2)],
    ..body("T581-BASE")
};
const TOP: CardDef = CardDef {
    properties: BASE.properties,
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, reduce),
        effect(When::WouldLink, EffectLocation::Top, reduce),
    ],
    effect_texts: &[
        text("digivolve-discount", 0, EffectSection::Main),
        text("link-discount", 1, EffectSection::Main),
    ],
    ..body("T581-TOP")
};
const UNDER: CardDef = CardDef {
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Inherited, reduce),
        effect(When::WouldLink, EffectLocation::Inherited, reduce),
    ],
    effect_texts: &[
        text("digivolve-discount", 0, EffectSection::Inherited),
        text("link-discount", 1, EffectSection::Inherited),
    ],
    ..body("T581-UNDER")
};
const LINKED: CardDef = CardDef {
    link: INCOMING_LINK.link,
    effects: &[effect(When::WouldLink, EffectLocation::Link, reduce)],
    effect_texts: &[text("link-discount", 0, EffectSection::Link)],
    ..body("T581-LINKED")
};
const SECURITY: CardDef = CardDef {
    card_type: CardType::Option,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    effects: &[effect(
        When::WouldDigivolve,
        EffectLocation::Security,
        reduce,
    )],
    effect_texts: &[text("digivolve-discount", 0, EffectSection::Security)],
    ..body("T581-SECURITY")
};
const OPTIONAL: CardDef = CardDef {
    number: "T581-OPTIONAL",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, optional),
        effect(When::WouldLink, EffectLocation::Top, optional),
    ],
    ..TOP
};
const WRONG: CardDef = CardDef {
    number: "T581-WRONG",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, wrong_window),
        effect(When::WouldLink, EffectLocation::Top, wrong_window),
    ],
    ..TOP
};
const NOTHING: CardDef = CardDef {
    number: "T581-NOTHING",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, |_| {
            Ok(crate::OutcomeData::Nothing)
        }),
        effect(When::WouldLink, EffectLocation::Top, |_| {
            Ok(crate::OutcomeData::Nothing)
        }),
    ],
    ..TOP
};
const OPS: CardDef = CardDef {
    number: "T581-OPS",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, prior_ops),
        effect(When::WouldLink, EffectLocation::Top, prior_ops),
    ],
    ..TOP
};
const PAID: CardDef = CardDef {
    number: "T581-PAID",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, prior_paid),
        effect(When::WouldLink, EffectLocation::Top, prior_paid),
    ],
    ..TOP
};
const PAYMENT: CardDef = CardDef {
    number: "T581-PAYMENT",
    effects: &[
        effect(When::WouldDigivolve, EffectLocation::Top, payment),
        effect(When::WouldLink, EffectLocation::Top, payment),
    ],
    ..TOP
};

const fn after(when: When, active_at: EffectLocation) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&DRAW)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )
}
const fn after_text(section: EffectSection) -> EffectText {
    EffectText {
        id: "post-draw",
        registrations: &[0],
        passive: &[],
        section,
        heading: None,
        text: PromptText::new("Draw 1 card.", "1枚引く。", "抽1張卡。", "抽1张卡。"),
    }
}
const INTO: CardDef = CardDef {
    level: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effects: &[after(When::WhenDigivolving, EffectLocation::Top)],
    effect_texts: &[after_text(EffectSection::Main)],
    ..body("T581-INTO")
};
const INCOMING_LINK: CardDef = CardDef {
    card_type: CardType::Tamer,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    link: Some(LinkReq {
        min_level: Some(4),
        traits: &[],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    effects: &[after(When::WhenLinking, EffectLocation::Link)],
    effect_texts: &[after_text(EffectSection::Link)],
    ..body("T581-INCOMING-LINK")
};

fn registry(card: &'static CardDef) -> Registry {
    Registry::new(vec![&BASE, &INTO, &INCOMING_LINK, card])
}
fn board(controller: Pid, card: &CardDef, link: bool) -> Game {
    let mut game = Game::new();
    game.turn = controller;
    game.phase = Phase::Main;
    game.turn_count = 4;
    game.memory = if controller == 0 { 10 } else { -10 };
    game.next_iid = 20;
    for player in &mut game.players {
        player.deck = vec![BASE.number.into(); 8];
    }
    let mut host = Instance::new(1, vec![BASE.number.into()]);
    let location = card.effects[0].active_at;
    match location {
        ActiveAt::Inherited => {
            host = Instance::new(1, vec![card.number.into(), BASE.number.into()])
        }
        ActiveAt::Link => host.links.push(card.number.into()),
        ActiveAt::Security => game.players[controller]
            .security
            .push(SecCard::up(card.number.into())),
        _ if link => host = Instance::new(1, vec![card.number.into()]),
        _ => game.players[controller]
            .battle
            .push(Instance::new(8, vec![card.number.into()])),
    }
    game.players[controller].battle.push(host);
    let incoming = if link {
        INCOMING_LINK.number
    } else {
        INTO.number
    };
    game.players[controller].hand = vec![incoming.into(); 2];
    game
}
fn action(controller: Pid, link: bool) -> Action {
    if link {
        Action::Link {
            player: controller,
            source: LinkSource::Hand(0),
            target: 1,
        }
    } else {
        Action::Digivolve {
            player: controller,
            hand_idx: 0,
            target: 1,
        }
    }
}
fn receipt(card: &CardDef, controller: Pid, link: bool) -> ClientEvent {
    let location = card.effects[0].active_at;
    let related = matches!(location, ActiveAt::Inherited | ActiveAt::Link);
    ClientEvent::EffectActivated {
        processing_label: None,
        effect_ref: Some(EffectRef {
            card: card.number.into(),
            id: if link {
                "link-discount"
            } else {
                "digivolve-discount"
            }
            .into(),
        }),
        source: CardRef {
            iid: if location == ActiveAt::Security {
                None
            } else {
                Some(if !link && location == ActiveAt::Top {
                    8
                } else {
                    1
                })
            },
            card: Some(if related { BASE.number } else { card.number }.into()),
        },
        owner: controller,
        timing: None,
        inherited_from: related.then(|| CardRef::named(card.number.into())),
        invoked_from: None,
        granted: false,
        link: location == ActiveAt::Link,
        prevent_kw: None,
    }
}
fn assert_receipt(events: &[ClientEvent], expected: Option<&ClientEvent>) {
    let activations: Vec<_> = events
        .iter()
        .filter(|event| matches!(event, ClientEvent::EffectActivated { .. }))
        .collect();
    assert_eq!(
        activations,
        expected.into_iter().collect::<Vec<_>>(),
        "accepted source receipt"
    );
}
fn finish<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    link: bool,
    expected: Option<&ClientEvent>,
    memory: i32,
) {
    let incoming = if link { &INCOMING_LINK } else { &INTO };
    assert_eq!(
        engine
            .decision()
            .expect("actual post-processing pause")
            .prompt
            .effect_ref,
        incoming.effect_ref(0)
    );
    assert_eq!(
        crate::memory_from(engine.game(), engine.game().turn),
        memory
    );
    assert!(engine.completed_steps().is_empty());
    let prefixes = [0, 1].map(|seat| engine.event_log().project(EventViewer::Seat(seat)));
    for prefix in &prefixes {
        assert_receipt(prefix, expected);
        let changed = prefix
            .iter()
            .position(|event| {
                if link {
                    matches!(event, ClientEvent::LinkAdded { host, card }
                        if host.iid == Some(1) && card.card.as_deref() == Some(INCOMING_LINK.number))
                } else {
                    matches!(event, ClientEvent::Digivolved { card, .. }
                        if card.iid == Some(1) && card.card.as_deref() == Some(INTO.number))
                }
            })
            .expect("the legal action changed the target before its post-processing pause");
        if let Some(expected) = expected {
            let activation = prefix
                .iter()
                .position(|event| event == expected)
                .expect("accepted source");
            let payment = prefix
                .iter()
                .position(|event| matches!(event, ClientEvent::MemoryChanged { .. }))
                .expect("actual memory payment");
            assert!(activation < payment && payment < changed);
        }
    }
    assert_eq!(
        answer(engine, registry, Answer::Bool(false)),
        StepResult::Idle
    );
    assert_eq!(
        crate::memory_from(engine.committed(), engine.game().turn),
        memory
    );
    let completed = engine
        .completed_steps()
        .first()
        .expect("new completed receipt before idle restore");
    for (seat, prefix) in prefixes.iter().enumerate() {
        let events = completed.events.project(EventViewer::Seat(seat));
        assert!(events.starts_with(prefix));
        assert_receipt(&events, expected);
    }
    let saved = serde_json::to_vec(&engine.snapshot()).expect("save idle continuation");
    let restored = Engine::restore(
        serde_json::from_slice(&saved).expect("read idle continuation"),
        registry,
    );
    assert_eq!(
        serde_json::to_value(engine.snapshot()).expect("snapshot"),
        serde_json::to_value(restored.snapshot()).expect("restored snapshot")
    );
    for seat in [0, 1] {
        assert_eq!(
            serde_json::to_value(
                crate::player_view(engine.game(), seat, registry).expect("live seat view")
            )
            .expect("serialize live seat"),
            serde_json::to_value(
                crate::player_view(restored.game(), seat, registry).expect("restored seat view")
            )
            .expect("serialize restored seat")
        );
    }
}

#[test]
fn costless_digivolution_names_field_inherited_and_security_sources_once() {
    for card in [&TOP, &UNDER, &SECURITY] {
        let registry = registry(card);
        for controller in [0, 1] {
            let mut engine = Engine::new(board(controller, card, false), &registry);
            let expected = receipt(card, controller, false);
            assert_eq!(
                input(&mut engine, &registry, Ok(action(controller, false))),
                StepResult::AwaitDecision
            );
            finish(&mut engine, &registry, false, Some(&expected), 8);
            assert_eq!(engine.committed().players[controller].deck.len(), 7);
            assert_eq!(
                input(&mut engine, &registry, Ok(action(controller, false))),
                StepResult::AwaitDecision
            );
            finish(&mut engine, &registry, false, None, 5);
            assert_eq!(engine.committed().players[controller].deck.len(), 6);
        }
    }
}

#[test]
fn costless_link_names_top_inherited_and_link_card_sources_once() {
    for card in [&TOP, &UNDER, &LINKED] {
        let registry = registry(card);
        for controller in [0, 1] {
            let mut engine = Engine::new(board(controller, card, true), &registry);
            let expected = receipt(card, controller, true);
            assert_eq!(
                input(&mut engine, &registry, Ok(action(controller, true))),
                StepResult::AwaitDecision
            );
            finish(&mut engine, &registry, true, Some(&expected), 8);
            assert_eq!(
                input(&mut engine, &registry, Ok(action(controller, true))),
                StepResult::AwaitDecision
            );
            finish(&mut engine, &registry, true, None, 5);
            let host = engine.committed().players[controller]
                .battle
                .iter()
                .find(|host| host.iid == 1)
                .expect("link host");
            assert_eq!(
                host.links()
                    .iter()
                    .filter(|number| number.as_str() == INCOMING_LINK.number)
                    .count(),
                2
            );
        }
    }
}

#[test]
fn prior_ops_paid_and_direct_payment_keep_one_source_receipt() {
    for card in [&OPS, &PAID, &PAYMENT] {
        let registry = registry(card);
        for controller in [0, 1] {
            for link in [false, true] {
                let mut engine = Engine::new(board(controller, card, link), &registry);
                let expected = receipt(card, controller, link);
                assert_eq!(
                    input(&mut engine, &registry, Ok(action(controller, link))),
                    StepResult::AwaitDecision
                );
                finish(&mut engine, &registry, link, Some(&expected), 8);
                assert_eq!(
                    engine.committed().players[controller].deck.len(),
                    if link { 7 } else { 6 }
                );
                assert_eq!(
                    input(&mut engine, &registry, Ok(action(controller, link))),
                    StepResult::AwaitDecision
                );
                finish(&mut engine, &registry, link, None, 5);
            }
        }
    }
}

#[test]
fn rejected_declined_and_nothing_outcomes_do_not_name_an_activation() {
    for card in [&WRONG, &NOTHING, &OPTIONAL] {
        let registry = registry(card);
        for controller in [0, 1] {
            for link in [false, true] {
                let mut engine = Engine::new(board(controller, card, link), &registry);
                assert_eq!(
                    input(&mut engine, &registry, Ok(action(controller, link))),
                    StepResult::AwaitDecision
                );
                if card.number == OPTIONAL.number {
                    assert_eq!(
                        engine
                            .decision()
                            .expect("actual reduction gate")
                            .prompt
                            .effect_ref,
                        card.effect_ref(if link { 1 } else { 0 })
                    );
                    for seat in [0, 1] {
                        assert_receipt(&engine.event_log().project(EventViewer::Seat(seat)), None);
                    }
                    assert_eq!(
                        answer(&mut engine, &registry, Answer::Bool(false)),
                        StepResult::AwaitDecision
                    );
                }
                finish(&mut engine, &registry, link, None, 7);
                assert!(
                    engine
                        .committed()
                        .used_counts
                        .iter()
                        .all(|((_, number, _), _)| number != card.number)
                );
                if card.number == OPTIONAL.number {
                    assert_eq!(
                        input(&mut engine, &registry, Ok(action(controller, link))),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(
                        answer(&mut engine, &registry, Answer::Bool(true)),
                        StepResult::AwaitDecision
                    );
                    finish(
                        &mut engine,
                        &registry,
                        link,
                        Some(&receipt(card, controller, link)),
                        5,
                    );
                }
            }
        }
    }
}
