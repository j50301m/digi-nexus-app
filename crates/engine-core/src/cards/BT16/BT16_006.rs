//! BT16-006 Cupimon（キュピモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Mini Angel].
//! Effect: (none)
//! Inherited: [On Deletion] By trashing 1 card in your hand, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[On Deletion]` (`ActiveAt::Inherited`, the BT15-006 hand-trash-cost idiom): fires
//!   when the Digimon this card sits UNDER is deleted (§4-3-3 / §15-3-4 "this card"); deleted as a
//!   battle-area TOP it does NOT fire.
//! - §15-7 optional cost = trash ANY 1 card in your hand (no restriction):
//!     1. hand empty → cost unpayable → not offered (the box does nothing);
//!     2. labeled yes/no gate (may decline — paying is optional);
//!     3. labeled pick over the whole hand, trash it (`Op::TrashFromHand`), then `Op::GainMemory +1`
//!        (the §15-7-2 benefit).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_006::COST_GATE;
use crate::decision::prompt::catalog::bt16_006::COST_PICK;

static INHERITED_ON_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false; // §15-7-2: empty hand → cost unpayable → not offered
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-006",
    name: "キュピモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_ANGEL],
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
            "[On Deletion] By trashing 1 card in your hand, gain 1 memory.",
            "【消滅時】自分の手札を1枚破棄することで、メモリー+1。",
            "【消滅時】廢除我方手牌1張，記憶體+1。",
            "【消灭时】可丢弃我方的1张手牌，并使内存值+1。",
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
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    /// p1's 5000 attacker deletes p0's host carrying Cupimon as a digivolution card.
    fn deletion_game(hand: &[&str]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT16-006", "T-HOST"], true));
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        (g, reg)
    }

    // [On Deletion]: pay the cost (trash 1 hand card) → gain 1 memory.
    #[test]
    fn deletion_pays_cost_for_memory() {
        let (g, reg) = deletion_game(&["T-FILL"]);
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert!(c.players[0].hand.is_empty(), "the hand card was trashed");
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "paid the cost → +1 memory"
        );
    }

    // [On Deletion]: decline the optional cost → no trash, no memory.
    #[test]
    fn decline_cost_gains_nothing() {
        let (g, reg) = deletion_game(&["T-FILL"]);
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Decline the yes/no gate; answer any later forced pick defensively.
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "declined → hand card kept"
        );
        assert_eq!(crate::memory_from(c, 0) - before, 0, "declined → no memory");
    }

    // [On Deletion]: empty hand → the cost is unpayable, so the box is never offered.
    #[test]
    fn empty_hand_not_offered() {
        let (g, reg) = deletion_game(&[]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle,
            "empty hand → no decision, attack resolves silently"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
    }
}
