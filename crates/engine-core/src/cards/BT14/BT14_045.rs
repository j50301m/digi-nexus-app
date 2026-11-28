//! BT14-045 Kuwagamon（クワガーモン） — Digimon / Green / Lv.4 / DP 5000 / play 4 / digivolve Green 2 from Lv.3
//!   / Champion / Virus
//! Traits: Insectoid
//! [Effect]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! ＜Jamming＞ (§16-9) is a printed engine-enforced keyword (`Property::Jamming`); the §13-1-8-3
//! security-battle immunity lives in the battle resolution, this card only declares the icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-045",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_jamming() {
        assert!(CARD.properties.contains(&Property::Jamming));
    }
}
