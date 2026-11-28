//! BT1-071 Vegiemon（ベジーモン） — Green Lv.4 Digimon, DP 6000, play cost 4, Champion, [Carnivorous Plant], Virus.
//! Digivolve: Lv.3 Green: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-071",
    name: "ベジーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CARNIVOROUS_PLANT],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_correct() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 4);
        assert!(CARD.effects.is_empty());
    }
}
