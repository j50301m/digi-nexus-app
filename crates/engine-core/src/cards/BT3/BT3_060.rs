//! BT3-060 Psychemon（サイケモン） — Black Digimon, Lv.3, DP 5000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: Black Lv.2: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats and digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-060",
    name: "サイケモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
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
    traits: &[crate::TypeTrait::REPTILE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 5000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 1);
    }
}
