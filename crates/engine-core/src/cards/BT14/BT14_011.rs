//! BT14-011 Monochromon（モノクロモン） — Digimon / Red / Lv.4 / DP 5000 / play 4 / digivolve Red 2 from Lv.3 /
//!   Champion / Data / [Ankylosaur].
//! Effect: ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Blocker＞ (§16-5) — a `Property` icon (no `effects`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-011",
    name: "モノクロモン",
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
    traits: &[crate::TypeTrait::ANKYLOSAUR],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT14-011"));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
