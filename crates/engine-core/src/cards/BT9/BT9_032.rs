//! BT9-032 ToyAgumon（トイアグモン） — Yellow Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Puppet], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed / inherited / security effect. Only the stat line + the single
//! Lv.2 Yellow digivolve source.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-032",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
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
    fn is_vanilla_rookie() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("BT9-032").is_some());
        assert!(CARD.effects.is_empty(), "no printed effects");
        assert!(CARD.persistent.is_empty(), "no persistent effects");
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.level, 3);
    }
}
