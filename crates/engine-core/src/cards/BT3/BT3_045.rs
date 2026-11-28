//! BT3-045 Kunemon（クネモン） — Green Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Larva], Virus.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-045",
    name: "クネモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::LARVA],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static G2: CardDef = CardDef {
        number: "T-G2",
        name: "Green2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_for_cost_zero_no_effect() {
        let reg = Registry::new(vec![&CARD, &G2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-G2"]));
        g.players[0].hand = vec!["BT3-045".into()];
        g.players[0].deck = vec!["T-G2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 5, "cost 0 — memory unchanged");
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000);
    }
}
