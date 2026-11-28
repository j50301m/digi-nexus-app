//! Engine-driven assertions shared by real-card tests.

use crate::cards::prelude::{Duration, Filter, Op, Outcome};
use crate::*;

use crate::decision::prompt::catalog::engine_persistent_test_support::AMOUNT;
use crate::decision::prompt::catalog::engine_persistent_test_support::TARGET;

static DP_PRESSURE: CardDef = CardDef {
    number: "TEST-DP-PRESSURE",
    name: "DP pressure",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    color_waiver: Some(|_| true),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let targets = ctx.all_digimons(Filter::any_digimon());
            let iid = ctx.pick_from_iids_prompt(targets, 1, 1, &TARGET)?[0].clone();
            let amount =
                ctx.pick_number_prompt(0, 100_000, NumberSense::AgainstOpponent, &AMOUNT)?;
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -amount,
                duration: Duration::ThisTurn,
            }]))
        },
    })],
    ..CardDef::EMPTY
};

/// The expected DP must be the exact boundary between surviving at 1 DP and rule deletion.
/// The fixture Option applies an ordinary DP effect; no trace or persistent callback is invoked.
/// Only verifies DP: other modifiers need their own behavioral assertions.
/// Use on Main-phase fixtures whose conditions remain stable through Option use and trashing.
pub(crate) fn assert_dp_zero_boundary(game: &Game, registry: &Registry, iid: Iid, expected: i32) {
    assert!(expected > 0);
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .chain([&DP_PRESSURE])
            .collect(),
    );
    for (reduction, survives) in [(expected - 1, true), (expected, false)] {
        let mut g = game.clone();
        g.phase = Phase::Main;
        let player = g.turn;
        let hand_idx = g.players[player].hand.len();
        g.players[player].hand.push(DP_PRESSURE.number.into());
        let mut engine = Engine::new(g, &reg);
        let mut result = engine.act(Action::UseOption { player, hand_idx });
        assert!(
            engine.refusals().is_empty(),
            "DP driver refused: {:?}",
            engine.refusals()
        );
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("decision");
            if matches!(decision.kind, DecisionKind::Optional { .. }) {
                result = engine.resume(Answer::Optional(None));
                continue;
            }
            result = match decision.kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. }
                    if decision.prompt.label.as_ref() == Some(&TARGET) =>
                {
                    engine.answer_choice(Answer::Iids(vec![iid]))
                }
                DecisionKind::ChooseNumber { .. }
                    if decision.prompt.label.as_ref() == Some(&AMOUNT) =>
                {
                    engine.answer_choice(Answer::Number(reduction))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    engine.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected DP boundary decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle, "DP reduction must commit");
        let present = engine
            .committed()
            .players
            .iter()
            .any(|p| p.battle.iter().any(|i| i.iid == iid));
        assert_eq!(
            present, survives,
            "expected {expected} DP, reduced by {reduction}"
        );
        if survives {
            assert_eq!(effective_dp(engine.committed(), &reg, iid), 1);
        }
    }
}

static CARRIER: CardDef = CardDef {
    number: "TEST-PERSISTENT-CARRIER",
    name: "Carrier",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(10),
    ..CardDef::EMPTY
};
static STRONG: CardDef = CardDef {
    number: "TEST-PERSISTENT-STRONG",
    name: "Strong",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    ..CardDef::EMPTY
};
static SMALL: CardDef = CardDef {
    number: "TEST-PERSISTENT-SMALL",
    name: "Small",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(1),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// An unconditional inherited keyword must change its real engine action's result.
/// The same carrier without the source is the negative control.
pub(crate) fn assert_inherited_keyword(card: &'static CardDef, keyword: Property) {
    let reg = Registry::new(vec![card, &CARRIER, &STRONG, &SMALL]);
    for granted in [true, false] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        let stack = if granted {
            vec![card.number.into(), CARRIER.number.into()]
        } else {
            vec![CARRIER.number.into()]
        };
        g.players[0].battle.push(Instance::new(1, stack));
        g.players[0].security = vec![SMALL.number.into(); 3];
        g.players[1].security = vec![SMALL.number.into(); 5];
        for p in &mut g.players {
            p.deck = vec![SMALL.number.into(); 5];
        }
        if matches!(keyword, Property::Reboot | Property::Blocker) {
            g.turn = 1;
            g.memory = -5;
        }
        assert_keyword_outcome(&g, &reg, 1, keyword, granted);
    }
}

/// The caller supplies the keyword condition. Blocker/Reboot run on the opponent's turn;
/// offensive keywords run on the supplied turn. Fixtures must stay valid through that action.
pub(crate) fn assert_keyword_outcome(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    keyword: Property,
    granted: bool,
) {
    if matches!(keyword, Property::Scapegoat | Property::Evade) {
        return assert_keyword_prevents_deletion(game, registry, iid, keyword, granted);
    }
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let owner = g
        .players
        .iter()
        .position(|p| p.battle.iter().any(|i| i.iid == iid))
        .expect("carrier");
    let opponent = 1 - owner;
    let foe_iid = g
        .players
        .iter()
        .flat_map(|p| &p.battle)
        .map(|i| i.iid)
        .max()
        .unwrap_or(0)
        + 1;
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .filter(|d| d.number != STRONG.number && d.number != SMALL.number)
            .chain([&STRONG, &SMALL])
            .collect(),
    );
    if matches!(keyword, Property::Reboot | Property::Blocker) {
        g.turn = opponent;
        g.memory = 0;
    }
    let fixture_turn = g.turn;
    let fixture_turn_count = g.turn_count;
    let carrier = g.players[owner]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap();
    if matches!(keyword, Property::Reboot | Property::Blocker) {
        carrier.suspended = keyword == Property::Reboot;
    } else if matches!(keyword, Property::Retaliation | Property::Barrier)
        && fixture_turn == opponent
    {
        carrier.suspended = true;
    } else {
        assert_eq!(
            fixture_turn, owner,
            "offensive keyword needs the carrier's turn"
        );
        carrier.suspended = false;
        carrier.entered_turn = 0;
        carrier.played_this_turn = false;
    }
    if keyword == Property::Rush {
        carrier.entered_turn = fixture_turn_count;
        carrier.played_this_turn = true;
    }
    let own_security = g.players[owner].security.len();
    if keyword == Property::Barrier {
        assert!(own_security > 0);
    }
    g.players[opponent].security = vec![SMALL.number.into(); 5];
    let action = match keyword {
        Property::Retaliation | Property::Barrier => {
            let mut foe = Instance::new(foe_iid, vec![STRONG.number.into()]);
            foe.suspended = g.turn == owner;
            g.players[opponent].battle.push(foe);
            if g.turn == owner {
                Action::Attack {
                    attacker: iid,
                    target: AttackTarget::Digimon(foe_iid),
                }
            } else {
                Action::Attack {
                    attacker: foe_iid,
                    target: AttackTarget::Digimon(iid),
                }
            }
        }
        Property::Piercing => {
            let mut foe = Instance::new(foe_iid, vec![SMALL.number.into()]);
            foe.suspended = true;
            g.players[opponent].battle.push(foe);
            Action::Attack {
                attacker: iid,
                target: AttackTarget::Digimon(foe_iid),
            }
        }
        Property::Jamming => {
            g.players[opponent].security = vec![STRONG.number.into(); 5];
            Action::Attack {
                attacker: iid,
                target: AttackTarget::Player,
            }
        }
        Property::Raid | Property::Collision => {
            let mut foe = Instance::new(foe_iid, vec![STRONG.number.into()]);
            if keyword == Property::Collision {
                foe.buffs_mut().push(Buff::rule(
                    BuffKind::Keyword(Kw::Blocker),
                    crate::Duration::Permanent,
                ));
            }
            g.players[opponent].battle.push(foe);
            Action::Attack {
                attacker: iid,
                target: AttackTarget::Player,
            }
        }
        Property::Alliance => {
            g.players[owner]
                .battle
                .push(Instance::new(foe_iid, vec![SMALL.number.into()]));
            Action::Attack {
                attacker: iid,
                target: AttackTarget::Player,
            }
        }
        Property::SecurityAttack(_) | Property::Rush => Action::Attack {
            attacker: iid,
            target: AttackTarget::Player,
        },
        Property::Blocker => {
            g.players[opponent]
                .battle
                .push(Instance::new(foe_iid, vec![SMALL.number.into()]));
            Action::Attack {
                attacker: foe_iid,
                target: AttackTarget::Player,
            }
        }
        Property::Reboot => {
            g.phase = Phase::Unsuspend;
            Action::OpenTurn
        }
        _ => panic!("no behavior assertion for {keyword:?}"),
    };
    let mut engine = Engine::new(g, &reg);
    let mut result = engine.act(action);
    for _ in 0..30 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let d = engine.decision().expect("decision");
        if matches!(d.kind, DecisionKind::Optional { .. }) {
            result = engine.resume(Answer::Optional(None));
            continue;
        }
        result = match d.kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => engine.answer_choice(Answer::Bool(
                keyword == Property::Barrier
                    && d.prompt
                        .label
                        .as_ref()
                        .is_some_and(|label| label.en.starts_with("＜Barrier＞:")),
            )),
            DecisionKind::ChooseDigimon { min, .. } if d.prompt.intent == PickIntent::Block => {
                let targets = match keyword {
                    Property::Blocker => vec![iid],
                    Property::Collision => {
                        assert_eq!(*min, u8::from(granted));
                        if granted { vec![foe_iid] } else { vec![] }
                    }
                    _ => vec![],
                };
                engine.answer_choice(Answer::Iids(targets))
            }
            DecisionKind::ChooseDigimon { options, .. }
                if matches!(keyword, Property::Raid | Property::Alliance)
                    && d.prompt.label.as_ref().is_some_and(|label| {
                        label.en.starts_with(if keyword == Property::Raid {
                            "＜Raid＞:"
                        } else {
                            "＜Alliance＞:"
                        })
                    }) =>
            {
                assert!(options.contains(&foe_iid));
                engine.answer_choice(Answer::Iids(vec![foe_iid]))
            }
            DecisionKind::ChooseDigimon { min: 0, .. } => {
                engine.answer_choice(Answer::Iids(vec![]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                engine.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::ChooseMode { labels, .. } if keyword == Property::Reboot => {
                assert_eq!(labels[0].en, "nothing");
                engine.answer_choice(Answer::Number(0))
            }
            other => panic!("unexpected {keyword:?} decision: {other:?}"),
        };
    }
    assert_eq!(result, StepResult::Idle, "{keyword:?} must commit");
    let c = engine.committed();
    let carrier_survived = c.players[owner].battle.iter().any(|i| i.iid == iid);
    match keyword {
        Property::Raid | Property::Collision => {
            assert_eq!(carrier_survived, !granted);
            assert!(c.players[opponent].battle.iter().any(|i| i.iid == foe_iid));
            assert_eq!(
                c.players[opponent].security.len(),
                if granted { 5 } else { 4 }
            );
        }
        Property::Alliance => {
            assert!(carrier_survived);
            assert_eq!(
                c.players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == foe_iid)
                    .unwrap()
                    .suspended,
                granted
            );
            assert_eq!(
                c.players[opponent].security.len(),
                if granted { 3 } else { 4 }
            );
        }
        Property::Rush => {
            assert!(carrier_survived);
            assert_eq!(
                c.players[opponent].security.len(),
                if granted { 4 } else { 5 }
            );
            assert_eq!(engine.refusals().is_empty(), granted);
        }
        Property::Retaliation => {
            assert!(!carrier_survived);
            assert_eq!(
                !c.players[opponent].battle.iter().any(|i| i.iid == foe_iid),
                granted
            );
        }
        Property::Barrier => {
            assert_eq!(carrier_survived, granted);
            assert_eq!(
                c.players[owner].security.len(),
                own_security - usize::from(granted)
            );
        }
        Property::Jamming => {
            assert_eq!(carrier_survived, granted);
            assert_eq!(c.players[opponent].security.len(), 4);
        }
        Property::Piercing => {
            assert!(carrier_survived);
            assert!(!c.players[opponent].battle.iter().any(|i| i.iid == foe_iid));
            assert_eq!(c.players[opponent].security.len() < 5, granted);
        }
        Property::SecurityAttack(n) => {
            assert!(carrier_survived);
            assert_eq!(
                c.players[opponent].security.len() as i32,
                5 - if granted { (1 + n).max(0) } else { 1 }
            );
        }
        Property::Blocker => {
            assert!(carrier_survived);
            assert_eq!(
                c.winner(),
                if !granted && own_security == 0 {
                    Some(opponent)
                } else {
                    None
                }
            );
            assert_eq!(
                c.players[owner].security.len(),
                own_security.saturating_sub(usize::from(!granted))
            );
            assert_eq!(
                c.players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .suspended,
                granted
            );
        }
        Property::Reboot => assert_eq!(
            c.players[owner]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .unwrap()
                .suspended,
            !granted
        ),
        _ => unreachable!(),
    }
}

pub(crate) fn assert_inherited_dp(card: &'static CardDef, turn: TurnScope, bonus: i32) {
    let reg = Registry::new(vec![card, &CARRIER]);
    for current_turn in [0, 1] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = current_turn;
        g.players[0].battle.push(Instance::new(
            1,
            vec![card.number.into(), CARRIER.number.into()],
        ));
        let active = match turn {
            TurnScope::Always | TurnScope::Unmarked => true,
            TurnScope::YourTurn => current_turn == 0,
            TurnScope::OpponentTurn => current_turn == 1,
        };
        assert_dp_zero_boundary(&g, &reg, 1, 6000 + if active { bonus } else { 0 });
        g.players[0].battle[0] = Instance::new(1, vec![CARRIER.number.into()]);
        assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}

use crate::decision::prompt::catalog::engine_persistent_test_support::REMOVAL;
static REMOVER: CardDef = CardDef {
    number: "TEST-PERSISTENT-REMOVER",
    card_type: CardType::Digimon,
    dp: CardNumber::new(3000),
    effects: &[Effect::new(
        When::WhenAnyDigimonAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let ids = ctx.all_digimons(Filter::any_digimon().card_type(None));
                let iid = ctx.pick_from_iids_prompt(ids, 1, 1, &TARGET)?[0].clone();
                let mode = ctx.pick_number_prompt(0, 1, NumberSense::AgainstOpponent, &REMOVAL)?;
                Ok(Outcome::Sequence(vec![if mode == 0 {
                    Op::Delete { iid }
                } else {
                    Op::ReturnToHand { iid }
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// An opponent Digimon attempts removal during the supplied turn, without changing the target's posture.
pub(crate) fn assert_removal_immunity(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    returns_to_hand: bool,
    protected: bool,
) {
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let owner = g
        .players
        .iter()
        .position(|p| p.battle.iter().any(|i| i.iid == iid))
        .unwrap();
    let next = g
        .players
        .iter()
        .flat_map(|p| &p.battle)
        .map(|i| i.iid)
        .max()
        .unwrap()
        + 1;
    g.players[1 - owner]
        .battle
        .push(Instance::new(next, vec![REMOVER.number.into()]));
    let fixture_turn = g.turn;
    g.players[fixture_turn]
        .battle
        .push(Instance::new(next + 1, vec![SMALL.number.into()]));
    let fixture_turn = g.turn;
    g.players[1 - fixture_turn].security = vec![SMALL.number.into(); 5];
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .chain([&REMOVER, &SMALL])
            .collect(),
    );
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::Attack {
        attacker: next + 1,
        target: AttackTarget::Player,
    });
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().unwrap();
        if matches!(d.kind, DecisionKind::Optional { .. }) {
            step = e.resume(Answer::Optional(None));
            continue;
        }
        step = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { .. } if d.prompt.label.as_ref() == Some(&TARGET) => {
                e.answer_choice(Answer::Iids(vec![iid]))
            }
            DecisionKind::ChooseNumber { .. } if d.prompt.label.as_ref() == Some(&REMOVAL) => {
                e.answer_choice(Answer::Number(i32::from(returns_to_hand)))
            }
            DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected removal decision: {other:?}"),
        };
    }
    assert_eq!(step, StepResult::Idle);
    assert_eq!(e.refusals().is_empty(), !protected);
    assert_eq!(
        e.committed().players[owner]
            .battle
            .iter()
            .any(|i| i.iid == iid),
        protected
    );
}

static SECURITY_DRAW: CardDef = CardDef {
    number: "TEST-PERSISTENT-SECURITY",
    card_type: CardType::Option,
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

pub(crate) fn assert_security_suppressed(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    suppressed: bool,
) {
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let owner = g.turn;
    let carrier = g.players[owner]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap();
    carrier.suspended = false;
    carrier.entered_turn = 0;
    carrier.played_this_turn = false;
    let foe = 1 - owner;
    let hand = g.players[foe].hand.len();
    g.players[foe].security = vec![SECURITY_DRAW.number.into()];
    g.players[foe].deck = vec![SMALL.number.into(); 5];
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .chain([&SECURITY_DRAW, &SMALL])
            .collect(),
    );
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::Attack {
        attacker: iid,
        target: AttackTarget::Player,
    });
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        step = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
            DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected security decision: {other:?}"),
        };
    }
    assert_eq!(step, StepResult::Idle);
    assert!(e.refusals().is_empty());
    assert!(e.committed().players[foe].security.is_empty());
    assert_eq!(
        e.committed().players[foe].hand.len(),
        hand + usize::from(!suppressed)
    );
}

static CAP_HOST: CardDef = CardDef {
    number: "TEST-CAP-HOST",
    card_type: CardType::Digimon,
    dp: CardNumber::new(6000),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
                let ids = ctx.all_digimons(Filter::opponent_digimon().max_dp(cap));
                Ok(Outcome::Sequence(
                    ids.into_iter().map(|iid| Op::Delete { iid }).collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

pub(crate) fn assert_deletion_cap(card: &'static CardDef, bonus: i32) {
    let reg = Registry::new(vec![card, &CAP_HOST, &CARRIER, &SMALL]);
    for source in [true, false] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        let stack = if source {
            vec![card.number.into(), CAP_HOST.number.into()]
        } else {
            vec![CAP_HOST.number.into()]
        };
        g.players[0].battle.push(Instance::new(1, stack));
        for (iid, dp) in [(2, 3000 + bonus), (3, 3001 + bonus)] {
            let mut foe = Instance::new(iid, vec![CARRIER.number.into()]);
            foe.buffs_mut().push(Buff::rule(
                BuffKind::Dp(dp - 6000),
                crate::Duration::Permanent,
            ));
            g.players[1].battle.push(foe);
        }
        g.players[1].security = vec![SMALL.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: AttackTarget::Player
            }),
            StepResult::Idle
        );
        assert!(e.refusals().is_empty());
        assert_eq!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            !source
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 3));
    }
}

fn decline_optional(engine: &mut Engine<'_>, mut step: StepResult) {
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        step = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => {
                engine.answer_choice(Answer::Bool(false))
            }
            DecisionKind::ChooseDigimon { min: 0, .. } => {
                engine.answer_choice(Answer::Iids(vec![]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                engine.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::ChooseMode { labels, .. } if labels[0].en == "nothing" => {
                engine.answer_choice(Answer::Number(0))
            }
            other => panic!("unexpected fixture decision: {other:?}"),
        };
    }
    assert_eq!(step, StepResult::Idle);
}

pub(crate) fn assert_attack_allowed(game: &Game, registry: &Registry, iid: Iid, allowed: bool) {
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let fixture_turn = g.turn;
    let carrier = g.players[fixture_turn]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap();
    carrier.suspended = false;
    carrier.entered_turn = 0;
    carrier.played_this_turn = false;
    let foe = 1 - g.turn;
    g.players[foe].security = vec![SMALL.number.into(); 5];
    let reg = Registry::new(registry.all().iter().copied().chain([&SMALL]).collect());
    let mut e = Engine::new(g, &reg);
    let step = e.act(Action::Attack {
        attacker: iid,
        target: AttackTarget::Player,
    });
    decline_optional(&mut e, step);
    assert_eq!(e.refusals().is_empty(), allowed);
    assert_eq!(e.committed().players[foe].security.len() < 5, allowed);
}

pub(crate) fn assert_unsuspend_allowed(game: &Game, registry: &Registry, iid: Iid, allowed: bool) {
    let mut g = game.clone();
    g.phase = Phase::Unsuspend;
    g.memory = 0;
    let owner = g.turn;
    g.players[owner]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap()
        .suspended = true;
    g.players[owner].deck = vec![SMALL.number.into(); 5];
    let reg = Registry::new(registry.all().iter().copied().chain([&SMALL]).collect());
    let mut e = Engine::new(g, &reg);
    let step = e.act(Action::OpenTurn);
    decline_optional(&mut e, step);
    assert_eq!(
        e.committed().players[owner]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .unwrap()
            .suspended,
        !allowed
    );
}

fn assert_keyword_prevents_deletion(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    keyword: Property,
    granted: bool,
) {
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let owner = g
        .players
        .iter()
        .position(|p| p.battle.iter().any(|i| i.iid == iid))
        .unwrap();
    let next = g
        .players
        .iter()
        .flat_map(|p| &p.battle)
        .map(|i| i.iid)
        .max()
        .unwrap()
        + 1;
    g.players[owner]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap()
        .suspended = false;
    g.players[owner]
        .battle
        .push(Instance::new(next, vec![SMALL.number.into()]));
    g.players[1 - owner]
        .battle
        .push(Instance::new(next + 1, vec![REMOVER.number.into()]));
    let fixture_turn = g.turn;
    g.players[fixture_turn]
        .battle
        .push(Instance::new(next + 2, vec![SMALL.number.into()]));
    // Preserve security-zone grants: the disposable attacker instead battles the other fixture.
    let target = if g.turn == owner { next + 1 } else { next };
    let fixture_turn = g.turn;
    g.players[1 - fixture_turn]
        .battle
        .iter_mut()
        .find(|i| i.iid == target)
        .unwrap()
        .suspended = true;
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .filter(|d| d.number != SMALL.number)
            .chain([&REMOVER, &SMALL])
            .collect(),
    );
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::Attack {
        attacker: next + 2,
        target: AttackTarget::Digimon(target),
    });
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().unwrap();
        if matches!(d.kind, DecisionKind::Optional { .. }) {
            step = e.resume(Answer::Optional(None));
            continue;
        }
        step = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { .. } if d.prompt.label.as_ref() == Some(&TARGET) => {
                e.answer_choice(Answer::Iids(vec![iid]))
            }
            DecisionKind::ChooseNumber { .. } if d.prompt.label.as_ref() == Some(&REMOVAL) => {
                e.answer_choice(Answer::Number(0))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => {
                e.answer_choice(Answer::Bool(d.prompt.label.as_ref().is_some_and(|l| {
                    l.en.starts_with(if keyword == Property::Evade {
                        "＜Evade＞:"
                    } else {
                        "＜Scapegoat＞:"
                    })
                })))
            }
            DecisionKind::ChooseDigimon { options, .. }
                if keyword == Property::Scapegoat
                    && d.prompt
                        .label
                        .as_ref()
                        .is_some_and(|l| l.en.starts_with("＜Scapegoat＞:")) =>
            {
                assert!(options.contains(&next));
                e.answer_choice(Answer::Iids(vec![next]))
            }
            DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected protection decision: {other:?}"),
        };
    }
    assert_eq!(step, StepResult::Idle);
    let carrier = e.committed().players[owner]
        .battle
        .iter()
        .find(|i| i.iid == iid);
    assert_eq!(carrier.is_some(), granted);
    if keyword == Property::Evade && granted {
        assert!(carrier.unwrap().suspended);
    }
    if keyword == Property::Scapegoat && granted {
        assert!(
            e.events().iter().any(|event| matches!(
                event,
                ClientEvent::Deleted { card, cause: Cause::Effect, .. }
                    if card.iid == Some(next)
            )),
            "the selected sacrifice must pay the effect deletion cost"
        );
    }
}

pub(crate) fn assert_block_prevented(game: &Game, registry: &Registry, iid: Iid, prevented: bool) {
    let mut g = game.clone();
    g.phase = Phase::Main;
    g.turn_count = g.turn_count.max(2);
    let owner = g.turn;
    let carrier = g.players[owner]
        .battle
        .iter_mut()
        .find(|i| i.iid == iid)
        .unwrap();
    carrier.suspended = false;
    carrier.entered_turn = 0;
    carrier.played_this_turn = false;
    let foe_iid = g
        .players
        .iter()
        .flat_map(|p| &p.battle)
        .map(|i| i.iid)
        .max()
        .unwrap()
        + 1;
    let mut foe = Instance::new(foe_iid, vec![STRONG.number.into()]);
    foe.buffs_mut().push(Buff::rule(
        BuffKind::Keyword(Kw::Blocker),
        crate::Duration::Permanent,
    ));
    g.players[1 - owner].battle.push(foe);
    g.players[1 - owner].security = vec![SMALL.number.into(); 5];
    let reg = Registry::new(
        registry
            .all()
            .iter()
            .copied()
            .chain([&STRONG, &SMALL])
            .collect(),
    );
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::Attack {
        attacker: iid,
        target: AttackTarget::Player,
    });
    let mut block_offered = false;
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().unwrap();
        if matches!(d.kind, DecisionKind::Optional { .. }) {
            step = e.resume(Answer::Optional(None));
            continue;
        }
        step = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } if d.prompt.intent == PickIntent::Block => {
                assert!(options.contains(&foe_iid));
                block_offered = true;
                e.answer_choice(Answer::Iids(vec![foe_iid]))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
            DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected block decision: {other:?}"),
        };
    }
    assert_eq!(step, StepResult::Idle);
    assert_eq!(block_offered, !prevented);
    assert_eq!(
        e.committed().players[1 - owner].security.len() < 5,
        prevented
    );
}

pub(crate) fn assert_collision_grants_blocker(card: &'static CardDef) {
    let reg = Registry::new(vec![card, &STRONG, &SMALL]);
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![card.number.into()]));
    g.players[1]
        .battle
        .push(Instance::new(2, vec![STRONG.number.into()]));
    g.players[1].security = vec![SMALL.number.into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: AttackTarget::Player
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().unwrap();
    assert_eq!(d.prompt.intent, PickIntent::Block);
    assert!(
        matches!(&d.kind, DecisionKind::ChooseDigimon { options, min: 1, .. } if options == &[2])
    );
    for viewer in [0, 1] {
        let view = player_view(e.game(), viewer, &reg).expect("board query settles");
        assert!(view.players[1].battle[0].modifiers.iter().any(|m| matches!(
            m, ModifierView::Keyword { name, .. } if name == "Blocker"
        )));
    }
    let step = e.answer_choice(Answer::Iids(vec![2]));
    decline_optional(&mut e, step);
    assert!(e.committed().players[0].battle.is_empty());
    assert_eq!(e.committed().players[1].security.len(), 1);
}
