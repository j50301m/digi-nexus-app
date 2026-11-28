//! BT3-085 SkullMeramon（デスメラモン） — Purple Digimon, Lv.5, DP 6000, play cost 5, Ultimate, [Flame], Data.
//! Digivolve: Purple Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-085",
    name: "デスメラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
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
    traits: &[crate::TypeTrait::FLAME],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[0].cost, 2);
        assert!(CARD.effects.is_empty());
    }
}
