//! BT3-028 Bastemon（バステモン） — Blue Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Beastkin], Virus.
//! Digivolve: Lv.4 Blue: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-028",
    name: "バステモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_stats() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT3-028").expect("registered");
        assert_eq!(d.level, 5);
        assert_eq!(d.dp, 8000);
        assert_eq!(d.play_cost, 7);
        assert!(d.effects.is_empty() && d.persistent.is_empty());
    }
}
