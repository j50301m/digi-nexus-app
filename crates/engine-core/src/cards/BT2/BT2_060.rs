//! BT2-060 Megadramon（メガドラモン） — Black Digimon, Lv.5, DP 9000, play cost 6, Ultimate, [Cyborg], Virus.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-060",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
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
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert_eq!(CARD.digivolve[0].level, Some(4));
        assert!(CARD.effects.is_empty() && CARD.persistent.is_empty());
    }
}
