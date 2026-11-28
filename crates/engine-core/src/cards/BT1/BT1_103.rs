//! BT1-103 Testament（テスタメント） — Yellow Option, play cost 3.
//! Effect: [Main] Until the end of your opponent's next turn, 1 of your Digimon gains ＜Blocker＞.
//!         (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent
//!         to attack it instead.)
//! Inherited: (none)
//! Security: [Security] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, add this card to
//!           your hand.
//!
//! [Main]: grant ＜Blocker＞ to 1 chosen Digimon (`Op::GrantKeyword`, `Kw::Blocker`,
//! `Duration::UntilEndOfOpponentsNextTurn` — used on your turn). [Security]: draw 1 (`Op::Draw`),
//! then return the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_103::BLOCKER_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-103",
    name: "テスタメント",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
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
                "[Security] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, add this card to your hand.",
                "【セキュリティ】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードを手札に加える。",
                "【安全區】《1抽》（從我方的卡組中抽取1張卡片）。之後，將這張卡片加入手牌。",
                "【安防】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，此卡牌加入手牌。",
            ),
        },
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
                "[Main] Until the end of your opponent's next turn, 1 of your Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【メイン】次の相手のターン終了時まで、自分のデジモン1体は、≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【主要】直到下个对方的回合结束时为止，我方的1只数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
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
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::Blocker,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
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

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-103".into()];
        g.players[0].battle.push(on_field(1, "T-YDG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Blocker
        ));
    }

    #[test]
    fn security_draws_then_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-YDG"));
        g.players[1].deck = vec!["D0".into()];
        g.players[1].security = vec!["BT1-103".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "D0"));
        assert!(c.players[1].hand.iter().any(|x| x == "BT1-103"));
        assert!(c.players[1].trash.iter().all(|x| x != "BT1-103"));
    }
}
