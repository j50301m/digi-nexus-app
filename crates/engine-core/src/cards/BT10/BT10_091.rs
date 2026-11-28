//! BT10-091 Ruli Tsukiyono（月夜野瑠璃） — Green Tamer, play cost 4.
//! (Type line blank in the Q&A oracle and null in the dump → no trait literal asserted here.)
//! Effect:
//!   [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!   [Your Turn] When you attack with a Digimon that has [Angoramon] in its name or is level 5 or
//!     higher, by suspending this Tamer, suspend 1 of your opponent's Digimon with 5000 DP or less.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::bt10_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_091::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt10_091::SUSPEND_TARGET;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid, .. } = &ctx.event else {
        return false;
    };
    if crate::find_instance(ctx.game, iid.clone()).is_none_or(|(owner, _)| owner != ctx.controller)
    {
        return false;
    }
    top_card_def(ctx.game, ctx.registry, iid.clone())
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_ANGORAMON) || d.is_level_at_least(5))
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: fail closed if already suspended.
        if is_suspended(ctx.game, me) {
            return false;
        }
        // §15-7-5: only the suspend cost decides whether to ask — no legal opponent target just
        // leaves the half after the cost with nothing to do.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(5000).suspended(false),
                false,
                &SUSPEND_TARGET,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT10-091",
    name: "月夜野瑠璃",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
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
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When you attack with a Digimon that has [Angoramon] in its name or is level 5 or higher, by suspending this Tamer, suspend 1 of your opponent's Digimon with 5000 DP or less.",
                "【自分のターン】名称に「アンゴラモン」を含むか、Lv.5以上の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、DP5000以下の相手のデジモン1体をレストさせる。",
                "【我方回合】我方名稱包含「安哥拉獸」或Lv.5以上的數碼寶貝攻擊時，使此馴獸師休息，使對方1隻DP值5000以下的數碼寶貝休息。",
                "【我方的回合】当我方名称中包含“安哥拉兽”，或Lv.5或更高等级的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将对方1只DP不高于5000的数码宝贝转换为休息状态。",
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

    static ANGORA: CardDef = CardDef {
        number: "T-ANG",
        name: "アンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL_OPP: CardDef = CardDef {
        number: "T-SOPP",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG_OPP: CardDef = CardDef {
        number: "T-BOPP",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "BT10-091"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    #[test]
    fn attack_with_angoramon_suspends_tamer_and_opp() {
        let reg = Registry::new(vec![&CARD, &ANGORA, &SMALL_OPP, &BIG_OPP]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-091")); // Ruli (unsuspended)
        g.players[0].battle.push(on_field(2, "T-ANG")); // Angoramon attacker
        g.players[1].battle.push(on_field(10, "T-SOPP")); // 5000 DP → suspendable
        g.players[1].battle.push(on_field(11, "T-BOPP")); // 11000 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        options[0]
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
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
            "Ruli suspended (cost)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the 5000 DP opponent Digimon was suspended"
        );
    }

    // §15-7-5 (ruling 99): the opponent's only Digimon is an 11000-DP one, so the suspend half can
    // do nothing — and the cost is still offered. Saying yes really suspends Ruli, nothing on the
    // opponent's side moves, and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_no_le5000_opponent() {
        let reg = Registry::new(vec![&CARD, &ANGORA, &BIG_OPP]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-091"));
        g.players[0].battle.push(on_field(2, "T-ANG"));
        g.players[1].battle.push(on_field(11, "T-BOPP")); // 11000 DP — never a target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the suspend half asks nothing — no ≤5000 DP opponent"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "the 11000-DP Digimon was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn attack_with_small_non_angoramon_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SMALL_OPP]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-091"));
        g.players[0].battle.push(on_field(2, "T-FILL")); // Lv.3, not Angoramon → no trigger
        g.players[1].battle.push(on_field(10, "T-SOPP"));
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a Lv.3 non-Angoramon attacker does not open the window"
        );
    }

    #[test]
    fn security_plays_ruli_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT10-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-091")),
            "Ruli played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the opponent stays unsuspended.
    #[test]
    fn a_suspend_locked_ruli_suspends_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &ANGORA, &SMALL_OPP, &BIG_OPP]);
        let mut g = game();
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT10-091")));
        g.players[0].battle.push(on_field(2, "T-ANG"));
        g.players[1].battle.push(on_field(10, "T-SOPP"));
        g.players[1].battle.push(on_field(11, "T-BOPP"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) {
                        10
                    } else {
                        options[0]
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Ruli")
                .suspended
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the small opponent")
                .suspended,
            "no suspend for an unpaid cost"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT10-091")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
