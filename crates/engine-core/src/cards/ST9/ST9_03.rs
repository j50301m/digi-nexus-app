//! ST9-03 Betamon（ベタモン） — Blue Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Amphibian], Virus.
//! Digivolve: cost 0 from a Lv.2 Blue or Green.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie (a colour-fixer body for the deck). The two digivolve lines model the
//! printed "Lv.2 [Blue/Green]" requirement as two alternatives (a source matches if its colors
//! contain blue, or green).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST9-03",
    name: "ベタモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_dual_color_digivolve() {
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.digivolve.len(), 2); // blue + green alternatives
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.level == Some(2) && r.cost == 0)
        );
    }
}
