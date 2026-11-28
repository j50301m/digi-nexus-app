//! BT12-049 Yakiimon（ヤキイモン） — Green Digimon, Lv.4, DP 3000, play cost 3, Champion, Vaccine, [Vegetation].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!          opponent to attack it instead.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! A vanilla ＜Blocker＞ (§16-5) — a single fixed `Property::Blocker` icon, no triggered effect.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-049",
    name: "ヤキイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_blocker_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT12-049".into()]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
