//! BT11-104 Buster Dive（バスターダイブ） — Green Option, play cost 4.
//! Effect: When you would use this card, if you have a green Tamer in play, reduce the cost by 1.
//!         [Main] 1 of your Digimon gets +5000 DP and gains ＜Rush＞ for the turn. (This Digimon may
//!           attack the turn it was played.) Then, 1 of your Digimon may attack your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q2132.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_104::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt11_104::BOOST_PICK;

/// `play_cost_mods`: −1 while the controller has a green Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    if controls_green_tamer(pctx.game, pctx.registry, pctx.controller) {
        1
    } else {
        0
    }
}

fn main_buster_dive(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // 1. 1 of your Digimon gets +5000 DP and ＜Rush＞ for the turn.
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BOOST_PICK)? {
        ops.push(Op::ModifyDp {
            iid: iid.clone(),
            delta: 5000,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        return attack_after_boost(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        attack_after_boost(ctx)
    }))
}

fn attack_after_boost(ctx: &Ctx) -> RunResult {
    let attackers: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Digimon))
        .collect();
    let attacker = match attackers.as_slice() {
        [] => return Ok(Outcome::Nothing),
        [only] => only.clone(),
        _ => {
            let Some(iid) = ctx
                .pick_from_iids_prompt(attackers, 1, 1, &ATTACKER_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            iid
        }
    };
    // The shared Digimon-target pick carries the may; no extra activation gate.
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: false,
    }]))
}

fn security_add_self(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-104",
    name: "バスターダイブ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】将此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gets +5000 DP and gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.) Then, 1 of your Digimon may attack your opponent's Digimon.",
                "【メイン】このターンの間、自分のデジモン1体をDP+5000し、≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。その後、自分のデジモン1体で相手のデジモンにアタックできる。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+5000，並獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。之後，可使用我方1隻數碼寶貝攻擊對方的數碼寶貝。",
                "【主要】本回合中，我方1只数码宝贝的DP+5000，并获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。此后，可以用我方的1只数码宝贝攻击对方数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buster_dive(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "Green Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    static GRN_DIGI: CardDef = CardDef {
        number: "T-GD",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool, played_this_turn: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()])
            .with_suspended(suspended)
            .with_played_this_turn(played_this_turn)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GRN_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-GT", false, false));
        assert_eq!(reduction(&g), 1);
    }

    // The boost resolves first: freshly played iid 1 gains Rush and becomes an attacker.
    #[test]
    fn main_boosts_and_optional_digimon_attack() {
        let reg = Registry::new(vec![&CARD, &GRN_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-104".into()];
        // a freshly-played friendly Digimon (would be summoning-sick without ＜Rush＞) — the boost target.
        g.players[0].battle.push(inst(1, "T-GD", false, true));
        g.players[0].battle.push(inst(2, "T-GD", false, false)); // §4-22 colour + the settled attacker
        // Q2132: only a SUSPENDED opponent Digimon is a legal target for this attack.
        g.players[1].battle.push(inst(10, "T-FOE", true, false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // boost pick (options [1,2]): target the fresh iid 1.
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // do the attack
                // The attacker and then the opponent-Digimon target use the actual boosted board.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The boost target got +5000 DP for the turn (5000 → 10000).
        assert_eq!(crate::effective_dp(c, &reg, 1), 10000, "+5000 DP applied");
        // The boosted 10000-DP attacker (iid 1) beat the suspended 4000 FOE → FOE deleted,
        // attacker suspended.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacked opponent Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "newly boosted attacker (iid 1) suspended after attacking"
        );
    }

    // [Main]: declining the attack still boosts.
    #[test]
    fn main_boost_then_decline_attack() {
        let reg = Registry::new(vec![&CARD, &GRN_DIGI, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-104".into()];
        g.players[0].battle.push(inst(1, "T-GD", false, false));
        g.players[1].battle.push(inst(10, "T-FOE", true, false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut declined = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    declined = true;
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 10000);
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(declined, "a genuinely legal attack was declined");
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "still boosted +5000"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no attack → opponent survives"
        );
    }

    // [Security]: add this card to its owner's hand.
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-FOE", false, false)); // p1 attacker
        g.players[0].security = vec!["BT11-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT11-104"),
            "[Security] added the Option to hand"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real `UseOption` — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-104".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, "T-CTAM", false, false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (4 - 1), "printed 4 − 1 paid");
    }

    #[test]
    fn fresh_rush_allows_the_new_digimon_to_attack_across_zero() {
        let reg = Registry::new(vec![&CARD, &GRN_DIGI, &FOE]);
        let mut g = game();
        g.memory = 1;
        g.players[0].hand = vec!["BT11-104".into()];
        g.players[0].battle.push(inst(1, "T-GD", false, true));
        g.players[1].battle.push(inst(10, "T-FOE", true, false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1]));
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "new Rush must enable the effect attack"
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 10000);
        assert!(crate::has_keyword(e.game(), &reg, 1, Property::Rush));
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected attack question {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
        );
        assert_eq!(e.committed().memory, -3);
    }
}
