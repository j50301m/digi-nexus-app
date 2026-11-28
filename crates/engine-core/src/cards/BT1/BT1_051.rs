//! BT1-051 Reppamon（レッパモン） — Yellow Lv.4 Digimon, DP 4000, play cost 3, Champion, [Holy Beast], Vaccine.
//! Digivolve: Lv.3 Yellow: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-051",
    name: "レッパモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_correct() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.colors, &[Color::Yellow]);
        assert!(CARD.effects.is_empty());
    }
}
