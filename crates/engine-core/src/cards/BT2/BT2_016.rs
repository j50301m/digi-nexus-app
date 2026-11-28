//! BT2-016 Lavogaritamon（ラヴォガリータモン） — Red Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Rock Dragon], Virus.
//! Digivolve: Red Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats and digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-016",
    name: "ラヴォガリータモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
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
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 8000);
        assert_eq!(CARD.play_cost, 7);
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }
}
