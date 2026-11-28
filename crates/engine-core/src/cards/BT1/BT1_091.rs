//! BT1-091 Scrap Claw（スクラップレスクロー） — Red Option, play cost 3.
//! Effect: [Main] 1 of your Digimon gains ＜Piercing＞ (When this Digimon attacks and deletes an
//!         opponent's Digimon and survives the battle, it performs any security checks it normally
//!         would) for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [Main]: grant ＜Piercing＞ to 1 chosen Digimon for the turn (`Op::GrantKeyword`, `Kw::Piercing`,
//! `Duration::ThisTurn`). Mandatory pick (auto-resolves when forced).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_091::PIERCING_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-091",
    name: "スクラップレスクロー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[EffectText {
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
            "[Main] 1 of your Digimon gains ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would) for the turn.",
            "【メイン】このターンの間、自分のデジモン1体は、≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
            "【主要】此回合內，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
            "【主要】本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            }]))
        },
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RDIGI: CardDef = CardDef {
        number: "T-RDG",
        name: "Redmon",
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
    fn main_grants_piercing_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-091".into()];
        g.players[0].battle.push(on_field(1, "T-RDG")); // §4-22 red source + sole target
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
            Property::Piercing
        ));
    }
}
