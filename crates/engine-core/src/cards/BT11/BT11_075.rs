//! BT11-075 DoKunemon（ドクネモン） — Purple Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Larva], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no boxes. Whole-card ownership is just the stat line + the single purple
//! Lv.2 digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-075",
    name: "ドクネモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::LARVA],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The vanilla stat line is registered (a smoke test the file builds + the card resolves).
    #[test]
    fn registers_with_expected_stats() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT11-075").expect("registered");
        assert_eq!(d.level, 3);
        assert_eq!(d.dp, 4000);
        assert_eq!(d.play_cost, 3);
        assert!(d.effects.is_empty(), "vanilla — no effects");
        assert_eq!(d.digivolve.len(), 1, "one purple Lv.2 line");
    }
}
