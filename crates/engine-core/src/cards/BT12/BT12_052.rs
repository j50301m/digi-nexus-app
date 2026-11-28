//! BT12-052 Potamon（ポテモン） — Green Digimon, Lv.4, DP 6000, play cost 6, Champion, Vaccine, [Food].
//! Digivolve: Green Lv.3: Cost 1.
//! [Effect] (none)
//! [Inherited] (none)
//! [Security] (none)
//!
//! A vanilla Champion (no effects) — only stats + the printed digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-052",
    name: "ポテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FOOD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 1);
        assert_eq!(CARD.effects.len(), 0);
    }
}
