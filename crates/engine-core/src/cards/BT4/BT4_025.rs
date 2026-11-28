//! BT4-025 Lobomon（ヴォルフモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Warrior], Variable,
//! rarity U.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: You may Digivolve this card from your hand onto one of your blue Tamers as if the Tamer
//!         is a level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! M2 (Spirit Evolution): the printed normal Lv.3-Blue digivolve line coexists with a
//! Spirit-Evolution line onto a blue Tamer (`digivolve_onto_tamer`). The engine's `digivolve_costs`
//! adds the Tamer line using this card's printed digivolve cost (Q4635: once declared it is
//! mandatory like any normal digivolution — there must be a legal source to declare into this card
//! at all). Reuses the standard digivolve machinery: the Tamer keeps its iid/`played_this_turn`
//! (Q1185/1186: a pre-existing Tamer can attack that turn, a Tamer played THIS turn can't), gets
//! the §8-1-3 bonus draw (Q1184), and on deletion the Tamer trashes as a digivolution card — it
//! stays a Tamer card (Q1183/1187: hit by "trash digivolution cards" but not "trash a Digimon";
//! Q1181: a Tamer's [Security] effect is NOT inherited). No printed effect of its own.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-025",
    name: "ヴォルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    // Official attribute "Variable" has no engine `Attribute` variant → `Unknown` (Hybrid convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn spirit_evolves_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-BTMR")); // pre-existing blue Tamer
        g.players[0].hand = vec!["BT4-025".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // One distinct cost line ⇒ a forced mode pick may still be raised.
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        // The Tamer became Lobomon's digivolution card (Q1183), keeping the iid.
        assert_eq!(
            inst.stack(),
            vec!["T-BTMR".to_string(), "BT4-025".to_string()]
        );
        // 5 memory − 2 cost = 3 (the §8-1-3 draw is on the deck; Q1184).
        assert_eq!(crate::memory_from(c, 0), 3, "paid the printed cost-2 line");
    }

    #[test]
    fn cannot_spirit_evolve_onto_wrong_color_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-RTMR"));
        g.players[0].hand = vec!["BT4-025".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_digivolve(0, 0, 1),
            "a blue Hybrid can't Spirit-Evolve onto a RED Tamer"
        );
    }

    #[test]
    fn normal_lv3_blue_line_still_works() {
        // The printed normal line coexists — digivolve onto a Lv.3 blue Digimon source.
        let reg = Registry::new(vec![&CARD, &BLUE3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-B3"));
        g.players[0].hand = vec!["BT4-025".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "the printed Lv.3 blue line is still legal onto a Lv.3 blue Digimon"
        );
    }
}
