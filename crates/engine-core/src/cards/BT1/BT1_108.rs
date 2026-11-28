//! BT1-108 Horn Buster（ホーンバスター） — Green Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon. Then add this card to its
//!           owner's hand.
//!
//! [Main] is a single +3000 DP buff this turn. [Security] suspends one opponent Digimon
//! (from the revealing controller's POV) then returns this revealed Option to its owner's
//! hand (`Op::ReturnThisSecurityCard`, which also suppresses the §13-1-8-4 trash).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_108::BUFF_PROMPT;
use crate::decision::prompt::catalog::bt1_108::SUSPEND_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-108",
    name: "ホーンバスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    effect_texts: &[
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
                "[Main] 1 of your Digimon gets +3000 DP for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000する。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon. Then add this card its owner's hand.",
                "【セキュリティ】相手のデジモン1体をレストさせる。その後、このカードを手札に加える。",
                "【安全區】使對方1隻數碼寶貝休息。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝转换为休息状态。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PROMPT)? {
                        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: 3000,
                            duration: Duration::ThisTurn,
                        }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Suspend 1 opponent Digimon (if any), then return this revealed card to hand.
                    let mut ops = Vec::new();
                    if let Some(iid) =
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
                    {
                        ops.push(Op::Suspend { iid });
                    }
                    ops.push(Op::ReturnThisSecurityCard);
                    Ok(Outcome::Sequence(ops))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MIN",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_buffs_own_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "T-MIN"));
        g.players[0].hand = vec!["BT1-108".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 8000);
    }

    #[test]
    fn security_suspends_opponent_and_returns_to_hand() {
        // p0 attacks p1; p1 reveals Horn Buster → suspend a p0 Digimon, card to p1's hand.
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-MIN")); // p0 attacker
        g.players[0].battle.push(on_field(2, "T-FOE")); // another p0 Digimon to suspend
        g.players[1].security = vec!["BT1-108".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p1's POV: opponent (p0) Digimon are iid 1 and 2; suspend iid 2.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"BT1-108".to_string())
        ); // returned to hand
        assert!(c.players[1].security.is_empty());
    }
}
