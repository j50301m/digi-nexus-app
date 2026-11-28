//! BT14-025 Shellmon（シェルモン） — Digimon / Blue / Lv.4 / DP 6000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Mollusk · Form Champion · Attribute Data
//! [Effect] ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that
//!   deletion.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! ＜Evade＞ = `Property::Evade` (engine-fixed §16-22). Whole card is the printed icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-025",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::MOLLUSK],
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
        g.players[0].battle.push(inst(1, &["BT14-025"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
    }
}
