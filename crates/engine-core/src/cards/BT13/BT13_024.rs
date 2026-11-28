//! BT13-024 Gawappamon（ガワッパモン） — Digimon / Blue / Lv.4 / DP 5000 / play 4 / digivolve Blue 2 from Lv.3
//! Traits: Cyborg · Form Champion · Attribute Data
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!   the opponent to attack it instead.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! Pure vanilla ＜Blocker＞ — `Property::Blocker` (engine-fixed §16-5). No run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT13-024",
    name: "ガワッパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-024"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }
}
