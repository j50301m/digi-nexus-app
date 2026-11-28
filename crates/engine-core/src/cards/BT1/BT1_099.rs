//! BT1-099 Hearts Attack（ラブリーアタック） — Blue Option, play cost 3.
//! Effect: [Main] Trash all digivolution cards under 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_099::TRASH_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-099",
    name: "ラブリーアタック",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
            "[Main] Trash all digivolution cards under 1 of your opponent's Digimon.",
            "【メイン】相手のデジモン1体の進化元を全て破棄する。",
            "【主要】廢除對方1隻數碼寶貝的全部進化元卡。",
            "【主要】丢弃对方1只数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            // Q2003: replacement preserves "all", not the original pile's size.
            Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                iid: target,
                count: Declared::All,
            }]))
        },
    })],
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
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trashes_all_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &BASE, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-099".into()];
        g.players[0].battle.push(stack_of(1, &["T-BDG"])); // §4-22 blue source
        // Opponent stack: BASE, BASE under TOP ⇒ 2 digivolution cards.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-BASE", "T-BASE", "T-TOP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-TOP".to_string()]); // only the top remains
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-BASE").count(),
            2
        );
    }

    #[test]
    fn no_digivolution_cards_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-099".into()];
        g.players[0].battle.push(stack_of(1, &["T-BDG"]));
        g.players[1].battle.push(stack_of(10, &["T-TOP"])); // no under-cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            vec!["T-TOP".to_string()]
        );
    }
}
