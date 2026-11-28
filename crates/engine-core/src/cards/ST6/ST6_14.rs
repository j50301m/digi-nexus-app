//! ST6-14 Matt Ishida（石田ヤマト） — Purple Tamer, play cost 2.
//! Effect: [Your Turn] When one of your Digimon is deleted, you may suspend this Tamer to
//!   gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_14::SUSPEND_GATE;

pub static CARD: CardDef = CardDef {
    number: "ST6-14",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon is deleted, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】自分のデジモンが消滅したとき、このテイマーをレストさせることで、メモリーを+1する。",
                "【我方回合】我方的數碼寶貝消滅時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return false;
                        };
                        // Scope: [Your Turn] AND the deleted Digimon was YOURS.
                        let your_digimon = ctx.event.deletions().iter().any(|m| {
                            m.owner == ctx.controller
                                && m.facts.as_ref().is_some_and(|f| f.is_digimon)
                        });
                        if !your_digimon || ctx.game.turn() != ctx.controller {
                            return false;
                        }
                        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended.
                        let tamer_suspended = is_suspended(ctx.game, me);
                        if tamer_suspended {
                            return false;
                        }

                        true
                    },
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&SUSPEND_GATE),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Process(|ctx, _| {
                            Ok(Outcome::Sequence(vec![Op::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            }]))
                        }),
                    }),
                },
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

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn suspends_to_gain_memory_when_your_digimon_dies_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-14"], false)); // Matt
        g.players[0].battle.push(stack_of(2, &["T-SML"], false)); // 3000 attacker
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true)); // 5000 suspended
        let mut e = Engine::new(g, &reg);
        // p0's 3000 attacks the 5000 ⇒ p0's attacker is deleted on p0's turn ⇒ Matt fires.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // Matt paid
        assert_eq!(c.memory, 1); // gained 1 memory
    }

    #[test]
    fn does_not_fire_when_opponents_digimon_dies() {
        // Matt only reacts to YOUR Digimon; an opponent's deletion (owner != controller) is ignored.
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-14"], false)); // Matt
        g.players[0].battle.push(stack_of(2, &["T-BIG"], false)); // 5000 attacker
        g.players[1].battle.push(stack_of(3, &["T-SML"], true)); // 3000 suspended (will die)
        let mut e = Engine::new(g, &reg);
        // p0's 5000 deletes p1's 3000 ⇒ an OPPONENT's Digimon died ⇒ Matt must NOT fire.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle // no pick_yesno
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // Matt untouched
        assert_eq!(c.memory, 0);
    }

    #[test]
    fn security_plays_matt_for_free() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-SML"], false)); // attacker
        g.players[1].security = vec!["ST6-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST6-14".to_string()])
        );
        assert!(c.players[1].trash.is_empty());
    }
}
