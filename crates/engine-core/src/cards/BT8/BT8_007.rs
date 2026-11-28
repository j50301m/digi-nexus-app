//! BT8-007 Gazimon（ガジモン） — Red Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Mammal], Virus.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + the single printed Lv.2 digivolve line only (no effects / inherited / security).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-007",
    name: "ガジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A vanilla has no effects/persistents/security — assert the shape so a later edit that adds one
    // is deliberate (the oracle prints no [Effect]/[Inherited]/[Security]).
    #[test]
    fn is_vanilla_with_one_digivolve_line() {
        assert!(CARD.effects.is_empty(), "no printed effects");
        assert!(CARD.persistent.is_empty(), "no persistents");
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert_eq!(CARD.digivolve[0].level, Some(2));
        assert_eq!(CARD.digivolve[0].colors, &[Color::Red]);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
    }
}
