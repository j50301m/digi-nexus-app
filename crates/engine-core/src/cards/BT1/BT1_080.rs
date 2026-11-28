//! BT1-080 Titamon（タイタモン） — Green Lv.6 Digimon, DP 12000, play cost 10, Mega, [Shaman], Virus.
//! Digivolve: Lv.5 Green: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-080",
    name: "タイタモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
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
    fn vanilla_stats() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert_eq!(CARD.play_cost, 10);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
