//! BT3-032 Armadillomon（アルマジモン） — Yellow Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mammal], Free.
//! Digivolve: Lv.2 Yellow: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-032",
    name: "アルマジモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_stats() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT3-032").expect("registered");
        assert_eq!(d.colors, &[Color::Yellow]);
        assert_eq!(d.dp, 4000);
        assert!(d.effects.is_empty() && d.persistent.is_empty());
    }
}
