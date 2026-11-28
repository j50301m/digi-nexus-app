//! BT1-013 Muchomon（ムーチョモン） — Red Lv.3 Digimon, DP 5000, play cost 3, Rookie, [Avian], Data.
//! Digivolve: cost 1 from a Lv.2 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-013",
    name: "ムーチョモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::AVIAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 5000);
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["鳥型"]
        );
        assert_eq!(CARD.digivolve[0].cost, 1);
    }
}
