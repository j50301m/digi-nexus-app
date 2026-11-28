//! BT1-026 Breakdramon（ブレイクドラモン） — Red Lv.6 Digimon, DP 11000, play cost 12, Mega, [Machine Dragon], Virus.
//! Digivolve: cost 3 from a Lv.5 Red.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and
//!         survives the battle, it performs any security checks it normally would.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Piercing＞ is the entire effect text — a printed §16-7 keyword, expressed as
//! `properties: &[Property::Piercing]` (no `effects`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-026",
    name: "ブレイクドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    properties: &[Property::Piercing],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_piercing() {
        assert_eq!(CARD.properties, &[Property::Piercing]);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 11000);
        assert_eq!(CARD.play_cost, 12);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
    }
}
