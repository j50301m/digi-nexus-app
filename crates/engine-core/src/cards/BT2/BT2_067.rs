//! BT2-067 DemiDevimon（ピコデビモン） — Purple Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Evil], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla Digimon — stats + one digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-067",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::EVIL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple][..]);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 0);
    }
}
