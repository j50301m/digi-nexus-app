//! BT4-024 Tobiumon（トビウモン） — Blue Digimon, Lv.4, DP 3000, play cost 3, Champion, [Sea Animal], Vaccine,
//! rarity C.
//! Digivolve: Blue Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.4 — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-024",
    name: "トビウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::AQUATIC],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The Japanese face prints 「水棲型」; the English face mistranslates it as [Sea Animal], so a
    /// requirement line written from the English face missed this card.
    #[test]
    fn a_line_requiring_the_printed_type_accepts_this_card() {
        let line = DigivolveReq {
            traits: &["水棲型"],
            ..DigivolveReq::EMPTY
        };
        assert!(
            line.traits
                .iter()
                .all(|t| crate::TraitRef::test_exact(t).matches(&crate::LiveCard::loose(&CARD)))
        );
        assert!(!crate::TraitRef::test_exact("Sea Animal").matches(&crate::LiveCard::loose(&CARD)));
    }
}
