//! BT15-003 Nyaromon（ニャロモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] By trashing the top or bottom card of your security
//!            stack, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`ActiveAt::Inherited`): live while Nyaromon sits
//!   under the attacking Digimon. An optional §15-7 "By trashing …" cost — offered only when the
//!   controller has at least 1 security card to trash:
//!     1. labeled yes/no gate (may decline — paying the cost is optional);
//!     2. labeled top-vs-bottom mode pick (skipped when only 1 security card — both ends are it);
//!     3. trash the chosen end (top = `Op::TrashSecurityTop { n: 1 }`; bottom =
//!        `Op::TrashThisSecurityCardAt { index: 0 }`), then `Op::GainMemory +1` (§15-7-2 benefit).
//!
//! Top = the `Vec` tail (the §13 check side); bottom = index 0.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_003::COST_GATE;
use crate::decision::prompt::catalog::bt15_003::END_PICK;
use crate::decision::prompt::catalog::bt15_003::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_003::MODE_TOP;

static INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-003",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing the top or bottom card of your security stack, gain 1 memory.",
            "【アタック時】［ターンに1回］自分のセキュリティを上か下から1枚破棄することで、メモリー+1。",
            "【攻擊時】［每回合1次］從我方安全區上面或下面廢除1張卡片，記憶體+1。",
            "【攻击时】[每回合1次]可丢弃我方安防区最上方或最下方的1张卡牌，并使内存值+1。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: pay the cost (trash the TOP), gain 1 memory.
    #[test]
    fn attacking_trashes_top_for_memory() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        // Host carrying Nyaromon (inherited box live); attack the opponent directly.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-003", "T-HOST"], false));
        g.players[0].security = vec![
            SecCard::down("T-BOTTOM".into()), // index 0 = bottom
            SecCard::down("T-TOP".into()),    // tail = top
        ];
        g.players[0].deck = vec!["T-HOST".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline any security check play, etc.
            };
        }
        let c = e.committed();
        assert!(crate::memory_from(c, 0) > before_mem, "gained 1 memory");
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-BOTTOM"),
            "bottom card stayed"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-TOP"),
            "top card was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOP"),
            "top card is in the trash"
        );
    }

    // [When Attacking]: pay the cost (trash the BOTTOM via index 0), gain 1 memory.
    #[test]
    fn attacking_trashes_bottom_for_memory() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-003", "T-HOST"], false));
        g.players[0].security = vec![
            SecCard::down("T-BOTTOM".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[0].deck = vec!["T-HOST".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // BOTTOM
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(crate::memory_from(c, 0) > before_mem, "gained 1 memory");
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-BOTTOM"),
            "bottom card was trashed"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-TOP"),
            "top card stayed"
        );
    }

    // Decline the cost: no memory, security untouched.
    #[test]
    fn declining_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-003", "T-HOST"], false));
        g.players[0].security = vec![SecCard::down("T-TOP".into())];
        g.players[0].deck = vec!["T-HOST".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), before_mem, "no memory gained");
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-TOP"),
            "security untouched"
        );
    }
}
