//! Decoy costs and member choices within a simultaneous deletion.

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    }
}

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

/// A red vanilla victim.
static VIC: CardDef = dgm("T-VIC", 3, 2000);

/// A ＜Decoy (Red)＞ carrier covering the red victims.
static DCY: CardDef = CardDef {
    properties: &[Property::Decoy {
        colors: &[Color::Red],
        traits: &[],
    }],
    ..dgm("T-DCY", 4, 4000)
};

/// A ＜Decoy (Red)＞ + ＜Evade＞ carrier: its own sacrifice deletion can be PREVENTED
/// (suspend instead), the closest reachable shape to "the holder survives its paid
/// sacrifice" (no real pool card prints both — registry-audited).
static DCE: CardDef = CardDef {
    properties: &[
        Property::Decoy {
            colors: &[Color::Red],
            traits: &[],
        },
        Property::Evade,
    ],
    ..dgm("T-DCE", 4, 4000)
};

static GATE: PromptRef = PromptRef::new("activate?", "activate?", "activate?", "activate?");

/// A red ＜Fragment≪1≫＞ carrier — with an under-card, the victim's OWN keyword
/// candidate on the reaction menu.
static FRG: CardDef = CardDef {
    properties: &[Property::Fragment { count: 1 }],
    ..dgm("T-FRG", 4, 3000)
};

/// A board `When::WouldLeaveBoard` rescuer: a gated prevent
/// whose draw-1 cost is the "this responder ran" canary.
static RSQ: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeaveBoard { .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    replace: crate::ReplaceData::PreventLeaves {
                        targets: match &ctx.event {
                            crate::LiveEvent::WouldLeaveBoard { members } => {
                                members.iter().map(|m| m.iid.clone()).collect()
                            }
                            _ => vec![],
                        },
                    },
                }))
            },
        },
    )],
    ..dgm("T-RSQ", 4, 4000)
};

static KL2: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(20), ctx.game.test_reference(21)],
                    }
                    .into_ops(),
                ))
            },
        },
    )],
    ..dgm("T-KL2", 3, 2000)
};

fn reg() -> Registry {
    Registry::new(vec![&VIC, &DCY, &DCE, &KL2, &FRG, &RSQ])
}

/// p0 mid-Main about to play `hand`; p1 defends `p1_battle`.
fn game(hand: Vec<CardId>, p1_battle: Vec<Instance>) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = (hand).into_iter().map(Into::into).collect();
    g.players[1].battle = p1_battle;
    g.players[1].deck = vec!["T-VIC".into(), "T-VIC".into()];
    g
}

fn play(e: &mut Engine) {
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
}

fn survivors(e: &Engine) -> Vec<Iid> {
    e.committed().players[1]
        .battle
        .iter()
        .map(|i| i.iid)
        .collect()
}

#[test]
fn each_holder_may_redirect_one_deletion() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KL2".into()],
            vec![
                inst(20, &["T-VIC"]),
                inst(21, &["T-VIC"]),
                inst(22, &["T-DCY"]),
                inst(23, &["T-DCY"]),
            ],
        ),
        &r,
    );
    play(&mut e);
    let DecisionKind::ChooseReaction { options } = &e.decision().unwrap().kind else {
        panic!("reaction menu");
    };
    assert_eq!(
        options.iter().map(|o| o.iid).collect::<Vec<_>>(),
        vec![Some(22), Some(23)]
    );
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 22));
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![21])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
    assert_eq!(survivors(&e), vec![20, 21]);
    assert_eq!(
        e.committed().players[1]
            .trash
            .iter()
            .filter(|c| *c == "T-DCY")
            .count(),
        2
    );
}

#[test]
fn one_holder_selects_either_member_after_payment() {
    let r = reg();
    for saved in [20, 21] {
        let mut e = Engine::new(
            game(
                vec!["T-KL2".into()],
                vec![
                    inst(20, &["T-VIC"]),
                    inst(21, &["T-VIC"]),
                    inst(22, &["T-DCY"]),
                ],
            ),
            &r,
        );
        play(&mut e);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 22));
        let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
            panic!("member choice");
        };
        assert_eq!(options, &[20, 21]);
        let snapshot = serde_json::to_string(&e.snapshot()).unwrap();
        e = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &r);
        assert_eq!(e.answer_choice(Answer::Iids(vec![saved])), StepResult::Idle);
        assert_eq!(survivors(&e), vec![saved]);
    }
}

#[test]
fn declining_the_one_trigger_leaves_both_members_unprotected() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KL2".into()],
            vec![
                inst(20, &["T-VIC"]),
                inst(21, &["T-VIC"]),
                inst(22, &["T-DCY"]),
            ],
        ),
        &r,
    );
    play(&mut e);
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(survivors(&e), vec![22]);
}

#[test]
fn a_prevented_sacrifice_cannot_retry_the_same_trigger() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KL2".into()],
            vec![
                inst(20, &["T-VIC"]),
                inst(21, &["T-VIC"]),
                inst(24, &["T-DCE"]),
            ],
        ),
        &r,
    );
    play(&mut e);
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(survivors(&e), vec![24]);
    assert!(e.committed().players[1].battle[0].suspended);
}

#[test]
fn the_batch_menu_has_each_keyword_copy_and_never_reoffers_a_paid_holder() {
    let r = reg();
    let mut e = Engine::new(
        game(
            vec!["T-KL2".into()],
            vec![
                inst(20, &["T-VIC", "T-FRG"]),
                inst(21, &["T-VIC", "T-FRG"]),
                inst(25, &["T-RSQ"]),
                inst(22, &["T-DCY"]),
            ],
        ),
        &r,
    );
    play(&mut e);
    let DecisionKind::ChooseReaction { options } = &e.decision().unwrap().kind else {
        panic!("reaction menu");
    };
    assert_eq!(options.len(), 4);
    let decoy = options
        .iter()
        .position(|o| o.label == ReactionLabel::Keyword("Decoy".into()))
        .unwrap();
    assert_eq!(
        e.answer_choice(Answer::Number(decoy as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![20])),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseReaction { options } = &e.decision().unwrap().kind else {
        panic!("remaining reactions");
    };
    assert_eq!(options.len(), 2);
    assert!(
        options
            .iter()
            .all(|o| o.label == ReactionLabel::Keyword("Fragment".into()))
    );
    assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(survivors(&e), vec![20, 25]);
    assert_eq!(e.committed().players[1].battle[0].stack().len(), 2);
    assert!(e.committed().players[1].hand.is_empty());
}
