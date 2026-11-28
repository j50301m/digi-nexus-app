//! BT14-010 Kokatorimon（コカトリモン） — Digimon / Red / Lv.4 / DP 5000 / play 4 / digivolve Red 2 from Lv.3 /
//!   Champion / Data / [Giant Bird].
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Jamming＞ (§16-9) — a `Property` icon (no `effects`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-010",
    name: "コカトリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT14-010"));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
