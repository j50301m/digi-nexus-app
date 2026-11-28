//! ST13-10 Gladimon（グラディモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Warrior], Vaccine.
//! Digivolve: cost 1 from a Lv.3 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-10",
    name: "グラディモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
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
    traits: &[crate::TypeTrait::WARRIOR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.number, "ST13-10");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 4);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
