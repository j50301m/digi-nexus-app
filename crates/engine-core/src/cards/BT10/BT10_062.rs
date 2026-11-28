//! BT10-062 Golemon（ゴーレモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Mineral], Virus.
//! Digivolve: Black Lv.3: Cost 1.
//! Effect: (none — vanilla; the Q&A oracle / dump show no top-box, inherited, or security effect)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-062",
    name: "ゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 5000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
