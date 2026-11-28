//! BT10-010 Asuramon（アシュラモン） — Red Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Wizard], Vaccine.
//! Digivolve: Red Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.5 — stats + the single printed digivolve line, no effect boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-010",
    name: "アシュラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats_registered() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT10-010").expect("registered");
        assert_eq!(d.dp, 8000);
        assert_eq!(d.play_cost, 7);
        assert_eq!(d.level, 5);
        assert!(d.effects.is_empty(), "vanilla — no effects");
        assert_eq!(d.digivolve.len(), 1, "single Red Lv.4 line");
    }
}
