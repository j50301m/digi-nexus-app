//! BT7-050 Triceramon（トリケラモン） — Green Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Ceratopsian], Data.
//! Digivolve: Green Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Digimon — only stats + its single digivolve line. No printed/inherited/security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-050",
    name: "トリケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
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
    traits: &[crate::TypeTrait::CERATOPSIAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_registration() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT7-050").expect("registered");
        assert_eq!(d.name, "トリケラモン");
        assert_eq!(d.card_type, CardType::Digimon);
        assert_eq!(d.colors, &[Color::Green]);
        assert_eq!(d.level, 5);
        assert_eq!(d.dp, 7000);
        assert_eq!(d.play_cost, 6);
        assert_eq!(d.form.as_trait(), ["完全体"]);
        assert_eq!(d.attribute.as_trait(), ["データ種"]);
        assert_eq!(
            d.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["角竜型"]
        );
        assert_eq!(d.digivolve.len(), 1);
        assert_eq!(d.digivolve[0].cost, 2);
        assert_eq!(d.digivolve[0].level, Some(4));
        // truly vanilla — no effects / persistents.
        assert!(d.effects.is_empty());
        assert!(d.persistent.is_empty());
    }
}
