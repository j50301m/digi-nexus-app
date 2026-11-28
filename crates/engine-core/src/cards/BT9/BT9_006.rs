//! BT9-006 Pagumon（パグモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking] You may trash 1 card in your hand to have this Digimon get +1000 DP
//!            for the turn.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_006::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_006::TRASH_PICK;

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 1000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-006",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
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
            "[When Attacking] You may trash 1 card in your hand to have this Digimon get +1000 DP for the turn.",
            "【アタック時】自分の手札を1枚破棄することで、このターンの間、このデジモンをDP+1000。",
            "【攻擊時】廢除我方手牌1張，在這個回合，此數碼寶貝的DP值+1000。",
            "【攻击时】可丢弃我方的1张手牌，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 carrier so Pagumon's inherited box is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: accept the gate → trash 1 hand card, the attacker (carrier) gets +1000 DP.
    #[test]
    fn attacking_trash_one_for_plus_1000() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT9-006", "T-TOP"]); // Pagumon under a Lv.3 top (the attacker)
        atk.entered_turn = 1; // no summoning sickness
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(matches!(d.kind, DecisionKind::Optional { .. }));
                    assert_eq!(options, &["T-FILL"]);
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the optional gate was offered when attacking with a hand card"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed as the cost"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-FILL"));
    }

    // Empty hand ⇒ no gate, no buff (nothing to pay).
    #[test]
    fn no_gate_with_empty_hand() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT9-006", "T-TOP"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        // empty hand
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if e.decision().expect("decision").kind == DecisionKind::YesNo {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(gates, 0, "no gate offered with an empty hand");
    }
}
