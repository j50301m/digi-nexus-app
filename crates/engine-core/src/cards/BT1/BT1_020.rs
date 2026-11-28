//! BT1-020 Groundramon（グラウンドラモン） — Red Lv.5 Digimon, DP 6000, play cost 5, Ultimate, [Earth Dragon], Virus.
//! Digivolve: cost 2 from a Lv.4 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-020",
    name: "グラウンドラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::EARTH_DRAGON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.digivolve[0].cost, 2);
    }
}
