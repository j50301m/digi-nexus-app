//! BT1-057 Sirenmon（セイレーンモン） — Yellow Lv.5 Digimon, DP 6000, play cost 5, Ultimate, [Shaman], Data.
//! Digivolve: Lv.4 Yellow: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-057",
    name: "セイレーンモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::SHAMAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_correct() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert!(CARD.effects.is_empty());
    }
}
