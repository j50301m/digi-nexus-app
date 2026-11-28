//! BT15-093 Celestial Arrow（ホーリーアロー） — Option / Yellow / play 5
//! [Effect]
//!   [Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, by trashing the top or
//!     bottom card of your security stack, 1 of your opponent's Digimon gets -6000 DP for the turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2590 — both -6000 may target the SAME Digimon (total -12000). The second is gated by the
//!   §15-7 "by trashing the top or bottom of your OWN security" cost.
//!
//! Whole-card ownership: `[Main]` (`ActiveAt::Hand`) and `[Security]` share one body.
//! - First -6000: mandatory when an opponent Digimon exists (`Op::ModifyDp { -6000, ThisTurn }`).
//! - Then the §15-7 cost: "by trashing the top OR bottom card of your security stack" — a labeled
//!   yes/no gate (offered only when you have ≥1 security card), then a top/bottom choice (only when
//!   both exist; forced when the stack has exactly one), then a SECOND -6000 (Q2590: may repeat the
//!   same target). Declining / empty security ⇒ the second -6000 doesn't happen.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_093::FIRST_PICK;

use crate::decision::prompt::catalog::bt15_093::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_093::MODE_TOP;
use crate::decision::prompt::catalog::bt15_093::SECOND_PICK;
use crate::decision::prompt::catalog::bt15_093::TOP_BOTTOM;

static MAIN_TWO_DP_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // First -6000 (mandatory when a target exists).
        if let Some(t1) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &FIRST_PICK)? {
            ops.push(Op::ModifyDp {
                iid: t1,
                delta: -6000,
                duration: Duration::ThisTurn,
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
            may_decline: true,
            prompt: &TOP_BOTTOM,
            top_label: &MODE_TOP,
            bottom_label: &MODE_BOTTOM,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // The second -6000 (Q2590: may be the SAME target as the first).
            let Some(t2) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECOND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: t2,
                delta: -6000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-093",
    name: "ホーリーアロー",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, by trashing the top or bottom card of your security stack, 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-6000。その後、自分のセキュリティを上か下から1枚破棄することで、ターン終了まで、相手のデジモン1体をDP-6000。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，從我方安全區上面或下面廢除1張卡片，在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【主要】直到回合结束为止，对方1只数码宝贝的DP-6000。此后，可丢弃我方安防区最上方或最下方的1张卡牌，直到回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_TWO_DP_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_TWO_DP_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: -6000 to the same target twice (Q2590) = -12000, paying the security trash cost.
    #[test]
    fn two_minus_6000_same_target_via_security_trash() {
        let reg = Registry::new(vec![&CARD, &YEL3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y3")); // yellow §4-22
        g.players[0].hand = vec!["BT15-093".into()];
        g.players[0].security = vec!["T-Y3".into(), "T-Y3".into()]; // top + bottom both exist
        g.players[1].battle.push(inst(10, "T-FOE")); // 12000 DP
        let sec_before = 2;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // both → iid 10
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // trash top
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 10),
            12000 - 12000,
            "-6000 twice = -12000 on the same target"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "one security card trashed (the cost)"
        );
    }

    // [Security]: activate this card's [Main] effect (shares the same handler as [Main]). Only this
    // one card was in security, so after the §13-1 check pops it the remaining stack is empty — only
    // the first -6000 fires (the second's trash-cost can't be paid).
    #[test]
    fn security_activates_main_first_minus_6000() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE")); // attacker, 12000 DP
        g.players[0].security = vec!["BT15-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 1),
            12000 - 6000,
            "[Security] activated the [Main] effect: the first -6000 fired"
        );
    }

    // [Main]: with no security stack, only the first -6000 happens (can't pay the second's cost).
    #[test]
    fn only_first_minus_6000_without_security() {
        let reg = Registry::new(vec![&CARD, &YEL3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y3"));
        g.players[0].hand = vec!["BT15-093".into()];
        // no security
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 10),
            12000 - 6000,
            "only the first -6000 (no security to pay)"
        );
    }
    #[test]
    fn first_dp_is_applied_before_optional_cost_without_mid_effect_rule_deletion() {
        static SIX: CardDef = CardDef {
            number: "T-SIX93",
            name: "Six",
            card_type: CardType::Digimon,
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL3, &SIX]);
        for pay in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.players[0].battle.push(inst(1, YEL3.number));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec![YEL3.number.into()];
            g.players[1].battle.push(inst(10, SIX.number));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TOP_BOTTOM.text())
            );
            assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
            assert_eq!(effective_dp(e.game(), &reg, 10), 0);
            let mut result = e.answer_choice(Answer::Number(if pay { 0 } else { 1 }));
            if pay {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(
                    matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10))
                );
                result = e.answer_choice(Answer::Iids(vec![10]));
            }
            assert_eq!(result, StepResult::Idle);
            assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            assert_eq!(e.committed().players[0].security.len(), usize::from(!pay));
        }
    }
}
