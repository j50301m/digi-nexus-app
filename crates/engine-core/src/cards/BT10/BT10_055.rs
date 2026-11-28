//! BT10-055 Gryphonmon（グリフォモン） — Green/Yellow Digimon, Lv.6, DP 13000, play cost 10, Mega,
//! [Mythical Beast], Data.
//! Digivolve: Green/Yellow Lv.5: Cost 3.
//! Effect: (none — vanilla)
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: a two-colour Lv.5 line modeled as TWO single-colour OR `DigivolveReq` lines (the
//!   §8-1-2-1 codebase convention — a Lv.5 source of EITHER colour for cost 3).
//! - no printed / inherited / security effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-055",
    name: "グリフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_two_or_lines() {
        assert_eq!(CARD.colors, &[Color::Green, Color::Yellow]);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 13000);
        assert_eq!(CARD.play_cost, 10);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "two single-colour OR digivolve lines"
        );
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
        assert!(CARD.persistent.is_empty());
    }
}
