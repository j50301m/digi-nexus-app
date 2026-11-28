//! BT5-066 WaruMonzaemon（ワルもんざえモン） — Black Digimon, Lv.5, DP 6000, play cost 5, Ultimate, [Puppet],
//! Virus.
//! Digivolve: Black Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla Lv.5 Digimon — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-066",
    name: "ワルもんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    traits: &[crate::TypeTrait::PUPPET],
    ..CardDef::EMPTY
};
