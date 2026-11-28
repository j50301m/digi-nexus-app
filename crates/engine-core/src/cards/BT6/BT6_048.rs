//! BT6-048 Parasaurmon（パラサウモン） — Green Digimon, Lv.4, DP 5000, play cost 3, Champion, [Dinosaur], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — no printed/inherited/security effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-048",
    name: "パラサウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_expected_stats() {
        let reg = Registry::new(vec![&CARD]);
        let def = reg.get("BT6-048").expect("registered");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.colors, &[Color::Green]);
        assert_eq!(def.level, 4);
        assert_eq!(def.dp, 5000);
        assert_eq!(def.play_cost, 3);
        assert!(def.effects.is_empty(), "no effects");
        assert!(def.persistent.is_empty(), "no persistents");
    }
}
