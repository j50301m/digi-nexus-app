//! BT18-020 Syakomon（シャコモン） — Digimon / Blue / Lv.3 / DP 3000 / play cost 2 / Rookie / Virus / [Crustacean].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (Rule) Trait: Has [Aquatic] Type.
//! Inherited: (none)
//! Security: (none)
//!
//! - the ONLY effect is the A7 rule-trait grant: the card is treated as also having [Aquatic]
//!   (`rule_traits: &["水棲型"]`), on top of its printed [Crustacean] type. No active effect body.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT18-020",
    name: "シャコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
    rule_traits: &["水棲型"],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The (Rule) trait surfaces in base_traits alongside the printed [Crustacean] type.
    #[test]
    fn has_aquatic_rule_trait() {
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(
            traits.contains(&"甲殻類型"),
            "keeps the printed [Crustacean] type"
        );
        assert!(
            traits.contains(&"水棲型"),
            "gains the [Aquatic] (Rule) type"
        );
    }
}
