//! BT1-019 DarkTyrannomon（ダークティラノモン） — Red Lv.4 Digimon, DP 6000, play cost 6, Champion, [Dinosaur], Virus.
//! Digivolve: cost 1 from a Lv.3 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-019",
    name: "ダークティラノモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 6);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.digivolve[0].cost, 1);
    }
}
