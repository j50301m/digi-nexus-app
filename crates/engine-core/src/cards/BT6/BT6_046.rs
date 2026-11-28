//! BT6-046 Pomumon（ポームモン） — Green Digimon, Lv.3, DP 5000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: Green Lv.2: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed/inherited/security effects. NOTE the unusual digivolve line: Green
//! Lv.2 for cost **1** (most Lv.3 digivolve from a Lv.2 for 0). Checked against the card: cost 1
//! is what this 5000-DP Rookie really prints.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-046",
    name: "ポームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::VEGETATION],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_expected_stats_and_cost1_line() {
        let reg = Registry::new(vec![&CARD]);
        let def = reg.get("BT6-046").expect("registered");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.colors, &[Color::Green]);
        assert_eq!(def.level, 3);
        assert_eq!(def.dp, 5000);
        assert_eq!(def.play_cost, 3);
        assert!(def.effects.is_empty(), "no effects");
        // The unusual cost-1 digivolve-from-Lv.2 line.
        assert_eq!(def.digivolve.len(), 1);
        assert_eq!(def.digivolve[0].level, Some(2));
        assert_eq!(
            def.digivolve[0].cost, 1,
            "Green Lv.2 → cost 1 (oracle-confirmed)"
        );
    }
}
