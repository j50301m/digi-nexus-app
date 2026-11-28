//! BT8-017 UltimateBrachiomon（アルティメットブラキモン） — Red/Black Digimon, Lv.6, DP 13000, play cost 10, Mega,
//! [Cyborg]/[X-Antibody], Data.
//! Digivolve: Red/Black Lv.5: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — two-colour stats + the printed Lv.5 digivolve line. The oracle line "RedBlack 3 from
//! Lv.5" is a 2-colour card's digivolve requirement satisfied by a Lv.5 source of EITHER colour
//! (§8-1-2-1 OR), encoded as TWO single-colour lines (the ST10-04 convention; `digivolve_line_ok`
//! ANDs a line's `colors`, so `&[Red, Black]` would wrongly demand a dual-colour source). [X-Antibody]
//! is a printed trait (no behaviour on this card — there is no inherited ＜Decoy＞/＜Reboot＞ box).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-017",
    name: "アルティメットブラキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vanilla_two_colour_with_two_single_colour_digivolve_lines() {
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.colors, &[Color::Red, Color::Black]);
        // The "RedBlack from Lv.5" requirement is OR — one single-colour line per colour, not one
        // dual-colour AND line (§8-1-2-1).
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Red]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Black]);
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.cost == 3 && r.level == Some(5))
        );
        assert_eq!(CARD.dp, 13000);
    }
}
