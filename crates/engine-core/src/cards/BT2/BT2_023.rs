//! BT2-023 Gomamon（ゴマモン） — Blue Lv.3 Digimon, DP 2000, play cost 4, Rookie, [Sea Beast], Vaccine.
//! Digivolve: Lv.2 Blue, cost 0.
//! Effect: When playing this card from your hand, reduce its memory cost by 1 for each of your
//!         opponent's Digimon with no digivolution cards.
//! Inherited: (none)
//! Security: (none)
//!

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-023",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    play_cost_mods: &[PlayCostMod {
        // -1 for each opponent Digimon with no digivolution cards.
        reduction: |ctx| {
            ctx.matching(InstanceFilter::opponent_digimon().max_digivolution_cards(0))
                .len() as i32
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Two bare opponent Digimon → cost 4 reduced by 2 = 2 paid.
    #[test]
    fn cost_reduced_per_bare_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-023".into()];
        g.players[1].battle = vec![
            inst(1, &["T-OPP"]),          // no digivolution cards → counts
            inst(2, &["T-EGG", "T-OPP"]), // has a digivolution card → excluded
            inst(3, &["T-OPP"]),          // no digivolution cards → counts
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // 4 − 2 = 2 paid → memory 3 → 1.
        assert_eq!(e.committed().memory, 1);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT2-023".to_string()])
        );
    }

    // No bare opponent Digimon → full cost 4.
    #[test]
    fn full_cost_when_all_opponents_have_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-023".into()];
        g.players[1].battle = vec![inst(2, &["T-EGG", "T-OPP"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0); // 4 − 0 = 4 paid
    }
}
