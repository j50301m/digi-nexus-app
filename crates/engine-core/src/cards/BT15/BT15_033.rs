//! BT15-033 Tapirmon（バクモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / digivolve Yellow 0 from Lv.2
//! Traits: Holy Beast · Form Rookie · Attribute Vaccine
//! [Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your
//!     security stack, prevent that deletion.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! - A pure vanilla ＜Barrier＞ Digimon: the §16-25 keyword is a printed icon
//!   (`Property::Barrier`); the engine expands its would-be-deleted-in-battle prevent. No custom
//!   `run`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT15-033",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Barrier],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-033"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }
}
