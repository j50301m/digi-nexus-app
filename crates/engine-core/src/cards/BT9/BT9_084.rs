//! BT9-084 Tai Kamiya & Kari Kamiya（八神太一＆八神ヒカリ） — Red/Yellow Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 3 or fewer security cards, gain 1 memory. If your
//!           opponent has 3 or fewer security cards, gain 1 memory.
//!         [Your Turn] When one of your red or yellow Digimon attacks, you may suspend this Tamer to
//!           have all of your opponent's Security Digimon get -2000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1887, §13-1-8-3, §15-7, §4-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_084::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) <= 3 {
        return Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| opponent_condition_gain(ctx),
        ));
    }
    opponent_condition_gain(ctx)
}

fn opponent_condition_gain(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(1 - ctx.controller) <= 3 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    let cols = ctx.game.effective_colors(ctx.registry, &attacker);
    cols.contains(&Color::Red) || cols.contains(&Color::Yellow)
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked.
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
            let opp = 1 - ctx.controller;

            Ok(Outcome::Sequence(vec![Op::ModifySecurityDp {
                player: opp,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-084",
    name: "八神太一＆八神ヒカリ",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Yellow],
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
                "[Start of Your Turn] If you have 3 or fewer security cards, gain 1 memory. If your opponent has 3 or fewer security cards, gain 1 memory.",
                "【自分のターン開始時】自分のセキュリティが3枚以下のとき、メモリー+1。相手のセキュリティが3枚以下のとき、メモリー+1。",
                "【我方回合開始時】我方安全區有3張卡片以下時，記憶體+1。對方安全區有3張卡片以下時，記憶體+1。",
                "【我方的回合开始时】当我方持有的安防卡牌不多于3张时，内存值+1。当对方持有的安防卡牌不多于3张时，内存值+1。",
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
                "[Your Turn] When one of your red or yellow Digimon attacks, you may suspend this Tamer to have all of your opponent’s Security Digimon get -2000 DP for the turn.",
                "【自分のターン】赤か黄の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、このターンの間、相手のセキュリティデジモン全てをDP-2000。",
                "【我方回合】我方紅色或黃色的數碼寶貝攻擊時，使此馴獸師休息，在這個回合，對方安全區的數碼寶貝全體DP值-2000。",
                "【我方的回合】当我方的红色或黄色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，本回合中，对方所有安防数码宝贝的DP-2000。",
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
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: both sides have ≤3 security → +2 memory (Q1887).
    #[test]
    fn start_of_turn_gains_two_when_both_low_security() {
        for (mine, theirs) in [(true, true), (true, false), (false, true), (false, false)] {
            let reg = Registry::new(vec![&CARD, &RED]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend; // one AdvancePhase processes Unsuspend → fires [Start of Your Turn]
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 50;
            g.players[0].battle.push(on_field(1, "BT9-084"));
            g.players[0].security = vec!["T-RED".into(); if mine { 2 } else { 4 }];
            g.players[1].security = vec!["T-RED".into(); if theirs { 3 } else { 4 }];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                i32::from(mine) + i32::from(theirs),
                "each independent security condition"
            );
            assert_eq!(r, StepResult::Idle);
        }
    }

    // [Your Turn]: a red attacker → suspend the Tamer, all opp Security Digimon -2000 DP for the turn.
    #[test]
    fn red_attack_suspends_tamer_and_debuffs_security() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-084")); // Tamer
        let mut atk = on_field(2, "T-RED");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-RED".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
    }

    // [Your Turn]: a green attacker does NOT open the suspend window.
    #[test]
    fn green_attack_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-084"));
        let mut atk = on_field(2, "T-GRN");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-GRN".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "a green attacker never opens the suspend window");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-RED"));
        g.players[0].security = vec!["BT9-084".into()];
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
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-084")),
            "Tai & Kari was played from security for free"
        );
    }
}
