//! BT6-074 Boogiemon（ブギーモン） — Purple Digimon, Lv.4, DP 7000, play cost 5, Champion, [Wizard], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Digimon — only stats + its single digivolve line. No printed/inherited/security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-074",
    name: "ブギーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_from_purple_lv3_for_two() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].hand = vec!["BT6-074".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT6-074")
        );
        assert_eq!(c.memory, 3, "5 − 2 digivolve cost");
    }
}
