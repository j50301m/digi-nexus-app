//! BT10-074 Quetzalmon（クアトルモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Armor Form, Free,
//! [Mythical Beast].
//! Digivolve: Purple Lv.3: cost 2.
//! Effect: ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Armor Purge＞ is the fixed §16-19 printed icon (`Property::ArmorPurge`) — the engine expands the
//! would-be-deleted replacement; the card only declares the icon. `form: Form::Armor` (the §2 Armor
//! Form).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-074",
    name: "クアトルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    properties: &[Property::ArmorPurge],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_armor_purge_and_armor_form() {
        assert_eq!(CARD.number, "BT10-074");
        assert_eq!(CARD.form.as_trait(), ["アーマー体"]);
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }
}
