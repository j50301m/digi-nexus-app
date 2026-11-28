//! BT14-021 Syakomon（シャコモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Crustacean · Form Rookie · Attribute Virus
//! [Effect] ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that
//!   deletion.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! ＜Evade＞ = `Property::Evade` (engine-fixed §16-22). Whole card is the printed icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-021",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
    properties: &[Property::Evade],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_evade() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-021"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
    }
}
