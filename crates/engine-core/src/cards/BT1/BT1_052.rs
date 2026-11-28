//! BT1-052 Seasarmon（シーサモン） — Yellow Lv.4 Digimon, DP 4000, play cost 4, Champion, [Holy Beast], Vaccine.
//! Digivolve: Lv.3 Yellow: Cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-052",
    name: "シーサモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_printed_jamming() {
        assert!(CARD.properties.contains(&Property::Jamming));
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 4);
    }
}
