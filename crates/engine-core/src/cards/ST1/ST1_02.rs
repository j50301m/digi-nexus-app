//! ST1-02 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 3000, play cost 2, [Bird].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! French-vanilla: stats only, no effect logic (empty `effects`/`persistent`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-02",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    // §8-1-2-1: digivolve from any Lv.2 for cost 0.
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    }],
    traits: &[crate::TypeTrait::BIRD],
    ..CardDef::EMPTY
};
