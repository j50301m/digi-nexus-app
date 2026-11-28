//! BT3-076 Candlemon（キャンドモン） — Purple Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Flame], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla. DP was scraper-null in the oracle (`[DP-BACKFILLED]`); the printed value is 3000
//! (wikimon / cards.jsonl cross-reference), authored here. The digivolve line is a plain Lv.2
//! source at cost 0 (no colour on the oracle's dr line).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-076",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::FLAME],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.colors, &[Color::Purple]);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert!(CARD.effects.is_empty());
    }
}
