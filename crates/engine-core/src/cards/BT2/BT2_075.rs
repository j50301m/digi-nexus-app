//! BT2-075 Myotismon（ヴァンデモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Undead], Virus.
//! Digivolve: Purple Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla Digimon — stats + one digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-075",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::UNDEAD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 7000);
        assert_eq!(CARD.play_cost, 6);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple][..]);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }
}
