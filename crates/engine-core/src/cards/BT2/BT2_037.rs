//! BT2-037 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 10000, play cost 7, Ultimate, [Archangel],
//! Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Digimon — no effects; stats + the printed digivolution line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-037",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 10000);
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.play_cost, 7);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Yellow][..]);
        assert!(CARD.effects.is_empty());
    }
}
