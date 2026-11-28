//! BT8-041 Kyukimon（キュウキモン） — Yellow/Purple Digimon, Lv.5, DP 9000, play cost 7, Ultimate,
//! [Mysterious Beast], Virus.
//! Digivolve: Yellow/Purple Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.5 — stats + the printed Lv.4 cost-3 digivolve line only, no effect boxes.
//! "YellowPurple … from Lv.4" = a 2-colour card's requirement satisfied by a Lv.4 source of EITHER
//! colour (§8-1-2-1 OR), encoded as TWO single-colour lines (the ST10-04 convention;
//! `digivolve_line_ok` ANDs a line's `colors`, so `&[Yellow, Purple]` would wrongly demand a
//! dual-colour source).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-041",
    name: "キュウキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(7),
    // oracle: "YellowPurple 3 from Lv.4" — a Lv.4 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    ..CardDef::EMPTY
};
