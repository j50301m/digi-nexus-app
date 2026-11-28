//! BT1-027 Armadillomon（アルマジモン） — Blue Lv.3 Digimon, DP 4000, play cost 2, Rookie, [Mammal], Free.
//! Digivolve: cost 1 from a Lv.2 Blue.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-027",
    name: "アルマジモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 2);
        assert!(CARD.effects.is_empty());
    }
}
