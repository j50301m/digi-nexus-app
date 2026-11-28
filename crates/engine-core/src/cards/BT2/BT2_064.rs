//! BT2-064 HiAndromon（ハイアンドロモン） — Black Digimon, Lv.6, DP 12000, cost 10, [Cyborg].
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla Mega — no printed / inherited / security effect; only stats + the printed
//! digivolution line (cost 2 from a Lv.5 Black).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-064",
    name: "ハイアンドロモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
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
    traits: &[crate::TypeTrait::CYBORG],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 12000);
        assert_eq!(CARD.play_cost, 10);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].level, Some(5));
        assert_eq!(CARD.digivolve[0].colors, &[Color::Black][..]);
        assert_eq!(CARD.digivolve[0].cost, 2);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
