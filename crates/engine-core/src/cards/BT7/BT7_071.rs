//! BT7-071 Loweemon（レーベモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Hybrid, [Warrior], Variable.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your purple Tamers as if the Tamer
//!         is a level 3 purple Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - M1 Spirit Evolution (PrintedLine): `digivolve_onto_tamer` adds ONE digivolve line whose legal
//!   source is the controller's purple Tamer (treated as a Lv.3 Digimon), paid at this card's printed
//!   Lv.3 line cost (Q1158: the real Lv.3-Digimon line coexists; Q4649 once declared it is mandatory).
//!   No per-card `run` — the whole standard digivolve machinery is reused. Mirror of BT4-011 (the
//!   PrintedLine spirit) but purple.
//! - `attribute: Unknown`: the engine `Attribute` enum has no "Variable" (Frontier Hybrid attribute);
//!   the spirit cards model it as `Unknown`, like BT4-011/013.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-071",
    name: "レーベモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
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
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Purple),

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

    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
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

    // M1: spirit-evolve onto a purple Tamer for the printed Lv.3 cost of 2; the Tamer becomes the
    // digivolution card and the §8-1-3 draw fires.
    #[test]
    fn spirit_evolves_onto_purple_tamer_for_cost_2() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PTMR"]));
        g.players[0].hand = vec!["BT7-071".into()];
        g.players[0].deck = vec!["T-PTMR".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack(),
            vec!["T-PTMR".to_string(), "BT7-071".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 printed Lv.3 cost"
        );
    }

    // A purple Hybrid can't Spirit-Evolve onto a BLUE Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-071".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a purple Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }
}
