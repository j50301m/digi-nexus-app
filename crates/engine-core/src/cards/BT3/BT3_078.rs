//! BT3-078 Shamanmon（シャーマモン） — Purple Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Demon], Data.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-078",
    name: "シャーマモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::DEMON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple][..]);
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert!(CARD.effects.is_empty());
    }
}
