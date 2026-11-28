//! BT8-061 Thundermon（サンダーボールモン） — Black Digimon, Lv.4, DP 6000, play cost 4, Champion, [Mutant], Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (Rule) Name: Also treated as [Mamemon].
//! Inherited: (none)
//! Security: (none)
//!
//! - The sole effect is a name-alias (Q1744): this card is ALWAYS also treated as if it has the
//!   [Mamemon] name — an errata-added "(Rule)". Modeled as `also_named: &["マメモン"]` so every
//!   name view (`name_is` / `name_contains`) counts it as [Mamemon] (e.g. BT8-068 BanchoMamemon's
//!   "another [Mamemon]" grant, BT8-065 CatchMamemon's hand/trash return). No ＜...＞ keyword,
//!   no trigger — purely a static name property, so the card is otherwise vanilla.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-061",
    name: "サンダーボールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MUTANT],
    // (Rule) Q1744: always also treated as name [Mamemon].
    also_named: &["マメモン"],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Q1744: the (Rule) name alias — this card is also treated as [Mamemon] while keeping its
    // printed name.
    #[test]
    fn also_treated_as_mamemon() {
        assert!(
            crate::test_name_is(&CARD, "マメモン"),
            "also named [Mamemon]"
        );
        assert!(
            crate::test_name_contains(&CARD, "マメモン"),
            "name view contains [Mamemon]"
        );
        assert!(
            crate::test_name_is(&CARD, "サンダーボールモン"),
            "keeps its printed name"
        );
    }
}
