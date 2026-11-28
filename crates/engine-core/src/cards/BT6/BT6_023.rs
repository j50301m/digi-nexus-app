//! BT6-023 Octomon（オクタモン） — Blue Digimon, Lv.4, DP 7000, play cost 5, Champion, [Mollusk], Virus.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla Champion — no printed / inherited / security effects, just stats + a digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-023",
    name: "オクタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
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

    #[test]
    fn stats_and_registration() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT6-023").expect("registered");
        assert_eq!(d.name, "オクタモン");
        assert_eq!(d.card_type, CardType::Digimon);
        assert_eq!(d.colors, &[Color::Blue]);
        assert_eq!(d.level, 4);
        assert_eq!(d.dp, 7000);
        assert_eq!(d.play_cost, 5);
        assert_eq!(d.form.as_trait(), ["成熟期"]);
        assert_eq!(d.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(
            d.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["軟体型"]
        );
        assert_eq!(d.digivolve.len(), 1);
        assert_eq!(d.digivolve[0].cost, 2);
        assert_eq!(d.digivolve[0].level, Some(3));
        assert!(d.effects.is_empty());
        assert!(d.persistent.is_empty());
    }
}
