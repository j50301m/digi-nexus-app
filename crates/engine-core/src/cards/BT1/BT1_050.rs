//! BT1-050 Liollmon（レオルモン） — Yellow Lv.3 Digimon, DP 4000, play cost 3, Rookie, [Holy Beast], Vaccine.
//! Digivolve: Lv.2 Yellow: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-050",
    name: "レオルモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_correct() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.colors, &[Color::Yellow]);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
