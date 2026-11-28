//! BT8-056 Spinomon（スピノモン） — Green/Red Digimon, Lv.6, DP 13000, play cost 10, Mega, [Dinosaur], Virus.
//! Digivolve: Green/Red Lv.5: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A pure vanilla Mega — only its stats and single digivolve line. Two-colour (green/red); the
//! digivolve line accepts a Lv.5 of EITHER of its own colours (`colors: &[Green, Red]` = an OR of
//! source colours, the standard 2-colour line). No printed/inherited/security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-056",
    name: "スピノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(10),
    // "GreenRed from Lv.5" — a Lv.5 source of EITHER colour (§8-1-2-1 OR), so two single-colour lines
    // (the ST10-04 convention; `digivolve_line_ok` ANDs a line's `colors`).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Vanilla: digivolves from a Lv.5 of one of its colours (red) for 3, ending as Spinomon.
    #[test]
    fn digivolves_from_red_lv5_for_three() {
        let reg = Registry::new(vec![&CARD, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT8-056".into()];
        g.players[0].deck = vec!["T-BASE5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-056")
        );
        assert_eq!(c.memory, 2, "Lv.5 line cost 3");
    }
}
