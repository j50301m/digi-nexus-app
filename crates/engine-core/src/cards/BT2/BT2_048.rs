//! BT2-048 Cherrymon（ジュレイモン） — Green Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Vegetation], Virus.
//! Digivolve: Green Lv.4: Cost 2.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Blocker＞ (§16-5) — a `Property`, no triggered effect.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-048",
    name: "ジュレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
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
    traits: &[crate::TypeTrait::VEGETATION],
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
    fn has_blocker_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-048"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
