//! ST15-07 Tankmon（タンクモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, [Cyborg], Data.
//! Digivolve: Lv.3 Black, cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Jamming＞ is a printed keyword icon (§16-9), so it is a `Property` in `properties` — no
//! `effects` entry needed (the icon's battle behaviour is engine-resolved, like ST8-08's printed
//! ＜Jamming＞).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST15-07",
    name: "タンクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-07"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
