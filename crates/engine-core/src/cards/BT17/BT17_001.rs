//! BT17-001 Gigimon（ギギモン） — digi-egg / red / Lv.2 / DP — / play — / In-Training / — / [Lesser].
//! Digivolve: (none).
//! Effect: (none)
//! Inherited: 【アタック時】1コスト支払うことで、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_001::COST_GATE;
use crate::decision::prompt::catalog::bt17_001::DELETE_PICK;

const INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-001",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] By paying 1 cost, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】1コスト支払うことで、DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】耗費消耗值1，並消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】可支付1费用，并消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 (eligible)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // >3000 (NOT eligible)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: pay 1 cost → delete the ≤3000 foe; the >3000 one is never a candidate.
    #[test]
    fn pays_one_and_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &HOST, &WEAK_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-001", "T-HOST"], false));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[1].battle.push(stack_of(10, &["T-WF"], false)); // 3000 ≤3000 (eligible)
        g.players[1].battle.push(stack_of(11, &["T-BF"], false)); // 4000 >3000 (not eligible)
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤3000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤3000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >3000 foe survives"
        );
        assert_eq!(c.memory, 2, "paid 1 cost (3 → 2)");
    }

    // Declining the cost gate deletes nothing and pays nothing.
    #[test]
    fn declining_does_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-001", "T-HOST"], false));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[1].battle.push(stack_of(10, &["T-WF"], false));
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe survives"
        );
        assert_eq!(c.memory, 3, "paid nothing");
    }

    // §15-7-5: paying 1 memory is always possible, so the gate is offered with no ≤3000 target —
    // the memory really is paid and the delete half finds nothing.
    #[test]
    fn the_cost_gate_is_offered_with_no_le_3000_target() {
        let reg = Registry::new(vec![&CARD, &HOST, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT17-001", "T-HOST"], false));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[1].battle.push(stack_of(10, &["T-BF"], false)); // 4000 only
        g.players[1].security = vec!["T-BF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — the memory cost is payable");
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "the 1 cost really was paid (3 → 2)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the >3000 foe was not deleted"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
