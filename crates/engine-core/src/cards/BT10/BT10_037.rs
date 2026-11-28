//! BT10-037 Weddinmon（ウェディンモン） — Yellow Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Fairy], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed/inherited/security effect. Just stats + the printed digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-037",
    name: "ウェディンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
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
        g.players[0].battle.push(inst(1, "BT10-037"));
        let e = Engine::new(g, &reg);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
