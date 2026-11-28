//! BT1-098 V-Nova Blast（ブイブレスアロー） — Blue Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles
//!         against Security Digimon) for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! [Main]: grant ＜Jamming＞ to 1 chosen Digimon for the turn (`Op::GrantKeyword`, `Kw::Jamming`,
//! `Duration::ThisTurn`). [Security]: add the revealed card to its owner's hand
//! (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_098::JAMMING_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-098",
    name: "ブイブレスアロー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the turn.",
                "【メイン】このターンの間、自分のデジモン1体は、≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
                "【主要】本回合中，我方的1只数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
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
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &JAMMING_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::Jamming,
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
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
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
    fn main_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].hand = vec!["BT1-098".into()];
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
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Jamming
        ));
    }

    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BDG"));
        g.players[1].security = vec!["BT1-098".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT1-098"));
        assert!(c.players[1].trash.iter().all(|x| x != "BT1-098"));
    }
}
