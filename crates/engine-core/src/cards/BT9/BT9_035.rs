//! BT9-035 Starmon（スターモン） — Yellow Digimon, Lv.4, DP 6000, play cost 4, Champion, [Mutant], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — stat line + the single Lv.3 Yellow digivolve source, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-035",
    name: "スターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_vanilla_champion() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("BT9-035").is_some());
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        assert_eq!(CARD.dp, 6000);
    }
}
