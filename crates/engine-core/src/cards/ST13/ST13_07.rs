//! ST13-07 Kotemon（コテモン） — Black Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Reptile], Data.
//! Digivolve: cost 0 from a Lv.2 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-07",
    name: "コテモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::REPTILE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.number, "ST13-07");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
