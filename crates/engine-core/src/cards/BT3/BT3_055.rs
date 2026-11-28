//! BT3-055 Dinobeemon（ディノビーモン） — Green Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Mutant], Free.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!         the battle, it performs any security checks it normally would.)
//!         ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! Two printed constant keywords (§16-7 ＜Piercing＞ / §16-9 ＜Jamming＞) → `properties`. The engine
//! owns both behaviours; the card only declares the icons.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-055",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::Piercing, Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_piercing_and_jamming() {
        assert_eq!(CARD.properties, &[Property::Piercing, Property::Jamming]);
    }

    // ＜Jamming＞ is read off the active top: a Dinobeemon on the field reports both keywords.
    #[test]
    fn keywords_live_on_field() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT3-055".into()]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
