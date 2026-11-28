//! [Gyuukimon]（ギュウキモン） Token — created by LM-018 Gyuukimon.
//! Digimon / Purple / play cost 7 / Lv.5 / Ultimate / Virus / Dark Animal / DP 3000.
//! Effect: (none). Inherited: (none). Security: (none).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "LM-GyuukimonToken",
    name: "ギュウキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DARK_ANIMAL],
    token: true,
    ..CardDef::EMPTY
};
