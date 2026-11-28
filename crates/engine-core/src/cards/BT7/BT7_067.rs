//! BT7-067 Ghostmon（ゴースモン） — Purple Digimon, Lv.3, DP 5000, play cost 3, Rookie, [Ghost], Data.
//! Digivolve: Purple Lv.2: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — stats + a single printed digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-067",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::GHOST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_registration() {
        let reg = Registry::new(vec![&CARD]);
        let def = reg.get("BT7-067").expect("registered");
        assert_eq!(def.name, "ゴースモン");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.colors, &[Color::Purple]);
        assert_eq!(def.level, 3);
        assert_eq!(def.dp, 5000);
        assert_eq!(def.play_cost, 3);
        assert_eq!(def.attribute.as_trait(), ["データ種"]);
        assert_eq!(def.form.as_trait(), ["成長期"]);
        assert!(def.effects.is_empty(), "vanilla — no effects");
        assert_eq!(def.digivolve.len(), 1);
    }
}
