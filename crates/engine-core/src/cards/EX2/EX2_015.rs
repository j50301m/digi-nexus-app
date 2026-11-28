//! EX2-015 Seasarmon（シーサモン） — Digimon / Blue / Lv.4 / DP 6000 / play 5 /
//!   digivolve Blue 2 from Lv.3 / Champion / Vaccine / [Holy Beast].
//! [Effect] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! Printed ＜Jamming＞ (§16-5): a `Property::Jamming` icon, no triggered effect.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX2-015",
    name: "シーサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX2-015"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
