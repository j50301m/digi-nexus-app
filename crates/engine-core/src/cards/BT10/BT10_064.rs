//! BT10-064 Gogmamon（ゴグマモン） — Black Digimon, Lv.5, DP 8000, play cost 5, Ultimate, [Rock], Vaccine.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: (none — vanilla; the Q&A oracle / dump show no top-box, inherited, or security effect)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-064",
    name: "ゴグマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ROCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 8000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.attribute.as_trait(), ["ワクチン種"]);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
