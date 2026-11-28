//! BT1-069 Ogremon（オーガモン） — Green Lv.4 Digimon, DP 4000, play cost 4, Champion, [Demon], Virus.
//! Digivolve: Lv.3 Green: Cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-069",
    name: "オーガモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::DEMON],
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
