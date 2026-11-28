//! BT4-038 BushiAgumon（ブシアグモン） — Yellow Digimon, Lv.3, DP 3000, play cost 5, Rookie, [Dinosaur], Vaccine,
//! rarity U.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Rush＞ → `Property::Rush` (engine-fixed §16-15: it may attack the turn it enters, no
//! summoning sickness).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-038",
    name: "ブシアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};
