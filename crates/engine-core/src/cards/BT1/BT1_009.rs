//! BT1-009 Monodramon（モノドラモン） — Red Lv.3 Digimon, DP 3000, play cost 2, Rookie, [Mini Dragon], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-009",
    name: "モノドラモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::MINI_DRAGON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
        assert_eq!(CARD.attribute.as_trait(), ["ワクチン種"]);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["小竜型"]
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 0);
    }
}
