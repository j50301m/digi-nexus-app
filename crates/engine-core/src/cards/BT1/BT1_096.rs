//! BT1-096 Mad Dog Fire（ヘルファイアー） — Blue Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Trigger ＜Draw 1＞ (Draw 1 card from your deck). Then add this card to its
//!           owner's hand.
//!
//! [Main]: give 1 chosen Digimon +3000 DP for the turn (`Op::ModifyDp`). [Security]: draw 1
//! (`Op::Draw`), then return the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_096::DP_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-096",
    name: "ヘルファイアー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
                "[Security] Trigger ＜Draw 1＞ (Draw 1 card from your deck). Then add this card to its owner's hand.",
                "【セキュリティ】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードを手札に加える。",
                "【安全區】《1抽》（從我方的卡組中抽取1張卡片）。之後，將這張卡片加入手牌。",
                "【安防】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::ModifyDp {
                    iid: target,
                    delta: 3000,
                    duration: Duration::ThisTurn,
                }]))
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
                    Ok(Outcome::Sequence(vec![
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                        Op::ReturnThisSecurityCard,
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BDIGI: CardDef = CardDef {
        number: "T-BDG",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_buffs_3000() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].hand = vec!["BT1-096".into()];
        g.players[0].battle.push(on_field(1, "T-BDG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 8000); // 5000 + 3000
    }

    #[test]
    fn security_draws_then_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BDG"));
        g.players[1].deck = vec!["D0".into()];
        g.players[1].security = vec!["BT1-096".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // p1 drew D0 and added the revealed Mad Dog Fire back to hand (so hand has both).
        assert!(c.players[1].hand.iter().any(|x| x == "D0"));
        assert!(c.players[1].hand.iter().any(|x| x == "BT1-096"));
        assert!(c.players[1].trash.iter().all(|x| x != "BT1-096"));
    }
}
