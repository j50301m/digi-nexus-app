//! BT3-059 Commandramon（コマンドラモン） — Black Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Cyborg][D-Brigade],
//! Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla. DATA NOTE: the scraper recorded `dp: null` for this card (same bug class as
//! BT2-072 Vilemon); the batch oracle backfilled it to DP 3000 — used here. The digivolve line's
//! colour array is empty in the oracle (`"colors": []`), so the requirement is a single
//! colour-agnostic Lv.2 line (`color: None`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-059",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 3000); // backfilled
        assert_eq!(CARD.play_cost, 2);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.colors, &[Color::Black]);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Black]);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 0);
    }
}
