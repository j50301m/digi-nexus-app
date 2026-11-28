//! BT3-020 Patamon（パタモン） — Blue Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Lv.2 Blue: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-020",
    name: "パタモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_stats() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT3-020").expect("registered");
        assert_eq!(d.level, 3);
        assert_eq!(d.dp, 4000);
        assert_eq!(d.play_cost, 3);
        assert!(d.effects.is_empty() && d.persistent.is_empty());
    }
}
