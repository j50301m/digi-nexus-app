//! BT6-089 T.K. Takaishi & Kari Kamiya（高石タケル＆八神ヒカリ） — Yellow Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have fewer security cards than your opponent, gain 2 memory.
//!         [Your Turn] When one of your yellow Digimon attacks, you may suspend this Tamer to have
//!           1 of your opponent's Digimon get -1000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: Q1479, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_089::DP_PICK;
use crate::decision::prompt::catalog::bt6_089::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let my_sec = ctx.game.security_len(me);
    let opp_sec = ctx.game.security_len(opp);
    // Q1479: strictly fewer — a tie does NOT activate.
    if my_sec >= opp_sec {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: me,
        delta: 2,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    if crate::find_instance(ctx.game, attacker.clone()).is_none_or(|(p, _)| p != ctx.controller) {
        return false;
    }
    {
        ctx.game
            .effective_colors(ctx.registry, attacker)
            .contains(&Color::Yellow)
    }
}

const ON_YELLOW_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended Tamer (or one under a "can't suspend" lock) can't pay.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -1000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-089",
    name: "高石タケル＆八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have fewer security cards than your opponent, gain 2 memory.",
                "【自分のターン開始時】自分のセキュリティの枚数が相手のセキュリティより少ないとき、メモリーを+2する。",
                "【我方回合開始時】我方安全區的卡片張數少於對方安全區的卡片張數時，記憶體+2。",
                "【我方的回合开始时】当我方安防卡牌张数少于对方的安防卡牌时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your yellow Digimon attacks, you may suspend this Tamer to have 1 of your opponent's Digimon get -1000 DP for the turn.",
                "【自分のターン】黄の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このターンの間、相手のデジモン1体のDPを-1000する。",
                "【我方回合】我方的黃色數碼寶貝攻擊時，使此馴獸師休息，在這個回合，對方1隻數碼寶貝的DP值-1000。",
                "【我方的回合】当我方的黄色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，本回合中，对方1只数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_YELLOW_ATTACKS_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: fewer security (1 < 2) → gain 2 memory.
    #[test]
    fn start_of_turn_fewer_security_gains_two() {
        let reg = Registry::new(vec![&CARD, &YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-089"], false));
        g.players[0].security = vec!["T-YEL".into()]; // 1
        g.players[1].security = vec!["T-YEL".into(), "T-YEL".into()]; // 2
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
    }

    // Q1479: a TIE in security count does NOT trigger.
    #[test]
    fn start_of_turn_tie_does_not_gain() {
        let reg = Registry::new(vec![&CARD, &YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-089"], false));
        g.players[0].security = vec!["T-YEL".into(), "T-YEL".into()];
        g.players[1].security = vec!["T-YEL".into(), "T-YEL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "tie → no memory");
    }

    // [Your Turn]: a yellow Digimon attacks → suspend this Tamer to give an opp Digimon -1000 DP.
    #[test]
    fn yellow_attack_suspends_tamer_for_minus_dp() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-YEL"], false)); // the yellow attacker
        g.players[0].battle.push(stack_of(9, &["BT6-089"], false)); // the Tamer
        g.players[1].battle.push(stack_of(20, &["T-OPP"], true)); // a suspended opp target
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else if matches!(d.kind, DecisionKind::ChooseDigimon { .. })
                && d.prompt.label.as_ref() == Some(&DP_PICK)
            {
                e.answer_choice(Answer::Iids(vec![20]))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(saw_gate, "the suspend gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "the Tamer suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            5000 - 1000,
            "the opp Digimon got -1000 DP"
        );
    }

    // A BLUE Digimon attacking does NOT offer the gate (the line is yellow-only).
    #[test]
    fn blue_attack_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &BLUE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-BLU"], false));
        g.players[0].battle.push(stack_of(9, &["BT6-089"], false));
        g.players[1].battle.push(stack_of(20, &["T-OPP"], true));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if e.decision().expect("decision").prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "a blue attacker gives no gate");
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(stack_of(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT6-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT6-089".to_string()])
        );
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when the opponent has
    // no Digimon to debuff. Opting in really suspends the Tamer, the debuff half finds nothing, and
    // no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-YEL"], false)); // the yellow attacker
        g.players[0].battle.push(stack_of(9, &["BT6-089"], false)); // the Tamer
        g.players[1].security = vec!["T-OPP".into()]; // nothing on the opponent's board
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                e.answer_choice(Answer::Bool(true))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the cost really was paid — the Tamer suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
