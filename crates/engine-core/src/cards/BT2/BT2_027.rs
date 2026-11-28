//! BT2-027 Zudomon（ズドモン） — Blue Lv.5 Digimon, DP 9000, play cost 6, Ultimate, [Sea Beast], Data.
//! Digivolve: Lv.4 Blue, cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + one digivolve line only. (Oracle lists the attribute as "Sea Beast", which is
//! a Type, not an attribute; no card text references it, so the attribute field is omitted.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-027",
    name: "ズドモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_digivolve_line() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 9000);
        assert_eq!(CARD.play_cost, 6);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert_eq!(CARD.digivolve[0].cost, 3);
    }
}
