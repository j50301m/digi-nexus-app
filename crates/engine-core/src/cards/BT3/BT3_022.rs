//! BT3-022 Penguinmon（ペンモン） — Blue Digimon, Lv.3, DP 5000, play cost 3, Rookie, [Avian], Vaccine.
//! Digivolve: Lv.2 Blue: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — no printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-022",
    name: "ペンモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AVIAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_stats() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT3-022").expect("registered");
        assert_eq!(d.dp, 5000);
        assert_eq!(d.digivolve.first().map(|r| r.cost), Some(1));
        assert!(d.effects.is_empty() && d.persistent.is_empty());
    }
}
