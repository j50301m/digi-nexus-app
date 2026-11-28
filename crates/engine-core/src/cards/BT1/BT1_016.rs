//! BT1-016 Tyrannomon（ティラノモン） — Red Lv.4 Digimon, DP 4000, play cost 4, Champion, [Dinosaur], Data.
//! Digivolve: cost 2 from a Lv.3 Red.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Jamming＞ is the entire effect text — a printed §16-9 keyword, expressed as
//! `properties: &[Property::Jamming]` (no `effects`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-016",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_jamming() {
        assert_eq!(CARD.properties, &[Property::Jamming]);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
    }
}
