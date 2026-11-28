//! BT9-019 Crabmon（ガニモン） — Blue Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Crustacean], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed/inherited/security effect. Just stats + the printed digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-019",
    name: "ガニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // A vanilla Crabmon is a plain field Digimon with no effects (no decisions raised).
    #[test]
    fn vanilla_has_no_effects() {
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT9-019"));
        let e = Engine::new(g, &reg);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
