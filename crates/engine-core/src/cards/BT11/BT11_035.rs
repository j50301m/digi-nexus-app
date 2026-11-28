//! BT11-035 ClearAgumon（クリアアグモン） — Yellow Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Puppet], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie: stats + a single same-colour digivolve line, no boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-035",
    name: "クリアアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_single_yellow_line() {
        assert_eq!(CARD.colors, &[Color::Yellow]);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Yellow]);
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert!(CARD.effects.is_empty(), "vanilla — no boxes");
    }
}
