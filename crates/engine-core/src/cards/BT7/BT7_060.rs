//! BT7-060 Grumblemon（グロットモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Demon], Variable.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your black Tamers as if the Tamer
//!         is a level 3 black Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 Spirit Evolution (PrintedLine cost): the card carries its printed Lv.3-black digivolve line
//! (cost 2) AND `digivolve_onto_tamer: Some(SpiritEvolution { color: Black, level: 3, cost:
//! PrintedLine })`. The engine adds ONE more digivolve line whose legal source is the controller's
//! black Tamer (treated as a Lv.3 Digimon), at this card's printed digivolve cost — no per-card
//! `run` (the whole standard digivolve machinery is reused: pay cost / stack-merge onto the Tamer /
//! §8-1-3 draw). Q1607-1613: the Tamer becomes a digivolution card (keeps `card_type == Tamer`); a
//! real Lv.3 Digimon line coexists (Q1608); orientation / summoning-sickness carry from the Tamer
//! (Q1611/1612); once declared the digivolution is mandatory (Q4647). `form: Form::Hybrid`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-060",
    name: "グロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    // The engine's `Attribute` enum has no `Variable` (Frontier Hybrid attribute) — modelled as
    // `Unknown`, like BT4-011/013 and the rest of the spirit line.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::DEMON],
    attribute: Attribute::Variable,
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
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit Evolution onto a black Tamer for the printed Lv.3 cost (2). The Tamer becomes a
    // digivolution card under Grumblemon.
    #[test]
    fn spirit_evolves_onto_black_tamer() {
        let reg = Registry::new(vec![&CARD, &BLACK_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-060".into()];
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
            vec!["T-BTMR".to_string(), "BT7-060".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 printed Lv.3 cost"
        );
    }

    // A black Hybrid can't Spirit-Evolve onto a RED Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].hand = vec!["BT7-060".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a black Hybrid can't Spirit-Evolve onto a RED Tamer"
        );
    }
}
