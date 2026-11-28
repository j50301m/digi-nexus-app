//! BT7-035 Kazemon（フェアリモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Fairy], Variable.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your yellow Tamers as if the
//!         Tamer is a level 3 yellow Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! M1 Spirit Evolution (PRINTED-line cost): the card carries its printed Lv.3-yellow digivolve line
//! (cost 2) AND `digivolve_onto_tamer: Some(SpiritEvolution { color: Yellow, level: 3, cost:
//! SpiritCost::PrintedLine })`. The engine adds ONE more digivolve line whose legal source is the
//! controller's yellow Tamer (treated as a level-3 yellow Digimon), at this card's printed Lv.3 cost
//! (2) — no per-card `run`. The whole standard digivolve machinery is reused (pay cost / stack-merge
//! onto the Tamer's instance / §8-1-3 draw). Q1553: a real Lv.3 Digimon line still coexists. Q4643:
//! once declared the digivolution is mandatory (no "may decline" after reveal). Q1554/1558: the
//! Tamer becomes a digivolution card (keeps `card_type == Tamer`); on deletion it trashes.
//! `Attribute::Variable` (Frontier Hybrid) has no engine enum → `Unknown` like every spirit card.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-035",
    name: "フェアリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::FAIRY],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Yellow),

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

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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

    // M1: spirit-evolve onto a yellow Tamer at the PRINTED Lv.3 cost (2); the Tamer becomes a
    // digivolution card under Kazemon.
    #[test]
    fn spirit_evolves_onto_yellow_tamer_printed_cost() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-YTMR"]));
        g.players[0].hand = vec!["BT7-035".into()];
        g.players[0].deck = vec!["T-YTMR".into()]; // §8-1-3 draw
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
            vec!["T-YTMR".to_string(), "BT7-035".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 (printed Lv.3 cost)"
        );
    }

    // A yellow Hybrid can't Spirit-Evolve onto a BLUE Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-035".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a yellow Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }
}
