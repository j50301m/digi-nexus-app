//! BT1-064 Goblimon（ゴブリモン） — Green Lv.3 Digimon, DP 3000, play cost 2, Rookie, [Demon], Virus.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-064",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::DEMON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_are_correct() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Green]); // the printed circle is green
        assert!(CARD.effects.is_empty());
    }
}
