//! ST5-14 Tai Kamiya（八神太一） — Black Tamer, play cost 2.
//! Effect: [Opponent's Turn] When you use ＜Blocker＞ to suspend one of your Digimon, you may
//!   suspend this Tamer to unsuspend 1 of your Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §12-1-7, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_14::SUSPEND_GATE;
use crate::decision::prompt::catalog::st5_14::UNSUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST5-14",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When you use ＜Blocker＞ to suspend one of your Digimon, you may suspend this Tamer to unsuspend 1 of your Digimon.",
                "【相手のターン】自分のデジモンが≪ブロッカー≫を使用してレストしたとき、このテイマーをレストさせることで、自分のデジモン1体をアクティブにする。",
                "【對方回合】我方數碼寶貝使用《格擋》後休息時，使此馴獸師休息，將我方1隻數碼寶貝置為活動狀態。",
                "【对方的回合】当我方的数码宝贝发动《阻挡者》效果并转换为休息状态时，可将此驯兽师转换为休息状态，并将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenBlocking,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return false;
                        };
                        // Scope: [Opponent's Turn] AND only when YOU declared the blocker.
                        let your_block = matches!(ctx.event.clone(), Event::Blocking { owner, .. } if owner == ctx.controller);
                        if !your_block || ctx.game.turn() == ctx.controller {
                            return false;
                        }
                        // §15-7 cost = suspend THIS Tamer: unavailable if it is already suspended.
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
                            Ok(Outcome::Sequence(
                                ctx.pick_digimon_prompt(
                                    Filter::your_digimon(),
                                    false,
                                    &UNSUSPEND_PICK,
                                )?
                                .into_iter()
                                .map(|iid| Op::Unsuspend { iid })
                                .collect(),
                            ))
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

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn using_blocker_lets_tai_unsuspend_the_blocker() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &ATTACKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — Tai's [Opponent's Turn] window
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "T-BLK")); // p0's <Blocker>
        g.players[0].battle.push(on_field(2, "ST5-14")); // Tai Kamiya
        g.players[0].security = vec!["T-OPT".into()];
        g.players[1].battle.push(on_field(3, "T-ATK")); // p1's attacker
        let mut e = Engine::new(g, &reg);
        // p1 attacks the player; p0 is offered a block.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p0 blocks with the <Blocker> (iid 1) → fires Tai's WhenBlocking (pick_yesno).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        // p0 says yes; then picks the unsuspend target — forced to the blocker (iid 1), the
        // only your-Digimon.
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Tai paid
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // blocker freed
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 3)); // 3000 attacker lost the battle
    }

    #[test]
    fn tai_does_not_fire_when_block_declined() {
        // No block ⇒ no Blocking event ⇒ Tai never triggers (stays unsuspended).
        let reg = Registry::new(vec![&CARD, &BLOCKER, &ATTACKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "T-BLK"));
        g.players[0].battle.push(on_field(2, "ST5-14"));
        g.players[0].security = vec!["T-OPT".into()];
        g.players[1].battle.push(on_field(3, "T-ATK"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline block
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // Tai untouched
        assert_eq!(c.players[0].security.len(), 0); // attack hit the player (1 security checked)
    }

    #[test]
    fn security_plays_tai_for_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-ATK")); // p0 attacker
        g.players[1].security = vec!["ST5-14".into()]; // p1's security = Tai
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // [Security] played Tai to p1's field (a Tamer instance), not trashed.
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST5-14".to_string()])
        );
        assert!(c.players[1].trash.is_empty());
        assert!(c.players[1].security.is_empty());
    }
}
