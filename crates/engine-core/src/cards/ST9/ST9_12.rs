//! ST9-12 JewelBeemon（ジュエルビーモン） — Green Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Insectoid],
//! Vaccine.
//! Digivolve: cost 2 from a Lv.4 Green.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Ultimate (Insectoid line body).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST9-12",
    name: "ジュエルビーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 7000);
        assert_eq!(CARD.play_cost, 6);
        assert_eq!(CARD.attribute.as_trait(), ["ワクチン種"]);
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
