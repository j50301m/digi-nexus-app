//! BT3-021 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Free.
//! Digivolve: Lv.2 Blue: Cost 0.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Jamming＞ is a printed keyword icon (§16-9), so it is an unconditional `Property` in
//! `properties` — no effect/persistent box, read by `has_keyword` (ST15-07 pattern).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-021",
    name: "ブイモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::MINI_DRAGON],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT3-021"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
