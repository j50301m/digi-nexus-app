//! BT3-037 Turuiemon（トゥルイエモン） — Yellow Digimon, Lv.4, DP 6000, play cost 6, Champion, [Beastkin], Data.
//! Digivolve: Yellow Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-037",
    name: "トゥルイエモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 yellow base to digivolve Turuiemon from for cost 1.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Vanilla: digivolving onto Turuiemon fires no effect; cost 1 is paid, no decision.
    #[test]
    fn digivolves_for_cost_one_no_effect() {
        let reg = Registry::new(vec![&CARD, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-Y3"]));
        g.players[0].hand = vec!["BT3-037".into()];
        g.players[0].deck = vec!["T-Y3".into()]; // §8-1-3 bonus draw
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
        assert_eq!(c.memory, 4, "cost 1 paid (5 → 4)");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT3-037")
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 6000);
    }
}
