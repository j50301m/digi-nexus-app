//! BT7-061 Gigasmon（ギガスモン） — Black Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Mineral], Variable.
//! Digivolve: Black Lv.3: Cost 3.
//! Effect: You may digivolve this card from your hand onto one of your black Tamers as if the Tamer
//!         is a level 3 black Digimon.
//!         ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//! - M1 Spirit Evolution (PrintedLine cost): the printed Lv.3-black digivolve line (cost 3) +
//!   `digivolve_onto_tamer: Some(SpiritEvolution { color: Black, level: 3, cost: PrintedLine })`.
//!   The engine adds the synthetic black-Tamer line (treated as Lv.3) at the printed cost; the whole
//!   standard digivolve machinery is reused. Q1614-1620/4648 carry over (Tamer → digivolution card,
//!   coexisting real Lv.3 line, mandatory once declared).
//! - Printed ＜Blocker＞ (§16-5): a `Property::Blocker` icon, no triggered effect.
//!
//! `form: Form::Hybrid`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-061",
    name: "ギガスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINERAL],
    attribute: Attribute::Variable,
    properties: &[Property::Blocker],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Black),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Blacktamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-UTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT7-061"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn spirit_evolves_onto_black_tamer_for_printed_cost_3() {
        let reg = Registry::new(vec![&CARD, &BLACK_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-061".into()];
        g.players[0].deck = vec!["T-BTMR".into()]; // §8-1-3 draw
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
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack(),
            vec!["T-BTMR".to_string(), "BT7-061".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "5 memory − 3 printed Lv.3 cost"
        );
    }

    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-UTMR"]));
        g.players[0].hand = vec!["BT7-061".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a black Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }
}
