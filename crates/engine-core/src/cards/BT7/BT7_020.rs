//! BT7-020 Shellmon（シェルモン） — Blue Digimon, Lv.4, DP 6000, play cost 4, Champion, [Mollusk], Data.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — no printed / inherited / security effects. Stats + the single printed
//! digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-020",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MOLLUSK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Vanilla: the card registers with its printed stats and its single digivolve line, and carries
    // no effects / persistents.
    #[test]
    fn registers_with_stats_and_no_effects() {
        let reg = Registry::new(vec![&CARD]);
        let def = reg.get("BT7-020").expect("registered");
        assert_eq!(def.name, "シェルモン");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.colors, &[Color::Blue]);
        assert_eq!(def.level, 4);
        assert_eq!(def.dp, 6000);
        assert_eq!(def.play_cost, 4);
        assert_eq!(def.form.as_trait(), ["成熟期"]);
        assert_eq!(def.attribute.as_trait(), ["データ種"]);
        assert!(def.effects.is_empty());
        assert!(def.persistent.is_empty());
        assert_eq!(def.digivolve.len(), 1);
        assert_eq!(def.digivolve[0].level, Some(3));
        assert_eq!(def.digivolve[0].cost, 2);
    }
}
