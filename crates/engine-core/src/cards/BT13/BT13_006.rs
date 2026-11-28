//! BT13-006 Kapurimon（カプリモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 3
//!            Digimon.
//! Security: (none)
//! Q&A: Q2258 — you may pay the cost (trash 1 from hand) EVEN IF the opponent has no level 3 Digimon;
//!      you simply don't delete one, but you still trash a card. So the optional gate is on PAYING,
//!      not on having a target.
//!
//! Inherited `[On Deletion]` (`ActiveAt::Inherited`): when the Digimon Kapurimon sits under is
//! deleted, "By trashing 1 card in your hand, delete 1 opp Lv.3 Digimon". §15-7 cost-then-effect:
//! a single optional — labeled yes/no gate (only offered if there IS a hand card to pay), pay the
//! cost (trash 1 chosen hand card), THEN delete 1 opp Lv.3 if any (Q2258: deletion may find no
//! target and still leave the cost paid).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_006::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_006::PAY_GATE;
use crate::decision::prompt::catalog::bt13_006::TRASH_PICK;

static INHERITED_ON_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_len = ctx.game.own_hand().len();
        if hand_len == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // Then delete 1 opp Lv.3 (Q2258: may find no target — the cost is already paid).
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().min_level(3).max_level(3),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-006",
    name: "カプリモン",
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
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 3 Digimon.",
            "【消滅時】自分の手札を1枚破棄することで、Lv.3の相手のデジモン1体を消滅させる。",
            "【消滅時】廢除我方手牌1張，並消滅對方1隻Lv.3的數碼寶貝。",
            "【消灭时】可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_ON_DELETION_STAGES,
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
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Deletion]: pay (trash 1 from hand) → delete the opp Lv.3.
    #[test]
    fn on_deletion_trash_then_delete_lv3() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &LV3]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks p0's host)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-006", "T-HOST"], true));
        g.players[0].hand = vec!["T-HOST".into()]; // a card to trash for the cost
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // attacker
        g.players[1].battle.push(stack_of(3, &["T-LV3"], false)); // the Lv.3 to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "paid the cost (trashed 1 from hand)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.3 opp Digimon deleted"
        );
    }

    // Q2258: you may pay the cost even with no Lv.3 target — the card is still trashed.
    #[test]
    fn pays_cost_even_without_target() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &LV3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-006", "T-HOST"], true));
        g.players[0].hand = vec!["T-HOST".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // only a Lv.4 attacker, no Lv.3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            0,
            "cost paid even with no target (Q2258)"
        );
    }
}
