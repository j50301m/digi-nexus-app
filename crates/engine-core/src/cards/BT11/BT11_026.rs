//! BT11-026 Hyogamon（ヒョーガモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Virus, [Ice-Snow].
//! Digivolve: Blue Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — stats + the printed Blue Lv.3 cost-1 digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-026",
    name: "ヒョーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ICE_SNOW],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 5000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Blue]);
        assert_eq!(CARD.digivolve[0].level, Some(3));
        assert_eq!(CARD.digivolve[0].cost, 1);
        assert!(CARD.effects.is_empty(), "vanilla — no effect boxes");
    }
}
