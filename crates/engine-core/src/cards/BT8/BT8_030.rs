//! BT8-030 Surfimon（サーフィモン） — Blue/Black Digimon, Lv.6, DP 13000, play cost 10, Mega, [Cyborg], Vaccine.
//! Digivolve: Blue/Black Lv.5: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + the single Blue/Black-Lv.5 digivolve line only (no boxes). 2-colour card
//! (`colors: &[Blue, Black]`), so a Lv.5 of EITHER colour satisfies the printed line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-030",
    name: "サーフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(10),
    form: Form::Mega,
    // 2-colour card: a Lv.5 of EITHER colour satisfies the printed line (§8-1-2-1 OR), so two
    // single-colour lines (the ST10-04 convention; `digivolve_line_ok` ANDs a line's `colors`).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
        DigivolveReq {
            colors: &[Color::Black],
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
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};
