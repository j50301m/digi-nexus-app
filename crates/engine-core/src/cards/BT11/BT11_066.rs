//! BT11-066 Tekkamon（テッカモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Machine], Virus.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Reboot＞ icon (`properties: &[Property::Reboot]`, §16-11) — fixed engine behaviour, no
//!   custom body.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-066",
    name: "テッカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Reboot],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_reboot_icon() {
        assert!(CARD.properties.contains(&Property::Reboot));
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 7000);
    }
}
