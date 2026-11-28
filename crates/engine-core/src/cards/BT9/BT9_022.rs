//! BT9-022 Ebidramon（エビドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 3, Champion, [Aquatic], Data.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed/inherited/security effect. Just stats + the printed digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-022",
    name: "エビドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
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
        g.players[0].battle.push(inst(1, "BT9-022"));
        let e = Engine::new(g, &reg);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
