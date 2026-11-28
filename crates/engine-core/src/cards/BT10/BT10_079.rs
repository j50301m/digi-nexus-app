//! BT10-079 Sandiramon（サンティラモン） — Purple Digimon, Lv.5, DP 6000, play cost 5, Ultimate, Virus,
//! [Holy Beast]/[Deva].
//! Digivolve: Purple Lv.4: cost 2.
//! Effect: (none — vanilla)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-079",
    name: "サンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_correct_stats() {
        assert_eq!(CARD.number, "BT10-079");
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.digivolve[0].cost, 2);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
    }
}
