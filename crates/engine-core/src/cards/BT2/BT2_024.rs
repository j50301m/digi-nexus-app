//! BT2-024 Seadramon（シードラモン） — Blue Lv.4 Digimon, DP 4000, play cost 3, Champion, [Sea Animal], Data.
//! Digivolve: Lv.3 Blue, cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + one digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-024",
    name: "シードラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::AQUATIC],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].level, Some(3));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }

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
