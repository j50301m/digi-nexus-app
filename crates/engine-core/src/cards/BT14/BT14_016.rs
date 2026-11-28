//! BT14-016 Triceramon（トリケラモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / digivolve Red 2 from Lv.4 /
//!   Ultimate / Data / [Ceratopsian].
//! Effect: ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!         opponent's unsuspended Digimon with the highest DP.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Raid＞ (§16-23) — a `Property` icon (no `effects`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-016",
    name: "トリケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CERATOPSIAN],
    properties: &[Property::Raid],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn has_printed_raid() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT14-016"));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Raid));
    }
}
