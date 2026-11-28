//! BT10-047 RedVegiemon（レッドベジーモン） — Green Digimon, Lv.4, DP 3000, play cost 3, Champion, [Vegetation], Virus.
//! Digivolve: Green Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed/inherited/security effect. Just stats + the printed digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-047",
    name: "レッドベジーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn vanilla_has_no_effects() {
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT10-047"));
        let e = Engine::new(g, &reg);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
