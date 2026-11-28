//! BT1-047 Tinkermon（ティンカーモン） — Yellow Lv.3 Digimon, DP 3000, play cost 3, Rookie, [Fairy], Virus.
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-047",
    name: "ティンカーモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::FAIRY],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 3);
        assert!(CARD.effects.is_empty());
    }
}
