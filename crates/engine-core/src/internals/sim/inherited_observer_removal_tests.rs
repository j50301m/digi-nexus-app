//! §15-4-4 Pending Activation: a triggered effect whose card LOSES the effect
//! before activation can no longer activate. The field case (user replay `718efe1c` frame
//! 37): an inherited retarget box triggered at the attack declaration, then the attacker's
//! own [When Attacking] effect trashed that digivolution card out of the defender's stack —
//! the pending must be silently dropped, not asked.

use crate::*;

fn inst(iid: Iid, stack: &[&str], suspended: bool) -> Instance {
    Instance {
        iid,
        stack: stack
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

static GATE: PromptRef = PromptRef::new("retarget?", "retarget?", "retarget?", "retarget?");

// The digivolution card carrying the observer box — an EX12-055/056-shaped inherited
// "[All Turns] when an opponent Digimon attacks, you may switch the target to this Digimon".
static UNDER: CardDef = CardDef {
    number: "T-UNDER99",
    name: "T-UNDER99",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(me),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The attacker whose [When Attacking] strips the defender host's digivolution cards —
// the EX12-017 shape, with the target hardwired for the fixture (iid 2's bottom card).
static STRIPPER: CardDef = CardDef {
    number: "T-STRIP99",
    name: "T-STRIP99",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashBottomDigivolution {
                        iid: ctx.game.test_reference(2),
                        count: Declared::Fixed(1),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The control attacker: same statline, no stripping.
static VANILLA_ATK: CardDef = CardDef {
    number: "T-VATK99",
    name: "T-VATK99",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    ..CardDef::EMPTY
};

static HOST: CardDef = CardDef {
    number: "T-HOST99",
    name: "T-HOST99",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};

/// Board: p1 (turn player) attacks the player with `attacker`; p0's HOST carries UNDER as a
/// digivolution card (the observer box's home).
fn game(attacker: &'static CardDef) -> (Game, Registry) {
    let reg = Registry::new(vec![&UNDER, &STRIPPER, &VANILLA_ATK, &HOST]);
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = -5;
    g.next_iid = 100;
    g.players[0].deck = vec!["T-HOST99".into(); 3];
    g.players[0].security = vec!["T-HOST99".into(), "T-HOST99".into()];
    g.players[0]
        .battle
        .push(inst(2, &["T-UNDER99", "T-HOST99"], false));
    g.players[1].deck = vec!["T-HOST99".into(); 3];
    g.players[1].security = vec!["T-HOST99".into()];
    g.players[1].battle.push(inst(1, &[attacker.number], false));
    (g, reg)
}

// Control: with a vanilla attacker the box stays owned, so the defender IS asked its gate —
// the fixture's trigger provably works (no vacuous pass).
#[test]
fn owned_inherited_observer_still_asks_its_gate() {
    let (g, reg) = game(&VANILLA_ATK);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::AwaitDecision, "the observer gate must ask");
    let d = e.decision().expect("gate");
    assert_eq!(d.chooser, 0, "the box belongs to the defender");
    assert!(matches!(d.kind, DecisionKind::YesNo), "got {:?}", d.kind);
}

// §15-4-4: the attacker's [When Attacking] trashes UNDER out of the stack BEFORE the pending
// observer resolves — the host lost the box, so the gate must never be asked. Revert the
// `pending_still_owned` check → the gate is asked (chooser 0) → this fails.
#[test]
fn stripped_inherited_observer_can_no_longer_activate() {
    let (g, reg) = game(&STRIPPER);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    for _ in 0..12 {
        if r != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().expect("decision").clone();
        assert_ne!(
            (d.chooser, matches!(d.kind, DecisionKind::YesNo)),
            (0, true),
            "the stripped box's gate was asked — §15-4-4 pending must have been dropped"
        );
        // Anything else (a pending picker etc.) takes the default path.
        r = match d.kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Indices(vec![0])),
        };
    }
    assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 2),
        "no retarget happened — the host never became the attack target"
    );
    assert_eq!(
        c.players[0].battle[0].stack(),
        vec!["T-HOST99".to_string()],
        "the digivolution card was stripped"
    );
}
