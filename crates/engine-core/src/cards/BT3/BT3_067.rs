//! BT3-067 Tankmon（タンクモン） — Black Digimon, Lv.4, DP 6000, play cost 6, Champion, [Cyborg], Data.
//! Digivolve: Black Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats and digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-067",
    name: "タンクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 6);
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.digivolve[0].level, Some(3));
        assert_eq!(CARD.digivolve[0].cost, 1);
    }
}
