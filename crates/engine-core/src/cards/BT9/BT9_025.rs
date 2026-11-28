//! BT9-025 TeslaJellymon（テスラジェリーモン） — Blue Digimon, Lv.4, DP 6000, play cost 5, Champion, [Mollusk], Data.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [End of Attack][Once Per Turn] You may trash 2 cards in your hand to unsuspend this
//!         Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_025::TRASH_PICK;
use crate::decision::prompt::catalog::bt9_025::UNSUSPEND_GATE;

static END_OF_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        let hand_len = ctx.game.own_hand().len();

        if hand_len < 2 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-025",
    name: "テスラジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Attack][Once Per Turn]",
            "【アタック終了時】[ターンに1回]",
            "【攻擊結束時】［每回合1次］",
            "【攻击结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Attack][Once Per Turn] You may trash 2 cards in your hand to unsuspend this Digimon.",
            "【アタック終了時】[ターンに1回]自分の手札を2枚破棄することで、このデジモンをアクティブにする。",
            "【攻擊結束時】［每回合1次］廢除我方手牌2張，並將此數碼寶貝置為活動狀態。",
            "【攻击结束时】[每回合1次]可丢弃我方的2张手牌，并将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfAttack,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &END_OF_ATTACK_UNSUSPEND_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [End of Attack]: after attacking (which suspends the attacker), trash 2 hand cards → unsuspend.
    #[test]
    fn end_of_attack_trashes_two_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT9-025"], false));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()]; // a security card to check
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            !inst.suspended,
            "TeslaJellymon was unsuspended after its attack"
        );
        assert_eq!(c.players[0].hand.len(), 1, "2 hand cards were trashed");
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2
        );
    }

    // Declining the gate leaves it suspended and the hand intact.
    #[test]
    fn declining_leaves_suspended() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT9-025"], false));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            inst.suspended,
            "stayed suspended after attacking (declined)"
        );
        assert_eq!(c.players[0].hand.len(), 2, "hand untouched");
    }

    // Fewer than 2 hand cards → the gate is never offered (cost unpayable); stays suspended.
    #[test]
    fn one_card_in_hand_no_offer() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT9-025"], false));
        g.players[0].hand = vec!["T-FILL".into()]; // only 1 — can't pay
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // no yes/no for the unsuspend (unpayable) — only normal attack flow.
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no unsuspend gate when cost unpayable"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(inst.suspended, "stayed suspended (couldn't pay)");
    }
}
