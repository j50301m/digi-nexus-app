//! BT4-011 Agunimon（アグニモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Wizard], Variable.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: You may Digivolve this card from your hand onto one of your red Tamers as if the Tamer
//!         is a level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! M2 Spirit Evolution: the card carries its printed Lv.3-red digivolve line (cost 2) AND
//! `digivolve_onto_tamer: Some(SpiritEvolution { color: Red })`. The engine adds ONE more
//! digivolve line whose legal source is the controller's red Tamer (treated as a Lv.3 Digimon),
//! at this card's printed digivolve cost — no per-card `run` needed; the whole standard digivolve
//! machinery (pay cost / stack-merge onto the Tamer's instance / §8-1-3 draw / `[When
//! Digivolving]`) is reused. Q1158: a real Lv.3 Digimon line still coexists. Q4633: once
//! declared, the digivolution is mandatory like any other (no "may decline"). Q1159: the Tamer
//! becomes a digivolution card (keeps `card_type == Tamer`). Q1161/Q1162: orientation /
//! summoning-sickness carry from the Tamer. Q1163: on deletion the Tamer trashes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-011",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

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

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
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
    fn spirit_evolves_onto_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].hand = vec!["BT4-011".into()];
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
        let stacked = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            stacked.stack(),
            vec!["T-RTMR".to_string(), "BT4-011".to_string()]
        );
        assert_eq!(crate::memory_from(c, 0), 3, "5 memory − 2 cost");
    }

    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT4-011".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a red Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }
}
